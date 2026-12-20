# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + Vue 3 + TypeScript + Bootstrap frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — SQL migrations.
- `resources/js/pages/` — Inertia Vue 3 page components.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + Vue 3 + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.

<!-- oxidize:start -->
## Oxidize for Laravel

This project runs two applications on one domain, database and Redis: a Laravel PHP app and a Laravel for Rust app, by default in `rust/` inside the PHP app. The Rust app serves only the routes defined in its router. Every other request belongs to PHP.

- The PHP app owns the shared schema, sessions and its own `jobs` and `failed_jobs` tables. Never run `laravel migrate`, `migrate:fresh` or `db:seed` in the Rust app against the shared database.
- Rust reads PHP sessions, logins, Sanctum tokens and CSRF tokens with the `oxidize-laravel` crate. It changes a PHP session only when `OXIDIZE_SESSION_WRITES=true`. The PHP cache and PHP rate limits are shared through `PhpCache` and `PhpThrottle`; Laravel for Rust's own cache and `Throttle` are separate from PHP's.
- PHP settings reach Rust through `rust/oxidize.json`, written by `php artisan oxidize:manifest`. Don't copy them into `OXIDIZE_*` variables. Secrets (`APP_KEY`, `APP_PREVIOUS_KEYS`, `REDIS_PASSWORD`) stay in the environment under the PHP names, and both apps need the same `APP_KEY`.
- Run both apps behind one URL with `php artisan oxidize:dev`. When something doesn't line up, run `php artisan oxidize:doctor` and apply the fix it prints.
- The Composer package `jakub-lipinski/oxidize-for-laravel` and the crate `oxidize-laravel` are released together and must share a minor version.
- Laravel for Rust APIs differ from Laravel PHP. In the Rust app, use its own `writing-laravel-rust-apps` skill to find the version-matched framework docs before writing code.
- Version-matched Oxidize docs are in the PHP app's `vendor/jakub-lipinski/oxidize-for-laravel/docs/`, and the crate's API in its source under `~/.cargo/registry/src/*/oxidize-laravel-*/`.
- Use the `oxidize-*` skills when moving routes, reading sessions or users, using the PHP cache or rate limits, sending queue messages between the apps, importing models, running or deploying both apps, and diagnosing problems.
<!-- oxidize:end -->
