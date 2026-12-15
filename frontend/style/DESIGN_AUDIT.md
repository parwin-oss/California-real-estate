# Design V2 — Phase 0 Audit

## Scope and current route coverage

This is a read-only audit of the existing rendered UI and its stylesheet/DOM
contracts. No Rust behavior, server functions, routes, data, or assets were
changed.

| Route / surface | Current rendering |
| --- | --- |
| `/` | Hero with agent portrait, five-field search component, property-type cards, featured listings, service-area chips, consultation/evaluation forms, live testimonials, and mortgage preview. |
| `/properties` | Page hero, shared search form, async results/loading/empty states, listing cards, saved-properties insertion points, and pagination. |
| `/properties/:id` | Async property details, image gallery and lightbox, facts/features, contact/showing form, mortgage calculator, and agent/contact sidebar. |
| `/buyers`, `/sellers`, `/sell` | Shared service-page renderer, four informational steps, compensation disclaimer, guide PDF link, and contact CTA. `/sell` and `/sellers` currently render the same seller page. |
| `/about` | Intro hero, existing About copy, service links, areas list. No portrait is currently rendered here. |
| `/contact` | Contact details beside the contact form. |
| `/mortgage-calculator` | Shared calculator component within a page hero and calculator content section. |
| `/admin`, `/admin/login`, `/admin/dashboard` | Same admin page for each route; login, dashboard, property/testimonial forms, tables, calculator settings, media, account, and help panels. |
| Fallback | Branded 404 component. Property details also render their own unavailable/not-found states. There is no explicit 500 page. |
| Legal pages | No Terms, Privacy, Accessibility, or Fair Housing routes/components were found. |

The global `Layout` wraps routes with the header and footer. There are no separate
page components for the legal routes requested later.

## Rendering components

| Component | Responsibility |
| --- | --- |
| `Layout` | Header navigation, saved-count badge, mobile navigation, global footer and brokerage/contact details. |
| `Logo` | Text-only wordmark and tagline; no brand mark is currently rendered. |
| `SearchBox` | City/type selects, minimum/maximum price, bedrooms, and submit action. It is shared by Home and Properties. |
| `ListingCard` | Property photo/placeholder, category and price labels, favorite control, facts, and detail link. |
| `ContactForm` | Shared inquiry/showing form and success/error states. |
| `MortgageCalculator` | Calculator inputs, estimate/breakdown, reset, and disclaimer. |
| `Pagination` | Previous/current/next navigation. |
| `CategoryCard` | Category-card component; no current call site was found. |
| `ScrollManager` | Hash/path scroll behavior; no current mount was found in the app/layout route tree. |

## Current Rust class inventory

The following inventory is from rendered Rust class attributes and class
directives. `category-*` and category-card `variant` values are dynamic.

