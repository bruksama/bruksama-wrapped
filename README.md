# bruksama-wrapped

Coding Wrapped 2026 — personal year-in-review CLI. Reads GitHub contributions and Claude Code session logs, generates a self-contained `wrapped.html` styled as a terminal-aesthetic recap (pastel pink / black / matcha, monospace, no gradients).

## Usage

    cargo run -- [--year 2026] [--output wrapped.html] [--github-token <token>] [--dry-run]

- `--year` (default 2026): the year to summarize
- `--output` (default `wrapped.html`): output HTML path
- `--github-token`: GitHub PAT; falls back to `GH_TOKEN` env, then gh CLI hosts.yml
- `--dry-run`: print collected stats to stdout, no HTML

## Data sources

- GitHub GraphQL contributionsCollection + REST API: commits, PRs, repos, languages, contribution heatmap
- `~/.claude/projects/**/*.jsonl`: Claude AI session logs (sessions, user messages, top projects, top tools)

## Output

Opens `wrapped.html` in your browser. The file is fully self-contained (inline CSS/JS, only external reference is the Google Fonts CDN for JetBrains Mono, with monospace fallback).

## Build

    cargo build --release
    ./target/release/bruksama-wrapped.exe

## Notes

- Commit counts come from the GitHub contributions API and may not include local-only work.
- Token resolution order: `--github-token` flag → `GH_TOKEN` env → `GITHUB_TOKEN` env → gh CLI hosts.yml → `gh auth token`. No credentials are written to the output file.
