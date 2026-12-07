use anyhow::{anyhow, Context, Result};
use reqwest::blocking::Client;
use serde::Deserialize;
use std::collections::HashMap;

pub struct GithubStats {
    pub total_commits: u32,
    pub total_prs: u32,
    pub prev_year_commits: u32,
    pub repos_touched: Vec<RepoStat>,
    pub language_breakdown: Vec<(String, usize)>,
    pub contribution_weeks: Vec<[u8; 7]>,
    pub most_active_day: String,
    pub day_of_week: [u32; 7], // index 0 = Sunday .. 6 = Saturday
    pub peak_day: Option<(String, u32)>, // (date, contributionCount)
    pub commit_hours: [u32; 24], // hour histogram from REST commit timestamps
    pub longest_streak: u32,
    pub first_commit_date: String,
    pub last_commit_date: String,
    /// (date "YYYY-MM-DD", contribution count) in calendar order, week-major.
    pub contribution_days: Vec<(String, u8)>,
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
    #[serde(rename = "commitContributionsByRepository", default)]
    commit_contributions_by_repository: Vec<CommitContributionsByRepo>,
}

#[derive(Deserialize)]
struct CommitContributionsByRepo {
    repository: RepoRef,
    contributions: ContributionCount,
}

#[derive(Deserialize)]
struct RepoRef {
    name: String,
    description: Option<String>,
    #[serde(rename = "primaryLanguage")]
    primary_language: Option<LangRef>,
}

#[derive(Deserialize)]
struct LangRef {
    name: String,
}

#[derive(Deserialize)]
struct ContributionCount {
    #[serde(rename = "totalCount")]
    total_count: u32,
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
}

#[derive(Deserialize)]
struct CommitEntry {
    commit: CommitInfo,
}

#[derive(Deserialize)]
struct CommitInfo {
    author: CommitAuthor,
}

#[derive(Deserialize)]
struct CommitAuthor {
    date: String,
}

struct CalendarData {
    weeks: Vec<[u8; 7]>,
    days: Vec<(String, u8)>,
    total_commits: u32,
    total_prs: u32,
    day_of_week: [u32; 7],
    peak_day: Option<(String, u32)>,
    first_commit_date: String,
    last_commit_date: String,
    top_repos: Vec<RepoStat>,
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

    let cal = fetch_contributions(&client, token, year)
        .context("fetching contribution calendar")?;

    let prev_year_commits = fetch_year_total(&client, token, year.saturating_sub(1)).unwrap_or(0);

    // Top repos come from GraphQL — no REST per-repo commit count needed.
    let repos_touched = cal.top_repos;

    // Language breakdown from REST (repo languages endpoint, top 30 by recency).
    let repos = fetch_repos(&client, token).context("fetching repos")?;
    let language_breakdown =
        fetch_language_breakdown(&client, token, repos).context("fetching language breakdown")?;

    // Real commit hours from REST for the top 5 active repos
    let mut commit_hours = [0u32; 24];
    for repo in &repos_touched {
        let hours = fetch_commit_hours(&client, token, &repo.name, year);
        for (h, c) in hours.iter().enumerate() {
            commit_hours[h] += *c;
        }
    }

    let most_active_day = day_name(
        cal.day_of_week
            .iter()
            .enumerate()
            .max_by_key(|&(_, &v)| v)
            .map(|(i, _)| i)
            .unwrap_or(1),
    )
    .to_owned();
    let longest_streak = compute_longest_streak(&cal.weeks);

    Ok(GithubStats {
        total_commits: cal.total_commits,
        total_prs: cal.total_prs,
        prev_year_commits,
        repos_touched,
        language_breakdown,
        contribution_weeks: cal.weeks,
        most_active_day,
        day_of_week: cal.day_of_week,
        peak_day: cal.peak_day,
        commit_hours,
        longest_streak,
        first_commit_date: cal.first_commit_date,
        last_commit_date: cal.last_commit_date,
        contribution_days: cal.days,
    })
}

fn day_name(idx: usize) -> &'static str {
    ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"][idx % 7]
}

