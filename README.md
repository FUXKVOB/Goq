# GitCLI - Простой Git CLI на Rust

Минимальная реализация Git CLI на Rust с использованием библиотеки git2.

## Возможности

### Основные команды
- `gitcli init` - инициализировать новый Git репозиторий
- `gitcli status` - показать статус репозитория (измененные, новые, удаленные файлы)
- `gitcli add <файлы>` - добавить файлы в staging (используй `.` для всех файлов)
- `gitcli commit -m "сообщение"` - создать коммит с сообщением
- `gitcli log` - показать историю коммитов (по умолчанию 10)
- `gitcli log --count N` - показать N последних коммитов

### Работа с ветками
- `gitcli branch` - показать список всех веток (текущая помечена *)
- `gitcli branch <имя>` - создать новую ветку
- `gitcli branch <имя> --delete` - удалить ветку

### Просмотр изменений
- `gitcli diff` - показать изменения в рабочей директории
- `gitcli diff --staged` - показать staged изменения

## Установка

```bash
cargo build --release
```

Исполняемый файл будет в `target/release/gitcli.exe`

## Примеры использования

```bash
# Инициализировать репозиторий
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

# Показать изменения
./target/release/gitcli.exe diff
```

## Технологии

- **git2** - биндинги к libgit2 для работы с Git
- **clap** - парсинг аргументов командной строки
- **colored** - цветной вывод в терминал
- **anyhow** - удобная обработка ошибок

## Что можно добавить дальше

- `checkout` - переключение между ветками
- `merge` - слияние веток
- `push/pull` - работа с удаленными репозиториями
- `clone` - клонирование репозиториев
- `reset` - отмена изменений
- `stash` - временное сохранение изменений
