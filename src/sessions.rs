use anyhow::Result;
use glob::glob;
use serde_json::Value;
use std::collections::HashMap;

pub struct SessionStats {
    pub total_sessions: usize,
    pub date_range: (String, String),
    pub total_user_messages: usize,
    pub top_projects: Vec<(String, usize)>,
    pub top_tools: Vec<(String, usize)>,
    pub busiest_day: (String, usize),
    pub session_hours: [u32; 24], // sessions started per hour 0-23
}

pub fn parse_sessions(year: u16) -> Result<SessionStats> {
    let home = std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .unwrap_or_else(|_| "C:/Users/c".to_owned());

    let pattern = format!("{}/.claude/projects/**/*.jsonl", home);
    let files: Vec<_> = glob(&pattern)
        .map(|paths| paths.filter_map(|p| p.ok()).collect())
        .unwrap_or_default();

    let mut total_sessions = 0usize;
    let mut total_user_messages = 0usize;
    let mut project_counts: HashMap<String, usize> = HashMap::new();
    let mut tool_counts: HashMap<String, usize> = HashMap::new();
    let mut sessions_per_day: HashMap<String, usize> = HashMap::new();
    let mut session_hours = [0u32; 24];
    let mut first_date = String::new();
    let mut last_date = String::new();
    let year_prefix = format!("{}", year);

    for path in &files {
        let content = match std::fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => continue,
        };

        let mut session_date: Option<String> = None;
        let mut session_hour: Option<usize> = None;
        let mut session_user_msgs = 0usize;
        let mut session_cwd: Option<String> = None;
        let mut has_messages = false;

        for line in content.lines() {
            if line.is_empty() {
                continue;
            }
            let v: Value = match serde_json::from_str(line) {
                Ok(v) => v,
                Err(_) => continue,
            };

            // Extract date + hour from timestamp fields (first occurrence wins)
            if session_date.is_none()
                && let Some(ts) = v.get("timestamp").and_then(|t| t.as_str())
                    && ts.starts_with(&year_prefix) {
                        session_date = Some(ts[..10].to_owned());
                        session_hour = parse_hour_from_ts(ts);
                    }

            // Also check message-level timestamp
            if session_date.is_none()
                && let Some(ts) = v
                    .get("message")
                    .and_then(|m| m.get("timestamp"))
                    .and_then(|t| t.as_str())
                    && ts.starts_with(&year_prefix) {
                        session_date = Some(ts[..10].to_owned());
                        session_hour = parse_hour_from_ts(ts);
                    }

            let msg_type = v.get("type").and_then(|t| t.as_str()).unwrap_or("");

            match msg_type {
                "user" => {
                    has_messages = true;
                    session_user_msgs += 1;

                    if session_cwd.is_none()
                        && let Some(cwd) = extract_cwd_from_value(&v) {
                            session_cwd = Some(cwd);
                        }
                }
                "assistant" => {
                    has_messages = true;
                    if let Some(content_arr) = v
                        .get("message")
                        .and_then(|m| m.get("content"))
                        .and_then(|c| c.as_array())
                    {
                        for item in content_arr {
                            if item.get("type").and_then(|t| t.as_str()) == Some("tool_use")
                                && let Some(name) = item.get("name").and_then(|n| n.as_str()) {
                                    *tool_counts.entry(name.to_owned()).or_default() += 1;
                                }
                        }
                    }
                }
                _ => {}
            }

            if session_cwd.is_none()
                && let Some(cwd) = extract_cwd_from_value(&v) {
                    session_cwd = Some(cwd);
                }
        }

        if !has_messages {
            continue;
        }

        total_sessions += 1;
        total_user_messages += session_user_msgs;

        if let Some(h) = session_hour
            && h < 24 {
                session_hours[h] += 1;
            }

        let project_name = if let Some(cwd) = session_cwd {
            project_name_from_path(&cwd)
        } else {
            project_name_from_jsonl_path(path.to_str().unwrap_or(""))
        };

        *project_counts.entry(project_name).or_default() += 1;

        if let Some(date) = session_date {
            *sessions_per_day.entry(date.clone()).or_default() += 1;
            if first_date.is_empty() || date < first_date {
                first_date = date.clone();
            }
            if date > last_date {
                last_date = date;
            }
        }
    }

    let mut top_projects: Vec<(String, usize)> = project_counts.into_iter().collect();
    top_projects.sort_by_key(|a| std::cmp::Reverse(a.1));
    top_projects.truncate(5);

    let mut top_tools: Vec<(String, usize)> = tool_counts.into_iter().collect();
    top_tools.sort_by_key(|a| std::cmp::Reverse(a.1));
    top_tools.truncate(5);

    if first_date.is_empty() {
        first_date = format!("{}-01-01", year);
    }
    if last_date.is_empty() {
        last_date = format!("{}-12-31", year);
    }

    let busiest_day = sessions_per_day
        .iter()
        .max_by_key(|&(_, &v)| v)
        .map(|(d, &c)| (d.clone(), c))
        .unwrap_or_else(|| (format!("{}-01-01", year), 0));

    Ok(SessionStats {
        total_sessions,
        date_range: (first_date, last_date),
        total_user_messages,
        top_projects,
        top_tools,
        busiest_day,
        session_hours,
    })
}

