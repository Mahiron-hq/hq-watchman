<div align="center">

<a href="setup/assets/icon-256.png"><img src="setup/assets/icon-256.png" width="96" alt="HQ Watchman icon"></a>

# HQ Watchman

---

<p align="center">
<b>Telegram bot that tells its owner about GitHub, Steam guide and Steam game events</b><br>
<b>Telegram-бот, который сообщает владельцу о событиях GitHub, руководств и игр Steam</b>
</p>

<p align="center">
<a href="https://github.com/Mahiron-hq/hq-watchman/releases/latest"><img src="https://img.shields.io/github/v/release/Mahiron-hq/hq-watchman?style=flat-square" alt="Release"></a>
<a href="https://github.com/Mahiron-hq/hq-watchman/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/Mahiron-hq/hq-watchman/ci.yml?branch=main&style=flat-square&label=CI" alt="CI"></a>
<a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-green?style=flat-square" alt="License"></a>
<a href="#install"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Docker-555?style=flat-square" alt="Platform"></a>
<a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/Rust-1.100-orange?style=flat-square" alt="Rust"></a>
</p>

<p align="center">
<a href="https://github.com/Mahiron-hq/hq-watchman/releases/latest"><img src="https://img.shields.io/badge/Download-latest-blue?style=for-the-badge" alt="Download"></a>
</p>

<p align="center">
<b><a href="#english">English</a></b> · <b><a href="#русский">Русский</a></b>
</p>

</div>

---

## English

HQ Watchman is a self-hosted Telegram bot for one person. It sends the owner private messages about activity in their GitHub repositories, comments under their Steam guides and updates of chosen Steam games. Nobody else can control it or learn anything about it. Changes: [CHANGELOG.md](CHANGELOG.md).

### Contents

