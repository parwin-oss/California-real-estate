#!/usr/bin/env sh
set -eu
if [ "$#" -ne 2 ]; then
  echo "Usage: scripts/restore.sh backup.sql.gz uploads.tar.gz" >&2
  exit 2
fi
if [ "${CONFIRM_DATABASE_RESTORE:-}" != "YES" ] || [ "${CONFIRM_UPLOAD_REPLACE:-}" != "YES" ]; then
  echo "This replaces the database and all uploaded files. Set CONFIRM_DATABASE_RESTORE=YES and CONFIRM_UPLOAD_REPLACE=YES to proceed." >&2
  exit 2
fi

project_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
db_archive=$(CDPATH= cd -- "$(dirname -- "$1")" && pwd)/$(basename -- "$1")
uploads_archive=$(CDPATH= cd -- "$(dirname -- "$2")" && pwd)/$(basename -- "$2")
cd "$project_root"
[ -f "$db_archive" ] || { echo "Database backup not found: $db_archive" >&2; exit 1; }
[ -f "$uploads_archive" ] || { echo "Uploads backup not found: $uploads_archive" >&2; exit 1; }
gzip -t "$db_archive"
tar -tzf "$uploads_archive" >/dev/null

docker compose exec -T db sh -c \
  'dropdb --if-exists -U "$POSTGRES_USER" "$POSTGRES_DB" && createdb -U "$POSTGRES_USER" "$POSTGRES_DB"'
gzip -dc "$db_archive" | docker compose exec -T db sh -c \
  'psql -v ON_ERROR_STOP=1 -U "$POSTGRES_USER" "$POSTGRES_DB"'

upload_volume="${COMPOSE_PROJECT_NAME:-california-real-estate}_uploads"
docker run --rm \
  -v "$upload_volume:/uploads" \
  -v "$(dirname "$uploads_archive"):/backup:ro" \
  alpine sh -c \
  'find /uploads -mindepth 1 -delete && tar -xzf "/backup/'"$(basename "$uploads_archive")"'" -C /uploads'
printf 'Database and uploads restored. Verify application health and representative listings before reopening traffic.\n'
