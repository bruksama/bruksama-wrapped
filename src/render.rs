use crate::github::GithubStats;
use crate::sessions::SessionStats;

pub fn render_html(github: &GithubStats, sessions: &SessionStats, year: u16) -> String {
    let heatmap_html = render_heatmap(&github.contribution_weeks);
    let lang_bars_html = render_language_bars(&github.language_breakdown);
    let top_repos_html = render_top_repos(&github.repos_touched);
    let ai_sprint_html = render_ai_sprint(sessions);
    let stat_cards_html = render_stat_cards(github);
    let footer_note = if github.total_commits == 0 {
        "note: GitHub API may not reflect all local commits"
    } else {
        "commits via GitHub contributions API · may not include local-only work"
    };
    let top_tools_html = render_top_tools(&sessions.top_tools);

    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>bruksama wrapped {year}</title>
<link rel="preconnect" href="https://fonts.googleapis.com">
<link href="https://fonts.googleapis.com/css2?family=JetBrains+Mono:wght@400;700&display=swap" rel="stylesheet">
<style>
:root {{
  --bg:        #0d0d0d;
  --bg-card:   #141414;
  --border:    #2a2a2a;
  --text:      #e8e8e8;
  --text-dim:  #666666;
  --pink:      #f4a7b9;
  --pink-dim:  #c47a8a;
  --matcha:    #a8c5a0;
  --matcha-dim:#6a9162;
  --matcha-hi: #d4edcc;
  --font: 'JetBrains Mono', 'Fira Code', 'Cascadia Code', monospace;
}}

*, *::before, *::after {{ box-sizing: border-box; margin: 0; padding: 0; }}

body {{
  background: var(--bg);
  color: var(--text);
  font-family: var(--font);
  line-height: 1.6;
  padding: 2rem 1rem;
  max-width: 900px;
  margin: 0 auto;
}}

a {{ color: var(--pink); text-decoration: none; }}
a:hover {{ color: var(--pink-dim); }}

/* ── HERO ─────────────────────────────────────── */
#hero {{
  padding: 4rem 0 3rem;
  border-bottom: 1px solid var(--border);
}}
.hero-label {{
  color: var(--text-dim);
  font-size: 0.75rem;
  letter-spacing: 0.15em;
  text-transform: uppercase;
  margin-bottom: 0.5rem;
}}
.hero-title {{
  font-size: clamp(1.6rem, 5vw, 2.8rem);
  font-weight: 700;
  color: var(--pink);
  letter-spacing: -0.02em;
  line-height: 1.1;
  margin-bottom: 1.5rem;
}}
.hero-title span {{
  color: var(--text-dim);
  font-weight: 400;
}}
.hero-counter-row {{
  display: flex;
  align-items: baseline;
  gap: 0.5rem;
  margin-bottom: 0.75rem;
}}
.hero-number {{
  font-size: clamp(2.5rem, 8vw, 4rem);
  font-weight: 700;
  color: var(--pink);
  line-height: 1;
}}
.hero-unit {{
  color: var(--text-dim);
  font-size: 0.9rem;
  letter-spacing: 0.05em;
}}
.tagline {{
  color: var(--text-dim);
  font-size: 0.85rem;
  overflow: hidden;
  white-space: nowrap;
  width: 0;
  animation: typewriter 2.5s steps(50) 0.5s forwards;
}}
@keyframes typewriter {{
  to {{ width: 100%; }}
}}

/* ── SECTION SHARED ───────────────────────────── */
.section {{
  padding: 2.5rem 0;
  border-bottom: 1px solid var(--border);
}}
.section-label {{
  color: var(--text-dim);
  font-size: 0.7rem;
  letter-spacing: 0.15em;
  text-transform: uppercase;
  margin-bottom: 1.25rem;
}}

/* ── HEATMAP ──────────────────────────────────── */
#heatmap .heatmap-grid {{
  display: grid;
  grid-template-columns: repeat(53, 1fr);
  grid-template-rows: repeat(7, 1fr);
  grid-auto-flow: column;
  gap: 2px;
  overflow-x: auto;
  min-width: 600px;
}}
.heatmap-scroll {{
  overflow-x: auto;
}}
.hm-cell {{
  width: 100%;
  aspect-ratio: 1;
  border-radius: 2px;
  cursor: default;
}}
.hm-0 {{ background: #1a1a1a; }}
.hm-1 {{ background: var(--matcha-hi); }}
.hm-2 {{ background: var(--matcha); }}
.hm-3 {{ background: var(--matcha-dim); }}
.hm-4 {{ background: #3a7a30; }}

/* ── STAT CARDS ───────────────────────────────── */
#stats-row .cards {{
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 1rem;
}}
@media (max-width: 600px) {{
  #stats-row .cards {{ grid-template-columns: repeat(2, 1fr); }}
}}
.stat-card {{
  background: var(--bg-card);
  border: 1px solid var(--border);
  border-radius: 6px;
  padding: 1.25rem;
  transition: border-color 0.15s;
}}
.stat-card:hover {{ border-color: var(--pink-dim); }}
.card-value {{
  font-size: 2rem;
  font-weight: 700;
  color: var(--pink);
  line-height: 1;
  margin-bottom: 0.4rem;
}}
.card-label {{
  color: var(--text-dim);
  font-size: 0.7rem;
  letter-spacing: 0.1em;
  text-transform: uppercase;
}}

/* ── LANGUAGE BARS ────────────────────────────── */
#languages .lang-list {{
  display: flex;
  flex-direction: column;
  gap: 0.6rem;
}}
.lang-row {{
  display: grid;
  grid-template-columns: 130px 1fr 60px;
  align-items: center;
  gap: 0.75rem;
}}
.lang-name {{
  color: var(--text-dim);
  font-size: 0.8rem;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}}
