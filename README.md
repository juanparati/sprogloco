# SprogLoco 🇩🇰 🤙

SprogLoco helps you write and learn Danish. You write in Danish, put the words you don't know in
`{braces}` in a helper language, and SprogLoco translates and corrects the whole text, then explains
every mistake. Over time it shows which mistakes you make most and which words you keep looking up.


## Deploy with Docker

Images are published to the GitHub Container Registry for `linux/amd64` and `linux/arm64`, so the
same tag runs on an x86 server and on an ARM one (a Raspberry Pi, an Ampere VPS, an Apple silicon
Mac):

```
ghcr.io/juanparati/sprogloco:latest
```

`latest` follows releases. Pin a version in production: `:0.1.0`, `:0.1` or `:0`.

> [!NOTE]
> `latest` exists once the first release is published. If the registry has no `latest` yet, publish
> a GitHub release with a `vX.Y.Z` tag — `gh release create v0.1.0 --generate-notes` — and the
> workflow publishes it. A prerelease tag (`v0.2.0-rc.1`) is published under that exact tag only and
> leaves `latest` alone. Packages are created private: make the package public on its GitHub page if
> you want to pull it without logging in.

### Run it

Take the `docker-compose.yml` from this repository and start it:

```shell
docker compose up -d
docker compose logs -f app
```

SprogLoco listens on port 8000. On first boot it creates its database, runs its migrations,
generates an encryption key, and tells you that it has no accounts yet.

### Create the first administrator

Nothing can log in until you create an administrator. The command asks for a name, an email address
and a password, so it needs a terminal:

```shell
docker compose exec -u app app sprogloco app:create-admin
```

Then open the app, sign in, and create the rest of the accounts from **Users** in the sidebar.

> [!IMPORTANT]
> `-u app` is not optional. The container runs the application as the `app` user, and a command run
> as `root` leaves root-owned SQLite side files behind that the application can no longer write.

### Give it an AI provider

Translation needs an API key. Sign in as the administrator, open **AI settings**, and enter a key on
the **API keys** tab for Anthropic, OpenAI, OpenRouter or Gemini (and ElevenLabs if you want
text-to-speech). The keys are stored encrypted in the database, so they stay in your volume and
never go into the compose file.

### Configuration

Everything is configured with environment variables, which override the defaults baked into the
image (see `.env.docker` for the full list). The ones you are likely to set:

| Variable                  | Default                 | What it does                                               |
| ------------------------- | ----------------------- | ---------------------------------------------------------- |
| `APP_URL`                 | `http://localhost:8000` | The public URL. Set it to your own domain.                 |
| `APP_KEY`                 | generated on first boot | Encrypts sessions and the saved API keys. See below.       |
| `SERVER_PORT`             | `8000`                  | The port inside the container.                             |
| `SERVER_SHUTDOWN_TIMEOUT` | `130`                   | Seconds to let a running translation finish when stopping. |
| `LOG_LEVEL`               | `info`                  | `error`, `warn`, `info`, `debug` or `trace`.               |

There is no queue worker and no scheduler to run: one container is the whole application.

### The encryption key

On first boot the container generates an `APP_KEY` and saves it to `app_key` inside the volume, so
it survives restarts and upgrades. That key encrypts the session cookies **and** the provider API
keys stored in the database.

Losing it (or changing it) logs everyone out and makes the saved API keys unreadable — the app falls
back to any keys given in the environment and otherwise asks the administrator to enter them again.
Back up the volume, or set `APP_KEY` yourself to a value you keep elsewhere:

```shell
docker run --rm ghcr.io/juanparati/sprogloco:latest sprogloco key:generate --show
```

### Storage

The volume mounted at `/app/storage` holds everything that is not configuration: the SQLite database
(which also holds sessions and the cache behind the AI rate limits), the generated audio for saved
texts, and the encryption key. Back up the volume and you have backed up the installation.

A bind mount (`./data:/app/storage`) works too — the container takes ownership of it on first boot.

## Behind a reverse proxy

A translation can take up to two minutes, so **the proxy's read timeout must be at least 130
seconds** or the browser gets a gateway error while the translation is still running.

Caddy handles TLS on its own and needs no timeout change:

```caddyfile
sprogloco.example.com {
    reverse_proxy localhost:8000
}
```

With nginx, raise the timeout explicitly:

```nginx
location / {
    proxy_pass http://127.0.0.1:8000;
    proxy_set_header Host $host;
    proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
    proxy_set_header X-Forwarded-Proto $scheme;
    proxy_read_timeout 130s;
}
```

Set `APP_URL` to the public `https://` URL so the app generates the right links.

The container answers health checks at `/up`. It reports that the server process is accepting
connections — not that the application is configured correctly.

## Upgrading

```shell
docker compose pull
docker compose up -d
```

Migrations run automatically when the new container starts. Take a backup first; there is no
downgrade path.

## Backups

SQLite writes through a write-ahead log, so copying `database.sqlite` out of a running container is
not a backup. Ask SQLite for a consistent copy instead:

```shell
docker compose exec -u app app \
    sqlite3 /app/storage/app/database.sqlite ".backup '/app/storage/backup.sqlite'"
docker compose cp app:/app/storage/backup.sqlite ./backup.sqlite
docker compose exec -u app app rm /app/storage/backup.sqlite
```

That covers the texts, the accounts and the encrypted API keys. For the generated audio and the
encryption key, copy the whole volume (with the container stopped), or keep a copy of `app_key`.

## Local development

Requires Rust (see `rust-version` in `Cargo.toml`) and Node 24.

```shell
cp .env.example .env
cargo run -- key:generate
npm install
npm run dev
```

`npm run dev` runs the Rust server and the Vite dev server together on
<http://localhost:8000>. Create an administrator with `cargo run -- app:create-admin`.

Day-to-day commands are listed in `AGENTS.md`: `cargo test`, `cargo clippy --all-targets`,
`npm run check`, `npm run types:check`.

## License

MIT. SprogLoco is built with [Laravel for Rust](https://laravel.com/rust/docs).
