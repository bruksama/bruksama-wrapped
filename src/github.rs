use anyhow::{anyhow, Context, Result};
use reqwest::blocking::Client;
use serde::Deserialize;
use std::collections::HashMap;

pub struct GithubStats {
    pub total_commits: u32,
    pub total_prs: u32,
    pub repos_touched: Vec<RepoStat>,
    pub language_breakdown: Vec<(String, usize)>,
    pub contribution_weeks: Vec<[u8; 7]>,
    pub most_active_day: String,
    pub longest_streak: u32,
    pub first_commit_date: String,
    pub last_commit_date: String,
}

pub struct RepoStat {
    pub name: String,
    pub commits: u32,
    pub language: String,
    pub description: String,
}

#[derive(Deserialize)]
struct GraphqlResponse {
    data: Option<GraphqlData>,
    errors: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct GraphqlData {
    user: Option<UserData>,
}

#[derive(Deserialize)]
struct UserData {
    #[serde(rename = "contributionsCollection")]
    contributions_collection: ContributionsCollection,
}

#[derive(Deserialize)]
struct ContributionsCollection {
    #[serde(rename = "totalCommitContributions")]
    total_commit_contributions: u32,
    #[serde(rename = "totalPullRequestContributions")]
    total_pull_request_contributions: u32,
    #[serde(rename = "contributionCalendar")]
    contribution_calendar: ContributionCalendar,
}

#[derive(Deserialize)]
struct ContributionCalendar {
    weeks: Vec<ContributionWeek>,
}

#[derive(Deserialize)]
struct ContributionWeek {
    #[serde(rename = "contributionDays")]
    contribution_days: Vec<ContributionDay>,
}

#[derive(Deserialize)]
struct ContributionDay {
    #[serde(rename = "contributionCount")]
    contribution_count: u8,
    date: String,
    #[serde(rename = "weekday")]
    weekday: Option<u8>,
}

#[derive(Deserialize)]
struct Repo {
    name: String,
    language: Option<String>,
    description: Option<String>,
    #[serde(rename = "stargazers_count")]
    _stars: Option<u32>,
}

pub fn resolve_token(flag_token: Option<&str>) -> Result<String> {
    // 1. CLI flag
    if let Some(t) = flag_token
        && !t.is_empty() {
            return Ok(t.to_owned());
        }

    // 2. GH_TOKEN env var
    if let Ok(t) = std::env::var("GH_TOKEN")
        && !t.is_empty() {
            return Ok(t);
        }

    // 3. GITHUB_TOKEN env var (common alternative)
    if let Ok(t) = std::env::var("GITHUB_TOKEN")
        && !t.is_empty() {
            return Ok(t);
        }

    // 4. gh CLI hosts.yml — Windows AppData path
    let appdata = std::env::var("APPDATA").unwrap_or_default();
    let paths = [
        format!("{}/GitHub CLI/hosts.yml", appdata),
        format!("{}/.config/gh/hosts.yml", std::env::var("HOME").unwrap_or_default()),
        "C:/Users/c/AppData/Roaming/GitHub CLI/hosts.yml".to_string(),
    ];

    for path in &paths {
        if let Ok(content) = std::fs::read_to_string(path)
            && let Some(token) = extract_oauth_token(&content) {
                return Ok(token);
            }
    }

    // 5. Try `gh auth token` command
    if let Ok(output) = std::process::Command::new("gh")
        .args(["auth", "token"])
        .output()
    {
        let token = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if !token.is_empty() && !token.contains("not logged") {
            return Ok(token);
        }
    }

    Err(anyhow!(
        "No GitHub token found. Set GH_TOKEN env var, pass --github-token, or authenticate with `gh auth login`."
    ))
}

fn extract_oauth_token(yaml: &str) -> Option<String> {
    // Simple line-by-line parser for `oauth_token: <value>`
    for line in yaml.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("oauth_token:") {
            let val = trimmed.trim_start_matches("oauth_token:").trim();
            if !val.is_empty() {
                return Some(val.to_owned());
            }
        }
    }
    None
}

