use anyhow::{Context, Result};
use colored::Colorize;
use git2::Repository;

pub fn run(name: Option<String>, delete: bool) -> Result<()> {
    let repo = Repository::open(".")
        .context("Не удалось открыть репозиторий")?;

    if delete {
        if let Some(branch_name) = name {
            let mut branch = repo.find_branch(&branch_name, git2::BranchType::Local)?;
            branch.delete()?;
            println!("{} {}", "✓ Ветка удалена:".green(), branch_name.red());
        } else {
            println!("{}", "Укажите имя ветки для удаления".yellow());
        }
        return Ok(());
    }

    if let Some(branch_name) = name {
        let head = repo.head()?;
        let commit = head.peel_to_commit()?;
        repo.branch(&branch_name, &commit, false)?;
        println!("{} {}", "✓ Создана новая ветка:".green(), branch_name.cyan());
    } else {
        println!("{}", "Список веток:".bold().cyan());
        
        let branches = repo.branches(Some(git2::BranchType::Local))?;
        let current_branch = repo.head()?.shorthand().unwrap_or("").to_string();

        for branch in branches {
            let (branch, _) = branch?;
            let name = branch.name()?.unwrap_or("???");
            
            if name == current_branch {
                println!("  {} {}", "*".green().bold(), name.green().bold());
            } else {
                println!("    {}", name);
            }
        }
    }

    Ok(())
}