.lang-track {{
  background: #1a1a1a;
  border-radius: 2px;
  height: 10px;
  overflow: hidden;
}}
.lang-fill {{
  height: 100%;
  border-radius: 2px;
  transition: width 1s ease;
}}
.lang-pct {{
  color: var(--text-dim);
  font-size: 0.75rem;
  text-align: right;
}}

/* ── TOP REPOS ────────────────────────────────── */
#top-repos .repo-list {{
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}}
.repo-card {{
  background: var(--bg-card);
  border: 1px solid var(--border);
  border-radius: 6px;
  padding: 1rem 1.25rem;
  display: grid;
  grid-template-columns: 1fr auto;
  align-items: center;
  gap: 1rem;
}}
.repo-name {{
  color: var(--text);
  font-weight: 700;
  font-size: 0.9rem;
}}
.repo-desc {{
  color: var(--text-dim);
  font-size: 0.75rem;
  margin-top: 0.2rem;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}}
.repo-lang {{
  display: inline-block;
  color: var(--matcha);
  font-size: 0.7rem;
  margin-top: 0.25rem;
}}
.repo-commits {{
  color: var(--pink);
  font-size: 1.3rem;
  font-weight: 700;
  text-align: right;
  white-space: nowrap;
}}
.repo-commits-label {{
  color: var(--text-dim);
  font-size: 0.65rem;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  text-align: right;
}}

/* ── AI SPRINT ────────────────────────────────── */
#ai-sprint {{
  border-left: 3px solid var(--pink);
  padding-left: 1.25rem;
}}
#ai-sprint .sprint-header {{
  display: flex;
  align-items: center;
  gap: 0.75rem;
  margin-bottom: 1.25rem;
}}
.badge {{
  background: #1f0f14;
  border: 1px solid var(--pink-dim);
  color: var(--pink);
  font-size: 0.65rem;
  letter-spacing: 0.1em;
  padding: 2px 8px;
  border-radius: 3px;
}}
.sprint-stat {{
  font-size: 1.8rem;
  font-weight: 700;
  color: var(--pink);
}}
.sprint-stat-label {{
  color: var(--text-dim);
  font-size: 0.75rem;
  margin-left: 0.4rem;
}}
.sprint-cols {{
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 2rem;
  margin-top: 1.25rem;
}}
@media (max-width: 500px) {{
  .sprint-cols {{ grid-template-columns: 1fr; gap: 1rem; }}
}}
.sprint-col-title {{
  color: var(--text-dim);
  font-size: 0.7rem;
  letter-spacing: 0.1em;
  text-transform: uppercase;
  margin-bottom: 0.6rem;
}}
.sprint-item {{
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  padding: 0.3rem 0;
  border-bottom: 1px solid #1a1a1a;
  font-size: 0.82rem;
}}
.sprint-item:last-child {{ border-bottom: none; }}
.sprint-item-name {{ color: var(--text); }}
.sprint-item-count {{ color: var(--pink); font-weight: 700; }}

/* ── FOOTER ───────────────────────────────────── */
#footer {{
  padding-top: 2.5rem;
  color: var(--text-dim);
  font-size: 0.72rem;
  line-height: 1.8;
}}
.footer-line {{ display: block; }}
</style>
</head>
<body>

<!-- HERO -->
<section id="hero">
  <div class="hero-label">year in review</div>
  <div class="hero-title">BRUKSAMA&nbsp;<span>WRAPPED</span>&nbsp;{year}</div>
  <div class="hero-counter-row">
    <div class="hero-number" data-target="{commits}">{commits}</div>
    <div class="hero-unit">commits shipped this year</div>
  </div>
  <div class="tagline">&gt; {first_date} → {last_date} · {prs} pull requests · {streak} day streak</div>
</section>

<!-- HEATMAP -->
<section id="heatmap" class="section">
  <div class="section-label">contribution heatmap</div>
  <div class="heatmap-scroll">
    <div class="heatmap-grid">{heatmap}</div>
  </div>
</section>

<!-- STAT CARDS -->
<section id="stats-row" class="section">
  <div class="section-label">year at a glance</div>
  <div class="cards">{stat_cards}</div>
</section>