| File | Classes |
| --- | --- |
| `components/category_card.rs` | `category-card`, `category-card-content`, `category-count`, `category-link`, dynamic `variant` |
| `components/contact_form.rs` | `contact-form`, `contact-intent-label`, `form-error`, `form-success`, `honeypot` |
| `components/layout.rs` | `btn`, `btn-secondary`, `container`, `favorites-count`, `footer-bottom`, `footer-contact`, `footer-container`, `footer-copyright`, `footer-document-links`, `footer-housing`, `footer-identity`, `footer-links`, `footer-office-address`, `footer-office-label`, `header-container`, `header-cta`, `header-phone-number`, `logo`, `main-nav`, `mobile-menu`, `mobile-menu-button`, `mobile-menu-sheet`, dynamic `mobile-menu-sheet-open`, `optional-brand-asset`, `saved-nav-link`, `site-footer`, `site-header` |
| `components/listings_card.rs` | `favorite-toggle`, `listing-card-city`, `listing-card-content`, `listing-card-details`, `listing-card-heading`, `listing-card-image`, `listing-card-link`, `listing-card-price`, `listing-image-label`, dynamic `listing-image-placeholder category-*`, `listing-photo-price` |
| `components/logo.rs` | `brand-lockup`, `brand-logo-lockup`, `brand-name`, `brand-tagline` |
| `components/mortgage_calculator.rs` | `admin-secondary`, `container`, `home-section-eyebrow`, `info-eyebrow`, `info-hero`, `mortgage-breakdown`, `mortgage-calculator`, `mortgage-disclaimer`, `mortgage-error`, `mortgage-example-note`, `mortgage-fields`, `mortgage-heading`, `mortgage-page-content`, `mortgage-reset`, `mortgage-total` |
| `components/pagination.rs` | `pagination`, `pagination-current`, `pagination-disabled`, `pagination-link` |
| `components/search_box.rs` | `property-search`, `search-button`, `search-field` |
| `pages/admin.rs` | `admin-account`, `admin-account-form`, `admin-account-grid`, `admin-account-heading`, `admin-actions`, `admin-calculator-form`, `admin-calculator-section`, `admin-check`, `admin-container`, `admin-content-links`, `admin-content-section`, `admin-dashboard`, `admin-eyebrow`, `admin-form`, `admin-heading`, `admin-help-grid`, `admin-help-section`, `admin-inline-actions`, `admin-leads-toolbar`, `admin-listing-form`, `admin-media-card`, `admin-media-grid`, `admin-media-section`, `admin-nav-action`, `admin-nav-heading`, `admin-notice`, `admin-overview`, `admin-page`, `admin-pagination`, `admin-panel`, `admin-password-field`, `admin-password-toggle`, `admin-permission-note`, `admin-photo-list`, `admin-photo-manager`, `admin-secondary`, `admin-sidebar`, `admin-summary-card`, `admin-summary-grid`, `admin-table`, `admin-table-wrap`, `admin-testimonials-section`, `admin-toolbar`, `admin-upload-dropzone`, `admin-upload-hint`, `admin-upload-selection`, `admin-upload-title`, `admin-wide`, `container`, `hero-button`, `is-active` |
| `pages/home.rs` | `consultation-card`, `consultation-contact`, `container`, `evaluation-address`, `evaluation-benefits`, `evaluation-card`, `home-action`, `home-action-grid`, `home-action-primary`, `home-action-secondary`, `home-action-section`, `home-actions`, `home-area-chip`, `home-area-list`, `home-areas`, `home-categories`, `home-category-card`, `home-category-grid`, `home-category-link`, `home-category-number`, `home-data-message`, `home-empty-state`, `home-eyebrow`, `home-featured`, `home-featured-grid`, `home-hero`, `home-hero-content`, `home-hero-pillars`, `home-hero-portrait`, `home-hero-wrapper`, `home-inline-button`, `home-intro`, `home-mortgage`, `home-office-note`, `home-page`, `home-search-section`, `home-search-wrap`, `home-section`, `home-section-eyebrow`, `home-section-heading`, `home-section-heading-row`, `home-testimonials`, `home-text-link`, `listing-grid`, `mortgage-example-note`, `testimonial-attribution`, `testimonial-card`, `testimonial-grid`, `testimonial-rating` |
| `pages/info.rs` | `about-area-section`, `about-content`, `about-service-links`, `contact-page-details`, `contact-page-form`, `contact-page-grid`, `container`, `hero-button`, `home-area-chip`, `home-area-list`, `info-actions`, `info-content`, `info-disclaimer`, `info-eyebrow`, `info-hero`, `info-page`, `info-secondary-link`, `info-step-card`, `info-step-grid` |
| `pages/listing.rs` | `category-*`, `container`, `data-loading`, `detail-agent-photo`, `detail-back`, `detail-body`, `detail-calculator`, `detail-category`, `detail-favorite`, `detail-form`, `detail-gallery-loading`, `detail-grid`, `detail-hero`, `detail-main`, `detail-price`, `detail-share`, `detail-side`, `detail-stats`, `favorite-toggle`, `gallery-control`, `gallery-counter`, `gallery-image-button`, `gallery-next`, `gallery-previous`, `hero-button`, `lightbox-close`, `lightbox-control`, `lightbox-counter`, `lightbox-next`, `lightbox-previous`, `listing-detail-page`, `listing-image-placeholder`, `listings-content`, `listings-empty-state`, `not-found-code`, `property-address`, `property-features`, `property-gallery`, `property-gallery-content`, `property-gallery-main`, `property-gallery-thumbnail`, `property-gallery-thumbnails`, `property-lightbox`, `side-link` |
| `pages/listings.rs` | `container`, `data-loading`, `hero-button`, `listing-grid`, `listings-content`, `listings-empty-state`, `listings-page`, `page-hero`, `results-count` |
| `pages/not_found.rs` | `container`, `not-found-button`, `not-found-code`, `not-found-content`, `not-found-page` |

## CSS-only selectors to re-check before removal

The stylesheet contains 184 distinct class selector names. A first-pass grep
found these class selectors without a corresponding current rendered Rust class
attribute/directive. They are candidates for removal after checking dynamic
class values and JS-created elements during implementation:

