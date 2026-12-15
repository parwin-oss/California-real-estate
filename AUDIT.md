# Najaf Ahmadi Homes — Repository Audit and Implementation Checklist

## Critical redesign update

The project was substantially redesigned after the previous pass was judged insufficiently visible. The new public design uses a warm ivory editorial palette, deep charcoal typography, restrained muted-gold accents, a text-first agency wordmark, wide image-led layouts, precise square-edged controls, consistent cards, and mobile-specific spacing. The previous glass-heavy visual treatment and exp mark as primary logo were removed.

A real browser test was performed with desktop Chromium DevTools: every desktop header item was clicked after hydration and reached the expected pathname. `/properties/0` direct loading and `/mortgage-calculator` direct loading were also verified. The prior mobile menu implementation was changed to a hydration-safe persistent menu element rather than a conditional `Show` block.

## Mortgage calculator management

The only existing calculator is the Mortgage Calculator; it exists in:

- Component: `frontend/src/components/mortgage_calculator.rs`
- Standalone route: `/mortgage-calculator`
- Property-detail route: `/properties/:id`
- Public API: `GET /api/v1/calculators/mortgage`
- Protected admin API: `GET/PUT /api/v1/admin/calculators/mortgage`
- Database: `calculator_configs` from `backend/migrations/0009_calculator_configuration.sql`

The formula remains fixed in Rust and cannot be changed unsafely through the dashboard. The dashboard manages visibility, title, description, section position, and safe numeric defaults.

Exact implemented admin path:

**Admin Dashboard → Website Content · Calculators → Mortgage Calculator**

A separate Storage Calculator does not exist in the repository and was not invented.


This is a repository-level implementation record, not a production security certification. No deployment, domain purchase, paid service, or live database change was performed. The working directory is not a Git repository, so a Git checkpoint was unavailable.

## Architecture reviewed

- **Workspace:** Rust 2021 with `shared`, `frontend`, and `backend` crates; Leptos 0.8 SSR/hydration, Axum 0.8, SQLx/PostgreSQL, and Cargo Leptos.
- **Frontend:** `frontend/src/app.rs` mounts one shared layout; `frontend/src/routes.rs` holds public and admin routes. Reusable pages and components live under `frontend/src/pages/` and `frontend/src/components/`.
- **Backend:** Axum starts in `backend/src/main.rs`; REST endpoints are nested under `/api/v1`; SQLx repositories, authentication, and API handlers are separated under `backend/src/`.
- **Data:** Eight additive PostgreSQL migrations are present in `backend/migrations/`; the schema covers listings, images, administrators/sessions, leads, testimonials, and email delivery. No migration was needed for this pass.
- **Deployment:** Docker build/runtime stages, Docker Compose, Caddy HTTPS reverse proxy, health/readiness endpoints, and database/upload backup scripts are present.
- **Assets:** The repository contains agent banner and portrait images, an eXp logo, and buyer/seller guide PDFs. There is no separate authorized Najaf Ahmadi Homes logo; the text wordmark remains the brand mark.

## Implementation checklist

