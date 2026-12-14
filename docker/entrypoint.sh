#!/bin/sh
# Prepares the container's writable state, then runs the command as the app user.
set -eu

storage=/app/storage
env_file=/app/.env
key_file="$storage/app_key"
database="$storage/app/database.sqlite"

# A named volume seeds itself from the image, a bind mount arrives empty and owned by
# root, so build the skeleton the application writes to either way.
mkdir -p "$storage/app/private/speech" "$storage/logs"

if [ "$(stat -c '%u' "$storage")" = "1000" ]; then
    chown 1000:1000 "$storage/app" "$storage/app/private" "$storage/app/private/speech" "$storage/logs"
else
    chown -R 1000:1000 "$storage"
fi

# APP_KEY encrypts the session cookie and the provider API keys saved on the AI settings
# page. A key that changed between boots would log everyone out and silently drop those
# keys, so the generated one lives in the volume rather than in the container.
if [ -z "${APP_KEY:-}" ]; then
    if [ ! -f "$key_file" ]; then
        sprogloco key:generate --show > "$key_file.tmp"
        mv "$key_file.tmp" "$key_file"
        chmod 600 "$key_file"
        chown 1000:1000 "$key_file"

        # Notices go to stderr so one-off commands keep a clean stdout.
        echo "SprogLoco generated an encryption key and saved it to storage/app_key." >&2
        echo "Back it up with the volume: without it, saved API keys can't be decrypted." >&2
    fi

    APP_KEY="$(cat "$key_file")"
    export APP_KEY

    # `docker exec` doesn't run this script, so the key also goes where every command
    # reads it from.
    sed -i "s|^APP_KEY=.*|APP_KEY=$APP_KEY|" "$env_file"
    chown root:app "$env_file"
    chmod 640 "$env_file"
fi

if [ "$#" -eq 0 ]; then
    set -- sprogloco
fi

# Migrations and the first-run notice belong to the server, not to one-off commands.
if [ "$#" -eq 1 ] && [ "$1" = "sprogloco" ]; then
    setpriv --reuid=1000 --regid=1000 --clear-groups sprogloco migrate --force

    administrators="$(setpriv --reuid=1000 --regid=1000 --clear-groups \
        sqlite3 "$database" 'select count(*) from users' 2> /dev/null || true)"

    if [ "$administrators" = "0" ]; then
        echo >&2
        echo "SprogLoco has no accounts yet. Create the first administrator with:" >&2
        echo "  docker compose exec -u app app sprogloco app:create-admin" >&2
        echo >&2
    fi
fi

exec setpriv --reuid=1000 --regid=1000 --clear-groups "$@"
