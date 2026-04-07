# GitCLI - Простой Git CLI на Rust

[![CI](https://github.com/FUXKVOB/Goq/workflows/CI/badge.svg)](https://github.com/FUXKVOB/Goq/actions)
[![Release](https://github.com/FUXKVOB/Goq/workflows/Release/badge.svg)](https://github.com/FUXKVOB/Goq/actions)

Минимальная реализация Git CLI на Rust с использованием библиотеки git2.

## Возможности

### Основные команды
- `gitcli init` - инициализировать новый Git репозиторий
- `gitcli clone <url> [путь]` - клонировать репозиторий
- `gitcli status` - показать статус репозитория (измененные, новые, удаленные файлы)
- `gitcli add <файлы>` - добавить файлы в staging (используй `.` для всех файлов)
- `gitcli commit -m "сообщение"` - создать коммит с сообщением
- `gitcli log` - показать историю коммитов (по умолчанию 10)
- `gitcli log --count N` - показать N последних коммитов

### Работа с ветками
- `gitcli branch` - показать список всех веток (текущая помечена *)
- `gitcli branch <имя>` - создать новую ветку
- `gitcli branch <имя> --delete` - удалить ветку
- `gitcli checkout <имя>` - переключиться на другую ветку

### Просмотр изменений
- `gitcli diff` - показать изменения в рабочей директории
- `gitcli diff --staged` - показать staged изменения

## Установка

### Из релизов (рекомендуется)

Скачай готовый бинарник для своей платформы из [Releases](https://github.com/FUXKVOB/Goq/releases):

**Windows:**
```bash
# Скачай gitcli-windows-x64.exe
# Переименуй в gitcli.exe и добавь в PATH
```

**macOS:**
```bash
# Intel
curl -L https://github.com/FUXKVOB/Goq/releases/latest/download/gitcli-macos-x64 -o gitcli
chmod +x gitcli
sudo mv gitcli /usr/local/bin/

# Apple Silicon
curl -L https://github.com/FUXKVOB/Goq/releases/latest/download/gitcli-macos-arm64 -o gitcli
chmod +x gitcli
sudo mv gitcli /usr/local/bin/
```

**Linux:**
```bash
curl -L https://github.com/FUXKVOB/Goq/releases/latest/download/gitcli-linux-x64 -o gitcli
chmod +x gitcli
sudo mv gitcli /usr/local/bin/
```

### Из исходников

```bash
git clone https://github.com/FUXKVOB/Goq.git
cd Goq
cargo build --release
```

Исполняемый файл будет в `target/release/gitcli.exe` (Windows) или `target/release/gitcli` (Unix)

## Примеры использования

```bash
# Клонировать репозиторий
./target/release/gitcli.exe clone https://github.com/user/repo.git

# Инициализировать новый репозиторий
./target/release/gitcli.exe init

# Добавить все файлы
./target/release/gitcli.exe add .

# Создать коммит
./target/release/gitcli.exe commit -m "Initial commit"

# Показать статус
./target/release/gitcli.exe status

# Показать последние 5 коммитов
./target/release/gitcli.exe log --count 5

# Создать новую ветку
./target/release/gitcli.exe branch feature-x

# Переключиться на ветку
./target/release/gitcli.exe checkout feature-x

# Показать изменения
./target/release/gitcli.exe diff

# Показать staged изменения
./target/release/gitcli.exe diff --staged
```

## Технологии

- **git2** - биндинги к libgit2 для работы с Git
- **clap** - парсинг аргументов командной строки
- **colored** - цветной вывод в терминал
- **anyhow** - удобная обработка ошибок

## Что можно добавить дальше

- `merge` - слияние веток
- `push/pull` - работа с удаленными репозиториями
- `reset` - отмена изменений
- `stash` - временное сохранение изменений
- `tag` - работа с тегами
- `remote` - управление удаленными репозиториями
- `rebase` - перебазирование веток
- Цветной diff с подсветкой синтаксиса
- Интерактивный режим для add/commit


## Разработка

### Запуск тестов
```bash
cargo test
```

### Проверка кода
```bash
# Форматирование
cargo fmt

# Линтинг
cargo clippy

# Аудит безопасности
cargo audit
```

### Создание релиза

1. Создай и запуш тег:
```bash
git tag v0.1.0
git push origin v0.1.0
```

2. GitHub Actions автоматически:
   - Соберет бинарники для Windows, macOS (Intel + ARM), Linux (x64 + ARM64)
   - Создаст релиз с артефактами
   - Добавит инструкции по установке

### CI/CD

Проект использует GitHub Actions для:
- **CI** - тестирование и линтинг на каждый push/PR
- **Release** - автоматическая сборка и публикация релизов при создании тега

## Лицензия

MIT