pub fn fetch_stats(token: &str, year: u16) -> Result<GithubStats> {
    let client = Client::builder()
        .user_agent("bruksama-wrapped/0.1")
        .build()?;

    let (contribution_weeks, total_commits, total_prs, first_commit_date, last_commit_date) =
        fetch_contributions(&client, token, year)
            .context("fetching contribution calendar")?;

    let repos = fetch_repos(&client, token).context("fetching repos")?;
    let (language_breakdown, repos_touched) =
        process_repos(&client, token, repos, year).context("processing repos")?;

    let most_active_day = find_most_active_day(&contribution_weeks);
    let longest_streak = compute_longest_streak(&contribution_weeks);

    Ok(GithubStats {
        total_commits,
        total_prs,
        repos_touched,
        language_breakdown,
        contribution_weeks,
        most_active_day,
        longest_streak,
        first_commit_date,
        last_commit_date,
    })
}

type ContributionResult = Result<(Vec<[u8; 7]>, u32, u32, String, String)>;
type RepoProcessResult = Result<(Vec<(String, usize)>, Vec<RepoStat>)>;

fn fetch_contributions(
    client: &Client,
    token: &str,
    year: u16,
) -> ContributionResult {
    let query = format!(
        r#"{{
  "query": "query {{ user(login: \"bruksama\") {{ contributionsCollection(from: \"{year}-01-01T00:00:00Z\", to: \"{year}-12-31T23:59:59Z\") {{ totalCommitContributions totalPullRequestContributions contributionCalendar {{ weeks {{ contributionDays {{ contributionCount date weekday }} }} }} }} }} }}"
}}"#,
        year = year
    );

    let resp: GraphqlResponse = client
        .post("https://api.github.com/graphql")
        .bearer_auth(token)
        .header("Content-Type", "application/json")
        .body(query)
        .send()
        .context("sending GraphQL request")?
        .json()
        .context("parsing GraphQL response")?;

    if let Some(errors) = resp.errors {
        return Err(anyhow!("GraphQL errors: {}", errors));
    }

    let user = resp
        .data
        .and_then(|d| d.user)
        .ok_or_else(|| anyhow!("no user data in GraphQL response"))?;

    let cc = user.contributions_collection;
    let total_commits = cc.total_commit_contributions;
    let total_prs = cc.total_pull_request_contributions;

    let mut weeks: Vec<[u8; 7]> = Vec::new();
    let mut all_days: Vec<&ContributionDay> = Vec::new();
    let raw_weeks = &cc.contribution_calendar.weeks;

    for week in raw_weeks {
        let mut row = [0u8; 7];
        for day in &week.contribution_days {
            let wd = day.weekday.unwrap_or(0) as usize;
            if wd < 7 {
                row[wd] = day.contribution_count;
            }
            all_days.push(day);
        }
        weeks.push(row);
    }

    // Find first and last commit dates from days with contributions
    let mut first = String::from("–");
    let mut last = String::from("–");
    for day in &all_days {
        if day.contribution_count > 0 {
            if first == "–" {
                first = day.date.clone();
            }
            last = day.date.clone();
        }
    }

    // Sort weeks so we have exactly what we need (keep the raw_weeks data)
    // Convert raw_weeks to owned Vec<[u8;7]>
    let mut owned_weeks: Vec<[u8; 7]> = Vec::new();
    for week in raw_weeks {
        let mut row = [0u8; 7];
        for day in &week.contribution_days {
            let wd = day.weekday.unwrap_or(0) as usize;
            if wd < 7 {
                row[wd] = day.contribution_count;
            }
        }
        owned_weeks.push(row);
    }

    Ok((owned_weeks, total_commits, total_prs, first, last))
}

fn fetch_repos(client: &Client, token: &str) -> Result<Vec<Repo>> {
    let mut all_repos = Vec::new();
    let mut page = 1u32;

    loop {
        let url = format!(
            "https://api.github.com/user/repos?per_page=100&sort=updated&page={}",
            page
        );
        let resp = client
            .get(&url)
            .bearer_auth(token)
            .header("Accept", "application/vnd.github+json")
            .send()?;

        let repos: Vec<Repo> = resp.json()?;
        if repos.is_empty() {
            break;
        }
        let got = repos.len();
        all_repos.extend(repos);
        if got < 100 {
            break;
        }
        page += 1;
    }

    Ok(all_repos)
}

