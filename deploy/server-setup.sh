#!/usr/bin/env bash
set -euo pipefail

if [[ "${EUID}" -ne 0 ]]; then
  echo "Run this setup script as root on Ubuntu 24.04." >&2
  exit 1
fi

SCRIPT_DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
APP_ROOT="/opt/california-real-estate"
DOMAIN="${DOMAIN:-}"
CERTBOT_EMAIL="${CERTBOT_EMAIL:-}"

if [[ -z "$DOMAIN" ]]; then
  read -r -p "Apex domain for the website (DNS must point here): " DOMAIN
fi
if [[ ! "$DOMAIN" =~ ^([A-Za-z0-9]([A-Za-z0-9-]*[A-Za-z0-9])?\.)+[A-Za-z]{2,}$ ]]; then
  echo "DOMAIN must be a valid apex hostname, such as example.com." >&2
  exit 1
fi

if [[ -z "$CERTBOT_EMAIL" ]]; then
  read -r -p "Email address for Let's Encrypt renewal notices: " CERTBOT_EMAIL
fi
if [[ ! "$CERTBOT_EMAIL" =~ ^[^[:space:]@]+@[^[:space:]@]+\.[^[:space:]@]+$ ]]; then
  echo "Set CERTBOT_EMAIL to a valid email address." >&2
  exit 1
fi

read -r -p "PostgreSQL database name [california_real_estate]: " DB_NAME
DB_NAME="${DB_NAME:-california_real_estate}"
read -r -p "PostgreSQL application user [california_real_estate]: " DB_USER
DB_USER="${DB_USER:-california_real_estate}"
if [[ ! "$DB_NAME" =~ ^[A-Za-z_][A-Za-z0-9_]{0,62}$ ||
      ! "$DB_USER" =~ ^[A-Za-z_][A-Za-z0-9_]{0,62}$ ]]; then
  echo "Database and user names must use only letters, numbers, and underscores." >&2
  exit 1
fi

export DEBIAN_FRONTEND=noninteractive
apt-get update
apt-get install -y certbot python3-certbot-nginx nginx postgresql postgresql-contrib ufw
systemctl enable --now postgresql

if ! id california-real-estate >/dev/null 2>&1; then
  useradd --system --home-dir "$APP_ROOT" --shell /usr/sbin/nologin california-real-estate
fi
install -d -o root -g root -m 0755 "$APP_ROOT" "$APP_ROOT/site"
install -d -o california-real-estate -g california-real-estate -m 0750 \
  "$APP_ROOT/uploads"
usermod -aG california-real-estate www-data

ROLE_EXISTS="$(runuser -u postgres -- psql -tAc \
  "SELECT 1 FROM pg_roles WHERE rolname = '$DB_USER'")"
if [[ "$ROLE_EXISTS" != "1" ]]; then
  echo "Create the PostgreSQL role '$DB_USER'; enter the same URL-safe password used in DATABASE_URL."
  runuser -u postgres -- createuser --pwprompt --login \
    --no-superuser --no-createdb --no-createrole "$DB_USER"
else
  echo "PostgreSQL role '$DB_USER' already exists; confirm its password matches DATABASE_URL."
fi

DATABASE_EXISTS="$(runuser -u postgres -- psql -tAc \
  "SELECT 1 FROM pg_database WHERE datname = '$DB_NAME'")"
if [[ "$DATABASE_EXISTS" != "1" ]]; then
  runuser -u postgres -- createdb --owner="$DB_USER" "$DB_NAME"
else
  echo "PostgreSQL database '$DB_NAME' already exists; no data was changed."
fi

install -o root -g root -m 0644 "$SCRIPT_DIR/nginx.conf" \
  /etc/nginx/sites-available/california-real-estate
sed -i "s/DOMAIN_PLACEHOLDER/$DOMAIN/g" \
  /etc/nginx/sites-available/california-real-estate
ln -sfn /etc/nginx/sites-available/california-real-estate \
  /etc/nginx/sites-enabled/california-real-estate
rm -f /etc/nginx/sites-enabled/default

ufw allow OpenSSH
ufw allow 'Nginx Full'
ufw --force enable

nginx -t
systemctl enable --now nginx
systemctl restart nginx
certbot --nginx --non-interactive --agree-tos \
  --email "$CERTBOT_EMAIL" --redirect \
  -d "$DOMAIN" -d "www.$DOMAIN"
systemctl enable --now certbot.timer

install -o root -g root -m 0644 "$SCRIPT_DIR/california-real-estate.service" \
  /etc/systemd/system/california-real-estate.service
systemctl daemon-reload
systemctl enable california-real-estate

cat <<EOF
Ubuntu server setup is complete.
PostgreSQL database: $DB_NAME
PostgreSQL user: $DB_USER
Upload directory: $APP_ROOT/uploads
Place the private environment file at $APP_ROOT/.env, then run deploy/deploy.sh
from the local project checkout to install and start the application.
EOF