<!-- LANGUAGES -->
<section id="languages" class="section">
  <div class="section-label">languages</div>
  <div class="lang-list">{lang_bars}</div>
</section>

<!-- TOP REPOS -->
<section id="top-repos" class="section">
  <div class="section-label">top repositories</div>
  <div class="repo-list">{top_repos}</div>
</section>

<!-- AI SPRINT -->
<section id="ai-sprint" class="section">
  <div class="sprint-header">
    <span class="badge">[AI SESSION]</span>
    <span style="color:var(--text-dim);font-size:0.8rem;">nov–dec {year}</span>
  </div>
  <div>
    <span class="sprint-stat" data-target="{sessions}">{sessions}</span>
    <span class="sprint-stat-label">Claude sessions</span>
    &nbsp;&nbsp;
    <span class="sprint-stat" data-target="{user_msgs}">{user_msgs}</span>
    <span class="sprint-stat-label">messages sent</span>
    &nbsp;&nbsp;
    <span class="sprint-stat" data-target="{busiest_count}">{busiest_count}</span>
    <span class="sprint-stat-label">sessions on {busiest_day}</span>
  </div>
  <div class="sprint-cols">
    <div>
      <div class="sprint-col-title">top projects</div>
      {ai_sprint}
    </div>
    <div>
      <div class="sprint-col-title">top tools</div>
      {top_tools}
    </div>
  </div>
</section>

<!-- FOOTER -->
<footer id="footer">
  <span class="footer-line">bruksama-wrapped · {year} · built with Rust</span>
  <span class="footer-line">data: github.com/bruksama + ~/.claude/sessions</span>
  <span class="footer-line">{footer_note}</span>
</footer>

<script>
(function() {{
  function animateCounter(el) {{
    const target = parseInt(el.dataset.target, 10);
    if (isNaN(target) || target === 0) return;
    const duration = 1200;
    const start = performance.now();
    function step(now) {{
      const elapsed = now - start;
      const progress = Math.min(elapsed / duration, 1);
      const eased = 1 - Math.pow(1 - progress, 3);
      el.textContent = Math.round(eased * target).toLocaleString();
      if (progress < 1) requestAnimationFrame(step);
    }}
    requestAnimationFrame(step);
  }}

  const counters = document.querySelectorAll('[data-target]');
  if ('IntersectionObserver' in window) {{
    const obs = new IntersectionObserver(function(entries) {{
      entries.forEach(function(entry) {{
        if (entry.isIntersecting) {{
          animateCounter(entry.target);
          obs.unobserve(entry.target);
        }}
      }});
    }}, {{ threshold: 0.5 }});
    counters.forEach(function(el) {{ obs.observe(el); }});
  }} else {{
    counters.forEach(animateCounter);
  }}
}})();
</script>
</body>
</html>
"#,
        year = year,
        commits = github.total_commits,
        prs = github.total_prs,
        first_date = github.first_commit_date,
        last_date = github.last_commit_date,
        streak = github.longest_streak,
        heatmap = heatmap_html,
        stat_cards = stat_cards_html,
        lang_bars = lang_bars_html,
        top_repos = top_repos_html,
        ai_sprint = ai_sprint_html,
        top_tools = top_tools_html,
        sessions = sessions.total_sessions,
        user_msgs = sessions.total_user_messages,
        busiest_day = sessions.busiest_day.0,
        busiest_count = sessions.busiest_day.1,
        footer_note = footer_note,
    )
}

fn render_heatmap(weeks: &[[u8; 7]]) -> String {
    // CSS grid is column-major (week columns), rows = days of week (Sun=0..Sat=6)
    // Build column by column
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
        return r#"<div style="color:var(--text-dim);font-size:0.8rem;">no language data</div>"#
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

fn render_stat_cards(github: &GithubStats) -> String {
    let lang_count = github.language_breakdown.len();
    let repo_count = github.repos_touched.len();

    format!(
        r#"<div class="stat-card">
  <div class="card-value" data-target="{commits}">{commits}</div>
  <div class="card-label">commits</div>
</div>
<div class="stat-card">
  <div class="card-value" data-target="{repos}">{repos}</div>
  <div class="card-label">repos touched</div>
</div>
<div class="stat-card">
  <div class="card-value" data-target="{langs}">{langs}</div>
  <div class="card-label">languages</div>
</div>
<div class="stat-card">
  <div class="card-value" data-target="{streak}">{streak}</div>
  <div class="card-label">day streak</div>
</div>"#,
        commits = github.total_commits,
        repos = repo_count,
        langs = lang_count,
        streak = github.longest_streak,
    )
}

fn render_top_repos(repos: &[crate::github::RepoStat]) -> String {
    if repos.is_empty() {
        return r#"<div style="color:var(--text-dim);font-size:0.8rem;">no repository data</div>"#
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
        return r#"<div style="color:var(--text-dim);font-size:0.8rem;">no session data</div>"#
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
        return r#"<div style="color:var(--text-dim);font-size:0.8rem;">no tool data</div>"#
            .to_owned();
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
