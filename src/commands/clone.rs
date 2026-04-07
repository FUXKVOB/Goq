use anyhow::{Context, Result};
use colored::Colorize;
use git2::Repository;
use std::path::Path;

pub fn run(url: String, path: Option<String>) -> Result<()> {
    let target_path = path.unwrap_or_else(|| {
        url.split('/')
            .last()
            .unwrap_or("repo")
            .trim_end_matches(".git")
            .to_string()
    });

    println!("{} {}", "Клонирование из:".cyan(), url);
    println!("{} {}", "В директорию:".cyan(), target_path);
    println!();

    Repository::clone(&url, Path::new(&target_path))
        .context("Не удалось клонировать репозиторий")?;

    println!();
    println!("{}", "✓ Репозиторий успешно склонирован!".green().bold());

    Ok(())
}
