use crate::github::GithubStats;
use crate::sessions::SessionStats;

// ── Developer quotes per slide type ─────────────────────────────────────────
// EN / VI pairs — no curly-quote decoration
const QUOTE_OPENING_EN: &str =
    "Talk is cheap. Show me the code. — Linus Torvalds";
const QUOTE_OPENING_VI: &str =
    "Nói thì dễ. Cho xem code đi. — Linus Torvalds";

const QUOTE_COMMITS_EN: &str =
    "It compiled without errors, so I thought I was dreaming.";
const QUOTE_COMMITS_VI: &str =
    "Build không lỗi, tưởng mình đang mơ.";

const QUOTE_STREAK_EN: &str =
    "In case of fire: git commit, git push, leave building.";
const QUOTE_STREAK_VI: &str =
    "Có cháy: git commit, git push, rồi chạy.";

const QUOTE_LANGUAGES_EN: &str =
    "Bad programmers worry about the code. Good programmers worry about data structures… — Torvalds";
const QUOTE_LANGUAGES_VI: &str =
    "Lập trình viên tệ lo về code. Người giỏi lo về cấu trúc dữ liệu. — Torvalds";

const QUOTE_REPOS_EN: &str =
    r#"git commit -m "final-final-FINAL version""#;
const QUOTE_REPOS_VI: &str =
    r#"git commit -m "phiên-bản-cuối-THẬT-SỰ-CUỐI""#;

const QUOTE_AI_EN: &str =
    "Intelligence is the ability to avoid doing work, yet getting the work done. — Torvalds";
const QUOTE_AI_VI: &str =
    "Thông minh là làm ít nhất có thể mà vẫn xong việc. — Torvalds";

const QUOTE_CLOSING_EN: &str =
    "Good software, like wine, takes time. — Joel Spolsky";
const QUOTE_CLOSING_VI: &str =
    "Phần mềm tốt, như rượu vang, cần thời gian. — Joel Spolsky";

pub struct Wrapped {
    pub year: u16,
    pub total_commits: u32,
    pub total_prs: u32,
    pub first_commit_date: String,
    pub last_commit_date: String,
    pub longest_streak: u32,
    pub peak_day: Option<(String, u32)>,
    pub heatmap_html: String,
    pub hour_chart_html: String,
    pub dow_chart_html: String,
    pub hero_lang: String,
    pub peak_hour: String,
    pub dow_top: String,
    pub lang_bars_html: String,
    pub top_repos_html: String,
    pub ai_sprint_html: String,
    pub top_tools_html: String,
    pub session_count: usize,
    pub user_msgs: usize,
    pub busiest_day: (String, usize),
    pub relatable_html_en: String,
    pub relatable_html_vi: String,
    pub archetype_name: String,
    pub archetype_name_vi: String,
    pub archetype_desc: String,
    pub archetype_desc_vi: String,
    pub archetype_badges: String,
    pub footer_note_en: String,
    pub footer_note_vi: String,
    pub streak_unit_en: String,
    pub streak_unit_vi: String,
    pub yoy_line: String,
    /// Commit options for the guess-before-reveal slide (low, correct, high)
    pub guess_options: (u32, u32, u32),
}

pub fn render_html(github: &GithubStats, sessions: &SessionStats, year: u16) -> String {
    let w = build_wrapped(github, sessions, year);
    render_document(&w)
}

fn build_wrapped(github: &GithubStats, sessions: &SessionStats, year: u16) -> Wrapped {
    let commits = github.total_commits;
    let sessions_count = sessions.total_sessions;
    let (relatable_html_en, relatable_html_vi) = build_relatable(github, sessions);

    let yoy_line = if github.prev_year_commits > 0 && commits > 0 {
        let delta = (commits as i64 - github.prev_year_commits as i64) * 100
            / github.prev_year_commits as i64;
        if delta >= 0 {
            format!("↑ {}% more than {}", delta, year - 1)
        } else {
            format!("↓ {}% vs {}", -delta, year - 1)
        }
    } else {
        String::new()
    };

    let (arch, arch_vi, desc, desc_vi, badges) = derive_archetype(github, sessions);

    let hero_lang = github
        .language_breakdown
        .first()
        .map(|(l, _)| l.clone())
        .unwrap_or_else(|| "code".to_owned());

    let hour_source = if github.commit_hours.iter().all(|&c| c == 0) {
        &sessions.session_hours
    } else {
        &github.commit_hours
    };
    let hour_chart_html = render_hour_chart(hour_source);
    let peak_hour = hour_source
        .iter()
        .enumerate()
        .max_by_key(|&(_, &c)| c)
        .filter(|&(_, &c)| c > 0)
        .map(|(h, _)| format!("{:02}:00", h))
        .unwrap_or_else(|| "–".to_owned());

    let dow_chart_html = render_dow_chart(&github.day_of_week);

    let (footer_note_en, footer_note_vi) = if commits == 0 {
        (
            "note: GitHub API may not reflect all local commits".to_owned(),
            "dữ liệu từ GitHub API · có thể chưa bao gồm commit local".to_owned(),
        )
    } else {
        (
            "commits via GitHub contributions API · may not include local-only work".to_owned(),
            "dữ liệu từ GitHub API · có thể chưa bao gồm commit local".to_owned(),
        )
    };

    let streak_weeks = github.longest_streak / 7;
    let (streak_unit_en, streak_unit_vi) = if streak_weeks >= 1 {
        (
            format!("that's {} week{} of daily commits", streak_weeks, if streak_weeks > 1 { "s" } else { "" }),
            format!("tương đương {} tuần commit liên tục", streak_weeks),
        )
    } else {
        (
            format!("{} consecutive days", github.longest_streak),
            format!("{} ngày liên tiếp", github.longest_streak),
        )
    };

    // Guess options: low = ~40% of real, correct = real, high = ~180%
    let low_guess = if commits > 0 { (commits as f64 * 0.4).round() as u32 } else { 50 };
    let high_guess = if commits > 0 { (commits as f64 * 1.8).round() as u32 } else { 500 };
    let guess_options = (low_guess, commits, high_guess);

    Wrapped {
        year,
        total_commits: commits,
        total_prs: github.total_prs,
        first_commit_date: github.first_commit_date.clone(),
        last_commit_date: github.last_commit_date.clone(),
        longest_streak: github.longest_streak,
        peak_day: github.peak_day.clone(),
        heatmap_html: render_heatmap(&github.contribution_weeks, &github.contribution_days),
        hour_chart_html,
        dow_chart_html,
        lang_bars_html: render_language_bars(&github.language_breakdown),
        hero_lang,
        peak_hour,
        dow_top: github.most_active_day.clone(),
        top_repos_html: render_top_repos(&github.repos_touched),
        ai_sprint_html: render_ai_sprint(sessions),
        top_tools_html: render_top_tools(&sessions.top_tools),
        session_count: sessions_count,
        user_msgs: sessions.total_user_messages,
        busiest_day: sessions.busiest_day.clone(),
        relatable_html_en,
        relatable_html_vi,
        archetype_name: arch,
        archetype_name_vi: arch_vi,
        archetype_desc: desc,
        archetype_desc_vi: desc_vi,
        archetype_badges: badges,
        footer_note_en,
        footer_note_vi,
        streak_unit_en,
        streak_unit_vi,
        yoy_line,
        guess_options,
    }
}

fn build_relatable(github: &GithubStats, sessions: &SessionStats) -> (String, String) {
    let mut en = String::new();
    let mut vi = String::new();
    let commits = github.total_commits;

    if commits > 0 {
        let days = 365u32;
        let per = (days as f64 / commits as f64).round() as u32;
        if per >= 1 {
            let (s_en, s_vi) = if per == 1 {
                (
                    "= một commit <em>mỗi ngày</em> trong năm".to_owned(),
                    "= một commit <em>mỗi ngày</em> trong năm".to_owned(),
                )
            } else {
                (
                    format!("= a commit <em>every {} days</em>", per),
                    format!("= một commit <em>mỗi {} ngày</em>", per),
                )
            };
            en.push_str(&relatable_row(
                &format!("{} commits", commits),
                &s_en,
            ));
            vi.push_str(&relatable_row(
                &format!("{} commits", commits),
                &s_vi,
            ));
        }
    }
    append_session_relatable(sessions, &mut en, &mut vi);
    append_streak_relatable(github, &mut en, &mut vi);

    if en.is_empty() {
        en.push_str(&relatable_row("not enough data", "for relatable units"));
        vi.push_str(&relatable_row("chưa đủ dữ liệu", "để tính tỉ lệ"));
    }
    (en, vi)
}

