# SprogLoco 🇩🇰 🤙

SprogLoco helps you write and learn Danish using LLM models. You write in Danish, put the words you don't know in `{braces}` in your language, and SprogLoco translates and corrects the whole text, then explains every mistake. Over time, it shows which mistakes you make most and which words you keep looking up.

## Features

- Mixed translations with support for the following languages:
  - Spanish
  - English
  - Romanian
- Sentence grammar correction with explanation
- Text-to-speech
- Synonymous sentences
- Record your most common mistakes


## Deployment

### Run a container pulled from repository

```shell
docker run -d --name sprogloco -p 8000:8000 \
  -v sprogloco:/app/storage --stop-timeout 140 \
  ghcr.io/juanparati/sprogloco:latest
```

### Create the first administrator

Nothing can log in until you create an administrator. The command asks for a name, an email address
and a password, so it needs a terminal:

```shell
docker exec -it -u app sprogloco sprogloco app:create-admin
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

## Configuration

Everything is configured with environment variables, which override the defaults baked into the
image (see `.env.docker` for the full list). The ones you are likely to set:

| Variable                  | Default                 | What it does                                               |
| ------------------------- | ----------------------- | ---------------------------------------------------------- |
| `APP_URL`                 | `http://localhost:8000` | The public URL. Set it to your own domain.                 |
| `APP_KEY`                 | generated on first boot | Encrypts sessions and the saved API keys. See below.       |
| `SERVER_PORT`             | `8000`                  | The port inside the container.                             |
| `SERVER_SHUTDOWN_TIMEOUT` | `130`                   | Seconds to let a running translation finish when stopping. |
| `LOG_LEVEL`               | `info`                  | `error`, `warn`, `info`, `debug` or `trace`.               |
| `TRUSTED_PROXIES`         | none                    | The HTTPS proxy in front of the container. See below.      |

### Behind an HTTPS proxy

When a reverse proxy terminates HTTPS in front of the container, SprogLoco must know the request
came in over HTTPS, or every redirect points to `http://` and the browser stops after signing in.

1. The proxy sends `X-Forwarded-Proto`. Traefik and Caddy do on their own. nginx needs
   `proxy_set_header X-Forwarded-Proto $scheme;`, and Apache needs these in the HTTPS virtual host:

   ```apache
   ProxyPreserveHost On
   RequestHeader set X-Forwarded-Proto "https"
   ```

2. `TRUSTED_PROXIES` lists the address the proxy connects from, as the container sees it: an
   address, a network such as `172.16.0.0/12` for Docker's default networks, or `*` for whichever
   proxy connects. Use `*` only when nothing but the proxy can reach the container's port (publish
   it as `-p 127.0.0.1:8000:8000`), or anyone could fake their IP address to slip past the login
   rate limit.



## Storage

The volume mounted at `/app/storage` holds everything that is not configuration: the SQLite database
(which also holds sessions and the cache behind the AI rate limits), the generated audio for saved
texts, and the encryption key. Back up the volume and you have backed up the installation.

A bind mount (`./data:/app/storage`) works too — the container takes ownership of it on first boot.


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