- [Features](#features)
- [Install without a console](#install-without-a-console)
- [Install](#install)
- [Usage](#usage)
- [Privacy](#privacy)
- [Build from source](#build-from-source)

### Features

- **GitHub** through a read-only GitHub App on all repositories, including private and future ones: new issues, pull requests and discussions, comments (new, edited, deleted), reviews, line comments, commit comments, new repositories, failed CI runs on the default branch and tags (and a notice when CI is green again). Your own actions and bots are filtered out. Missed webhooks are redelivered from the GitHub delivery log.
- **Steam guides** of one profile: new and deleted comments with the full text, new and removed guides. A deletion is reported only after two complete reads.
- **Steam games**: public build changes, beta branches, DLC (soundtracks excluded), news and patch notes from the developer feed. A build and its patch note arrive as one thread.
- **Delivery**: queue in SQLite, nothing is lost on restart, no duplicates. Long texts come as a Markdown file, bursts as one digest. Quiet hours with silent messages, pause with automatic resume.
- **Safety**: authorization by numeric Telegram ID, HMAC check before parsing, strict limits on every input, external text escaped and stripped of control and bidi characters, TLS via rustls only, no `unsafe`, non-root read-only container without a shell.
- **Any combination of sources**: only GitHub, only games, games and guides, or all three. Only the credentials of the chosen sources are needed.
- **Settings in Telegram**: `/settings` with buttons for sources, event types, repositories, games (add by name, link or AppID), quiet hours, time zone and language. Per game: updates, beta branches, DLC, news, patch notes.
- **Groups and channels**: add the bot to a group or channel and choose which sources go there.
- **GitHub without a domain**: polling mode reads events from the GitHub App delivery log, no open port needed.
- **Russian or English** bot messages.
- **Self-monitoring**: one message when a source fails and one when it recovers.

### Install without a console

**HQ Watchman Setup** is a desktop app for Windows, macOS and Linux that installs the bot on your server (Docker or systemd) or on this Windows computer, step by step:

1. Choose where the bot runs and enter the server address and password (passwords are never saved).
2. Choose the sources: GitHub, Steam guides, Steam games.
3. Paste the Telegram bot token, press Open the bot and then Start in Telegram: the bot gets a one-time code and the app learns your ID.
4. For GitHub, press two buttons in the browser: the read-only GitHub App is created and installed automatically.
5. Add games by name, pick language, time zone and quiet hours.
6. Press **Install**: the app checks the signature of the release files, sets everything up and checks that the bot works.

<a href="docs/images/setup-wizard.webp"><img src="docs/images/setup-wizard.webp" width="400" alt="Setup wizard"></a> <a href="docs/images/setup-games.webp"><img src="docs/images/setup-games.webp" width="400" alt="Games in the setup app"></a>

Later the same app changes settings, shows logs, updates the bot with automatic rollback, backs up and restores the database and removes the bot. Download it from [Releases](https://github.com/Mahiron-hq/hq-watchman/releases); details in [docs/install.en.md](docs/install.en.md).

### Install

Manual installation on a Linux server with Docker: [docs/install.en.md](docs/install.en.md#3-manual-installation). In short:

1. Create a Telegram bot; for GitHub a private read-only GitHub App; for guides your SteamID64.
2. Load the image for your CPU from a release and check `SHA256SUMS.txt` and its minisign signature ([`minisign.pub`](minisign.pub)).
3. Copy [`deploy/compose.yaml`](deploy/compose.yaml) and [`deploy/config.example.toml`](deploy/config.example.toml), fill `.env` with the variables from [`deploy/.env.example`](deploy/.env.example).
4. `docker compose up -d`.

### Usage

| Command | What it does |
|---|---|
| `/settings` | Settings with buttons |
| `/help` | List of commands |
| `/status` | Version, uptime, state of every source, pause, queue size, quiet hours |
| `/sources` | Watched repositories, guides, games with branches and DLC |
| `/pause [2h]` | Pause notifications, forever or for a time (`30m`, `2h`, `1d`, `1w`) |
| `/resume` | Resume; collected events arrive, as a digest if there are many |
| `/check_now [github\|guides\|games]` | Check now, at most once a minute per source; the result arrives as a message |
| `/reload` | Re-read the config file without a restart |
| `/strangers` | Who else tried to write to the bot in the last 7 days |

Repositories and guides are picked up automatically. Games, event types and delivery are changed in `/settings`.

### Privacy

HQ Watchman runs on your own server, and its data stays there: the settings, the event queue and what it has already seen are kept in its SQLite database. The bot talks only to Telegram, GitHub and Steam and sends no telemetry. The setup app connects only to your server and to GitHub, Telegram and Steam for the steps above, and does not save passwords. Report vulnerabilities privately, see [SECURITY.md](SECURITY.md).

### Build from source

Requires Rust 1.100 (pinned in `rust-toolchain.toml`).

```sh
cargo build --release --locked
cargo test --locked
docker build -t hq-watchman:0.2.0 .
cd setup && cargo build --release --locked
```

Queries are checked at compile time against the `.sqlx` data in the repository, so no database is needed to build. On Linux the setup app needs the fontconfig, xkbcommon and Wayland/X11 development packages. Design notes: [docs/design.md](docs/design.md).

---

## Русский

HQ Watchman – Telegram-бот для одного человека, который работает на своём сервере. Он пишет владельцу в личные сообщения о событиях в его репозиториях GitHub, о комментариях под его руководствами Steam и об обновлениях выбранных игр Steam. Никто другой не может им управлять или что-то о нём узнать. История изменений: [CHANGELOG.md](CHANGELOG.md).

### Содержание

- [Возможности](#возможности)
- [Установка без консоли](#установка-без-консоли)
- [Установка](#установка)
- [Использование](#использование)
- [Конфиденциальность](#конфиденциальность)
- [Сборка из исходников](#сборка-из-исходников)

### Возможности

- **GitHub** через GitHub App только на чтение на всех репозиториях, включая приватные и будущие: новые Issue, Pull Request и обсуждения, комментарии (новые, изменённые, удалённые), ревью, комментарии к коду, комментарии к коммитам, новые репозитории, падения CI на основной ветке и в тегах (и сообщение, когда CI снова зелёный). Ваши собственные действия и боты отфильтрованы. Пропущенные вебхуки запрашиваются повторно из журнала доставок GitHub.
- **Руководства Steam** одного профиля: новые и удалённые комментарии с полным текстом, новые и пропавшие руководства. Об удалении бот сообщает только после двух полных чтений.
- **Игры Steam**: смена билда ветки public, бета-ветки, DLC (без саундтреков), новости и патчноуты из канала разработчика. Билд и его патчноут приходят одной веткой сообщений.
- **Доставка**: очередь в SQLite, при перезапуске ничего не теряется и не дублируется. Длинные тексты приходят файлом Markdown, всплески событий одним дайджестом. Тихие часы с беззвучными сообщениями, пауза с автоматическим снятием.
- **Безопасность**: авторизация по числовому ID Telegram, проверка HMAC до разбора, строгие лимиты на всех входах, внешний текст экранируется и очищается от управляющих символов и символов направления текста, TLS только через rustls, без `unsafe`, контейнер без root, без оболочки и с файловой системой только для чтения.
- **Любое сочетание источников**: только GitHub, только игры, игры и руководства или все три. Нужны ключи только выбранных источников.
- **Настройки в Telegram**: `/settings` с кнопками для источников, типов событий, репозиториев, игр (добавление по названию, ссылке или AppID), тихих часов, часового пояса и языка. Для каждой игры: обновления, бета-ветки, DLC, новости, патчноуты.
- **Группы и каналы**: добавьте бота в группу или канал и выберите, какие источники туда слать.
- **GitHub без домена**: режим опроса читает события из журнала доставок GitHub App, открытый порт не нужен.
- **Русский или английский** язык сообщений бота.
- **Самоконтроль**: одно сообщение при сбое источника и одно при восстановлении.

### Установка без консоли

**HQ Watchman Setup** это программа для Windows, macOS и Linux, которая шаг за шагом устанавливает бота на ваш сервер (Docker или systemd) или на этот компьютер с Windows:

1. Выберите, где работает бот, и введите адрес сервера и пароль (пароли не сохраняются).
2. Выберите источники: GitHub, руководства Steam, игры Steam.
3. Вставьте токен Telegram-бота, нажмите «Открыть бота», а затем Start в Telegram: бот получит одноразовый код, и программа узнает ваш ID.
4. Для GitHub нажмите две кнопки в браузере: GitHub App только на чтение создаётся и устанавливается само.
5. Добавьте игры по названию, выберите язык, часовой пояс и тихие часы.
6. Нажмите **Установить**: программа проверит подпись файлов релиза, всё настроит и проверит работу бота.

<a href="docs/images/setup-wizard.webp"><img src="docs/images/setup-wizard.webp" width="400" alt="Мастер установки"></a> <a href="docs/images/setup-timezone.webp"><img src="docs/images/setup-timezone.webp" width="400" alt="Настройки в программе установки"></a>

Потом та же программа меняет настройки, показывает журнал, обновляет бота с автоматическим откатом, делает и восстанавливает резервную копию базы и удаляет бота. Скачать: [Releases](https://github.com/Mahiron-hq/hq-watchman/releases); подробности в [docs/install.ru.md](docs/install.ru.md).

### Установка

Установка вручную на сервер Linux с Docker: [docs/install.ru.md](docs/install.ru.md#3-установка-вручную). Коротко:

1. Создайте Telegram-бота; для GitHub приватное GitHub App только на чтение; для руководств ваш SteamID64.
2. Загрузите образ для своего процессора из релиза и проверьте `SHA256SUMS.txt` и его подпись minisign ([`minisign.pub`](minisign.pub)).
3. Скопируйте [`deploy/compose.yaml`](deploy/compose.yaml) и [`deploy/config.example.toml`](deploy/config.example.toml), заполните `.env` переменными из [`deploy/.env.example`](deploy/.env.example).
4. `docker compose up -d`.

### Использование

| Команда | Что делает |
|---|---|
| `/settings` | Настройки с кнопками |
| `/help` | Список команд |
| `/status` | Версия, время работы, состояние каждого источника, пауза, очередь, тихие часы |
| `/sources` | Отслеживаемые репозитории, руководства, игры с ветками и DLC |
| `/pause [2h]` | Пауза уведомлений, без срока или на время (`30m`, `2h`, `1d`, `1w`) |
| `/resume` | Снять паузу; накопленное придёт, дайджестом, если событий много |
| `/check_now [github\|guides\|games]` | Проверить сейчас, не чаще раза в минуту на источник; итог приходит сообщением |
| `/reload` | Перечитать конфиг без перезапуска |
| `/strangers` | Кто ещё пытался писать боту за 7 дней |

Репозитории и руководства подключаются сами. Игры, типы событий и доставка меняются в `/settings`.

### Конфиденциальность

HQ Watchman работает на вашем собственном сервере, и его данные остаются там: настройки, очередь событий и то, что он уже видел, хранятся в его базе SQLite. Бот обращается только к Telegram, GitHub и Steam и не отправляет телеметрию. Программа установки подключается только к вашему серверу, а также к GitHub, Telegram и Steam для шагов выше, и не сохраняет пароли. Об уязвимостях сообщайте закрыто, см. [SECURITY.md](SECURITY.md).

### Сборка из исходников

Нужен Rust 1.100 (закреплён в `rust-toolchain.toml`).

```sh
cargo build --release --locked
cargo test --locked
docker build -t hq-watchman:0.2.0 .
cd setup && cargo build --release --locked
```

Запросы к базе проверяются при компиляции по данным `.sqlx` из репозитория, поэтому база для сборки не нужна. На Linux программе установки нужны пакеты разработки fontconfig, xkbcommon и Wayland/X11. Заметки об устройстве: [docs/design.md](docs/design.md).

---

## License / Лицензия

- Code / Код: [GPL-3.0-or-later](LICENSE)

---

<div align="center">
<sub>Copyright © 2026 Lev Burmistrov (Mahiron-hq)</sub>
<br>
<sub>Mahiron.HQ@protonmail.com | <a href="https://t.me/mahiron_hq">t.me/mahiron_hq</a></sub>
</div>