fn append_session_relatable(sessions: &SessionStats, en: &mut String, vi: &mut String) {
    let (d0, d1) = parse_dates(&sessions.date_range.0, &sessions.date_range.1);
    let span_days = days_between(&d0, &d1).unwrap_or(365).max(1) as f64;
    if sessions.total_sessions > 0 {
        let per_week = (sessions.total_sessions as f64 / (span_days / 7.0)).round();
        let n = per_week.max(1.0) as u32;
        en.push_str(&relatable_row(
            &format!("{} sessions", sessions.total_sessions),
            &format!("~{} sessions <em>a week</em>", n),
        ));
        vi.push_str(&relatable_row(
            &format!("{} phiên", sessions.total_sessions),
            &format!("~{} phiên <em>mỗi tuần</em>", n),
        ));
    }

    if sessions.total_user_messages > 0 {
        en.push_str(&relatable_row(
            "you wrote",
            &format!("~<em>{} messages</em> to your AI", sessions.total_user_messages),
        ));
        vi.push_str(&relatable_row(
            "bạn đã gửi",
            &format!("~<em>{} tin nhắn</em> gửi AI", sessions.total_user_messages),
        ));
    }
}

fn append_streak_relatable(github: &GithubStats, en: &mut String, vi: &mut String) {
    if github.longest_streak >= 7 {
        let weeks = github.longest_streak / 7;
        let pct = ((github.longest_streak as f64 / 365.0) * 100.0).round() as u32;
        let (unit_en, unit_vi) = if weeks >= 1 {
            (
                format!("that's <em>{} week{}</em> of daily commits", weeks, if weeks > 1 { "s" } else { "" }),
                format!("tương đương <em>{} tuần</em> commit liên tục", weeks),
            )
        } else {
            (
                format!("that's <em>{} days straight</em>", github.longest_streak),
                format!("<em>{} ngày</em> không ngừng nghỉ", github.longest_streak),
            )
        };
        en.push_str(&relatable_row(
            &format!("{}-day streak", github.longest_streak),
            &format!("{} — <em>{}% of the year</em>", unit_en, pct),
        ));
        vi.push_str(&relatable_row(
            &format!("streak {} ngày", github.longest_streak),
            &format!("{} — <em>{}% trong năm</em>", unit_vi, pct),
        ));
    }
}

fn relatable_row(left: &str, right: &str) -> String {
    format!(
        r#"<div class="rel-row"><div class="rel-left">{left}</div><div class="rel-right">{right}</div></div>"#,
        left = left,
        right = right,
    )
}

fn parse_dates(a: &str, b: &str) -> ((i32, u32, u32), (i32, u32, u32)) {
    fn parse(s: &str) -> (i32, u32, u32) {
        let mut parts = s.split('-');
        let y: i32 = parts.next().unwrap_or("0").parse().unwrap_or(0);
        let m: u32 = parts.next().unwrap_or("1").parse().unwrap_or(1);
        let d: u32 = parts.next().unwrap_or("1").parse().unwrap_or(1);
        (y, m, d)
    }
    (parse(a), parse(b))
}

fn is_leap(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => if is_leap(y) { 29 } else { 28 },
    }
}

fn days_between(a: &(i32, u32, u32), b: &(i32, u32, u32)) -> Option<u32> {
    fn doy(y: i32, m: u32, d: u32) -> u32 {
        let mut n = d;
        for mm in 1..m {
            n += days_in_month(y, mm);
        }
        n
    }
    if a.0 == b.0 {
        Some(doy(b.0, b.1, b.2).saturating_sub(doy(a.0, a.1, a.2)))
    } else {
        None
    }
}
fn derive_archetype(
    github: &GithubStats,
    sessions: &SessionStats,
) -> (String, String, String, String, String) {
    let mut hours = [0u32; 2]; // [night 22:00-04:59, day 08:00-16:59]
    for (h, c) in github.commit_hours.iter().enumerate() {
        if (22..=23).contains(&h) || (0..=4).contains(&h) {
            hours[0] += *c;
        } else if (8..=16).contains(&h) {
            hours[1] += *c;
        }
    }
    for (h, c) in sessions.session_hours.iter().enumerate() {
        if (22..=23).contains(&h) || (0..=4).contains(&h) {
            hours[0] += *c;
        } else if (8..=16).contains(&h) {
            hours[1] += *c;
        }
    }

    let (arch, arch_vi, desc, desc_vi) = if hours[0] > hours[1] {
        (
            "NIGHT-OWL MODE".to_owned(),
            "CHẾ ĐỘ CÚ ĐÊM".to_owned(),
            "Your best code shipped while the rest of the world slept. 22:00–05:00 is your prime time.".to_owned(),
            "Code tốt nhất của bạn ra đời lúc cả thế giới đang ngủ. 22:00–05:00 là giờ vàng.".to_owned(),
        )
    } else {
        (
            "9-TO-5 GRINDER".to_owned(),
            "KIỂU 9-TO-5".to_owned(),
            "You code like a job even when it's passion. Business hours are your battlefield.".to_owned(),
            "Bạn code như đi làm, kể cả khi đó là đam mê. Giờ hành chính là chiến trường của bạn.".to_owned(),
        )
    };

    let mut badges = String::new();
    if github.language_breakdown.len() >= 5 {
        badges.push_str(&badge_html("POLYGLOT", "5+ languages", "5+ ngôn ngữ"));
    }
    if github.longest_streak >= 14 {
        badges.push_str(&badge_html("STREAK RUNNER", "14+ day streak", "streak 14+ ngày"));
    }
    if sessions.total_sessions >= 50 && !sessions.top_tools.is_empty() {
        badges.push_str(&badge_html("AI ORCHESTRATOR", "50+ AI sessions", "50+ phiên AI"));
    }
    if github.total_prs >= 5 {
        badges.push_str(&badge_html("SHIPPER", "5+ PRs merged", "5+ PRs đã merge"));
    }

    (arch, arch_vi, desc, desc_vi, badges)
}

fn badge_html(name: &str, reason_en: &str, reason_vi: &str) -> String {
    format!(
        r#"<div class="arch-badge"><span class="badge-name">+{name}</span><span class="badge-reason" data-en="{reason_en}" data-vi="{reason_vi}">{reason_en}</span></div>"#,
        name = name,
        reason_en = reason_en,
        reason_vi = reason_vi,
    )
}

