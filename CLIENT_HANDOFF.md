# Client Handoff and Ongoing Support

## Public identity to verify before launch

- Advisor: Najaf Ali Ahmadi, REALTOR®
- Agent license: DRE# 02391569 / CalDRE# 02391569
- Brokerage: eXp Realty of California Inc
- Phone: (916) 886-3971
- WhatsApp: 19168863971
- Office: 915 Highland Pointe Dr #250, Roseville, CA 95678
- Service areas: Sacramento, Elk Grove, Roseville, Folsom, Lincoln, Rocklin, Antelope, and Rancho Cordova, California.

The supplied buyer and seller guide PDFs contain the advisor's name, license, phone, and email, but show an eXp San Ramon office address and an older website reference. The PDFs are published source assets; replace them only after the client provides corrected, approved PDFs. Confirm all public license and brokerage wording with the client and brokerage before launch.

## Managing the site

1. Visit `/admin` and sign in with the administrator account created from `BOOTSTRAP_ADMIN_EMAIL` and `BOOTSTRAP_ADMIN_PASSWORD`.
2. The bootstrap credentials create an account only when the database has no admin users. Changing the environment values after that does not change an existing account; update credentials through the authenticated admin account tools or use the documented account recovery procedure.
3. Use the dashboard's property tools to add or edit listings, set their status, manage photos, choose a cover image, and review public visibility.
4. Use the inquiry and showing-request tools to review new leads, update their workflow status, and respond promptly using the contact details submitted.
5. Review testimonial submissions/content in the admin tools. Publish only verified statements with client permission and admin approval; no placeholder or invented reviews should be published.
6. Keep `SEED_DEMO=false` in production. Confirm every public listing and photo is authorized and current.

## Hosting, maintenance, and backups

- Production hosting must provide a maintained Linux server, Docker Engine/Compose, domain DNS, HTTPS, persistent PostgreSQL and uploads storage, and a working outbound email provider if email notifications are required.
- Set production-only values in an untracked `.env`: unique database credentials; a real administrator email and strong unique password in `BOOTSTRAP_ADMIN_EMAIL` / `BOOTSTRAP_ADMIN_PASSWORD`; real `DOMAIN` and `PUBLIC_BASE_URL`; exact HTTPS `CORS_ALLOWED_ORIGINS`; `COOKIE_SECURE=true`; and `SEED_DEMO=false`. Configure SMTP credentials only as runtime environment values, never frontend build arguments.
- For local development, open the site consistently at `http://localhost:3000` or `http://0.0.0.0:3000`, set `PUBLIC_BASE_URL` to the chosen local origin and `COOKIE_SECURE=false`. The backend allows those loopback origins plus `http://127.0.0.1:3000` for local HTTP. On HTTPS, the session cookie receives `Secure` automatically even if the setting is false; production should still explicitly use `COOKIE_SECURE=true`.
- Admin state-changing requests require a browser `Origin` matching the exact configured allowlist or the request's own `Host`. This allows same-host reverse-proxy and tunnel traffic without permitting unrelated cross-origin sites. Keep `CORS_ALLOWED_ORIGINS` explicit; do not use wildcard origins.
- `scripts/backup.sh` creates permission-restricted PostgreSQL and uploads archives under `backups/` by default, pruning matching archives older than 30 days. Set `BACKUP_DIR` and `RETENTION_DAYS` to change the destination and retention. Copy both archives to encrypted off-site storage; a server-local copy alone is not disaster recovery.
- Test restores periodically on a separate, isolated environment. `scripts/restore.sh` replaces the selected database and uploaded files and requires both `CONFIRM_DATABASE_RESTORE=YES` and `CONFIRM_UPLOAD_REPLACE=YES`. Never use it against production for a restore drill.
- Routine operations include operating-system and Docker updates, application releases, database health/capacity checks, disk and upload monitoring, HTTPS renewal checks, email-delivery checks, and periodic backup-restore tests.

## Pre-launch checklist

- Confirm production DNS, HTTPS, canonical URL, allowed origins, secure cookies, and administrator access.
- Confirm public identity, license and brokerage language, office address, phone, email, service areas, Equal Housing assets, and approved PDF guides.
- Test a real listing, photo upload, property search/map, saved-property flow, calculator, consultation/evaluation form, TCPA text, lead receipt, admin follow-up, and SMTP delivery.
- Confirm robots and sitemap output; verify `/admin` and private admin endpoints are not indexed.
- Check public pages at phone and desktop sizes and verify there are no broken images, failed requests, or console errors.
- Confirm backups exist off-site and that the client knows who operates hosting, updates, incident response, and support.

This handoff describes repository capabilities, not a hosting or maintenance service-level agreement. The client and provider should document support ownership, response times, and recovery objectives separately.
