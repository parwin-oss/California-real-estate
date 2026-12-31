# Najaf Ahmadi Homes

SSR-rendered California property search for real estate agent Najaf Ali Ahmadi. The Rust workspace uses Axum, SQLx/PostgreSQL, Leptos 0.8, and a responsive frontend.

## Local development

Requirements: stable Rust, `wasm32-unknown-unknown`, `cargo-leptos`, Docker Compose, and (for browser checks) Chromium.

```sh
cp .env.example .env
# Set unique POSTGRES_PASSWORD and BOOTSTRAP_ADMIN_PASSWORD values in .env.
docker compose up -d db
cargo leptos watch
```

The local server listens on `http://127.0.0.1:3000`. SQLx migrations run automatically at startup. For sample inventory during local development only, set `SEED_DEMO=true`; it is `false` by default. Demo records are flagged and cannot be changed through the admin listing editor.

Production build:

```sh
cargo leptos build --release
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

## Ubuntu 24.04 deployment

The VPS deployment uses PostgreSQL, Nginx, Certbot, and a hardened systemd service. Point both the apex domain and `www` DNS records at the server first. Copy `deploy/.env.production.example` to `deploy/.env.production`, replace all placeholders, and keep that private file out of version control. The PostgreSQL database name, user, and URL-safe password must match the values entered by `deploy/server-setup.sh`.

Run the one-time setup script on the VPS after copying the three server-side configuration files:

```sh
ssh root@64.23.128.16 'mkdir -p /root/california-real-estate-deploy'
scp deploy/nginx.conf deploy/california-real-estate.service deploy/server-setup.sh \
  root@64.23.128.16:/root/california-real-estate-deploy/