`about-portrait`, `agent-card`, `agent-photo`, `brand-container`,
`brand-logo-img`, `calculator-card`, `calculator-layout`, `calculator-result`,
`cards-grid`, `contact-card`, `contact-layout`, `detail-layout`,
`detail-sidebar`, `filter-bar`, `glass-card`, `home-categories-grid`,
`home-hero-banner-box`, `home-hero-banner-img`, `home-search-box`, `info-card`,
`inquiry-box`, `listing-badge`, `listing-card-media`, `listing-price`,
`listing-specs`, `listings-grid`, `property-detail-grid`, `property-price`,
`property-specs`, `search-bar`, `search-box`, `sticky-sidebar`, `summary-box`.

The scan also reported `mobile-menu-sheet-open` and `is-error`, but both are
live: the former is toggled by the Layout class directive and the latter is
toggled by `admin.js`. `sr-only` is an unused utility candidate rather than a
page-specific selector. `agent-photo` is also in a reveal.js selector list, but
no rendered element currently receives that class.

## Repeated selector blocks

An exact-selector scan found repeated declarations for:

- `body` (3), `button` (2), `input` (2), `select` (2), `textarea` (2),
  `h1` (3), `h2` (3), `h3` (3), `h4` (2), `.container` (5).
- `.header-cta` (4), `.admin-secondary` (2), `.admin-nav-action` (3),
  `.info-secondary-link` (2), `.pagination-link` (2),
  `.admin-nav-action:hover` (2), `.header-phone-number` (2).
- `.home-action` (5), `.home-area-chip` (2), `.listing-card-link` (2),
  `.home-action:hover` (2), `.home-area-chip:hover` (2),
  `.home-action-primary` (3).
- `.site-header` (3), `.header-container` (2), `.brand-lockup` (2),
  `.brand-name` (4), `.brand-tagline` (3), `.main-nav` (3),
  `.main-nav a` (3), `.mobile-menu` (3).
- `.home-hero` (8), `.page-hero` (2), `.info-hero` (2),
  `.home-hero-wrapper` (6), `.home-hero-banner-box` (4),
  `.home-hero-banner-img` (2), `.home-hero-content` (5),
  `.home-eyebrow` (3), `.home-section-eyebrow` (3),
  `.info-eyebrow` (2), `.home-intro` (4), `.home-actions` (6),
  `.home-section` (4), `.home-section-heading` (2),
  `.home-section-heading-row` (3), `.listing-card` (2),
  `.contact-card` (2), `.site-footer` (3), `.footer-container` (3).
- `.listing-card-media` (4), `.listing-card-media img` (2),
  `.sticky-sidebar` (2), `.agent-card` (3), `.inquiry-box` (3).

Some repeats are responsive overrides, but there are also late global
overrides that replace earlier token values or component properties. The full
file has 1,535 lines (39,894 bytes), several overlapping redesign sections, and
multiple media-query clusters; it is not one coherent design system.

## Conflicts and visual findings

- **Fonts:** Inter is only named as a fallback stack; there is no `@font-face`,
  font import, font stylesheet link, or self-hosted font in the current CSS or
  shell. Headings name Playfair Display/Cormorant Garamond without loading either.
  The resulting serif fallback explains the Times-like rendering. There are no
  width/height font asset checks to perform yet.
- **Theme tokens:** The stylesheet defines `:root` more than once. The initial
  pearl/navy/gold values are replaced by an editorial charcoal/navy set and
  later by a near-black/alternate-gold set. Several components also use literal
  colors unrelated to the requested tokens.
- **Header:** Fixed positioning, heights, opacity, blur and colors are changed
  in multiple blocks. Current nav text is 13px, below the requested 14–15px.
  The call CTA is hidden below 640px. Mobile navigation is a signal-controlled
  floating panel, not the requested full-width action sheet.
- **Brand:** `Logo` only renders text; the inline house mark is absent. The
  footer currently has three columns and does not render the eXp logo. The
  public assets include `/brand/exp-logo.jpg`; no blue PNG was found in the
  provided asset inventory.
- **Home:** Rust renders the portrait in the hero and has no banner figure;
  `.home-hero-banner-*` CSS rules are unused. The shared search currently shows
  City, type, min price, max price, and bedrooms together. Category cards and
  live testimonials are also present. The requested home redesign can retain
  current page data/copy while changing its visual arrangement.
- **Forms/buttons:** Global controls and labels vary in size and do not enforce
  the requested 48px/16px minimum system. Actions use several parallel class
  families (`hero-button`, `home-action`, `btn`, `admin-secondary`, etc.) with
  different heights, corner radii, colors, and hover behavior.
