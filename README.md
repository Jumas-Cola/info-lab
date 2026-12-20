# InfoLab

Электронный образовательный ресурс для обучения информатике: [info-lab-edu.ru](https://info-lab-edu.ru/).

## Архитектура

Проект работает как гибрид на **Oxidize for Laravel**:

- **Rust + Laravel for Rust + Inertia + Vue 3** (`rust/`) — публичная часть сайта.
- **PHP + Laravel 12 + Twill 3** (корень репозитория) — Twill-админка, медиатека/Glide (`/img/**`) и инфраструктура Oxidize.

Публичные маршруты обслуживаются Rust:

- `GET /` — главная;
- `GET /pages`, `GET /pages/{slug}` — страницы и вложенные разделы;
- `GET /search` — поиск по страницам (JSON);
- `GET /activity/*` — шесть интерактивных активностей;
- `POST /test-check` — проверка квиза;
- `POST /contact-us` — форма обратной связи (reCAPTCHA + SMTP);
- `POST /activity/ai-teacher/chat` — AI-чат через Yandex GPT.

PHP остаётся включённым для Twill-админки `/admin/**`, Glide-изображений `/img/**`, команд `php artisan oxidize:*` и общей инфраструктуры. `routes/web.php` публичных маршрутов не содержит.

## Возможности

- Статьи и лабораторные работы с древовидными разделами и облаком тегов.
- Интерактивные активности: системы счисления, машина Тьюринга, нормальные алгоритмы, игра «Жизнь», интерпретатор Python (Brython), логические схемы.
- AI-помощник по информатике.
- Управление контентом в Twill: страницы, меню, настройки главной, медиатека.
- Тёмная тема, поиск, баннер cookie и адаптивная навигация.

## Требования

- PHP 8.2+ с расширениями Laravel/Twill (включая GD для Glide);
- Composer 2;
- Rust 1.99+ и Cargo;
- Node.js 22+ и npm;
- Laravel CLI for Rust (`laravel --version` должен печатать `Laravel CLI`).

## Установка

```bash
git clone https://github.com/Jumas-Cola/info-lab.git
cd info-lab

cp .env.example .env
composer install
php artisan key:generate

touch database/database.sqlite
php artisan migrate --seed

npm install
cd rust
npm install
cp .env.example .env
cd ..
```

Настройте окружение:

- синхронизируйте `APP_KEY` между корневым `.env` и `rust/.env`;
- в `rust/.env` укажите `DATABASE_URL=sqlite:////абсолютный/путь/к/database/database.sqlite`;
- при необходимости заполните `MAIL_*`, `RECAPTCHA_*`, `YANDEX_GPT_OAUTH_TOKEN`, `YANDEX_GPT_FOLDER_ID` (значения не коммитятся);
- сгенерируйте manifest Oxidize:

```bash
php artisan oxidize:manifest
```

`rust/oxidize.json` и файлы `.env` игнорируются Git и создаются для каждого окружения отдельно.

## Локальная разработка

Запуск гибрида одной командой из корня проекта:

```bash
php artisan oxidize:dev
```

Будут запущены:

- **http://127.0.0.1:8000** — единый front-door (Rust + fallback на PHP);
- PHP на `127.0.0.1:8100`;
- Vite dev-сервер Rust на `localhost:5173`.

Открывайте именно `http://127.0.0.1:8000`: маршруты Rust и PHP доступны на одном URL.

Если в локальном PHP не установлен GD, штатный Glide недоступен; для разработки можно временно использовать локальный image service:

```bash
MEDIA_LIBRARY_IMAGE_SERVICE='A17\Twill\Services\MediaLibrary\Local' php artisan oxidize:dev
```

Полезные команды:

```bash
php artisan oxidize:doctor      # проверка связки PHP/Rust
php artisan route:list --except-vendor
php artisan oxidize:proxy nginx --help
```

## Тесты и проверки

```bash
php vendor/bin/phpunit                 # PHP-тесты
cd rust && cargo test                  # Rust-тесты (включая AI-чат с fake HTTP)
cd rust && npm run build               # production-ассеты Rust
cd rust && npm run check               # форматирование/линт фронтенда Rust
```

Для обновления PHP-ассетов превью блоков Twill (Codemirror + Brython):

```bash
npm run build
```

В корневом `vite.config.js` намеренно оставлены только `resources/js/codemirror.js` и два Brython-файла, необходимые превью `coderunner` в Twill-админке. `resources/views/site/blocks`, `resources/views/site/layouts/block`, `resources/views/twill` и `public/build` относятся к админке и не удаляются.

## Production-сборка

Rust-приложение собирается в release-бинарник:

```bash
cd rust
npm run build
cargo build --release
```

Артефакты:

- бинарник — `rust/target/release/rust`;
- фронтенд-ассеты — `rust/public/build/`;
- корневой view — `rust/resources/views/app.html`;
- рядом с бинарником при запуске нужны `public/`, `resources/views/`, `storage/`, `rust/.env` и сгенерированный для окружения `oxidize.json`.

Пример переменных production-окружения:

```ini
APP_ENV=production
APP_DEBUG=false
APP_URL=https://example.com
SERVER_HOST=127.0.0.1
SERVER_PORT=8000
```

Для production PHP и Rust запускаются отдельно за Nginx/Caddy/Traefik, маршрутизация генерируется командой:

```bash
php artisan oxidize:proxy nginx \
  --php-upstream=unix:/run/php/php8.4-fpm.sock \
  --rust-upstream=http://127.0.0.1:8000 \
  --output=deploy/nginx.conf
```

`php artisan oxidize:dev` (front-door режим) предназначен только для разработки.

## Структура проекта

```text
app/                      PHP: Twill-контроллеры, модели, репозитории, сервисы
config/                   PHP-конфигурация Laravel/Twill/Oxidize
database/                 SQLite-база и сидеры
resources/views/twill/    формы/настройки Twill-админки
resources/views/site/     Blade-превью блоков и layout для Twill-админки
resources/js/             минимальный Vite-вход (Codemirror + Brython) для превью блоков
public/build/             PHP-ассеты превью Twill
routes/                   PHP routes (публичных маршрутов нет) и console routes
rust/src/                 Laravel for Rust: app.rs, routes, http handlers/middleware, models, config
rust/resources/js/        Inertia + Vue 3 страницы и компоненты
rust/resources/views/     root view Inertia
rust/tests/               feature-тесты Rust
.thinkrail/context/       локальные task-spec и рабочие артефакты (вне Git)
```
