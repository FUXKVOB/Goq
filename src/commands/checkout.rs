use anyhow::{Context, Result};
use colored::Colorize;
use git2::Repository;

pub fn run(branch_name: String) -> Result<()> {
    let repo = Repository::open(".")
        .context("Не удалось открыть репозиторий")?;

    let branch = repo.find_branch(&branch_name, git2::BranchType::Local)
        .with_context(|| format!("Ветка '{}' не найдена", branch_name))?;

    let reference = branch.get();
    let commit = reference.peel_to_commit()?;
    
    repo.checkout_tree(commit.as_object(), None)?;
    repo.set_head(reference.name().context("Неверное имя ветки")?)?;

    println!("{} {}", "✓ Переключено на ветку:".green(), branch_name.cyan().bold());

    Ok(())
}
