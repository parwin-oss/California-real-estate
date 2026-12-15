#!/usr/bin/env sh
set -eu

project_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$project_root"
backup_dir=${BACKUP_DIR:-"$project_root/backups"}
case "$backup_dir" in
  /*) ;;
  *) backup_dir="$project_root/$backup_dir" ;;
esac
retention_days=${RETENTION_DAYS:-30}
case "$retention_days" in
  ''|*[!0-9]*|0) echo "RETENTION_DAYS must be a positive number of days" >&2; exit 2 ;;
esac

umask 077
mkdir -p "$backup_dir"
chmod 700 "$backup_dir"

stamp="$(date +%Y%m%d-%H%M%S)-$$"
sql_tmp=$(mktemp "$backup_dir/.database.XXXXXX")
db_tmp=$(mktemp "$backup_dir/.database-archive.XXXXXX")
uploads_tmp=$(mktemp "$backup_dir/.uploads-archive.XXXXXX")
cleanup() {
  rm -f "$sql_tmp" "$db_tmp" "$uploads_tmp"
}
trap cleanup EXIT HUP INT TERM

docker compose exec -T db sh -c 'pg_dump -U "$POSTGRES_USER" "$POSTGRES_DB"' > "$sql_tmp"
gzip -c "$sql_tmp" > "$db_tmp"
rm -f "$sql_tmp"

upload_volume="${COMPOSE_PROJECT_NAME:-california-real-estate}_uploads"
docker run --rm \
  -v "$upload_volume:/uploads:ro" \
  -v "$backup_dir:/backup" \
  alpine tar -czf "/backup/$(basename "$uploads_tmp")" -C /uploads .

db_path="$backup_dir/backup-$stamp.sql.gz"
uploads_path="$backup_dir/uploads-$stamp.tar.gz"
mv "$db_tmp" "$db_path"
mv "$uploads_tmp" "$uploads_path"
chmod 600 "$db_path" "$uploads_path"
find "$backup_dir" -type f \( -name 'backup-*.sql.gz' -o -name 'uploads-*.tar.gz' \) \
  -mtime "+$retention_days" -delete

printf 'Created %s and %s\n' "$db_path" "$uploads_path"
printf 'Copy both archives to encrypted off-site storage and periodically test a restore.\n'