pub fn render_hour_chart(hours: &[u32; 24]) -> String {
    let max = hours.iter().copied().max().unwrap_or(1).max(1);
    let mut html = String::new();
    html.push_str(r#"<div class="bars-chart hour-chart"><div class="bars">"#);
    for (h, &c) in hours.iter().enumerate() {
        let pct = (c as f64 / max as f64 * 100.0).round() as u32;
        let label = if h % 3 == 0 { format!("{:02}", h) } else { String::new() };
        let peak = if c == max && c > 0 { " peak" } else { "" };
        html.push_str(&format!(
            r#"<div class="bar-wrap"><div class="bar-col"><div class="bar{peak}" style="height:{pct}%"></div></div><span class="bar-label">{label}</span></div>"#,
            peak = peak,
            pct = if c > 0 { pct.max(4) } else { 0 },
            label = label,
        ));
    }
    html.push_str("</div></div>");
    html
}

pub fn render_dow_chart(totals: &[u32; 7]) -> String {
    let names = ["S", "M", "T", "W", "T", "F", "S"];
    let full_names = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
    let max = totals.iter().copied().max().unwrap_or(1).max(1);
    let order = [1, 2, 3, 4, 5, 6, 0];
    let mut html = String::new();
    html.push_str(r#"<div class="bars-chart dow-chart"><div class="bars">"#);
    for &idx in &order {
        let c = totals[idx];
        let pct = (c as f64 / max as f64 * 100.0).round() as u32;
        let peak = if c == max && c > 0 { " peak" } else { "" };
        html.push_str(&format!(
            r#"<div class="bar-wrap" title="{full}"><div class="bar-col"><div class="bar{peak}" style="height:{pct}%"></div></div><span class="bar-label">{n}</span></div>"#,
            full = full_names[idx],
            peak = peak,
            pct = if c > 0 { pct.max(4) } else { 0 },
            n = names[idx],
        ));
    }
    html.push_str("</div></div>");
    html
}
fn render_heatmap(weeks: &[[u8; 7]], days: &[(String, u8)]) -> String {
    let mut cells = String::new();
    if weeks.is_empty() {
        return cells;
    }
    for (idx, (date, count)) in days.iter().enumerate() {
        let count = *count;
        let level = contribution_level(count);
        cells.push_str(&format!(
            r#"<div class="hm-cell hm-{level}" data-date="{date}" data-count="{count}" data-idx="{idx}"></div>"#,
            level = level,
            date = html_escape(date),
            count = count,
            idx = idx,
        ));
    }
    cells
}

fn contribution_level(count: u8) -> u8 {
    match count {
        0 => 0,
        1..=3 => 1,
        4..=6 => 2,
        7..=10 => 3,
        _ => 4,
    }
}

fn render_language_bars(langs: &[(String, usize)]) -> String {
    if langs.is_empty() {
        return r#"<div style="color:var(--dim);font-size:0.8rem;">no language data</div>"#
            .to_owned();
    }
    let total_bytes: usize = langs.iter().map(|(_, b)| b).sum();
    if total_bytes == 0 {
        return String::new();
    }
    let colors = [
        "var(--pink)",
        "var(--matcha)",
        "#7ec8c8",
        "#c8b7a6",
        "#a09cc8",
        "var(--pink-dim)",
        "var(--matcha-dim)",
        "#c8c87e",
    ];
    let mut html = String::new();
    for (i, (lang, bytes)) in langs.iter().enumerate() {
        let pct = (*bytes as f64 / total_bytes as f64 * 100.0).round() as u32;
        let color = colors[i % colors.len()];
        html.push_str(&format!(
            r#"<div class="lang-row" data-lang="{lang_esc}" data-pct="{pct}" data-bytes="{bytes}">
  <div class="lang-name">{lang_esc}</div>
  <div class="lang-track"><div class="lang-fill" style="width:0%;background:{color}" data-width="{pct}%"></div></div>
  <div class="lang-pct">{pct}%</div>
  <div class="lang-detail" aria-hidden="true"></div>
</div>"#,
            lang_esc = html_escape(lang),
            pct = pct,
            bytes = bytes,
            color = color,
        ));
    }
    html
}

fn render_top_repos(repos: &[crate::github::RepoStat]) -> String {
    if repos.is_empty() {
        return r#"<div style="color:var(--dim);font-size:0.8rem;">no repository data</div>"#
            .to_owned();
    }
    let mut html = String::new();
    for repo in repos {
        let desc = if repo.description.is_empty() {
            "–".to_owned()
        } else {
            html_escape(&repo.description)
        };
        html.push_str(&format!(
            r#"<div class="repo-card">
  <div>
    <div class="repo-name">{name}</div>
    <div class="repo-desc">{desc}</div>
    <span class="repo-lang">{lang}</span>
  </div>
  <div>
    <div class="repo-commits" data-target="{commits}">{commits}</div>
    <div class="repo-commits-label">commits</div>
  </div>
</div>"#,
            name = html_escape(&repo.name),
            desc = desc,
            lang = html_escape(&repo.language),
            commits = repo.commits,
        ));
    }
    html
}

fn render_ai_sprint(sessions: &SessionStats) -> String {
    if sessions.top_projects.is_empty() {
        return r#"<div style="color:var(--dim);font-size:0.8rem;">no session data</div>"#
            .to_owned();
    }
    let mut html = String::new();
    for (name, count) in &sessions.top_projects {
        html.push_str(&format!(
            r#"<div class="sprint-item">
  <span class="sprint-item-name">● {name}</span>
  <span class="sprint-item-count">{count}</span>
</div>"#,
            name = html_escape(name),
            count = count,
        ));
    }
    html
}

fn render_top_tools(tools: &[(String, usize)]) -> String {
    if tools.is_empty() {
        return r#"<div style="color:var(--dim);font-size:0.8rem;">no tool data</div>"#.to_owned();
    }
    let mut html = String::new();
    for (name, count) in tools {
        html.push_str(&format!(
            r#"<div class="sprint-item">
  <span class="sprint-item-name">● {name}</span>
  <span class="sprint-item-count">{count}</span>
</div>"#,
            name = html_escape(name),
            count = count,
        ));
    }
    html
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn format_date(d: &str) -> String {
    let months = ["January","February","March","April","May","June",
                  "July","August","September","October","November","December"];
    let parts: Vec<&str> = d.split('-').collect();
    if parts.len() == 3 {
        let y = parts[0];
        let m: usize = parts[1].parse().unwrap_or(1);
        let day: u32 = parts[2].parse().unwrap_or(1);
        let month = months.get(m.saturating_sub(1)).copied().unwrap_or("?");
        format!("{} {}, {}", month, day, y)
    } else {
        d.to_owned()
    }
}

fn render_document(w: &Wrapped) -> String {
    let peak_slide = if let Some((date, count)) = &w.peak_day {
        format!(
            r#"<section class="slide" id="slide-peak" data-share="Biggest day: {count} commits on {date}">
  <div class="slide-inner">
    <div class="slide-eyebrow reveal-el" data-en="your biggest day" data-vi="ngày bận rộn nhất">your biggest day</div>
    <div class="slide-hero reveal-el" data-target="{count}">{count}</div>
    <div class="slide-label reveal-el" data-en="commits on {date_fmt}" data-vi="commit vào {date_fmt}">commits on {date_fmt}</div>
    <div class="slide-sub reveal-el">{date}</div>
    <button class="share-btn" title="Copy to clipboard"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8"/><polyline points="16 6 12 2 8 6"/><line x1="12" y1="2" x2="12" y2="15"/></svg></button>
  </div>
</section>"#,
            count = count,
            date_fmt = format_date(date),
            date = html_escape(date),
        )
    } else {
        String::new()
    };

    let streak_unit_en = w.streak_unit_en.clone();
    let streak_unit_vi = w.streak_unit_vi.clone();

    let total_slides = if w.peak_day.is_some() { 15 } else { 14 };

    let (guess_low, guess_correct, guess_high) = w.guess_options;

    let mut doc = String::new();
    doc.push_str(&format!(r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>bruksama wrapped {year}</title>
<link rel="preconnect" href="https://fonts.googleapis.com">
<link href="https://fonts.googleapis.com/css2?family=JetBrains+Mono:wght@400;700&display=swap" rel="stylesheet">
<style>
:root {{
  --bg:         #0a0b0d;
  --bg-card:    #101114;
  --border:     #22242a;
  --text:       #e8e8e8;
  --dim:        #666666;
  --pink:       #f4a7b9;
  --pink-dim:   #c47a8a;
  --matcha:     #a8c5a0;
  --matcha-dim: #6a9162;
  --matcha-hi:  #d4edcc;
  --font: 'JetBrains Mono', 'Fira Code', 'Cascadia Code', monospace;
  --slide-dur:  380ms;
}}
*, *::before, *::after {{ box-sizing: border-box; margin: 0; padding: 0; }}
body {{
  background: var(--bg);
  color: var(--text);
  font-family: var(--font);
  letter-spacing: 0.3px;
  overflow: hidden;
  height: 100dvh;
  user-select: none;
}}
/* ── SLIDE CONTAINER ─────────────────────────────── */
#deck {{
  position: relative;
  width: 100%;
  height: 100dvh;
}}
.slide {{
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  opacity: 0;
  transform: translateY(40px) scale(0.98);
  pointer-events: none;
  transition: opacity var(--slide-dur) cubic-bezier(.22,1,.36,1),
              transform var(--slide-dur) cubic-bezier(.22,1,.36,1);
  overflow: hidden;
}}
.slide.active {{
  opacity: 1;
  transform: translateY(0) scale(1);
  pointer-events: auto;
}}
.slide.exit-up {{
  opacity: 0;
  transform: translateY(-40px) scale(0.98);
}}
.slide-inner {{
  max-width: 820px;
  width: 100%;
  padding: 2rem 1.5rem;
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}}
/* ── STAGGERED REVEALS ──────────────────────────── */
.reveal-el {{
  opacity: 0;
  transform: translateY(18px);
  transition: opacity 0.38s ease, transform 0.38s cubic-bezier(.22,1,.36,1);
}}
.slide.active .reveal-el:nth-child(1) {{ transition-delay: 0.05s; opacity: 1; transform: none; }}
.slide.active .reveal-el:nth-child(2) {{ transition-delay: 0.14s; opacity: 1; transform: none; }}
.slide.active .reveal-el:nth-child(3) {{ transition-delay: 0.23s; opacity: 1; transform: none; }}
.slide.active .reveal-el:nth-child(4) {{ transition-delay: 0.32s; opacity: 1; transform: none; }}
.slide.active .reveal-el:nth-child(5) {{ transition-delay: 0.41s; opacity: 1; transform: none; }}
.slide.active .reveal-el:nth-child(6) {{ transition-delay: 0.50s; opacity: 1; transform: none; }}
/* ── TYPE SCALE ──────────────────────────────────── */
.slide-eyebrow {{
  color: var(--dim);
  font-size: 0.72rem;
  letter-spacing: 0.18em;
  text-transform: uppercase;
}}
.slide-title {{
  font-size: clamp(2rem, 7vw, 4rem);
  font-weight: 700;
  color: var(--pink);
  line-height: 1.05;
  letter-spacing: -0.02em;
}}
.slide-hero {{
  font-size: clamp(3rem, 14vw, 6.5rem);
  font-weight: 700;
  color: var(--pink);
  line-height: 1;
  letter-spacing: -0.03em;
}}
.slide-label {{
  color: var(--text);
  font-size: clamp(0.95rem, 2.5vw, 1.3rem);
  line-height: 1.4;
}}
.slide-sub {{
  color: var(--dim);
  font-size: 0.82rem;
  line-height: 1.6;
}}
.slide-quote {{
  color: var(--dim);
  font-size: 0.72rem;
  font-style: italic;
  line-height: 1.6;
  margin-top: 0.5rem;
  opacity: 0.75;
}}
/* ── PROGRESS ────────────────────────────────────── */
#progress {{
  position: fixed;
  bottom: 1.5rem;
  left: 50%;
  transform: translateX(-50%);
  display: flex;
  align-items: center;
  gap: 0.5rem;
  z-index: 100;
}}
.prog-dots {{ display: flex; gap: 5px; }}
.prog-dot {{
  width: 6px; height: 6px;
  border-radius: 50%;
  background: var(--border);
  transition: background 0.2s, transform 0.2s;
}}
.prog-dot.on {{ background: var(--pink); transform: scale(1.3); }}
.prog-label {{
  color: var(--dim);
  font-size: 0.65rem;
  letter-spacing: 0.08em;
  min-width: 3rem;
  text-align: center;
}}
/* ── VIEW-ALL BUTTON ─────────────────────────────── */
#toggle-all {{
  position: fixed; top: 1rem; right: 1rem;
  background: transparent;
  border: 1px solid var(--border);
  color: var(--dim);
  font-family: var(--font);
  font-size: 0.65rem; letter-spacing: 0.08em;
  padding: 4px 10px; cursor: pointer; border-radius: 3px;
  z-index: 100;
  transition: border-color 0.15s, color 0.15s;
}}
#toggle-all:hover {{ border-color: var(--pink-dim); color: var(--pink); }}
/* ── LANGUAGE TOGGLE BUTTON ──────────────────────── */
#lang-toggle {{
  position: fixed; top: 1rem; left: 1rem;
  background: transparent;
  border: 1px solid var(--border);
  color: var(--dim);
  font-family: var(--font);
  font-size: 0.65rem; letter-spacing: 0.08em;
  padding: 4px 10px; cursor: pointer; border-radius: 3px;
  z-index: 100;
  transition: border-color 0.15s, color 0.15s;
}}
#lang-toggle:hover {{ border-color: var(--pink-dim); color: var(--pink); }}
/* ── SCROLL MODE ─────────────────────────────────── */
body.scroll-mode {{ overflow: auto; height: auto; }}
body.scroll-mode .slide {{
  position: relative; opacity: 1; transform: none;
  pointer-events: auto; min-height: 100dvh;
  border-bottom: 1px solid var(--border);
}}
body.scroll-mode #progress,
body.scroll-mode #toggle-all {{ display: none; }}
/* ── SHARE BUTTON ────────────────────────────────── */
.share-btn {{
  position: absolute; bottom: 1.2rem; right: 1.2rem;
  background: transparent;
  border: 1px solid var(--border);
  color: var(--dim);
  font-size: 0.75rem;
  width: 28px; height: 28px; border-radius: 50%;
  cursor: pointer; display: flex; align-items: center; justify-content: center;
  transition: border-color 0.15s, color 0.15s;
  z-index: 10;
}}
.share-btn:hover {{ border-color: var(--pink-dim); color: var(--pink); }}
/* ── TOAST ───────────────────────────────────────── */
#toast {{
  position: fixed; bottom: 4rem; left: 50%;
  transform: translateX(-50%) translateY(8px);
  background: var(--bg-card); border: 1px solid var(--border);
  color: var(--matcha); font-size: 0.72rem; padding: 6px 14px;
  border-radius: 4px; opacity: 0;
  transition: opacity 0.2s, transform 0.2s;
  pointer-events: none; z-index: 200;
}}
#toast.show {{ opacity: 1; transform: translateX(-50%) translateY(0); }}
/* ── KEYBOARD HINT ───────────────────────────────── */
.keyboard-hint {{
  color: var(--dim); font-size: 0.6rem; letter-spacing: 0.1em;
  margin-top: 1.5rem; opacity: 0.5;
}}
/* ── HEATMAP ─────────────────────────────────────── */
.heatmap-scroll {{ overflow: hidden; position: relative; }}
.heatmap-grid {{
  display: grid;
  grid-template-columns: repeat(53, minmax(0, 1fr));
  grid-template-rows: repeat(7, 1fr);
  grid-auto-flow: column;
  gap: 1px; width: 100%;
}}
.hm-cell {{
  width: 100%; aspect-ratio: 1; border-radius: 2px;
  opacity: 0;
  transition: transform 0.1s ease;
  cursor: pointer;
}}
.hm-cell:hover {{ transform: scale(1.4); z-index: 2; position: relative; }}
.hm-0 {{ background: #1a1a1a; }}
.hm-1 {{ background: var(--matcha-hi); }}
.hm-2 {{ background: var(--matcha); }}
.hm-3 {{ background: var(--matcha-dim); }}
.hm-4 {{ background: #3a7a30; }}
/* Custom heatmap tooltip */
#hm-tooltip {{
  position: fixed; pointer-events: none;
  background: var(--bg-card); border: 1px solid var(--border);
  padding: 5px 10px; border-radius: 4px;
  font-size: 0.7rem; color: var(--text);
  z-index: 300; opacity: 0; transition: opacity 0.1s;
  white-space: nowrap;
}}
#hm-tooltip.visible {{ opacity: 1; }}
/* ── BAR CHARTS ──────────────────────────────────── */
.bars-chart {{ width: 100%; }}
.bars {{
  display: flex; align-items: flex-end; gap: 3px;
  height: 120px; padding-top: 8px;
}}
.bar-wrap {{
  flex: 1; display: flex; flex-direction: column;
  align-items: center; height: 100%; gap: 0;
}}
.bar-col {{ flex: 1; width: 100%; display: flex; align-items: flex-end; }}
.bar {{
  width: 100%; background: var(--matcha-dim);
  border-radius: 2px 2px 0 0; min-height: 2px;
  transition: height 0.7s cubic-bezier(.22,1,.36,1);
}}
.bar.peak {{ background: var(--pink); }}
.bar-label {{
  color: var(--dim); font-size: 0.55rem; margin-top: 3px;
  line-height: 1; text-align: center;
}}
/* ── LANGUAGE BARS ───────────────────────────────── */
.lang-list {{ display: flex; flex-direction: column; gap: 0.5rem; }}
.lang-row {{
  display: grid;
  grid-template-columns: 100px 1fr 48px;
  align-items: center; gap: 0.6rem;
  cursor: pointer;
  transition: opacity 0.15s;
}}
.lang-row:hover {{ opacity: 0.85; }}
.lang-name {{ color: var(--dim); font-size: 0.75rem; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }}
.lang-track {{ background: #1a1a1a; border-radius: 2px; height: 8px; overflow: hidden; }}
.lang-fill {{ height: 100%; border-radius: 2px; width: 0%; transition: width 0.9s cubic-bezier(.22,1,.36,1); }}
.lang-pct {{ color: var(--dim); font-size: 0.7rem; text-align: right; }}
.lang-detail {{
  grid-column: 1 / -1;
  display: none; overflow: hidden;
  color: var(--matcha); font-size: 0.68rem; padding: 4px 0 2px 100px;
  line-height: 1.6;
}}
.lang-row.expanded .lang-detail {{ display: block; }}
.lang-row.expanded .lang-name {{ color: var(--pink); }}
.hero-lang {{
  font-size: clamp(2rem, 10vw, 5rem);
  font-weight: 700; color: var(--matcha); line-height: 1;
  letter-spacing: -0.02em; margin-bottom: 0.25rem;
}}
/* ── REPO CARDS ──────────────────────────────────── */
.repo-list {{ display: flex; flex-direction: column; gap: 0.6rem; }}
.repo-card {{
  background: var(--bg-card); border: 1px solid var(--border);
  border-radius: 6px; padding: 0.75rem 1rem;
  display: grid; grid-template-columns: 1fr auto;
  align-items: center; gap: 0.75rem;
}}
.repo-name {{ color: var(--text); font-weight: 700; font-size: 0.85rem; }}
.repo-desc {{ color: var(--dim); font-size: 0.7rem; margin-top: 0.15rem; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }}
.repo-lang {{ color: var(--matcha); font-size: 0.65rem; margin-top: 0.2rem; display: inline-block; }}
.repo-commits {{ color: var(--pink); font-size: 1.2rem; font-weight: 700; text-align: right; white-space: nowrap; }}
.repo-commits-label {{ color: var(--dim); font-size: 0.6rem; text-transform: uppercase; letter-spacing: 0.08em; text-align: right; }}
/* ── AI SPRINT ───────────────────────────────────── */
.sprint-cols {{ display: grid; grid-template-columns: 1fr 1fr; gap: 2rem; margin-top: 1rem; }}
.sprint-col-title {{ color: var(--dim); font-size: 0.65rem; letter-spacing: 0.1em; text-transform: uppercase; margin-bottom: 0.5rem; }}
.sprint-item {{ display: flex; justify-content: space-between; align-items: baseline; padding: 0.25rem 0; border-bottom: 1px solid #1a1a1a; font-size: 0.78rem; }}
.sprint-item:last-child {{ border-bottom: none; }}
.sprint-item-name {{ color: var(--text); }}
.sprint-item-count {{ color: var(--pink); font-weight: 700; }}
/* ── STAT CARDS ──────────────────────────────────── */
.cards {{ display: grid; grid-template-columns: repeat(2, 1fr); gap: 0.75rem; }}
.stat-card {{ background: var(--bg-card); border: 1px solid var(--border); border-radius: 6px; padding: 1rem; }}
.card-value {{ font-size: 1.8rem; font-weight: 700; color: var(--pink); line-height: 1; margin-bottom: 0.3rem; }}
.card-label {{ color: var(--dim); font-size: 0.65rem; letter-spacing: 0.1em; text-transform: uppercase; }}
/* ── RELATABLE ───────────────────────────────────── */
.rel-row {{ display: grid; grid-template-columns: 1fr 1.6fr; gap: 1rem; align-items: baseline; padding: 0.6rem 0; border-bottom: 1px solid #1a1a1a; }}
.rel-row:last-child {{ border-bottom: none; }}
.rel-left {{ color: var(--pink); font-weight: 700; font-size: 0.9rem; }}
.rel-right {{ color: var(--text); font-size: 0.82rem; }}
.rel-right em {{ color: var(--matcha); font-style: normal; }}
/* ── ARCHETYPE CARD-FLIP ─────────────────────────── */
.arch-flip-scene {{
  perspective: 900px;
  width: 100%;
  min-height: 160px;
  cursor: pointer;
}}
.arch-flip-card {{
  width: 100%; min-height: 160px;
  position: relative;
  transform-style: preserve-3d;
  transition: transform 0.65s cubic-bezier(.22,1,.36,1);
}}
.arch-flip-scene.flipped .arch-flip-card {{
  transform: rotateY(180deg);
}}
.arch-flip-front,
.arch-flip-back {{
  position: absolute; inset: 0;
  backface-visibility: hidden;
  -webkit-backface-visibility: hidden;
  display: flex; flex-direction: column;
  justify-content: center;
  border: 1px solid var(--border);
  border-radius: 8px; padding: 1.25rem;
  background: var(--bg-card);
}}
.arch-flip-back {{ transform: rotateY(180deg); }}
.arch-flip-hint {{
  color: var(--dim); font-size: 0.75rem;
  letter-spacing: 0.15em; text-align: center;
  display: flex; flex-direction: column; align-items: center; gap: 0.4rem;
}}
.arch-flip-hint .flip-icon {{ display: flex; align-items: center; justify-content: center; opacity: 0.4; }}
.share-btn svg, .replay-btn svg {{ display: inline-block; vertical-align: middle; }}
.reaction-icon {{ display: inline-flex; align-items: center; vertical-align: middle; margin-right: 4px; }}
.reaction-icon svg {{ vertical-align: middle; }}
.arch-name {{
  font-size: clamp(2.2rem, 8vw, 4rem);
  font-weight: 700; color: var(--pink);
  letter-spacing: -0.02em; line-height: 1.05;
}}
.arch-desc {{ color: var(--dim); font-size: 0.85rem; max-width: 480px; line-height: 1.6; margin-top: 0.25rem; }}
.arch-badges {{ display: flex; flex-wrap: wrap; gap: 0.5rem; margin-top: 1rem; }}
.arch-badge {{
  background: #1f0f14; border: 1px solid var(--pink-dim);
  border-radius: 4px; padding: 4px 10px;
  display: flex; flex-direction: column; gap: 1px;
}}
.badge-name {{ color: var(--pink); font-size: 0.65rem; letter-spacing: 0.1em; }}
.badge-reason {{ color: var(--dim); font-size: 0.6rem; }}
/* ── YOY ─────────────────────────────────────────── */
.yoy-line {{ color: var(--matcha); font-size: 0.85rem; margin-top: 0.25rem; }}
/* ── OPENING SLIDE ───────────────────────────────── */
#slide-opening .title-wrap {{ display: flex; flex-direction: column; gap: 0.4rem; }}
.opening-eyebrow {{ color: var(--dim); font-size: 0.75rem; letter-spacing: 0.2em; text-transform: uppercase; }}
.opening-title {{
  font-size: clamp(2rem, 9vw, 5rem);
  font-weight: 700; letter-spacing: -0.03em; line-height: 1;
}}
.opening-title .w1 {{ color: var(--pink); }}
.opening-title .w2 {{ color: var(--dim); }}
.opening-hint {{ color: var(--dim); font-size: 0.65rem; letter-spacing: 0.12em; margin-top: 1.5rem; animation: blink 1.5s step-end infinite; }}
@keyframes blink {{ 50% {{ opacity: 0; }} }}
/* ── GUESS SLIDE ─────────────────────────────────── */
.guess-options {{ display: flex; gap: 1rem; margin-top: 1rem; flex-wrap: wrap; }}
.guess-btn {{
  flex: 1; min-width: 80px;
  background: var(--bg-card); border: 1px solid var(--border);
  color: var(--text); font-family: var(--font);
  font-size: 1.1rem; font-weight: 700;
  padding: 0.75rem 1rem; border-radius: 6px;
  cursor: pointer; transition: border-color 0.15s, color 0.15s, transform 0.1s;
}}
.guess-btn:hover {{ border-color: var(--pink-dim); color: var(--pink); transform: scale(1.03); }}
.guess-btn:active {{ transform: scale(0.97); }}
.guess-reaction {{
  margin-top: 0.75rem;
  color: var(--matcha); font-size: 1rem; font-weight: 700;
  min-height: 1.4em;
  display: none;
}}
/* ── OUTRO / REPLAY ──────────────────────────────── */
.outro-line {{ color: var(--dim); font-size: 0.75rem; line-height: 1.9; }}
.outro-line a {{ color: var(--pink); text-decoration: none; }}
.replay-btn {{
  margin-top: 1.5rem;
  background: transparent; border: 1px solid var(--pink-dim);
  color: var(--pink); font-family: var(--font);
  font-size: 0.8rem; letter-spacing: 0.1em;
  padding: 8px 20px; border-radius: 4px;
  cursor: pointer; transition: background 0.15s;
}}
.replay-btn:hover {{ background: #1f0f14; }}
/* ── RESPONSIVE ──────────────────────────────────── */
@media (max-width: 500px) {{
  .sprint-cols {{ grid-template-columns: 1fr; gap: 1rem; }}
  .lang-row {{ grid-template-columns: 80px 1fr 40px; }}
  .guess-options {{ flex-direction: column; }}
}}
</style>
</head>
<body>
"#, year = w.year));
    // ── DECK ──────────────────────────────────────────────────────────────────
    doc.push_str(r#"<div id="deck">"#);

    // Slide 1 — Opening
    doc.push_str(&format!(r#"
<section class="slide" id="slide-opening" data-share="bruksama wrapped {year}">
  <div class="slide-inner">
    <div class="title-wrap">
      <div class="opening-eyebrow reveal-el" data-en="year in review" data-vi="điểm lại năm qua">year in review</div>
      <div class="opening-title reveal-el">
        <span class="w1">BRUKSAMA</span><br>
        <span class="w2">WRAPPED</span>&nbsp;<span class="w1">{year}</span>
      </div>
      <div class="slide-quote reveal-el" data-en="{quote_en}" data-vi="{quote_vi}">{quote_en}</div>
      <div class="opening-hint reveal-el" data-en="scroll or press space to begin →" data-vi="cuộn hoặc nhấn space để bắt đầu →">scroll or press space to begin →</div>
      <div class="keyboard-hint reveal-el" data-en="← → space" data-vi="← → space">← → space</div>
    </div>
  </div>
</section>"#, year = w.year, quote_en = QUOTE_OPENING_EN, quote_vi = QUOTE_OPENING_VI));

    // Slide 2 — Guess-before-reveal
    doc.push_str(&format!(r#"
<section class="slide" id="slide-guess" data-share="How many commits in {year}? Take a guess">
  <div class="slide-inner">
    <div class="slide-eyebrow reveal-el" data-en="quick quiz" data-vi="câu hỏi nhỏ">quick quiz</div>
    <div class="slide-label reveal-el" style="font-size:1.5rem;color:var(--text)" data-en="How many commits did you ship in {year}?" data-vi="Bạn đã ship bao nhiêu commit trong {year}?">How many commits did you ship in {year}?</div>
    <div class="guess-options reveal-el">
      <button class="guess-btn" data-guess="low">{low}</button>
      <button class="guess-btn" data-guess="correct">{correct}</button>
      <button class="guess-btn" data-guess="high">{high}</button>
    </div>
    <div class="guess-reaction" id="guess-reaction"></div>
  </div>
</section>"#,
        year = w.year,
        low = guess_low,
        correct = guess_correct,
        high = guess_high,
    ));

    // Slide 3 — Hook number (reveal)
    doc.push_str(&format!(r#"
<section class="slide" id="slide-hook" data-share="{commits} commits shipped in {year}">
  <div class="slide-inner">
    <div class="slide-eyebrow reveal-el" data-en="your year in code" data-vi="năm của bạn trong code">your year in code</div>
    <div class="slide-hero reveal-el" data-target="{commits}">{commits}</div>
    <div class="slide-label reveal-el" data-en="commits shipped in {year}" data-vi="commit đã ship trong {year}">commits shipped in {year}</div>
    <div class="slide-sub reveal-el">{first_date} → {last_date}{yoy}</div>
    <div class="slide-quote reveal-el" data-en="{quote_en}" data-vi="{quote_vi}">{quote_en}</div>
    <button class="share-btn" title="Copy to clipboard"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8"/><polyline points="16 6 12 2 8 6"/><line x1="12" y1="2" x2="12" y2="15"/></svg></button>
  </div>
</section>"#,
        commits = w.total_commits,
        year = w.year,
        first_date = html_escape(&w.first_commit_date),
        last_date = html_escape(&w.last_commit_date),
        yoy = if w.yoy_line.is_empty() { String::new() } else {
            format!(" · <span style='color:var(--matcha)'>{}</span>", html_escape(&w.yoy_line))
        },
        quote_en = QUOTE_COMMITS_EN,
        quote_vi = QUOTE_COMMITS_VI,
    ));

    // Slide 4 — Heatmap
    doc.push_str(&format!(r#"
<section class="slide" id="slide-heatmap" data-share="{commits} contributions across 52 weeks — {prs} PRs">
  <div class="slide-inner">
    <div class="slide-eyebrow reveal-el" data-en="52 weeks" data-vi="52 tuần">52 weeks</div>
    <div class="slide-label reveal-el" style="margin-bottom:0.75rem" data-en="contribution heatmap" data-vi="contribution heatmap">contribution heatmap</div>
    <div class="heatmap-scroll reveal-el">
      <div class="heatmap-grid">{heatmap}</div>
    </div>
    <div class="slide-sub reveal-el" data-en="{commits} contributions · {prs} pull requests" data-vi="{commits} contributions · {prs} pull requests">{commits} contributions · {prs} pull requests</div>
    <button class="share-btn" title="Copy to clipboard"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8"/><polyline points="16 6 12 2 8 6"/><line x1="12" y1="2" x2="12" y2="15"/></svg></button>
  </div>
</section>"#,
        heatmap = w.heatmap_html,
        commits = w.total_commits,
        prs = w.total_prs,
    ));

    // Slide 5 — Peak day (conditional)
    doc.push_str(&peak_slide);

    // Slide 6 — Streak
    doc.push_str(&format!(r#"
<section class="slide" id="slide-streak" data-share="{streak}-day commit streak in {year}">
  <div class="slide-inner">
    <div class="slide-eyebrow reveal-el" data-en="longest streak" data-vi="streak dài nhất">longest streak</div>
    <div class="slide-hero reveal-el" data-target="{streak}">{streak}</div>
    <div class="slide-label reveal-el" data-en="consecutive days of commits" data-vi="ngày liên tiếp có commit">consecutive days of commits</div>
    <div class="slide-sub reveal-el" data-en="{streak_unit_en}" data-vi="{streak_unit_vi}">{streak_unit_en}</div>
    <div class="slide-quote reveal-el" data-en="{quote_en}" data-vi="{quote_vi}">{quote_en}</div>
    <button class="share-btn" title="Copy to clipboard"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8"/><polyline points="16 6 12 2 8 6"/><line x1="12" y1="2" x2="12" y2="15"/></svg></button>
  </div>
</section>"#,
        streak = w.longest_streak,
        streak_unit_en = html_escape(&streak_unit_en),
        streak_unit_vi = html_escape(&streak_unit_vi),
        quote_en = QUOTE_STREAK_EN,
        quote_vi = QUOTE_STREAK_VI,
        year = w.year,
    ));

    // Slide 7 — Languages
    doc.push_str(&format!(r#"
<section class="slide" id="slide-languages" data-share="top language {year}: {hero_lang}">
  <div class="slide-inner">
    <div class="slide-eyebrow reveal-el" data-en="your languages" data-vi="ngôn ngữ của bạn">your languages</div>
    <div class="hero-lang reveal-el">{hero_lang}</div>
    <div class="lang-list reveal-el" style="margin-top:0.5rem">{lang_bars}</div>
    <div class="slide-quote reveal-el" data-en="{quote_en}" data-vi="{quote_vi}">{quote_en}</div>
    <button class="share-btn" title="Copy to clipboard"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8"/><polyline points="16 6 12 2 8 6"/><line x1="12" y1="2" x2="12" y2="15"/></svg></button>
  </div>
</section>"#,
        hero_lang = html_escape(&w.hero_lang),
        lang_bars = w.lang_bars_html,
        quote_en = QUOTE_LANGUAGES_EN,
        quote_vi = QUOTE_LANGUAGES_VI,
        year = w.year,
    ));

    // Slide 8 — Hour of day
    doc.push_str(&format!(r#"
<section class="slide" id="slide-hours" data-share="peak coding hour: {peak_hour}">
  <div class="slide-inner">
    <div class="slide-eyebrow reveal-el" data-en="when you code" data-vi="khi bạn code">when you code</div>
    <div class="slide-label reveal-el" data-en="hour-of-day — your peak: <span style='color:var(--pink)'>{peak_hour}</span>" data-vi="giờ trong ngày — đỉnh cao: <span style='color:var(--pink)'>{peak_hour}</span>">hour-of-day — your peak: <span style="color:var(--pink)">{peak_hour}</span></div>
    <div class="reveal-el">{hour_chart}</div>
    <div class="slide-sub reveal-el" data-en="derived from real commit timestamps" data-vi="từ timestamp thật của commit">derived from real commit timestamps</div>
    <button class="share-btn" title="Copy to clipboard"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8"/><polyline points="16 6 12 2 8 6"/><line x1="12" y1="2" x2="12" y2="15"/></svg></button>
  </div>
</section>"#,
        peak_hour = html_escape(&w.peak_hour),
        hour_chart = w.hour_chart_html,
    ));

    // Slide 9 — Day of week
    doc.push_str(&format!(r#"
<section class="slide" id="slide-dow" data-share="most active day: {dow_top}">
  <div class="slide-inner">
    <div class="slide-eyebrow reveal-el" data-en="day-of-week" data-vi="thứ trong tuần">day-of-week</div>
    <div class="slide-label reveal-el" data-en="your most active day: <span style='color:var(--pink)'>{dow_top}</span>" data-vi="ngày hoạt động nhiều nhất: <span style='color:var(--pink)'>{dow_top}</span>">your most active day: <span style="color:var(--pink)">{dow_top}</span></div>
    <div class="reveal-el">{dow_chart}</div>
    <button class="share-btn" title="Copy to clipboard"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8"/><polyline points="16 6 12 2 8 6"/><line x1="12" y1="2" x2="12" y2="15"/></svg></button>
  </div>
</section>"#,
        dow_top = html_escape(&w.dow_top),
        dow_chart = w.dow_chart_html,
    ));

    // Slide 10 — Top repos
    doc.push_str(&format!(r#"
<section class="slide" id="slide-repos" data-share="main stage {year}: top repositories">
  <div class="slide-inner">
    <div class="slide-eyebrow reveal-el" data-en="your main stage" data-vi="sân khấu chính">your main stage</div>
    <div class="slide-label reveal-el" style="margin-bottom:0.75rem" data-en="top repositories" data-vi="kho lưu trữ hàng đầu">top repositories</div>
    <div class="repo-list reveal-el">{repos}</div>
    <div class="slide-quote reveal-el" data-en="{quote_en}" data-vi="{quote_vi}">{quote_en}</div>
    <button class="share-btn" title="Copy to clipboard"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8"/><polyline points="16 6 12 2 8 6"/><line x1="12" y1="2" x2="12" y2="15"/></svg></button>
  </div>
</section>"#,
        repos = w.top_repos_html,
        quote_en = QUOTE_REPOS_EN,
        quote_vi = QUOTE_REPOS_VI,
        year = w.year,
    ));

    // Slide 11 — AI sprint
    doc.push_str(&format!(r#"
<section class="slide" id="slide-ai" data-share="{sessions} AI sessions · {msgs} messages in {year}">
  <div class="slide-inner">
    <div class="slide-eyebrow reveal-el" data-en="AI sprint" data-vi="sprint AI">AI sprint</div>
    <div class="slide-hero reveal-el" data-target="{sessions}">{sessions}</div>
    <div class="slide-label reveal-el" data-en="Claude sessions · {msgs} messages" data-vi="phiên Claude · {msgs} tin nhắn">Claude sessions · <span style="color:var(--matcha)">{msgs} messages</span></div>
    <div class="slide-sub reveal-el" data-en="busiest day: {busiest_day} ({busiest_count} sessions)" data-vi="ngày bận nhất: {busiest_day} ({busiest_count} phiên)">busiest day: {busiest_day} ({busiest_count} sessions)</div>
    <div class="slide-quote reveal-el" data-en="{quote_en}" data-vi="{quote_vi}">{quote_en}</div>
    <div class="sprint-cols reveal-el">
      <div>
        <div class="sprint-col-title" data-en="top projects" data-vi="dự án hàng đầu">top projects</div>
        {sprint}
      </div>
      <div>
        <div class="sprint-col-title" data-en="top tools" data-vi="công cụ hàng đầu">top tools</div>
        {tools}
      </div>
    </div>
    <button class="share-btn" title="Copy to clipboard"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8"/><polyline points="16 6 12 2 8 6"/><line x1="12" y1="2" x2="12" y2="15"/></svg></button>
  </div>
</section>"#,
        sessions = w.session_count,
        msgs = w.user_msgs,
        busiest_day = html_escape(&w.busiest_day.0),
        busiest_count = w.busiest_day.1,
        sprint = w.ai_sprint_html,
        tools = w.top_tools_html,
        quote_en = QUOTE_AI_EN,
        quote_vi = QUOTE_AI_VI,
        year = w.year,
    ));

    // Slide 12 — Relatable units
    doc.push_str(&format!(r#"
<section class="slide" id="slide-relatable" data-share="bruksama in perspective — {year} by the numbers">
  <div class="slide-inner">
    <div class="slide-eyebrow reveal-el" data-en="put in perspective" data-vi="nhìn lại con số">put in perspective</div>
    <div class="slide-label reveal-el" style="margin-bottom:0.75rem" data-en="numbers that land" data-vi="số liệu đáng ngẫm">numbers that land</div>
    <div class="reveal-el" data-en-html="{relatable_en_attr}" data-vi-html="{relatable_vi_attr}" id="relatable-content">{relatable_en}</div>
    <button class="share-btn" title="Copy to clipboard"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8"/><polyline points="16 6 12 2 8 6"/><line x1="12" y1="2" x2="12" y2="15"/></svg></button>
  </div>
</section>"#,
        relatable_en = w.relatable_html_en,
        relatable_en_attr = html_escape(&w.relatable_html_en),
        relatable_vi_attr = html_escape(&w.relatable_html_vi),
        year = w.year,
    ));

    // Slide 13 — Personality archetype (card-flip)
    doc.push_str(&format!(r#"
<section class="slide" id="slide-archetype" data-share="archetype: {arch_en}">
  <div class="slide-inner">
    <div class="slide-eyebrow reveal-el" data-en="you are" data-vi="bạn là">you are</div>
    <div class="arch-flip-scene reveal-el" id="arch-scene">
      <div class="arch-flip-card">
        <div class="arch-flip-front">
          <div class="arch-flip-hint">
            <span class="flip-icon"><svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="7" width="16" height="13" rx="2"/><path d="M6 7V5a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v13a2 2 0 0 1-2 2h-2"/></svg></span>
            <span data-en="TAP TO REVEAL" data-vi="NHẤN ĐỂ KHÁM PHÁ">TAP TO REVEAL</span>
          </div>
        </div>
        <div class="arch-flip-back">
          <div class="arch-name" data-en="{arch_en}" data-vi="{arch_vi}">{arch_en}</div>
          <div class="arch-desc" data-en="{desc_en}" data-vi="{desc_vi}">{desc_en}</div>
          <div class="arch-badges">{badges}</div>
        </div>
      </div>
    </div>
    <button class="share-btn" title="Copy to clipboard"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8"/><polyline points="16 6 12 2 8 6"/><line x1="12" y1="2" x2="12" y2="15"/></svg></button>
  </div>
</section>"#,
        arch_en = html_escape(&w.archetype_name),
        arch_vi = html_escape(&w.archetype_name_vi),
        desc_en = html_escape(&w.archetype_desc),
        desc_vi = html_escape(&w.archetype_desc_vi),
        badges = w.archetype_badges,
    ));

    // Slide 14/15 — Outro
    doc.push_str(&format!(r#"
<section class="slide" id="slide-outro" data-share="that's a wrap — bruksama wrapped {year}">
  <div class="slide-inner">
    <div class="opening-title reveal-el" style="margin-bottom:1.5rem">
      <span class="w1" data-en="that's a" data-vi="đó là tất cả">that's a</span><br><span class="w2" data-en="wrap." data-vi=".">wrap.</span>
    </div>
    <div class="slide-quote reveal-el" data-en="{quote_en}" data-vi="{quote_vi}">{quote_en}</div>
    <div class="outro-line reveal-el">bruksama-wrapped · {year} · built with Rust</div>
    <div class="outro-line reveal-el">data: <a href="https://github.com/bruksama" target="_blank">github.com/bruksama</a> + ~/.claude/sessions</div>
    <div class="outro-line reveal-el" style="margin-top:0.5rem;color:var(--dim);font-size:0.65rem" data-en="{footer_note_en}" data-vi="{footer_note_vi}">{footer_note_en}</div>
    <button class="replay-btn reveal-el" id="replay-btn"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="1 4 1 10 7 10"/><path d="M3.51 15a9 9 0 1 0 .49-3.51"/></svg> <span data-en="replay" data-vi="xem lại">replay</span></button>
    <button class="share-btn" title="Copy to clipboard"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8"/><polyline points="16 6 12 2 8 6"/><line x1="12" y1="2" x2="12" y2="15"/></svg></button>
  </div>
</section>"#,
        year = w.year,
        footer_note_en = html_escape(&w.footer_note_en),
        footer_note_vi = html_escape(&w.footer_note_vi),
        quote_en = QUOTE_CLOSING_EN,
        quote_vi = QUOTE_CLOSING_VI,
    ));

    doc.push_str("\n</div>"); // #deck
    // ── PROGRESS INDICATOR ────────────────────────────────────────────────────
    doc.push_str(&format!(r#"
<div id="toast" data-en="Copied!" data-vi="Đã sao chép!">Copied!</div>
<div id="hm-tooltip"></div>
<div id="progress">
  <div class="prog-dots" id="prog-dots"></div>
  <span class="prog-label" id="prog-label">1 / {total}</span>
</div>
<button id="lang-toggle" title="Switch language">EN</button>
<button id="toggle-all" title="Toggle scroll mode" data-en="view all" data-vi="xem tất cả">view all</button>"#,
        total = total_slides,
    ));
    // ── SCRIPT ────────────────────────────────────────────────────────────────
    doc.push_str(&format!(r#"
<script>
(function() {{
  var TOTAL = {total};
  var deck = document.getElementById('deck');
  var slides = Array.from(deck.querySelectorAll('.slide'));
  var dots = document.getElementById('prog-dots');
  var label = document.getElementById('prog-label');
  var current = 0;
  var locked = false;

  // Build progress dots
  slides.forEach(function(_, i) {{
    var d = document.createElement('div');
    d.className = 'prog-dot' + (i === 0 ? ' on' : '');
    dots.appendChild(d);
  }});

  function triggerSlideAnimations(idx) {{
    var slide = slides[idx];
    // Heatmap stagger
    if (slide.id === 'slide-heatmap') {{
      var cells = slide.querySelectorAll('.hm-cell');
      cells.forEach(function(cell, i) {{
        setTimeout(function() {{
          cell.style.opacity = '1';
        }}, 30 + i * 7);
      }});
    }}
    // Language bar fills (spring-ish via CSS transition, trigger by setting width)
    if (slide.id === 'slide-languages') {{
      var fills = slide.querySelectorAll('.lang-fill');
      fills.forEach(function(fill, i) {{
        setTimeout(function() {{
          fill.style.width = fill.dataset.width || '0%';
        }}, 80 + i * 110);
      }});
    }}
    // Count-up with pop
    var hero = slide.querySelector('[data-target]');
    if (hero) animateCounter(hero);
  }}

  function goTo(idx) {{
    if (idx < 0 || idx >= slides.length) return;
    if (locked) return;
    locked = true;
    var from = current;
    slides[from].classList.remove('active');
    slides[from].classList.add('exit-up');
    // Reset reveal-el states in outgoing slide for a fresh re-entry
    slides[from].querySelectorAll('.reveal-el').forEach(function(el) {{
      el.style.opacity = '';
      el.style.transform = '';
    }});
    current = idx;
    slides[current].classList.add('active');
    slides[current].classList.remove('exit-up');
    setTimeout(function() {{
      slides[from].classList.remove('exit-up');
      locked = false;
    }}, 420);
    var allDots = dots.querySelectorAll('.prog-dot');
    allDots.forEach(function(d, i) {{ d.classList.toggle('on', i === current); }});
    label.textContent = (current + 1) + ' / ' + slides.length;
    triggerSlideAnimations(current);
  }}

  // Start
  slides[0].classList.add('active');
  triggerSlideAnimations(0);

  // Keyboard
  document.addEventListener('keydown', function(e) {{
    if (e.key === 'ArrowDown' || e.key === 'ArrowRight' || e.key === ' ') {{
      e.preventDefault(); goTo(current + 1);
    }} else if (e.key === 'ArrowUp' || e.key === 'ArrowLeft') {{
      e.preventDefault(); goTo(current - 1);
    }}
  }});

  // Scroll
  var scrollLock = false;
  window.addEventListener('wheel', function(e) {{
    if (document.body.classList.contains('scroll-mode')) return;
    e.preventDefault();
    if (scrollLock) return;
    scrollLock = true;
    if (e.deltaY > 0) goTo(current + 1); else goTo(current - 1);
    setTimeout(function() {{ scrollLock = false; }}, 450);
  }}, {{ passive: false }});

  // Touch
  var touchStartY = 0;
  window.addEventListener('touchstart', function(e) {{
    touchStartY = e.touches[0].clientY;
  }}, {{ passive: true }});
  window.addEventListener('touchend', function(e) {{
    if (document.body.classList.contains('scroll-mode')) return;
    var dy = touchStartY - e.changedTouches[0].clientY;
    if (Math.abs(dy) > 30) {{ if (dy > 0) goTo(current + 1); else goTo(current - 1); }}
  }}, {{ passive: true }});

  // View-all toggle
  document.getElementById('toggle-all').addEventListener('click', function() {{
    document.body.classList.toggle('scroll-mode');
    if (document.body.classList.contains('scroll-mode')) {{
      slides.forEach(function(s) {{
        s.classList.add('active');
        triggerSlideAnimations(slides.indexOf(s));
      }});
    }} else {{
      slides.forEach(function(s, i) {{ s.classList.toggle('active', i === current); }});
    }}
  }});

  // Counter animation with pop on finish
  function animateCounter(el) {{
    var target = parseInt(el.dataset.target, 10);
    if (isNaN(target) || target === 0) return;
    var duration = 1200;
    var start = performance.now();
    function step(now) {{
      var elapsed = now - start;
      var progress = Math.min(elapsed / duration, 1);
      var eased = 1 - Math.pow(1 - progress, 3);
      el.textContent = Math.round(eased * target).toLocaleString();
      if (progress < 1) {{
        requestAnimationFrame(step);
      }} else {{
        el.textContent = target.toLocaleString();
        // Pop
        el.style.transform = 'scale(1.1)';
        el.style.transition = 'transform 0.18s cubic-bezier(.22,1,.36,1)';
        setTimeout(function() {{ el.style.transform = 'scale(1)'; }}, 180);
      }}
    }}
    requestAnimationFrame(step);
  }}

  // ── Guess-before-reveal ──────────────────────────────────────────────────
  var guessDone = false;
  var CORRECT_IDX = 2; // hook/reveal slide index (slide-opening=0, slide-guess=1, slide-hook=2)
  var REACTION_ICONS = {{
    correct: '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="10"/><circle cx="12" cy="12" r="6"/><circle cx="12" cy="12" r="2"/></svg>',
    low: '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><line x1="12" y1="5" x2="12" y2="19"/><polyline points="19 12 12 19 5 12"/></svg>',
    high: '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><line x1="12" y1="19" x2="12" y2="5"/><polyline points="5 12 12 5 19 12"/></svg>'
  }};
  var guessReactionMsgs = {{
    en: {{ correct: 'Nailed it!', low: 'Too modest!', high: 'Bold guess!' }},
    vi: {{ correct: 'Chính xác!', low: 'Khiêm tốn quá!', high: 'Dự đoán táo bạo!' }}
  }};
  function reactionHtml(key, lang) {{
    var msgs = guessReactionMsgs[lang] || guessReactionMsgs.en;
    return '<span class="reaction-icon">' + REACTION_ICONS[key] + '</span> ' + (msgs[key] || msgs.correct);
  }}
  document.querySelectorAll('.guess-btn').forEach(function(btn) {{
    btn.addEventListener('click', function() {{
      if (guessDone) return;
      guessDone = true;
      var guess = btn.dataset.guess;
      var reaction = document.getElementById('guess-reaction');
      reaction.innerHTML = reactionHtml(guess, lang || 'en');
      reaction.style.display = 'block';
      document.querySelectorAll('.guess-btn').forEach(function(b) {{
        b.disabled = true;
        b.style.opacity = b.dataset.guess === 'correct' ? '1' : '0.35';
        if (b.dataset.guess === 'correct') {{ b.style.borderColor = 'var(--matcha)'; b.style.color = 'var(--matcha)'; }}
      }});
      setTimeout(function() {{ goTo(CORRECT_IDX); }}, 1800);
    }});
  }});

  // ── Archetype card-flip ──────────────────────────────────────────────────
  var archScene = document.getElementById('arch-scene');
  if (archScene) {{
    archScene.addEventListener('click', function() {{
      archScene.classList.toggle('flipped');
    }});
  }}

  // ── Heatmap custom tooltip ───────────────────────────────────────────────
  var hmTooltip = document.getElementById('hm-tooltip');
  document.addEventListener('mousemove', function(e) {{
    var cell = e.target.closest('.hm-cell');
    if (!cell) {{ hmTooltip.classList.remove('visible'); return; }}
    var date = cell.dataset.date || '';
    var count = cell.dataset.count || '0';
    hmTooltip.textContent = date + ' · ' + count + (count === '1' ? ' contribution' : ' contributions');
    hmTooltip.classList.add('visible');
    var x = e.clientX + 12, y = e.clientY - 36;
    if (x + 200 > window.innerWidth) x = e.clientX - 200;
    hmTooltip.style.left = x + 'px';
    hmTooltip.style.top = y + 'px';
  }});
  document.addEventListener('mouseleave', function() {{ hmTooltip.classList.remove('visible'); }});

  // ── Language bar expand ──────────────────────────────────────────────────
  document.querySelectorAll('.lang-row').forEach(function(row) {{
    row.addEventListener('click', function() {{
      var wasExpanded = row.classList.contains('expanded');
      document.querySelectorAll('.lang-row').forEach(function(r) {{ r.classList.remove('expanded'); }});
      if (!wasExpanded) {{
        row.classList.add('expanded');
        var detail = row.querySelector('.lang-detail');
        if (detail && !detail.dataset.filled) {{
          var bytes = parseInt(row.dataset.bytes || '0', 10);
          var lang = row.dataset.lang || '';
          var kb = bytes > 0 ? (bytes / 1024).toFixed(1) + ' KB' : '–';
          detail.textContent = lang + ' · ' + kb;
          detail.dataset.filled = '1';
        }}
      }}
    }});
  }});

  // ── Share button ─────────────────────────────────────────────────────────
  var toast = document.getElementById('toast');
  function showToast() {{
    toast.classList.add('show');
    setTimeout(function() {{ toast.classList.remove('show'); }}, 1800);
  }}
  document.querySelectorAll('.share-btn').forEach(function(btn) {{
    btn.addEventListener('click', function(e) {{
      e.stopPropagation();
      var slide = btn.closest('.slide');
      var text = slide ? (slide.dataset.share || document.title) : document.title;
      if (navigator.clipboard) {{
        navigator.clipboard.writeText(text).then(showToast).catch(showToast);
      }} else {{
        showToast();
      }}
    }});
  }});

  // ── Replay button ─────────────────────────────────────────────────────────
  var replayBtn = document.getElementById('replay-btn');
  if (replayBtn) {{
    replayBtn.addEventListener('click', function() {{
      guessDone = false;
      document.querySelectorAll('.guess-btn').forEach(function(b) {{
        b.disabled = false; b.style.opacity = ''; b.style.borderColor = ''; b.style.color = '';
      }});
      var reaction = document.getElementById('guess-reaction');
      if (reaction) {{ reaction.style.display = 'none'; reaction.textContent = ''; }}
      if (archScene) archScene.classList.remove('flipped');
      goTo(0);
    }});
  }}

  // ── Language switcher ─────────────────────────────────────────────────────
  var lang = 'en';
  var langToggle = document.getElementById('lang-toggle');
  if (langToggle) {{
    langToggle.addEventListener('click', function() {{
      lang = lang === 'en' ? 'vi' : 'en';
      this.textContent = lang.toUpperCase();
      document.body.classList.toggle('lang-vi', lang === 'vi');
      document.querySelectorAll('[data-en]').forEach(function(el) {{
        el.innerHTML = lang === 'vi' ? el.dataset.vi : el.dataset.en;
      }});
      var rc = document.getElementById('relatable-content');
      if (rc) {{ rc.innerHTML = lang === 'vi' ? rc.dataset.viHtml : rc.dataset.enHtml; }}
      var toast = document.getElementById('toast');
      if (toast) {{ toast.textContent = lang === 'vi' ? toast.dataset.vi : toast.dataset.en; }}
    }});
  }}

}})();
</script>
</body>
</html>"#, total = total_slides));

    doc
}
