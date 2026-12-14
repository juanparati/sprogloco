# SprogLoco

SprogLoco helps you write and learn Danish: you write in Danish, put the words you don't know in
`{braces}` in a helper language, and the app translates and corrects the whole text, then explains
every mistake. `SPEC.md` is the product spec; it is the authority on what the app should do.

It is a Laravel for Rust application with an Inertia + Vue 3 + TypeScript + Tailwind frontend,
ported from a Laravel (PHP) application of the same name.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `src/ai/` — The AI layer: the `Corrector` trait and its aisdk and fake implementations, the
  prompt, the `Translation` value object that renders the corrected text, text-to-speech, and the
  rolling-hour quotas.
- `src/support.rs` — Shared value objects (select options, toasts, the password policy).
- `database/migrations/` — Migrations.
- `resources/js/pages/` — Inertia Vue page components.
- `resources/js/routes/` — Hand-written URL helpers the pages import (Laravel for Rust has no Wayfinder).
- `resources/js/components/ui/` — shadcn-vue primitives, copied as-is; don't reformat or lint them.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).
- `Dockerfile`, `docker-compose.yml`, `.env.docker`, `docker/entrypoint.sh` — the published container image, its defaults, and what it does on boot.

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
- `inertia-frontend` — Building Inertia v3 pages, forms, shared props, and Vite Plus assets. The skill is
  written for React; this application uses Vue 3 with `@inertiajs/vue3`, so follow its server-side guidance
  and the Vue adapter for the client.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.

## This application

- **Closed app.** No self sign-up and no email: the first admin comes from `laravel app:create-admin`,
  and admins manage every other account. There is no registration, password reset, email verification
  or two-factor authentication, and nothing in the app sends mail.
- **SQLite** holds everything, including sessions and the cache (the cache backs the AI quotas, so it
  must persist). There is no queue worker and no scheduler.
- **Admin-only pages** sit behind the `ensure_admin` middleware; record-level rules live in policies.
- **AI is never called in tests.** Translation goes through the `Corrector` trait in `src/ai/`, so
  tests pass a `FakeCorrector` (or swap one in with `app.swap_as(..)`) instead of reaching aisdk,
  which bypasses `client::fake()`. Text-to-speech calls its providers over `laravel::http::client`,
  so `client::fake()` covers it.
- **aisdk stays behind `src/ai/`.** It is pinned to an exact version and ships breaking changes
  weekly, so no `aisdk::` import belongs outside that module.
- **Private texts must not be stored or logged.** Never log a text's content, and keep request bodies
  out of `tracing` spans.