/// Parse hour (0–23) from an ISO-8601 timestamp string like "2026-11-27T22:31:05Z".
fn parse_hour_from_ts(ts: &str) -> Option<usize> {
    // Format: YYYY-MM-DDTHH:... — hour is at index 11..13
    if ts.len() >= 13 {
        ts[11..13].parse().ok()
    } else {
        None
    }
}

fn extract_cwd_from_value(v: &Value) -> Option<String> {
    if let Some(cwd) = v.get("cwd").and_then(|c| c.as_str()) {
        return Some(cwd.to_owned());
    }
    if let Some(content) = v
        .get("attachment")
        .and_then(|a| a.get("content"))
        .and_then(|c| c.as_str())
        && let Ok(inner) = serde_json::from_str::<Value>(content)
            && let Some(cwd) = inner.get("cwd").and_then(|c| c.as_str()) {
                return Some(cwd.to_owned());
            }
    None
}

fn project_name_from_path(path: &str) -> String {
    let normalized = path.replace('\\', "/");
    normalized
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("unknown")
        .to_owned()
}

fn project_name_from_jsonl_path(path: &str) -> String {
    let normalized = path.replace('\\', "/");
    if let Some(dir) = normalized.rsplit('/').nth(1) {
        let parts: Vec<&str> = dir.split('-').collect();
        if let Some(pos) = parts.iter().position(|&s| s == "projects") {
            let project = parts[pos + 1..].join("-");
            if !project.is_empty() {
                return project;
            }
        }
        return parts.last().unwrap_or(&"unknown").to_string();
    }
    "unknown".to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_project_name_from_path() {
        assert_eq!(
            project_name_from_path("C:\\Users\\c\\orca\\projects\\auto-submit"),
            "auto-submit"
        );
        assert_eq!(
            project_name_from_path("/home/user/projects/my-app/"),
            "my-app"
        );
    }

    #[test]
    fn test_project_name_from_jsonl() {
        assert_eq!(
            project_name_from_jsonl_path(
                "/c/Users/c/.claude/projects/C--Users-c-orca-projects-auto-submit/abc.jsonl"
            ),
            "auto-submit"
        );
    }

    #[test]
    fn test_parse_hour_from_ts() {
        assert_eq!(parse_hour_from_ts("2026-11-27T22:31:05Z"), Some(22));
        assert_eq!(parse_hour_from_ts("2026-11-27T00:00:00Z"), Some(0));
        assert_eq!(parse_hour_from_ts("short"), None);
    }
}
