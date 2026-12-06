use crate::github::GithubStats;
use crate::sessions::SessionStats;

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
    pub relatable_html: String,
    pub archetype_name: String,
    pub archetype_desc: String,
    pub archetype_badges: String,
    pub footer_note: String,
    pub yoy_line: String,
}

pub fn render_html(github: &GithubStats, sessions: &SessionStats, year: u16) -> String {
    let w = build_wrapped(github, sessions, year);
    render_document(&w)
}

fn build_wrapped(github: &GithubStats, sessions: &SessionStats, year: u16) -> Wrapped {
    // ── Relatable units ──
    let commits = github.total_commits;
    let sessions_count = sessions.total_sessions;
    let relatable_html = build_relatable(github, sessions);

    // ── YoY line ──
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

    // ── Personality archetype ──
    let (arch, desc, badges) = derive_archetype(github, sessions);

    // ── Derived display values ──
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

    let footer_note = if commits == 0 {
        "note: GitHub API may not reflect all local commits".to_owned()
    } else {
        "commits via GitHub contributions API · may not include local-only work".to_owned()
    };

    Wrapped {
        year,
        total_commits: commits,
        total_prs: github.total_prs,
        first_commit_date: github.first_commit_date.clone(),
        last_commit_date: github.last_commit_date.clone(),
        longest_streak: github.longest_streak,
        peak_day: github.peak_day.clone(),
        heatmap_html: render_heatmap(&github.contribution_weeks),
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
        relatable_html,
        archetype_name: arch,
        archetype_desc: desc,
        archetype_badges: badges,
        footer_note,
        yoy_line,
    }
}

fn build_relatable(github: &GithubStats, sessions: &SessionStats) -> String {
    let mut items = String::new();
    let commits = github.total_commits;

    if commits > 0 {
        let days = 365u32;
        let per = (days as f64 / commits as f64).round() as u32;
        if per >= 1 {
            let s = if per == 1 {
                "one commit <em>every day</em> of the year".to_owned()
            } else {
                format!("a commit <em>every {} days</em>", per)
            };
            items.push_str(&relatable_row(
                &format!("{} commits", commits),
                &format!("= {s}"),
            ));
        }
    }

    let (d0, d1) = parse_dates(&sessions.date_range.0, &sessions.date_range.1);
    let span_days = days_between(&d0, &d1).unwrap_or(365).max(1) as f64;
    if sessions.total_sessions > 0 {
        let per_week = (sessions.total_sessions as f64 / (span_days / 7.0)).round();
        items.push_str(&relatable_row(
            &format!("{} sessions", sessions.total_sessions),
            &format!("~{} sessions <em>a week</em>", per_week.max(1.0) as u32),
        ));
    }

    if sessions.total_user_messages > 0 {
        let approx = sessions.total_user_messages;
        items.push_str(&relatable_row(
            "you wrote",
            &format!("~<em>{} messages</em> to your AI", approx),
        ));
    }

    if github.longest_streak >= 7 {
        let weeks = github.longest_streak / 7;
        let pct = ((github.longest_streak as f64 / 365.0) * 100.0).round() as u32;
        let unit = if weeks >= 1 {
            format!("that's <em>{} week{}</em> of daily commits", weeks, if weeks > 1 { "s" } else { "" })
        } else {
            format!("that's <em>{} days straight</em>", github.longest_streak)
        };
        items.push_str(&relatable_row(
            &format!("{}-day streak", github.longest_streak),
            &format!("{} — <em>{}% of the year</em>", unit, pct),
        ));
    }

    if items.is_empty() {
        items.push_str(&relatable_row("not enough data", "for relatable units"));
    }
    items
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
    // day-of-year based, same-year assumption (sufficient for a wrapped year span)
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
) -> (String, String, String) {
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

    let (arch, desc) = if hours[0] > hours[1] {
        (
            "NIGHT-OWL MODE".to_owned(),
            "Your best code shipped while the rest of the world slept. 22:00–05:00 is your prime time.".to_owned(),
        )
    } else {
        (
            "9-TO-5 GRINDER".to_owned(),
            "You code like a job even when it's passion. Business hours are your battlefield.".to_owned(),
        )
    };

    let mut badges = String::new();
    if github.language_breakdown.len() >= 5 {
        badges.push_str(&badge_html("POLYGLOT", "5+ languages"));
    }
    if github.longest_streak >= 14 {
        badges.push_str(&badge_html("STREAK RUNNER", "14+ day streak"));
    }
    if sessions.total_sessions >= 50 && !sessions.top_tools.is_empty() {
        badges.push_str(&badge_html("AI ORCHESTRATOR", "50+ AI sessions"));
    }
    if github.total_prs >= 5 {
        badges.push_str(&badge_html("SHIPPER", "5+ PRs merged"));
    }

    (arch, desc, badges)
}

