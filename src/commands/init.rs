use anyhow::Result;
use colored::Colorize;
use git2::Repository;
use std::env;

pub fn run() -> Result<()> {
    let current_dir = env::current_dir()?;
    
    Repository::init(&current_dir)?;
    
    println!("{}", "✓ Инициализирован пустой Git репозиторий".green().bold());
    println!("{} {}", "Путь:".cyan(), current_dir.display());
    
    Ok(())
}
