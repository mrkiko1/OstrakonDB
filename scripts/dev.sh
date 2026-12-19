#!/usr/bin/env bash
# Runs one server role locally against the cluster from scripts/db.sh, with development secrets in
# .tmp/secrets (made on first run) and mail written to .tmp/mail instead of sent.
# Usage: scripts/dev.sh public|staff|worker|migrate|staff-add <email> <role>
set -euo pipefail
cd "$(dirname "$0")/.."
secrets="$PWD/.tmp/secrets"
mkdir -p "$secrets" .tmp/evidence .tmp/snapshots .tmp/mail
for key in master feed; do
  if [ ! -f "$secrets/$key.key" ]; then
    (umask 077 && head -c 32 /dev/urandom | base64 > "$secrets/$key.key")
  fi
done
db="$(scripts/db.sh start)"
psql "$db/postgres" -Atqc "select 1 from pg_database where datname = 'ostrakon'" | grep -q 1 || createdb -h 127.0.0.1 -p 54330 -U ostrakon ostrakon
(umask 077 && echo "$db/ostrakon" > "$secrets/database-url")

export OSTRAKON_DATABASE_URL_FILE="$secrets/database-url"
export OSTRAKON_MASTER_KEY_FILE="$secrets/master.key"
export OSTRAKON_FEED_KEY_FILE="$secrets/feed.key"
export OSTRAKON_EVIDENCE_DIR="$PWD/.tmp/evidence"
export OSTRAKON_SNAPSHOT_DIR="$PWD/.tmp/snapshots"
export OSTRAKON_MAIL_DIR="$PWD/.tmp/mail"
export OSTRAKON_SITE_ORIGIN="http://localhost:5173"
export OSTRAKON_CONSOLE_ORIGIN="http://localhost:5174"
export RUST_LOG="${RUST_LOG:-info}"

# the public role migrates first; a second process migrating at once waits on the same lock
[ "${1:-}" != public ] || cargo run -q -p ostrakon-server -- migrate
exec cargo run -q -p ostrakon-server -- "$@"