fn badge_html(name: &str, reason: &str) -> String {
    format!(
        r#"<div class="arch-badge"><span class="badge-name">+{name}</span><span class="badge-reason">{reason}</span></div>"#,
        name = name,
        reason = reason,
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
    // Reorder Mon..Sun (Mon = index 1, ..., Sun = index 0)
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

fn render_heatmap(weeks: &[[u8; 7]]) -> String {
    let mut cells = String::new();
    if weeks.is_empty() {
        return cells;
    }
    for week in weeks {
        for (day_idx, &count) in week.iter().enumerate() {
            let level = contribution_level(count);
            let day_name = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][day_idx];
            cells.push_str(&format!(
                r#"<div class="hm-cell hm-{level}" title="{day_name}: {count} contributions"></div>"#,
                level = level,
                day_name = day_name,
                count = count,
            ));
        }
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
            r#"<div class="lang-row">
  <div class="lang-name">{lang}</div>
  <div class="lang-track"><div class="lang-fill" style="width:{pct}%;background:{color}"></div></div>
  <div class="lang-pct">{pct}%</div>
</div>"#,
            lang = html_escape(lang),
            pct = pct,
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
    // "2026-11-27" → "November 27, 2026"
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
            r#"<section class="slide" id="slide-peak">
  <div class="slide-inner">
    <div class="slide-eyebrow">your biggest day</div>
    <div class="slide-hero" data-target="{count}">{count}</div>
    <div class="slide-label">commits on {date_fmt}</div>
    <div class="slide-sub">{date}</div>
  </div>
</section>"#,
            count = count,
            date_fmt = format_date(date),
            date = html_escape(date),
        )
    } else {
        String::new()
    };

    let streak_weeks = w.longest_streak / 7;
    let streak_unit = if streak_weeks >= 1 {
        format!("that's {} week{} of daily commits", streak_weeks, if streak_weeks > 1 { "s" } else { "" })
    } else {
        format!("{} consecutive days", w.longest_streak)
    };

    // Count total slides for the indicator
    // Slides: opening, hook, heatmap, peak (maybe), streak, languages,
    //         hour-chart, dow-chart, top-repos, ai-sprint, relatable, archetype, outro
    let total_slides = if w.peak_day.is_some() { 13 } else { 12 };

    let mut doc = String::new();

    // ── HEAD ──────────────────────────────────────────────────────────────────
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
  --bg:         #0d0d0d;
  --bg-card:    #141414;
  --border:     #2a2a2a;
  --text:       #e8e8e8;
  --dim:        #666666;
  --pink:       #f4a7b9;
  --pink-dim:   #c47a8a;
  --matcha:     #a8c5a0;
  --matcha-dim: #6a9162;
  --matcha-hi:  #d4edcc;
  --font: 'JetBrains Mono', 'Fira Code', 'Cascadia Code', monospace;
  --slide-dur:  400ms;
}}
*, *::before, *::after {{ box-sizing: border-box; margin: 0; padding: 0; }}
body {{
  background: var(--bg);
  color: var(--text);
  font-family: var(--font);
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
  transform: translateY(40px);
  pointer-events: none;
  transition: opacity var(--slide-dur) ease, transform var(--slide-dur) ease;
  overflow: hidden;
}}
.slide.active {{
  opacity: 1;
  transform: translateY(0);
  pointer-events: auto;
}}
.slide.exit-up {{
  opacity: 0;
  transform: translateY(-40px);
}}
.slide-inner {{
  max-width: 820px;
  width: 100%;
  padding: 2rem 1.5rem;
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}}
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
  font-size: clamp(3rem, 12vw, 6rem);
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
.prog-dots {{
  display: flex;
  gap: 5px;
}}
.prog-dot {{
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: var(--border);
  transition: background 0.2s, transform 0.2s;
}}
.prog-dot.on {{
  background: var(--pink);
  transform: scale(1.3);
}}
.prog-label {{
  color: var(--dim);
  font-size: 0.65rem;
  letter-spacing: 0.08em;
  min-width: 3rem;
  text-align: center;
}}
/* ── VIEW-ALL BUTTON ─────────────────────────────── */
#toggle-all {{
  position: fixed;
  top: 1rem;
  right: 1rem;
  background: transparent;
  border: 1px solid var(--border);
  color: var(--dim);
  font-family: var(--font);
  font-size: 0.65rem;
  letter-spacing: 0.08em;
  padding: 4px 10px;
  cursor: pointer;
  border-radius: 3px;
  z-index: 100;
  transition: border-color 0.15s, color 0.15s;
}}
#toggle-all:hover {{ border-color: var(--pink-dim); color: var(--pink); }}
/* ── SCROLL MODE ─────────────────────────────────── */
body.scroll-mode {{
  overflow: auto;
  height: auto;
}}
body.scroll-mode .slide {{
  position: relative;
  opacity: 1;
  transform: none;
  pointer-events: auto;
  min-height: 100dvh;
  border-bottom: 1px solid var(--border);
}}
body.scroll-mode #progress,
body.scroll-mode #toggle-all {{ display: none; }}
/* ── HEATMAP ─────────────────────────────────────── */
.heatmap-scroll {{ overflow-x: auto; }}
.heatmap-grid {{
  display: grid;
  grid-template-columns: repeat(53, 1fr);
  grid-template-rows: repeat(7, 1fr);
  grid-auto-flow: column;
  gap: 2px;
  min-width: 540px;
}}
.hm-cell {{
  width: 100%;
  aspect-ratio: 1;
  border-radius: 2px;
}}
.hm-0 {{ background: #1a1a1a; }}
.hm-1 {{ background: var(--matcha-hi); }}
.hm-2 {{ background: var(--matcha); }}
.hm-3 {{ background: var(--matcha-dim); }}
.hm-4 {{ background: #3a7a30; }}
/* ── BAR CHARTS ──────────────────────────────────── */
.bars-chart {{ width: 100%; }}
.bars {{
  display: flex;
  align-items: flex-end;
  gap: 3px;
  height: 120px;
  padding-top: 8px;
}}
.bar-wrap {{
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  height: 100%;
  gap: 0;
}}
.bar-col {{
  flex: 1;
  width: 100%;
  display: flex;
  align-items: flex-end;
}}
.bar {{
  width: 100%;
  background: var(--matcha-dim);
  border-radius: 2px 2px 0 0;
  min-height: 2px;
  transition: height 0.6s ease;
}}
.bar.peak {{ background: var(--pink); }}
.bar-label {{
  color: var(--dim);
  font-size: 0.55rem;
  margin-top: 3px;
  line-height: 1;
  text-align: center;
}}
/* ── LANGUAGE BARS ───────────────────────────────── */
.lang-list {{ display: flex; flex-direction: column; gap: 0.5rem; }}
.lang-row {{
  display: grid;
  grid-template-columns: 100px 1fr 48px;
  align-items: center;
  gap: 0.6rem;
}}
.lang-name {{ color: var(--dim); font-size: 0.75rem; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }}
.lang-track {{ background: #1a1a1a; border-radius: 2px; height: 8px; overflow: hidden; }}
.lang-fill {{ height: 100%; border-radius: 2px; transition: width 1s ease; }}
.lang-pct {{ color: var(--dim); font-size: 0.7rem; text-align: right; }}
.hero-lang {{
  font-size: clamp(2rem, 10vw, 5rem);
  font-weight: 700;
  color: var(--matcha);
  line-height: 1;
  letter-spacing: -0.02em;
  margin-bottom: 0.25rem;
}}
/* ── REPO CARDS ──────────────────────────────────── */
.repo-list {{ display: flex; flex-direction: column; gap: 0.6rem; }}
.repo-card {{
  background: var(--bg-card);
  border: 1px solid var(--border);
  border-radius: 6px;
  padding: 0.75rem 1rem;
  display: grid;
  grid-template-columns: 1fr auto;
  align-items: center;
  gap: 0.75rem;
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
/* ── ARCHETYPE ───────────────────────────────────── */
.arch-name {{
  font-size: clamp(2.2rem, 8vw, 4rem);
  font-weight: 700;
  color: var(--pink);
  letter-spacing: -0.02em;
  line-height: 1.05;
}}
.arch-desc {{ color: var(--dim); font-size: 0.85rem; max-width: 480px; line-height: 1.6; margin-top: 0.25rem; }}
.arch-badges {{ display: flex; flex-wrap: wrap; gap: 0.5rem; margin-top: 1rem; }}
.arch-badge {{
  background: #1f0f14;
  border: 1px solid var(--pink-dim);
  border-radius: 4px;
  padding: 4px 10px;
  display: flex;
  flex-direction: column;
  gap: 1px;
}}
.badge-name {{ color: var(--pink); font-size: 0.65rem; letter-spacing: 0.1em; }}
.badge-reason {{ color: var(--dim); font-size: 0.6rem; }}
/* ── YOY ─────────────────────────────────────────── */
.yoy-line {{ color: var(--matcha); font-size: 0.85rem; margin-top: 0.25rem; }}
/* ── OPENING SLIDE ───────────────────────────────── */
#slide-opening .title-wrap {{
  display: flex;
  flex-direction: column;
  gap: 0.4rem;
}}
.opening-eyebrow {{ color: var(--dim); font-size: 0.75rem; letter-spacing: 0.2em; text-transform: uppercase; }}
.opening-title {{
  font-size: clamp(2rem, 9vw, 5rem);
  font-weight: 700;
  letter-spacing: -0.03em;
  line-height: 1;
}}
.opening-title .w1 {{ color: var(--pink); }}
.opening-title .w2 {{ color: var(--dim); }}
.opening-hint {{ color: var(--dim); font-size: 0.65rem; letter-spacing: 0.12em; margin-top: 1.5rem; animation: blink 1.5s step-end infinite; }}
@keyframes blink {{ 50% {{ opacity: 0; }} }}
/* ── OUTRO ───────────────────────────────────────── */
.outro-line {{ color: var(--dim); font-size: 0.75rem; line-height: 1.9; }}
.outro-line a {{ color: var(--pink); text-decoration: none; }}
/* ── RESPONSIVE ──────────────────────────────────── */
@media (max-width: 500px) {{
  .sprint-cols {{ grid-template-columns: 1fr; gap: 1rem; }}
  .lang-row {{ grid-template-columns: 80px 1fr 40px; }}
}}
</style>
</head>
<body>
"#, year = w.year));

    // ── DECK ──────────────────────────────────────────────────────────────────
    doc.push_str(r#"<div id="deck">"#);

    // Slide 1 — Opening
    doc.push_str(&format!(r#"
<section class="slide" id="slide-opening">
  <div class="slide-inner">
    <div class="title-wrap">
      <div class="opening-eyebrow">year in review</div>
      <div class="opening-title">
        <span class="w1">BRUKSAMA</span><br>
        <span class="w2">WRAPPED</span>&nbsp;<span class="w1">{year}</span>
      </div>
      <div class="opening-hint">scroll or press space to begin →</div>
    </div>
  </div>
</section>"#, year = w.year));

    // Slide 2 — Hook number
    doc.push_str(&format!(r#"
<section class="slide" id="slide-hook">
  <div class="slide-inner">
    <div class="slide-eyebrow">your year in code</div>
    <div class="slide-hero" data-target="{commits}">{commits}</div>
    <div class="slide-label">commits shipped in {year}</div>
    <div class="slide-sub">{first_date} → {last_date}{yoy}</div>
  </div>
</section>"#,
        commits = w.total_commits,
        year = w.year,
        first_date = html_escape(&w.first_commit_date),
        last_date = html_escape(&w.last_commit_date),
        yoy = if w.yoy_line.is_empty() { String::new() } else {
            format!(" · <span style='color:var(--matcha)'>{}</span>", html_escape(&w.yoy_line))
        },
    ));

    // Slide 3 — Heatmap
    doc.push_str(&format!(r#"
<section class="slide" id="slide-heatmap">
  <div class="slide-inner">
    <div class="slide-eyebrow">52 weeks</div>
    <div class="slide-label" style="margin-bottom:0.75rem">contribution heatmap</div>
    <div class="heatmap-scroll">
      <div class="heatmap-grid">{heatmap}</div>
    </div>
    <div class="slide-sub">{commits} contributions · {prs} pull requests</div>
  </div>
</section>"#,
        heatmap = w.heatmap_html,
        commits = w.total_commits,
        prs = w.total_prs,
    ));

    // Slide 4 — Peak day (conditional)
    doc.push_str(&peak_slide);

    // Slide 5 — Streak
    doc.push_str(&format!(r#"
<section class="slide" id="slide-streak">
  <div class="slide-inner">
    <div class="slide-eyebrow">longest streak</div>
    <div class="slide-hero" data-target="{streak}">{streak}</div>
    <div class="slide-label">consecutive days of commits</div>
    <div class="slide-sub">{streak_unit}</div>
  </div>
</section>"#,
        streak = w.longest_streak,
        streak_unit = html_escape(&streak_unit),
    ));

    // Slide 6 — Languages
    doc.push_str(&format!(r#"
<section class="slide" id="slide-languages">
  <div class="slide-inner">
    <div class="slide-eyebrow">your languages</div>
    <div class="hero-lang">{hero_lang}</div>
    <div class="lang-list" style="margin-top:0.5rem">{lang_bars}</div>
  </div>
</section>"#,
        hero_lang = html_escape(&w.hero_lang),
        lang_bars = w.lang_bars_html,
    ));

    // Slide 7 — Hour of day
    doc.push_str(&format!(r#"
<section class="slide" id="slide-hours">
  <div class="slide-inner">
    <div class="slide-eyebrow">when you code</div>
    <div class="slide-label">hour-of-day — your peak: <span style="color:var(--pink)">{peak_hour}</span></div>
    {hour_chart}
    <div class="slide-sub">derived from real commit timestamps</div>
  </div>
</section>"#,
        peak_hour = html_escape(&w.peak_hour),
        hour_chart = w.hour_chart_html,
    ));

    // Slide 8 — Day of week
    doc.push_str(&format!(r#"
<section class="slide" id="slide-dow">
  <div class="slide-inner">
    <div class="slide-eyebrow">day-of-week</div>
    <div class="slide-label">your most active day: <span style="color:var(--pink)">{dow_top}</span></div>
    {dow_chart}
  </div>
</section>"#,
        dow_top = html_escape(&w.dow_top),
        dow_chart = w.dow_chart_html,
    ));

    // Slide 9 — Top repos
    doc.push_str(&format!(r#"
<section class="slide" id="slide-repos">
  <div class="slide-inner">
    <div class="slide-eyebrow">your main stage</div>
    <div class="slide-label" style="margin-bottom:0.75rem">top repositories</div>
    <div class="repo-list">{repos}</div>
  </div>
</section>"#,
        repos = w.top_repos_html,
    ));

    // Slide 10 — AI sprint
    doc.push_str(&format!(r#"
<section class="slide" id="slide-ai">
  <div class="slide-inner">
    <div class="slide-eyebrow">AI sprint</div>
    <div class="slide-hero" data-target="{sessions}">{sessions}</div>
    <div class="slide-label">Claude sessions · <span style="color:var(--matcha)">{msgs} messages</span></div>
    <div class="slide-sub">busiest day: {busiest_day} ({busiest_count} sessions)</div>
    <div class="sprint-cols">
      <div>
        <div class="sprint-col-title">top projects</div>
        {sprint}
      </div>
      <div>
        <div class="sprint-col-title">top tools</div>
        {tools}
      </div>
    </div>
  </div>
</section>"#,
        sessions = w.session_count,
        msgs = w.user_msgs,
        busiest_day = html_escape(&w.busiest_day.0),
        busiest_count = w.busiest_day.1,
        sprint = w.ai_sprint_html,
        tools = w.top_tools_html,
    ));

    // Slide 11 — Relatable units
    doc.push_str(&format!(r#"
<section class="slide" id="slide-relatable">
  <div class="slide-inner">
    <div class="slide-eyebrow">put in perspective</div>
    <div class="slide-label" style="margin-bottom:0.75rem">numbers that land</div>
    {relatable}
  </div>
</section>"#,
        relatable = w.relatable_html,
    ));

    // Slide 12 — Personality archetype
    doc.push_str(&format!(r#"
<section class="slide" id="slide-archetype">
  <div class="slide-inner">
    <div class="slide-eyebrow">you are</div>
    <div class="arch-name">{arch}</div>
    <div class="arch-desc">{desc}</div>
    <div class="arch-badges">{badges}</div>
  </div>
</section>"#,
        arch = html_escape(&w.archetype_name),
        desc = html_escape(&w.archetype_desc),
        badges = w.archetype_badges,
    ));

    // Slide 13 — Outro
    doc.push_str(&format!(r#"
<section class="slide" id="slide-outro">
  <div class="slide-inner">
    <div class="opening-title" style="margin-bottom:1.5rem">
      <span class="w1">that's a</span><br><span class="w2">wrap.</span>
    </div>
    <div class="outro-line">bruksama-wrapped · {year} · built with Rust</div>
    <div class="outro-line">data: <a href="https://github.com/bruksama" target="_blank">github.com/bruksama</a> + ~/.claude/sessions</div>
    <div class="outro-line" style="margin-top:0.5rem;color:var(--dim);font-size:0.65rem">{footer_note}</div>
  </div>
</section>"#,
        year = w.year,
        footer_note = html_escape(&w.footer_note),
    ));

    doc.push_str("\n</div>"); // #deck

    // ── PROGRESS INDICATOR ────────────────────────────────────────────────────
    doc.push_str(&format!(r#"
<div id="progress">
  <div class="prog-dots" id="prog-dots"></div>
  <span class="prog-label" id="prog-label">1 / {total}</span>
</div>
<button id="toggle-all" title="Toggle scroll mode">view all</button>"#,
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

  // Build progress dots
  slides.forEach(function(_, i) {{
    var d = document.createElement('div');
    d.className = 'prog-dot' + (i === 0 ? ' on' : '');
    dots.appendChild(d);
  }});

  function goTo(idx) {{
    if (idx < 0 || idx >= slides.length) return;
    slides[current].classList.remove('active');
    slides[current].classList.add('exit-up');
    var from = current;
    current = idx;
    slides[current].classList.add('active');
    slides[current].classList.remove('exit-up');
    // Reset previous after transition
    setTimeout(function() {{
      slides[from].classList.remove('exit-up');
    }}, 420);
    // Progress
    var allDots = dots.querySelectorAll('.prog-dot');
    allDots.forEach(function(d, i) {{
      d.classList.toggle('on', i === current);
    }});
    label.textContent = (current + 1) + ' / ' + slides.length;
    // Trigger counter if present
    var hero = slides[current].querySelector('[data-target]');
    if (hero) animateCounter(hero);
  }}

  // Start
  slides[0].classList.add('active');

  // Keyboard
  document.addEventListener('keydown', function(e) {{
    if (e.key === 'ArrowDown' || e.key === 'ArrowRight' || e.key === ' ') {{
      e.preventDefault();
      goTo(current + 1);
    }} else if (e.key === 'ArrowUp' || e.key === 'ArrowLeft') {{
      e.preventDefault();
      goTo(current - 1);
    }}
  }});

  // Scroll
  var scrollLock = false;
  window.addEventListener('wheel', function(e) {{
    if (document.body.classList.contains('scroll-mode')) return;
    e.preventDefault();
    if (scrollLock) return;
    scrollLock = true;
    if (e.deltaY > 0) goTo(current + 1);
    else goTo(current - 1);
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
    if (Math.abs(dy) > 30) {{
      if (dy > 0) goTo(current + 1);
      else goTo(current - 1);
    }}
  }}, {{ passive: true }});

  // View-all toggle
  document.getElementById('toggle-all').addEventListener('click', function() {{
    document.body.classList.toggle('scroll-mode');
    if (document.body.classList.contains('scroll-mode')) {{
      slides.forEach(function(s) {{
        s.classList.add('active');
        var h = s.querySelector('[data-target]');
        if (h) animateCounter(h);
      }});
    }} else {{
      slides.forEach(function(s, i) {{
        s.classList.toggle('active', i === current);
      }});
    }}
  }});

  // Counter animation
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
      if (progress < 1) requestAnimationFrame(step);
    }}
    requestAnimationFrame(step);
  }}

  // Trigger counter on first active slide
  var firstHero = slides[0].querySelector('[data-target]');
  if (firstHero) animateCounter(firstHero);
}})();
</script>
</body>
</html>"#, total = total_slides));

    doc
}