- **Cards/layout:** Legacy glass cards and later flat/editorial overrides both
  remain. Card radii range from 2–24px or are reset to 3px; grids and widths
  diverge across page-specific and late override blocks.
- **Buy/sell:** Steps are a plain grid of cards, not the requested numbered
  timeline/aside layout. There is no sticky contact action bar.
- **Mortgage:** Calculation and validation are already implemented in the Rust
  component; the visible form is a flat input set and result markup does not
  yet have the requested two-column grouped form/result-card presentation.
- **Footer:** Existing markup contains identity, service links, contact and
  housing text, but only three grid children. The copyright text is currently
  styled at 0.8rem (12.8px), below the requested minimum. The provided
  brokerage string and address source currently differ from the approved facts
  in the design request; `brand.rs` is outside the permitted edit scope.
- **Routes/content gaps:** No legal page components or explicit 500 component
  were found. Existing guides are PDF links; the buyer/seller pages do not
  render guide accordions. Do not invent content to fill these gaps without
  authorization.

## Inline styling and shell constraints

- No Rust `style=` attributes were found in the rendered pages/components.
- `shell.rs` has an inline `<style>` block with global `!important` rules
  affecting the logo, header stacking/clickability, and closed mobile menu.
  The shell also includes `HydrationScripts`; it must not be changed as part of
  this visual work except for permitted font links/meta tags.
- `reveal.js` sets dynamic inline custom properties `--d`, `--mx`, and `--my`,
  and temporarily applies inline styles to its clipboard fallback element.
  These are JavaScript-owned runtime styles, not Rust inline style attributes.
- `calculator.js`, `favorites.js`, `admin.js`, and `reveal.js` are existing
  behavior contracts and are out of scope for phase 0.

## JavaScript DOM contracts — IDs

IDs referenced by JavaScript (including `querySelector('#…')` selectors):

- `admin.js`: `admin-account`, `admin-account-email`, `admin-add-property`,
  `admin-calculator-form`, `admin-calculators`, `admin-cancel-edit`,
  `admin-content`, `admin-dashboard`, `admin-email-form`, `admin-form-title`,
  `admin-help`, `admin-inquiries`, `admin-leads`, `admin-listing-form`,
  `admin-listings`, `admin-listings-next`, `admin-listings-page`,
  `admin-listings-pagination`, `admin-listings-previous`, `admin-login-form`,
  `admin-login-panel`, `admin-logout`, `admin-media`,
  `admin-nav-add-property`, `admin-nav-logout`, `admin-notice`,
  `admin-overview`, `admin-password-form`, `admin-photo-list`,
  `admin-photo-manager`, `admin-photo-progress`, `admin-photo-retry`,
  `admin-photo-upload`, `admin-properties`,
  `admin-testimonial-cancel-edit`, `admin-testimonial-form`,
  `admin-testimonial-form-title`, `admin-testimonials`,
  `admin-upload-dropzone`, `admin-upload-selection`, `admin-shell`,
  `admin-account-email`.
- `calculator.js`: `mortgage-title`, `mortgage-price`,
  `mortgage-down-percent`, `mortgage-rate`, `mortgage-term`, `mortgage-tax`,
  `mortgage-insurance`, `mortgage-hoa`.
- `favorites.js`: `favorites-count`, `saved-properties-results`,
  `saved-properties-empty`.
- `reveal.js`: `contact-intent`.

`admin-account-email` is listed once above; JavaScript reads/writes it more than
once. Other element IDs in `admin.js` are also looked up through a string-keyed
summary map; the IDs in the source markup (`admin-total-properties`,
`admin-active-listings`, `admin-pending-listings`, `admin-sold-listings`,
`admin-draft-properties`, `admin-inactive-properties`,
`admin-total-inquiries`, `admin-recent-inquiries`) must remain unchanged.

## JavaScript DOM contracts — data attributes

- `admin.js`: `data-admin-target`, `data-admin-target-button`,
  `data-cover-image-url` (read through `dataset.coverImageUrl`),
  `data-password-toggle`.
- `calculator.js`: `data-user-edited`.
- `favorites.js`: `data-favorite-id`, `data-lightbox-next`,
  `data-lightbox-previous`, `data-property-id`, `data-share-property`.
- `reveal.js`: `data-copy-value`, `data-rv`.

These are not styling-only hooks. Preserve them and their associated IDs,
`name` values, and form semantics during subsequent visual phases.