fn fetch_contributions(client: &Client, token: &str, year: u16) -> Result<CalendarData> {
    let query = format!(
        r#"{{"query": "query {{ user(login: \"bruksama\") {{ contributionsCollection(from: \"{year}-01-01T00:00:00Z\", to: \"{year}-12-31T23:59:59Z\") {{ totalCommitContributions totalPullRequestContributions contributionCalendar {{ weeks {{ contributionDays {{ contributionCount date weekday }} }} }} commitContributionsByRepository(maxRepositories: 25) {{ repository {{ name description primaryLanguage {{ name }} }} contributions {{ totalCount }} }} }} }} }}"}}"#,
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

    let mut weeks: Vec<[u8; 7]> = Vec::new();
    let mut days: Vec<(String, u8)> = Vec::new();
    let mut day_of_week = [0u32; 7];
    let mut peak_day: Option<(String, u32)> = None;
    let mut first = String::from("–");
    let mut last = String::from("–");

    for week in &cc.contribution_calendar.weeks {
        let mut row = [0u8; 7];
        for day in &week.contribution_days {
            let wd = day.weekday.unwrap_or(0) as usize;
            if wd < 7 {
                row[wd] = day.contribution_count;
                day_of_week[wd] += day.contribution_count as u32;
            }
            days.push((day.date.clone(), day.contribution_count));
            if day.contribution_count > 0 {
                if first == "–" {
                    first = day.date.clone();
                }
                last = day.date.clone();
                if peak_day
                    .as_ref()
                    .is_none_or(|(_, c)| (day.contribution_count as u32) > *c)
                {
                    peak_day = Some((day.date.clone(), day.contribution_count as u32));
                }
            }
        }
        weeks.push(row);
    }

    // Parse top repos from GraphQL commitContributionsByRepository
    let mut top_repos: Vec<RepoStat> = cc
        .commit_contributions_by_repository
        .into_iter()
        .map(|r| RepoStat {
            name: r.repository.name,
            commits: r.contributions.total_count,
            language: r
                .repository
                .primary_language
                .map(|l| l.name)
                .unwrap_or_else(|| "–".to_owned()),
            description: r.repository.description.unwrap_or_default(),
        })
        .collect();
    top_repos.sort_by_key(|r| std::cmp::Reverse(r.commits));
    top_repos.truncate(5);

    Ok(CalendarData {
        weeks,
        days,
        total_commits: cc.total_commit_contributions,
        total_prs: cc.total_pull_request_contributions,
        day_of_week,
        peak_day,
        first_commit_date: first,
        last_commit_date: last,
        top_repos,
    })
}

/// Total commit contributions for a single year (used for YoY delta).
fn fetch_year_total(client: &Client, token: &str, year: u16) -> Result<u32> {
    let query = format!(
        r#"{{"query": "query {{ user(login: \"bruksama\") {{ contributionsCollection(from: \"{year}-01-01T00:00:00Z\", to: \"{year}-12-31T23:59:59Z\") {{ totalCommitContributions }} }} }}"}}"#,
        year = year
    );

    let resp: GraphqlResponse = client
        .post("https://api.github.com/graphql")
        .bearer_auth(token)
        .header("Content-Type", "application/json")
        .body(query)
        .send()
        .context("sending YoY GraphQL request")?
        .json()
        .context("parsing YoY GraphQL response")?;

    let user = resp
        .data
        .and_then(|d| d.user)
        .ok_or_else(|| anyhow!("no user data in YoY response"))?;

    Ok(user.contributions_collection.total_commit_contributions)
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

fn fetch_language_breakdown(
    client: &Client,
    token: &str,
    repos: Vec<Repo>,
) -> Result<Vec<(String, usize)>> {
    let mut lang_bytes: HashMap<String, usize> = HashMap::new();

    // Limit to avoid rate limiting — take top 30 by recency (already sorted)
    let take = repos.len().min(30);
    for repo in repos.into_iter().take(take) {
        let url = format!("https://api.github.com/repos/bruksama/{}/languages", repo.name);
        if let Ok(resp) = client
            .get(&url)
            .bearer_auth(token)
            .header("Accept", "application/vnd.github+json")
            .send()
            && let Ok(langs) = resp.json::<HashMap<String, usize>>()
        {
            for (lang, bytes) in langs {
                *lang_bytes.entry(lang).or_default() += bytes;
            }
        }
    }

    let mut lang_vec: Vec<(String, usize)> = lang_bytes.into_iter().collect();
    lang_vec.sort_by_key(|a| std::cmp::Reverse(a.1));
    lang_vec.truncate(8);

    Ok(lang_vec)
}

/// Hour histogram (0–23) of real commit timestamps for one repo, max 2 pages.
fn fetch_commit_hours(client: &Client, token: &str, repo: &str, year: u16) -> [u32; 24] {
    let mut hours = [0u32; 24];
    for page in 1..=2 {
        let url = format!(
            "https://api.github.com/repos/bruksama/{}/commits?author=bruksama&since={}-01-01T00:00:00Z&until={}-12-31T23:59:59Z&per_page=100&page={}",
            repo, year, year, page
        );
        let Ok(resp) = client
            .get(&url)
            .bearer_auth(token)
            .header("Accept", "application/vnd.github+json")
            .send()
        else {
            return hours;
        };
        let Ok(entries) = resp.json::<Vec<CommitEntry>>() else {
            return hours;
        };
        if entries.is_empty() {
            return hours;
        }
        for entry in &entries {
            // commit.author.date is ISO 8601 with hour: "2026-11-27T22:31:05+01:00" (local)
            let d = &entry.commit.author.date;
            if d.len() >= 13
                && let Ok(h) = d[11..13].parse::<usize>()
                    && h < 24 {
                        hours[h] += 1;
                    }
        }
    }
    hours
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_longest_streak() {
        let weeks: Vec<[u8; 7]> = vec![[0, 1, 1, 1, 0, 0, 0], [0, 0, 1, 1, 1, 1, 0]];
        assert_eq!(compute_longest_streak(&weeks), 4);
        let empty: Vec<[u8; 7]> = vec![];
        assert_eq!(compute_longest_streak(&empty), 0);
    }
}
