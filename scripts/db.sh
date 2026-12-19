#!/usr/bin/env bash
# The local PostgreSQL for development and tests: its own cluster in .tmp, never a shared server.
# Usage: scripts/db.sh start|stop|url. Prints the server URL without a database name. With
# OSTRAKON_DATABASE_URL already set (CI), start only prints it.
set -euo pipefail
export LC_ALL=C
cd "$(dirname "$0")/.."
dataDir="$PWD/.tmp/pgdata"
port=54330
pgMajor=18
url="postgres://ostrakon@127.0.0.1:$port"

if [ -n "${OSTRAKON_DATABASE_URL:-}" ] && [ "${1:-start}" != stop ]; then
  echo "$OSTRAKON_DATABASE_URL"
  exit 0
fi

version="$(initdb --version | awk '{print $3}')"
if [ "${version%%.*}" != "$pgMajor" ]; then
  echo "need PostgreSQL $pgMajor binaries on PATH, found $version" >&2
  exit 1
fi
if [ -f "$dataDir/PG_VERSION" ] && [ "$(cat "$dataDir/PG_VERSION")" != "$pgMajor" ]; then
  echo "$dataDir is from PostgreSQL $(cat "$dataDir/PG_VERSION"). Move it aside and rerun." >&2
  exit 1
fi

case "${1:-start}" in
  start)
    if [ ! -f "$dataDir/PG_VERSION" ]; then
      mkdir -p "$dataDir"
      initdb -D "$dataDir" -U ostrakon --auth=trust >/dev/null
    fi
    if ! pg_ctl -D "$dataDir" status >/dev/null 2>&1; then
      pg_ctl -D "$dataDir" -l "$PWD/.tmp/pg.log" -o "-p $port -k $PWD/.tmp -c listen_addresses=127.0.0.1 -c max_connections=400" -w start >/dev/null
    fi
    echo "$url"
    ;;
  url)
    echo "$url"
    ;;
  stop)
    pg_ctl -D "$dataDir" -m fast stop >/dev/null 2>&1 || true
    ;;
  *)
    echo "usage: $0 start|stop|url" >&2
    exit 2
    ;;
esac
