use anyhow::{Context, Result};
use colored::Colorize;
use git2::{Repository, Signature};

pub fn run(message: String) -> Result<()> {
    let repo = Repository::open(".")
        .context("Не удалось открыть репозиторий")?;

    let mut index = repo.index()?;
    let tree_id = index.write_tree()?;
    let tree = repo.find_tree(tree_id)?;

    let signature = Signature::now("GitCLI User", "user@gitcli.local")?;

    let parent_commit = match repo.head() {
        Ok(head) => {
            let oid = head.target().context("HEAD не указывает на коммит")?;
            Some(repo.find_commit(oid)?)
        }
        Err(_) => None,
    };

    let parents = match &parent_commit {
        Some(commit) => vec![commit],
        None => vec![],
    };

    let oid = repo.commit(
        Some("HEAD"),
        &signature,
        &signature,
        &message,
        &tree,
        &parents,
    )?;

    println!("{}", "✓ Коммит создан успешно!".green().bold());
    println!("{} {}", "Хеш:".cyan(), format!("{:.7}", oid).yellow());
    println!("{} {}", "Сообщение:".cyan(), message);

    Ok(())
}