fn process_repos(
    client: &Client,
    token: &str,
    repos: Vec<Repo>,
    year: u16,
) -> RepoProcessResult {
    let mut lang_bytes: HashMap<String, usize> = HashMap::new();
    let mut repo_stats: Vec<RepoStat> = Vec::new();

    // Limit to avoid rate limiting — take top 30 by recency (already sorted)
    let take = repos.len().min(30);
    for repo in repos.into_iter().take(take) {
        // Fetch language bytes
        let url = format!("https://api.github.com/repos/bruksama/{}/languages", repo.name);
        if let Ok(resp) = client
            .get(&url)
            .bearer_auth(token)
            .header("Accept", "application/vnd.github+json")
            .send()
            && let Ok(langs) = resp.json::<HashMap<String, usize>>() {
                for (lang, bytes) in langs {
                    *lang_bytes.entry(lang).or_default() += bytes;
                }
            }

        // Fetch commit count for this year
        let commits = fetch_commit_count(client, token, &repo.name, year).unwrap_or(0);
        if commits > 0 {
            repo_stats.push(RepoStat {
                name: repo.name.clone(),
                commits,
                language: repo.language.unwrap_or_else(|| "–".to_owned()),
                description: repo.description.unwrap_or_default(),
            });
        }
    }

    // Sort repos by commits desc, keep top 5
    repo_stats.sort_by_key(|a| std::cmp::Reverse(a.commits));
    repo_stats.truncate(5);

    // Build language breakdown sorted by bytes desc
    let mut lang_vec: Vec<(String, usize)> = lang_bytes.into_iter().collect();
    lang_vec.sort_by_key(|a| std::cmp::Reverse(a.1));
    lang_vec.truncate(8);

    Ok((lang_vec, repo_stats))
}

fn fetch_commit_count(client: &Client, token: &str, repo: &str, year: u16) -> Result<u32> {
    // Use the commits list endpoint with since/until, count pages
    let url = format!(
        "https://api.github.com/repos/bruksama/{}/commits?author=bruksama&since={}-01-01T00:00:00Z&until={}-12-31T23:59:59Z&per_page=1",
        repo, year, year
    );
    let resp = client
        .get(&url)
        .bearer_auth(token)
        .header("Accept", "application/vnd.github+json")
        .send()?;

    // Try to get total from Link header (last page number)
    if let Some(link) = resp.headers().get("link") {
        let link_str = link.to_str().unwrap_or("");
        if let Some(last) = parse_last_page(link_str) {
            return Ok(last);
        }
    }

    // Fall back: if no Link header, it's 0 or 1 page
    let commits: serde_json::Value = resp.json()?;
    if let Some(arr) = commits.as_array() {
        return Ok(arr.len() as u32);
    }
    Ok(0)
}

fn parse_last_page(link: &str) -> Option<u32> {
    // Link: <url?page=N>; rel="last"
    for part in link.split(',') {
        if part.contains("rel=\"last\"")
            && let Some(start) = part.find("page=") {
                let after = &part[start + 5..];
                let end = after.find(|c: char| !c.is_ascii_digit()).unwrap_or(after.len());
                return after[..end].parse().ok();
            }
    }
    None
}

fn find_most_active_day(weeks: &[[u8; 7]]) -> String {
    let names = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
    let mut totals = [0u32; 7];
    for week in weeks {
        for (i, &count) in week.iter().enumerate() {
            totals[i] += count as u32;
        }
    }
    let max_idx = totals
        .iter()
        .enumerate()
        .max_by_key(|&(_, &v)| v)
        .map(|(i, _)| i)
        .unwrap_or(1);
    names[max_idx].to_owned()
}

fn compute_longest_streak(weeks: &[[u8; 7]]) -> u32 {
    let mut all: Vec<u8> = Vec::new();
    for week in weeks {
        for &d in week {
            all.push(d);
        }
    }
    let mut max_streak = 0u32;
    let mut cur = 0u32;
    for &c in &all {
        if c > 0 {
            cur += 1;
            max_streak = max_streak.max(cur);
        } else {
            cur = 0;
        }
    }
    max_streak
}
