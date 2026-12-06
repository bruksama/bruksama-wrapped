mod github;
mod sessions;
mod render;

use anyhow::Result;
use clap::Parser;
use std::fs;

#[derive(Parser, Debug)]
#[command(name = "bruksama-wrapped", about = "Coding Wrapped 2026 — personal year-in-review")]
struct Args {
    /// Year to generate wrapped for
    #[arg(long, default_value = "2026")]
    year: u16,

    /// Output HTML file path
    #[arg(long, default_value = "wrapped.html")]
    output: String,

    /// GitHub personal access token (overrides GH_TOKEN env and gh CLI auth)
    #[arg(long)]
    github_token: Option<String>,

    /// Print stats to stdout without generating HTML
    #[arg(long)]
    dry_run: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    eprintln!("bruksama-wrapped {} — collecting data...", args.year);

    // Fetch GitHub stats
    let token = github::resolve_token(args.github_token.as_deref())?;
    eprintln!("  [github] token resolved, fetching contributions...");
    let github_stats = github::fetch_stats(&token, args.year)?;
    eprintln!(
        "  [github] {} commits, {} repos",
        github_stats.total_commits,
        github_stats.repos_touched.len()
    );

    // Parse Claude sessions
    eprintln!("  [sessions] scanning ~/.claude/projects/**/*.jsonl ...");
    let session_stats = sessions::parse_sessions(args.year)?;
    eprintln!(
        "  [sessions] {} sessions found",
        session_stats.total_sessions
    );

    if args.dry_run {
        println!("=== GitHub Stats ===");
        println!("Total commits: {}", github_stats.total_commits);
        println!("Total PRs:     {}", github_stats.total_prs);
        println!("Longest streak:{} days", github_stats.longest_streak);
        println!("Most active:   {}", github_stats.most_active_day);
        println!();
        println!("=== Session Stats ===");
        println!("Total sessions:  {}", session_stats.total_sessions);
        println!("User messages:   {}", session_stats.total_user_messages);
        println!("Date range:      {} → {}", session_stats.date_range.0, session_stats.date_range.1);
        return Ok(());
    }

    eprintln!("  [render] generating HTML...");
    let html = render::render_html(&github_stats, &session_stats, args.year);

    fs::write(&args.output, &html)?;
    let size = html.len();
    eprintln!(
        "  [done] wrote {} ({} KB) — open in your browser",
        args.output,
        size / 1024
    );

    Ok(())
}
