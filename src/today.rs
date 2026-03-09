use crate::models::MessageRole;
use crate::parser;
use anyhow::Result;
use chrono::Local;

pub fn run() -> Result<()> {
    let today = Local::now().date_naive();

    let projects = parser::list_projects()?;
    if projects.is_empty() {
        eprintln!("No projects found.");
        return Ok(());
    }

    let mut found = false;

    for project in &projects {
        let sessions = parser::list_sessions(&project.dir_name)?;

        let today_sessions: Vec<_> = sessions
            .into_iter()
            .filter(|s| {
                s.timestamp
                    .map(|t| t.with_timezone(&Local).date_naive() == today)
                    .unwrap_or(false)
            })
            .collect();

        if today_sessions.is_empty() {
            continue;
        }

        found = true;
        println!("=== {} ===", project.original_path);

        for session in &today_sessions {
            let ts = session
                .timestamp
                .map(|t| {
                    let local = t.with_timezone(&Local);
                    format!("{}", local.format("%H:%M:%S"))
                })
                .unwrap_or_default();

            let branch_info = if session.git_branch.is_empty() {
                String::new()
            } else {
                format!(" ({})", session.git_branch)
            };

            println!("\n--- {}{} ---", ts, branch_info);

            let messages = parser::load_session(&project.dir_name, &session.session_id)?;
            for msg in &messages {
                match msg.role {
                    MessageRole::User => {
                        println!("\n[USER]");
                        println!("{}", msg.text);
                    }
                    MessageRole::Assistant => {
                        println!("\n[ASSISTANT]");
                        println!("{}", msg.text);
                    }
                    MessageRole::ToolUse => {
                        println!("  {}", msg.text);
                    }
                    MessageRole::ToolResult => {
                        // Skip tool results to keep output concise
                    }
                    MessageRole::System => {
                        // Skip system messages
                    }
                    MessageRole::Progress => {
                        // Skip progress messages
                    }
                }
            }
        }
        println!();
    }

    if !found {
        eprintln!("No sessions found for today.");
    }

    Ok(())
}
