use clap::{Parser, Subcommand};
use anyhow::Result;

mod commands;

#[derive(Parser)]
#[command(name = "gitcli")]
#[command(about = "Простой Git CLI на Rust", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Показать статус репозитория
    Status,
    /// Показать историю коммитов
    Log {
        /// Количество коммитов для показа
        #[arg(short, long, default_value_t = 10)]
        count: usize,
    },
    /// Добавить файлы в staging
    Add {
        /// Файлы для добавления (. для всех)
        files: Vec<String>,
    },
    /// Создать коммит
    Commit {
        /// Сообщение коммита
        #[arg(short, long)]
        message: String,
    },
    /// Управление ветками
    Branch {
        /// Имя новой ветки (если не указано - показать все)
        name: Option<String>,
        /// Удалить ветку
        #[arg(short, long)]
        delete: bool,
    },
    /// Показать изменения в файлах
    Diff {
        /// Показать staged изменения
        #[arg(long)]
        staged: bool,
    },
    /// Инициализировать новый репозиторий
    Init,
    /// Переключиться на другую ветку
    Checkout {
        /// Имя ветки
        branch: String,
    },
    /// Клонировать репозиторий
    Clone {
        /// URL репозитория
        url: String,
        /// Путь для клонирования (опционально)
        path: Option<String>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Status => commands::status::run()?,
        Commands::Log { count } => commands::log::run(count)?,
        Commands::Add { files } => commands::add::run(files)?,
        Commands::Commit { message } => commands::commit::run(message)?,
        Commands::Branch { name, delete } => commands::branch::run(name, delete)?,
        Commands::Diff { staged } => commands::diff::run(staged)?,
        Commands::Init => commands::init::run()?,
        Commands::Checkout { branch } => commands::checkout::run(branch)?,
        Commands::Clone { url, path } => commands::clone::run(url, path)?,
    }

    Ok(())
}