| Area | Finding / work | Status and verification |
|---|---|---|
| Workspace baseline | Formatting, workspace compilation, and Rust tests were run before changes. | Passed before changes. |
| Homepage architecture | One shared shell and homepage route already existed; sections were not complete. | Added live latest listings, buyer/seller/investment service cards, and a mortgage calculator preview without adding another homepage or shell. |
| Mortgage estimate | The property-detail calculator only estimated principal and interest and silently clamped some inputs. | Replaced it with a shared calculator on property details and `/mortgage-calculator`; added editable price/down-payment amount and percentage, interest, term, annual tax/insurance, monthly HOA, PMI estimate, total payment, total interest, reset, validation, and disclosures. |
| Mortgage calculation tests | The formula needs to cover zero interest, PMI threshold, and invalid input. | Added focused Rust unit tests; final test run is recorded below. |
| Listing/search experience | Existing database-backed listings, city/category/price/bedroom filters, pagination, property details, galleries, favorites, and admin photo workflow were retained. | Existing implementation preserved; latest homepage results use the existing `newest` sort. |
| Showing/contact flow | Contact inquiries persist through the existing lead API/server function; detail-page showing preferences are recorded in the lead message. | Existing flow retained. Showing details are not a separate structured showing-request table/workflow. |
| Branding and external actions | The audit claimed WhatsApp was absent although the detail page still linked to it; CSS remotely fetched Google Fonts despite the documented system-font setup. | Removed the unverified WhatsApp action and remote font import; kept contact by phone/email and system font stacks. |
| Upload configuration | Upload writes, serving, and cleanup were hard-coded to `uploads`. | Added configurable `UPLOAD_DIR` end-to-end for writes, static serving, and cleanup; path cleanup rejects traversal. Default remains `uploads` locally. |
| Runtime configuration | App binding used `HOST`/`PORT` only. | Added preferred `APP_HOST`/`APP_PORT`, retaining `HOST`/`PORT` compatibility. Compose mounts the upload volume at the configured directory. |
| Session secret | Existing sessions use cryptographically random opaque tokens stored as hashes in PostgreSQL, not signed/encrypted client tokens. | No `SESSION_SECRET` is needed for this design; no unused secret setting was added. |
| SEO | Dynamic sitemap included only the home and properties pages plus listings. | Added about, contact, buyer, seller, and mortgage-calculator URLs. Canonical metadata and complete per-page Open Graph coverage remain incomplete. |
| Security and admin | Existing Argon2 auth, session cookies, authorization middleware, origin checks, rate limits, upload validation, SQLx parameterization, and outbox worker were preserved. | Rust tests cover existing core behavior; this pass is not a full security assessment or live admin-auth verification. |
| Documentation and deployment | Deployment files and instructions existed but needed this pass's calculator/configuration details. | README updated. Compose, image build, database-backed browser journeys, SMTP, TLS issuance, backups/restores, and a live deployment still require environment-specific verification. |
| Checkpoint | User requested a backup or Git checkpoint before substantial changes. | No `.git` repository exists in this working directory; no Git checkpoint could be created. |

## Known gaps and launch prerequisites

- Property-map coordinates are not modeled in the current listing schema, so the detail page does not fabricate a map. Add verified latitude/longitude fields before enabling a map provider.
- Property comparison has not been implemented in the backend or detail UI.
- The full content CMS described for Homepage Sections, Services, Areas, and Agent Profile is not complete. The database-backed calculator and existing property/inquiry/account management are implemented; additional homepage copy remains source-controlled.
- Dedicated showing-request data is not separate from inquiry leads. Showing preferences are persisted in the lead message text.
- Browser automation dependencies and Playwright could not be installed with the available non-root package environment. Direct Chromium DevTools click tests and HTTP route checks were used instead.


- The official primary logo is not present. Continue using the text wordmark until an authorized logo is supplied; do not make the eXp mark the primary brand.
- Confirm public agent/broker DRE values and office address before launch. The repository has existing DRE values, while the prompt's `00000000` reads as a placeholder; this pass did not replace repository values with an unverified number.
- Supply real listing data and photography through the admin dashboard; demo records remain opt-in and excluded from public listings.
- Configure and verify SMTP credentials and sender-domain SPF/DKIM/DMARC. Without SMTP, inquiries persist but notification delivery is disabled.
- Favorites are browser-local, not account-backed. Property comparison is not implemented. Showing requests are leads with preference text, not a dedicated structured queue.
- No public map integration, stored latitude/longitude workflow, or production analytics integration was verified.
- Configure `DOMAIN`, `PUBLIC_BASE_URL`, `CORS_ALLOWED_ORIGINS`, secure cookies, bootstrap credentials, and persistent upload storage before production. `SESSION_SECRET` is unnecessary for the current database-backed random-token design.
- No production deployment is claimed. Domain DNS, HTTPS issuance, live migration, backups/restores, production logging, and external services need operator setup and verification.

## Verification commands

```sh
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
cargo leptos build --release
docker compose config --quiet
```

Database-backed HTTP smoke tests require an isolated `TEST_DATABASE_URL` whose database name contains `test`; do not run them against production. The browser suite in `e2e/` requires the app and browser dependencies to be running.
