use anyhow::{Context, Result};
use colored::Colorize;
use git2::Repository;

pub fn run(count: usize) -> Result<()> {
    let repo = Repository::open(".")
        .context("Не удалось открыть репозиторий")?;

    let mut revwalk = repo.revwalk()?;
    revwalk.push_head()?;

    println!("{}", format!("Последние {} коммитов:", count).bold().cyan());
    println!();

    for (i, oid) in revwalk.enumerate() {
        if i >= count {
            break;
        }

        let oid = oid?;
        let commit = repo.find_commit(oid)?;
        
        let hash = format!("{:.7}", oid).yellow();
        let author = commit.author();
        let message = commit.message().unwrap_or("").trim();
        let time = commit.time();
        
        println!("{} {}", "commit".bold(), hash);
        println!("Author: {}", author.name().unwrap_or("Unknown"));
        println!("Date:   {}", format_time(time.seconds()));
        println!();
        println!("    {}", message);
        println!();
    }

    Ok(())
}

fn format_time(timestamp: i64) -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    
    let duration = std::time::Duration::from_secs(timestamp as u64);
    let datetime = UNIX_EPOCH + duration;
    
    match datetime.duration_since(SystemTime::now()) {
        Ok(_) => format!("{} seconds from now", timestamp),
        Err(e) => {
            let secs = e.duration().as_secs();
            if secs < 60 {
                format!("{} seconds ago", secs)
            } else if secs < 3600 {
                format!("{} minutes ago", secs / 60)
            } else if secs < 86400 {
                format!("{} hours ago", secs / 3600)
            } else {
                format!("{} days ago", secs / 86400)
            }
        }
    }
}