ssh root@64.23.128.16 'bash /root/california-real-estate-deploy/server-setup.sh'
scp deploy/.env.production root@64.23.128.16:/opt/california-real-estate/.env
ssh root@64.23.128.16 'chown root:root /opt/california-real-estate/.env && chmod 600 /opt/california-real-estate/.env'
```

The setup script installs PostgreSQL, Nginx, Certbot, UFW rules for SSH/HTTP/HTTPS, creates the application account and persistent uploads directory, creates the requested database/user, and obtains HTTPS certificates for the apex and `www` hosts. The generated systemd service reads `/opt/california-real-estate/.env`; uploads are stored at `/opt/california-real-estate/uploads`.

After confirming local Rust, the `wasm32-unknown-unknown` target, `cargo-leptos`, `rsync`, and SSH access are ready, deploy from the project root:

```sh
./deploy/deploy.sh
```

The script builds the release, syncs the backend binary, root `Cargo.toml` (required at runtime for Leptos options), build hash, and generated site (preserving the VPS `.env` and `uploads/`), then restarts and verifies the systemd service. Back up PostgreSQL and `/opt/california-real-estate/uploads` together.

## Admin access

### Mortgage calculator management

The exact implemented path is:

**Admin Dashboard → Website Content · Calculators → Mortgage Calculator**

This page controls the mortgage calculator title, description, visibility, section position, and safe default values. It does not expose formula editing. Public updates are persisted in PostgreSQL in `calculator_configs` and served through `GET /api/v1/calculators/mortgage`; updates require admin authentication and use `PUT /api/v1/admin/calculators/mortgage`.


Set `BOOTSTRAP_ADMIN_EMAIL` and `BOOTSTRAP_ADMIN_PASSWORD` before starting the application for the first time, then open `/admin`. The application hashes the initial password with Argon2. Bootstrap only creates the first admin account; changing these environment variables later does not reset an existing password.

The admin dashboard at `/admin` (login alias `/admin/login`) supports session login/logout, executive property and inquiry summaries, paginated inventory management, property editing and deletion, Active/Sold/Pending/Hidden listing status and featured controls, photo uploads and external photo URLs, MP4 and hosted video tours, inquiry workflow statuses, and testimonial create/edit/delete. Admin APIs require a valid session and mutations require an allowed origin or a same-host `Origin` check, including requests through a reverse proxy or temporary tunnel. The dashboard has no public registration flow. Admin mutations require an HttpOnly, SameSite=Lax session cookie. Five incorrect password attempts lock a known admin account for 15 minutes; login and account-lock events are auditable. Admin API responses are marked `Cache-Control: no-store`. Testimonials are public only when both client permission and admin approval are enabled. For production, set `COOKIE_SECURE=true` and set `CORS_ALLOWED_ORIGINS` to the exact HTTPS site origin.

## Brand assets, property photos, and fonts

The homepage is one continuous page in the shared application shell: the live listing search, category links, featured and latest listings, service links, areas, agent profile link, mortgage calculator preview, and contact form. The advisor portrait is shown on the About page, not as the Home hero. The city/property-type/minimum-price/maximum-price/bedroom/bathroom search submits to the existing property search. Active, non-demo database listings are combined with for-sale listings from RapidAPI when configured. External results are cached in memory for 30 minutes per location and include source links and coordinates; if the provider is unavailable, the server logs the failure and continues to serve database listings.

The project does not currently contain a standalone Najaf Ahmadi Homes logo. Its public brand directory has `agent-portrait.jpg` and `exp-logo.jpg`; the eXp mark is not the primary brand logo. The site uses a readable Najaf Ahmadi Homes text wordmark in the shared header, hero, and footer instead. Supply the authorized primary logo at `frontend/public/brand/ahmadi-logo.png` before replacing that fallback; do not use the brokerage mark as the primary logo. The supplied portrait appears on About with a controlled 3:4 crop.

Admins can upload up to 40 JPEG, PNG, or WebP photos per property (15 MB each); the server validates and re-encodes them as WebP, creates thumbnails, and stores them under the persistent `uploads` directory. The dashboard supports photo ordering, captions, room labels, cover selection, replacement, and removal. Only active, non-demo listings and their gallery metadata are returned by public listing routes. Demo seed rows are preserved in PostgreSQL for local use but are excluded from public listings, property details, galleries, categories, and area counts. Back up the `uploads` volume together with PostgreSQL. The frontend uses system font fallbacks and does not request remote font files.

The buyer and seller guide PDFs are available from the corresponding service pages and footer links. Service-page summaries use the verified process guidance in those PDFs and intentionally do not present their dated market statistics as current facts. The supplied PDFs include older website and San Ramon office details; obtain client-approved replacements before launch. The mortgage calculator is available on `/mortgage-calculator` and on property details. It calculates principal and interest, annual property tax, annual insurance, monthly HOA, estimated PMI below 20% down, total estimated monthly payment, and total interest. The initial calculator page price is clearly labeled as illustrative; results are not loan offers.

## Environment

Copy `.env.example` to `.env`. Important values:

| Variable | Purpose |
| --- | --- |
| `POSTGRES_USER`, `POSTGRES_PASSWORD`, `POSTGRES_DB` | PostgreSQL credentials; use a unique URL-safe password. |
| `DOMAIN` | Hostname used by Caddy for automatic HTTPS. |
| `PUBLIC_BASE_URL` | Canonical public origin used by page canonical metadata, `robots.txt`, and `sitemap.xml`; provide it at build and runtime. |
| `BROKER_DRE` | Brokerage DRE number shown in the public footer. Verify it with the brokerage and at `dre.ca.gov`; leave blank until confirmed. |
| `OFFICE_ADDRESS` | Brokerage office address shown in the public footer; leave blank until verified. |
| `WEBSITE_DOMAIN` | Public website domain shown in the footer. |
| `CORS_ALLOWED_ORIGINS` | Comma-separated exact origins allowed for auth and mutations. |
| `COOKIE_SECURE` | Set `true` behind HTTPS; `false` is only for local HTTP development. |
| `LEPTOS_HASH_FILES` | Keep `true` in production so SSR links hashed JS/WASM/CSS assets; Docker Compose enables this and the runtime image includes the build hash manifest. |
| `BOOTSTRAP_ADMIN_EMAIL`, `BOOTSTRAP_ADMIN_PASSWORD` | Initial admin login. |
| `SEED_DEMO` | Opt-in demo listings; leave `false` in production. |
| `RAPIDAPI_KEY`, `RAPIDAPI_HOST`, `RAPIDAPI_SEARCH_URL` | Optional Unofficial-Zillow-API credentials and POST search endpoint; configure all three together. Results are cached for 30 minutes. |
| `DB_MAX_CONNECTIONS`, `DB_ACQUIRE_TIMEOUT_SECONDS` | PostgreSQL pool maximum (1–100) and acquire timeout (1–120 seconds). The application retries initial connection failures with bounded exponential backoff. |
| `TRUST_PROXY_HEADERS` | Trust `X-Real-IP` only when the app is reachable exclusively through the configured reverse proxy. Docker Compose keeps the app un-published and enables this for Caddy; direct deployments default to false. |
| `SMTP_HOST`, `SMTP_PORT`, `SMTP_USER`, `SMTP_PASS`, `SMTP_FROM` | SMTP transport for inquiry notifications. Configure all five together; use a provider-issued credential and verified sender. `SMTP_USERNAME` and `SMTP_PASSWORD` remain supported aliases. |
| `SMTP_TO` | Required email notification recipient whenever SMTP is configured. `AGENT_NOTIFY_EMAIL`, `CONTACT_EMAIL`, and `AGENT_CONTACT_EMAIL` remain supported as fallback variable names. There is no hard-coded recipient fallback. |
| `RUST_LOG` | Structured tracing filter, e.g. `info` or `backend=debug`. |
| `APP_HOST`, `APP_PORT` | Bind address and port; legacy `HOST` and `PORT` remain supported. |
| `UPLOAD_DIR` | Persistent upload root. Defaults to `./uploads` for local runs and `/app/uploads` in Compose. Keep the Compose mount target aligned with this path. |

The session cookie uses a cryptographically random opaque token stored as a hash in PostgreSQL; there is no signing/encryption secret to configure for this session design.

Never commit `.env`. `.env.example` contains placeholders only.

Inquiry submissions and their email-outbox records are written atomically to PostgreSQL. With SMTP configured, a background worker sends the notification and retries temporary failures with backoff, preserving and logging the exact SMTP error; the visitor is told the inquiry was received, not that an email was sent. Without SMTP configuration, submissions are still saved but notification delivery is disabled and the server logs a warning. Production deployments must configure `SMTP_HOST`, `SMTP_PORT`, `SMTP_USER`, `SMTP_PASS`, `SMTP_FROM`, and `SMTP_TO`. A successful SMTP response cannot guarantee inbox placement, so validate delivery using the chosen provider before launch.

Use the email provider's setup instructions to publish SPF and DKIM records for the sending domain, and configure DMARC with a monitored reporting address. Do not copy SMTP credentials into frontend or build-time variables.

`BROKER_DRE`, `OFFICE_ADDRESS`, `WEBSITE_DOMAIN`, and `PUBLIC_BASE_URL` are public build-time values for the static Leptos frontend. Docker Compose passes them into the image build from `.env`; for local `cargo leptos` builds, export the values in the shell before building. The agent DRE number, phone, WhatsApp contact, and email are centralized in `frontend/src/brand.rs`.

The public email is `Homes.ahmadi@gmail.com`. Confirm all public brokerage and Equal Housing assets and information before launch.

## VPS deployment

On a small Debian/Ubuntu VPS (Hetzner or DigitalOcean), install Docker Engine and the Compose plugin, point the domain's A/AAAA records to the server, and allow inbound TCP 80/443 (plus UDP 443 for HTTP/3). Then:

```sh
git clone <your-private-repository-url> ahmadi-residences
cd ahmadi-residences
cp .env.example .env
```

Edit `.env`: set `DOMAIN` and `PUBLIC_BASE_URL` to the real HTTPS origin, set `CORS_ALLOWED_ORIGINS` to that exact origin, set `COOKIE_SECURE=true`, and replace every password with a strong unique value. Keep `SEED_DEMO=false`.

```sh
docker compose up --build -d
docker compose ps
curl --fail https://your-domain.example/health
curl --fail https://your-domain.example/health/ready
```

Caddy provisions and renews HTTPS certificates and sets HSTS and browser security headers. PostgreSQL, application, uploads, and Caddy state use named Docker volumes. Database port 5432 is not published by the compose stack; the app port is not published either.

### Backups and updates

Back up the database and uploads before upgrading. The maintained script uses a restricted local directory and retention policy:

```sh
scripts/backup.sh
```

Copy both archives to encrypted off-site storage and periodically test restores in an isolated environment. See [CLIENT_HANDOFF.md](./CLIENT_HANDOFF.md) for retention, restore safety, and launch checks.

To update:

```sh
git pull --ff-only
docker compose up --build -d
docker compose logs --tail=100 app
```

Migrations run during app startup and are additive; do not edit an already-applied migration.
