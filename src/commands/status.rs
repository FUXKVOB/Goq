use anyhow::{Context, Result};
use colored::Colorize;
use git2::{Repository, Status};

pub fn run() -> Result<()> {
    let repo = Repository::open(".")
        .context("Не удалось открыть репозиторий. Убедитесь, что вы в git-репозитории")?;

    println!("{}", "Статус репозитория:".bold().cyan());
    
    let statuses = repo.statuses(None)?;
    
    if statuses.is_empty() {
        println!("{}", "  Нет изменений".green());
        return Ok(());
    }

    for entry in statuses.iter() {
        let status = entry.status();
        let path = entry.path().unwrap_or("???");
        
        let status_str = match status {
            s if s.contains(Status::WT_NEW) => format!("  {} {}", "??".red(), path),
            s if s.contains(Status::WT_MODIFIED) => format!("  {} {}", " M".yellow(), path),
            s if s.contains(Status::WT_DELETED) => format!("  {} {}", " D".red(), path),
            s if s.contains(Status::INDEX_NEW) => format!("  {} {}", "A ".green(), path),
            s if s.contains(Status::INDEX_MODIFIED) => format!("  {} {}", "M ".green(), path),
            s if s.contains(Status::INDEX_DELETED) => format!("  {} {}", "D ".green(), path),
            _ => format!("  {} {}", "  ", path),
        };
        
        println!("{}", status_str);
    }

    Ok(())
}
