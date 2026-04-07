use anyhow::{Context, Result};
use colored::Colorize;
use git2::Repository;
use std::path::Path;

pub fn run(files: Vec<String>) -> Result<()> {
    let repo = Repository::open(".")
        .context("Не удалось открыть репозиторий")?;

    let mut index = repo.index()?;

    if files.is_empty() {
        println!("{}", "Укажите файлы для добавления или используйте '.' для всех".yellow());
        return Ok(());
    }

    for file in &files {
        if file == "." {
            index.add_all(["*"].iter(), git2::IndexAddOption::DEFAULT, None)?;
            println!("{}", "✓ Добавлены все файлы".green());
        } else {
            let path = Path::new(file);
            index.add_path(path)
                .with_context(|| format!("Не удалось добавить файл: {}", file))?;
            println!("{} {}", "✓ Добавлен:".green(), file);
        }
    }

    index.write()?;
    Ok(())
}
