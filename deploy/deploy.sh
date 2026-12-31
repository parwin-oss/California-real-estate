#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
ENV_SOURCE="${ENV_SOURCE:-$REPO_ROOT/deploy/.env.production}"
DEPLOY_TARGET="${DEPLOY_TARGET:-root@64.23.128.16}"
APP_ROOT="/opt/california-real-estate"

if [[ ! -f "$ENV_SOURCE" ]]; then
  echo "Missing private production environment file: $ENV_SOURCE" >&2
  echo "Copy deploy/.env.production.example to deploy/.env.production and set real values." >&2
  exit 1
fi

read_env() {
  local value
  value="$(sed -n "s/^$1=//p" "$ENV_SOURCE" | head -n 1 | tr -d '\r')"
  value="${value#\"}"
  value="${value%\"}"
  value="${value#\'}"
  value="${value%\'}"
  printf '%s' "$value"
}

PUBLIC_BASE_URL="$(read_env PUBLIC_BASE_URL)"
WEBSITE_DOMAIN="$(read_env WEBSITE_DOMAIN)"
BROKER_DRE="$(read_env BROKER_DRE)"
OFFICE_ADDRESS="$(read_env OFFICE_ADDRESS)"
if [[ ! "$PUBLIC_BASE_URL" =~ ^https://[A-Za-z0-9.-]+$ ]]; then
  echo "Set PUBLIC_BASE_URL to the production HTTPS origin in $ENV_SOURCE." >&2
  exit 1
fi

for command in cargo rsync ssh; do
  if ! command -v "$command" >/dev/null 2>&1; then
    echo "Missing required local command '$command'." >&2
    exit 1
  fi
done

ssh "$DEPLOY_TARGET" \
  "test -d '$APP_ROOT/uploads' && test -d '$APP_ROOT/site' && \
   test -f '$APP_ROOT/.env' && test -f /etc/systemd/system/california-real-estate.service"

cd "$REPO_ROOT"
PUBLIC_BASE_URL="$PUBLIC_BASE_URL" \
WEBSITE_DOMAIN="$WEBSITE_DOMAIN" \
BROKER_DRE="$BROKER_DRE" \
OFFICE_ADDRESS="$OFFICE_ADDRESS" \
cargo leptos build --release

if [[ ! -x "$REPO_ROOT/target/release/backend" ||
      ! -d "$REPO_ROOT/target/site" ]]; then
  echo "The release backend or generated target/site directory is missing." >&2
  exit 1
fi

rsync -a "$REPO_ROOT/target/release/backend" \
  "$DEPLOY_TARGET:$APP_ROOT/backend.bin.new"
rsync -a "$REPO_ROOT/Cargo.toml" \
  "$DEPLOY_TARGET:$APP_ROOT/Cargo.toml.new"
rsync -a "$REPO_ROOT/deploy/california-real-estate.service" \
  "$DEPLOY_TARGET:$APP_ROOT/california-real-estate.service.new"
if [[ -f "$REPO_ROOT/target/release/hash.txt" ]]; then
  rsync -a "$REPO_ROOT/target/release/hash.txt" \
    "$DEPLOY_TARGET:$APP_ROOT/hash.txt.new"
fi
rsync -a --delete "$REPO_ROOT/target/site/" \
  "$DEPLOY_TARGET:$APP_ROOT/site/"

ssh "$DEPLOY_TARGET" "
  chown california-real-estate:california-real-estate '$APP_ROOT/backend.bin.new'
  chmod 0755 '$APP_ROOT/backend.bin.new'
  mv -f '$APP_ROOT/backend.bin.new' '$APP_ROOT/backend.bin'
  install -o root -g root -m 0644 '$APP_ROOT/Cargo.toml.new' '$APP_ROOT/Cargo.toml'
  rm -f '$APP_ROOT/Cargo.toml.new'
  install -o root -g root -m 0644 '$APP_ROOT/california-real-estate.service.new' '/etc/systemd/system/california-real-estate.service'
  rm -f '$APP_ROOT/california-real-estate.service.new'
  systemctl daemon-reload
  if test -f '$APP_ROOT/hash.txt.new'; then
    install -o root -g root -m 0644 '$APP_ROOT/hash.txt.new' '$APP_ROOT/hash.txt'
    rm -f '$APP_ROOT/hash.txt.new'
  fi
  chown -R root:root '$APP_ROOT/site'
  chmod -R a+rX '$APP_ROOT/site'
  systemctl restart california-real-estate
  systemctl is-active --quiet california-real-estate
  curl --fail --silent --show-error http://127.0.0.1:3000/health/ready
"

echo "Deployment succeeded to $DEPLOY_TARGET."
echo "The runtime Cargo.toml was installed; uploads and $APP_ROOT/.env were preserved."
