use anyhow::{Context, Result};
use colored::Colorize;
use git2::{Repository, DiffOptions};

pub fn run(staged: bool) -> Result<()> {
    let repo = Repository::open(".")
        .context("Не удалось открыть репозиторий")?;

    let mut opts = DiffOptions::new();
    
    let diff = if staged {
        let head = repo.head()?.peel_to_tree()?;
        let mut index = repo.index()?;
        let index_tree = repo.find_tree(index.write_tree()?)?;
        repo.diff_tree_to_tree(Some(&head), Some(&index_tree), Some(&mut opts))?
    } else {
        repo.diff_index_to_workdir(None, Some(&mut opts))?
    };

    let stats = diff.stats()?;
    
    if stats.files_changed() == 0 {
        println!("{}", "Нет изменений".green());
        return Ok(());
    }

    println!("{}", if staged { "Staged изменения:" } else { "Изменения:" }.bold().cyan());
    println!();

    diff.print(git2::DiffFormat::Patch, |_delta, _hunk, line| {
        let content = std::str::from_utf8(line.content()).unwrap_or("");
        match line.origin() {
            '+' => print!("{}", format!("+{}", content).green()),
            '-' => print!("{}", format!("-{}", content).red()),
            '>' | '<' => print!("{}", content.cyan()),
            _ => print!("{}", content),
        }
        true
    })?;

    println!();
    println!("{}", format!(
        "{} файлов изменено, {} добавлено(+), {} удалено(-)",
        stats.files_changed(),
        stats.insertions(),
        stats.deletions()
    ).bold());

    Ok(())
}
