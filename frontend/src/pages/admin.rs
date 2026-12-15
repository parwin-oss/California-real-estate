use leptos::prelude::*;
use leptos_meta::Meta;

use crate::{brand, components::logo::Logo};

#[component]
pub fn AdminPage() -> impl IntoView {
    view! {
        <Meta name="robots" content="noindex, nofollow"/>
        <div class="admin-page" id="admin-shell">
            <div class="container admin-container">
                <header class="admin-heading">
                    <Logo/>
                    <div class="admin-heading-copy">
                        <p class="admin-eyebrow">"PRIVATE OFFICE · GREATER SACRAMENTO"</p>
                        <h1>"Executive dashboard"</h1>
                        <p>"A considered view of your properties, clients, and next steps."</p>
                    </div>
                    <span class="admin-secure-mark">"PRIVATE · SECURE"</span>
                </header>
                <p class="admin-notice" id="admin-notice" role="status" aria-live="polite"></p>
                <section id="admin-login-panel" class="admin-panel">
                    <p class="admin-eyebrow">"WELCOME BACK"</p>
                    <h2>"Your office, at a glance."</h2>
                    <p class="admin-login-intro">"Sign in to manage your California property portfolio and client relationships."</p>
                    <form id="admin-login-form" class="admin-form">
                        <label>"Administrator email"<input type="email" name="email" placeholder="Homes.ahmadi@gmail.com" autocomplete="username" required/></label>
                        <label>"Password"<input type="password" name="password" placeholder="Password" autocomplete="current-password" required/></label>
                        <button class="hero-button" type="submit">"Sign in securely"</button>
                    </form>
                    <p class="admin-login-footnote">{format!("{} · CalDRE# {}", brand::BROKERAGE_NAME, brand::AGENT_DRE)}</p>
                </section>
                <section id="admin-dashboard" class="admin-dashboard" hidden>
                    <nav class="admin-sidebar" aria-label="Dashboard navigation">
                        <p class="admin-nav-heading">"Navigation"</p>
                        <a href="#admin-overview" data-admin-target="overview" class="is-active">"Overview"</a>
                        <p class="admin-nav-heading">"Property Management"</p>
                        <a href="#admin-properties" data-admin-target="properties">"All Properties"</a>
                        <button id="admin-nav-add-property" class="admin-nav-action" type="button">"Add New Property"</button>
                        <p class="admin-nav-heading">"Customer Management"</p>
                        <a href="#admin-inquiries" data-admin-target="inquiries">"Inquiries & Showing Requests"</a>
                        <p class="admin-nav-heading">"Website"</p>
                        <a href="#admin-calculators" data-admin-target="calculators">"Calculator Management"</a>
                        <a href="#admin-content" data-admin-target="content">"Homepage & Agent Profile"</a>
                        <a href="#admin-testimonials" data-admin-target="testimonials">"Testimonials"</a>
                        <a href="#admin-media" data-admin-target="media">"Media Management"</a>
                        <p class="admin-nav-heading">"Account"</p>
                        <a href="#admin-account" data-admin-target="account">"Profile & Security"</a>
                        <a href="#admin-help" data-admin-target="help">"Admin Help & Quick Guide"</a>
                        <button id="admin-nav-logout" class="admin-nav-action" type="button">"Logout"</button>
                    </nav>
                    <section id="admin-overview" class="admin-overview" aria-labelledby="admin-overview-title">
                        <h2 id="admin-overview-title">"Overview"</h2>
                        <div class="admin-summary-grid">
                            <article class="admin-summary-card"><span>"Portfolio volume"</span><strong id="admin-portfolio-volume">"—"</strong><small>"Combined asking prices"</small></article>
                            <article class="admin-summary-card"><span>"Active properties"</span><strong id="admin-active-listings">"—"</strong><small>"Currently on the market"</small></article>
                            <article class="admin-summary-card"><span>"Pending & sold"</span><strong id="admin-pending-sold">"—"</strong><small>"In transaction or completed"</small></article>
                            <article class="admin-summary-card"><span>"Featured estates"</span><strong id="admin-featured-listings">"—"</strong><small>"Curated for the website"</small></article>
                            <article class="admin-summary-card"><span>"New inquiries"</span><strong id="admin-new-inquiries">"—"</strong><small>"Awaiting a first response"</small></article>
                        </div>
                    </section>
                    <div id="admin-properties" class="admin-toolbar">
                        <div>
                            <p class="admin-eyebrow">"THE PORTFOLIO"</p>
                            <h2>"Property inventory"</h2>
                        </div>
                        <button id="admin-logout" class="admin-secondary" type="button">"Sign out"</button>
                    </div>
                    <div class="admin-toolbar admin-inline-actions">
                        <span>"Changes are saved to the live property database."</span>
                        <button id="admin-add-property" class="hero-button" type="button">"Add property"</button>
                    </div>
                    <div id="admin-portfolio-filters" class="admin-portfolio-filters" aria-label="Filter portfolio">
                        <label>"Search portfolio"
                            <input id="admin-property-search" type="search" placeholder="Property, city, or address"/>
                        </label>
                        <label>"Status"
                            <select id="admin-property-status">
                                <option value="all">"All statuses"</option>
                                <option value="active">"Active"</option>
                                <option value="pending">"Pending"</option>
                                <option value="sold">"Sold"</option>
                                <option value="hidden">"Hidden"</option>
                            </select>
                        </label>
                    </div>
                    <form id="admin-listing-form" class="admin-form admin-listing-form" hidden>
                        <input type="hidden" name="id"/>
                        <h3 id="admin-form-title">"Add a property"</h3>
                        <label>"Title"<input name="title" maxlength="200" required/></label>
                        <label>"Slug (optional)"<input name="slug" maxlength="180"/></label>
                        <label>"MLS number (optional)"<input name="mls_number" maxlength="80"/></label>
                        <label>"City"<input name="city" maxlength="120" required/></label>
                        <label>"Address (optional)"<input name="address" maxlength="300"/></label>
                        <label>"State (optional)"<input name="state" value="CA" maxlength="80"/></label>
                        <label>"Postal code"<input name="postal_code" maxlength="20"/></label>
                        <label>"Category"
                            <select name="category">
                                <option value="single-family">"Single Family"</option>
                                <option value="multi-family">"Apartments"</option>
                                <option value="condos">"Condos"</option>
                                <option value="land">"Land"</option>
                            </select>
                        </label>
                        <label>"Price (USD, optional)"<input name="price" type="number" min="0"/></label>
                        <label>"Bedrooms (optional)"<input name="bedrooms" type="number" min="0"/></label>
                        <label>"Bathrooms (optional)"<input name="bathrooms" type="number" min="0" step="0.5"/></label>
                        <label>"Area (sq ft, optional)"<input name="sqft" type="number" min="0"/></label>
                        <label>"Lot size (sq ft, optional)"<input name="lot_size_sqft" type="number" min="0"/></label>
                        <label>"Year built (optional)"<input name="year_built" type="number" min="1700" max="2200"/></label>
                        <label class="admin-wide">"Description"<textarea name="description" rows="5" maxlength="10000"></textarea></label>
                        <label class="admin-wide">"Additional features"<textarea name="features" rows="3" maxlength="50000" placeholder="Separate features with commas or line breaks. Optional tours and image URLs can be added in Property Media."></textarea></label>
                        <label class="admin-check"><input name="is_featured" type="checkbox"/> "Feature this property"</label>
                        <label>"Listing status"
                            <select name="status">
                                <option value="active">"Active"</option>
                                <option value="pending">"Pending"</option>
                                <option value="sold">"Sold"</option>
                                <option value="hidden">"Hidden"</option>
                            </select>
                        </label>
                        <div class="admin-photo-manager admin-wide" id="admin-photo-manager" hidden>
                            <div class="admin-media-studio-heading">
                                <p class="admin-eyebrow">"PROPERTY MEDIA"</p>
                                <h4>"The visual story"</h4>
                                <p>"Upload, arrange, or add secure image URLs. Choose a primary image for the listing cover."</p>
                            </div>
                            <label class="admin-upload-dropzone" id="admin-upload-dropzone">
                                <span class="admin-upload-title">"Drop property photos here or choose files"</span>
                                <span class="admin-upload-hint">"JPEG, PNG, or WebP · up to 15 MB each"</span>
                                <input
                                    id="admin-photo-upload"
                                    type="file"
                                    accept="image/*"
                                    multiple
                                    aria-label="Choose multiple property photos"
                                />
                            </label>
                            <p class="admin-upload-selection" id="admin-upload-selection" aria-live="polite"></p>
                            <button id="admin-photo-retry" class="admin-secondary" type="button" hidden>"Retry unsent photos"</button>
                            <progress id="admin-photo-progress" max="100" value="0" hidden></progress>
                            <div id="admin-photo-list" class="admin-photo-list"></div>
                            <div class="admin-media-url-entry">
                                <label>"Add a photo by URL"
                                    <input id="admin-photo-url-entry" type="url" inputmode="url" placeholder="https://…" autocomplete="url"/>
                                </label>
                                <button id="admin-add-photo-url" class="admin-secondary" type="button">"Add photo URL"</button>
                            </div>
                            <div id="admin-photo-url-previews" class="admin-media-url-grid" aria-live="polite"></div>
                            <div class="admin-media-divider"></div>
                            <div class="admin-media-studio-heading">
                                <p class="admin-eyebrow">"MOVING IMAGE"</p>
                                <h4>"Video & virtual tours"</h4>
                                <p>"Add MP4 uploads or secure YouTube, Vimeo, and MP4 links. A preview is shown before saving."</p>
                            </div>
                            <label class="admin-upload-dropzone admin-video-upload">
                                <span class="admin-upload-title">"Choose MP4 video files"</span>
                                <span class="admin-upload-hint">"MP4 · up to 100 MB each"</span>
                                <input id="admin-video-upload" type="file" accept="video/mp4,.mp4" multiple aria-label="Choose multiple MP4 property videos"/>
                            </label>
                            <p id="admin-video-upload-selection" class="admin-upload-selection" aria-live="polite"></p>
                            <div class="admin-media-url-entry">
                                <label>"Add a video or virtual tour URL"
                                    <input id="admin-video-url-entry" type="url" inputmode="url" placeholder="https://…" autocomplete="url"/>
                                </label>
                                <button id="admin-add-video-url" class="admin-secondary" type="button">"Add video URL"</button>
                            </div>
                            <div id="admin-video-url-previews" class="admin-media-url-grid admin-video-preview-grid" aria-live="polite"></div>
                        </div>
                        <div class="admin-actions admin-wide">
                            <button class="hero-button" type="submit">"Save property"</button>
                            <button id="admin-cancel-edit" class="admin-secondary" type="button">"Cancel"</button>
                        </div>
                    </form>
                    <div id="admin-listings-wrap" class="admin-table-wrap">
                        <table class="admin-table admin-listings-table">
                            <thead><tr><th>"Photo"</th><th>"Property"</th><th>"Address"</th><th>"Price"</th><th>"Type"</th><th>"Status"</th><th>"Featured"</th><th>"Actions"</th></tr></thead>
                            <tbody id="admin-listings"></tbody>
                        </table>
                    </div>
                    <nav id="admin-listings-pagination" class="admin-pagination" aria-label="Property pages" hidden>
                        <button id="admin-listings-previous" class="admin-secondary" type="button">"Previous"</button>
                        <span id="admin-listings-page" aria-live="polite"></span>
                        <button id="admin-listings-next" class="admin-secondary" type="button">"Next"</button>
                    </nav>
                    <div id="admin-inquiries" class="admin-toolbar admin-leads-toolbar">
                        <div>
                            <p class="admin-eyebrow">"CLIENT RELATIONSHIPS"</p>
                            <h2>"Client inquiry inbox"</h2>
                        </div>
                        <a class="admin-secondary" href="/api/v1/admin/leads.csv">"Download CSV"</a>
                    </div>
                    <div id="admin-crm-filters" class="admin-crm-filters" role="group" aria-label="Filter client inquiries">
                        <button type="button" class="admin-filter-tab is-active" data-lead-filter="all">"All"</button>
                        <button type="button" class="admin-filter-tab" data-lead-filter="new">"New"</button>
                        <button type="button" class="admin-filter-tab" data-lead-filter="contacted">"Contacted"</button>
                        <button type="button" class="admin-filter-tab" data-lead-filter="in_progress">"Tour Scheduled"</button>
                        <button type="button" class="admin-filter-tab" data-lead-filter="closed">"Closed"</button>
                        <span id="admin-lead-count" aria-live="polite"></span>
                    </div>
                    <div id="admin-inquiries-wrap" class="admin-table-wrap">
                        <table class="admin-table">
                            <thead><tr><th>"Received"</th><th>"Contact"</th><th>"Message"</th><th>"Intent / Property"</th><th>"Status"</th><th>"Update"</th></tr></thead>
                            <tbody id="admin-leads"></tbody>
                        </table>
                    </div>
                    <section id="admin-calculators" class="admin-calculator-section">
                        <div class="admin-account-heading">
                            <p class="admin-eyebrow">"Website Content · Calculators"</p>
                            <h2>"Mortgage Calculator"</h2>
                            <p>"Control visibility and safe default values. Calculation formulas remain fixed."</p>
                        </div>
                        <form id="admin-calculator-form" class="admin-form admin-calculator-form">
                            <input type="hidden" name="calculator_key" value="mortgage"/>
                            <label class="admin-wide">"Calculator title"<input name="title" maxlength="160" required/></label>
                            <label class="admin-wide">"Description"<textarea name="description" rows="3" maxlength="1000" required></textarea></label>
                            <label class="admin-check"><input name="enabled" type="checkbox"/> "Visible on the website"</label>
                            <label>"Section position"<input name="position" type="number" min="0" max="100" step="1"/></label>
                            <label>"Default home price (USD)"<input name="default_home_price" type="number" min="0" step="1000"/></label>
                            <label>"Default down payment (%)"<input name="default_down_payment_percent" type="number" min="0" max="100" step="0.1"/></label>
                            <label>"Default interest rate (%)"<input name="default_interest_rate" type="number" min="0" max="30" step="0.01"/></label>
                            <label>"Default loan term (years)"<input name="default_term_years" type="number" min="1" max="40" step="1"/></label>
                            <label>"Annual property tax (USD)"<input name="default_property_tax" type="number" min="0" step="100"/></label>
                            <label>"Annual insurance (USD)"<input name="default_insurance" type="number" min="0" step="100"/></label>
                            <label>"Monthly HOA (USD)"<input name="default_hoa" type="number" min="0" step="25"/></label>
                            <div class="admin-actions admin-wide">
                                <button class="hero-button" type="submit">"Save calculator settings"</button>
                            </div>
                        </form>
                    </section>
                    <section id="admin-content" class="admin-content-section">
                        <div class="admin-account-heading">
                            <p class="admin-eyebrow">"Website Content"</p>
                            <h2>"Homepage, Services & Agent Profile"</h2>
                        </div>
                        <p>"Current homepage, service pages, agent profile, contact details, and footer come from the verified brand configuration in the application. This release preserves the existing copy and provides safe database management for listings, images, testimonials, calculator defaults, and account settings. No unverified content has been invented."</p>
                        <div class="admin-content-links">
                            <a class="admin-secondary" href="#admin-properties" data-admin-target="properties">"Manage Properties"</a>
                            <a class="admin-secondary" href="#admin-calculators" data-admin-target="calculators">"Manage Calculators"</a>
                            <a class="admin-secondary" href="#admin-account" data-admin-target="account">"Manage Agent Account"</a>
                        </div>
                    </section>
                    <section id="admin-account" class="admin-account">
                        <div class="admin-account-heading">
                            <h2>"Account Settings"</h2>
                            <p>"Manage your signed-in administrator account."</p>
                        </div>
                        <div class="admin-account-grid">
                            <form id="admin-email-form" class="admin-form admin-account-form">
                                <h3>"Change Email"</h3>
                                <label class="admin-wide">"Current Email"<input id="admin-account-email" type="email" readonly/></label>
                                <label class="admin-wide">"New Email"<input name="new_email" type="email" autocomplete="email" maxlength="254" required/></label>
                                <label class="admin-wide">"Current Password"
                                    <span class="admin-password-field">
                                        <input name="current_password" type="password" autocomplete="current-password" required/>
                                        <button class="admin-password-toggle" type="button" data-password-toggle>"Show"</button>
                                    </span>
                                </label>
                                <button class="hero-button" type="submit">"Save Email Changes"</button>
                            </form>
                            <form id="admin-password-form" class="admin-form admin-account-form">
                                <h3>"Change Password"</h3>
                                <label class="admin-wide">"Current Password"
                                    <span class="admin-password-field">
                                        <input name="current_password" type="password" autocomplete="current-password" required/>
                                        <button class="admin-password-toggle" type="button" data-password-toggle>"Show"</button>
                                    </span>
                                </label>
                                <label class="admin-wide">"New Password"
                                    <span class="admin-password-field">
                                        <input name="new_password" type="password" autocomplete="new-password" minlength="12" maxlength="128" required/>
                                        <button class="admin-password-toggle" type="button" data-password-toggle>"Show"</button>
                                    </span>
                                </label>
                                <label class="admin-wide">"Confirm New Password"
                                    <span class="admin-password-field">
                                        <input name="confirm_password" type="password" autocomplete="new-password" minlength="12" maxlength="128" required/>
                                        <button class="admin-password-toggle" type="button" data-password-toggle>"Show"</button>
                                    </span>
                                </label>
                                <button class="hero-button" type="submit">"Update Password"</button>
                            </form>
                        </div>
                    </section>
                    <section id="admin-testimonials" class="admin-testimonials-section">
                        <div class="admin-toolbar admin-leads-toolbar">
                            <h2>"Testimonials"</h2>
                        </div>
                        <p class="admin-permission-note">"Only publish a testimonial with the client's permission."</p>
                        <form id="admin-testimonial-form" class="admin-form admin-listing-form">
                            <input type="hidden" name="id"/>
                            <h3 id="admin-testimonial-form-title">"Add a testimonial"</h3>
                            <label>"Display name"<input name="name" maxlength="120" required/></label>
                            <label>"City (optional)"<input name="city" maxlength="120"/></label>
                            <label class="admin-wide">"Testimonial text"<textarea name="text" rows="4" maxlength="5000" required></textarea></label>
                            <label>"Rating (optional)"
                                <select name="rating">
                                    <option value="">"Not provided"</option>
                                    <option value="1">"1"</option>
                                    <option value="2">"2"</option>
                                    <option value="3">"3"</option>
                                    <option value="4">"4"</option>
                                    <option value="5">"5"</option>
                                </select>
                            </label>
                            <label>"Source (optional)"<input name="source" maxlength="80" placeholder="Google, Zillow, Direct"/></label>
                            <label class="admin-wide">"Source URL (optional)"<input name="source_url" type="url" maxlength="2048"/></label>
                            <label class="admin-check"><input name="consent_given" type="checkbox"/> "Client permission received"</label>
                            <label class="admin-check"><input name="approved" type="checkbox"/> "Approved for public display"</label>
                            <div class="admin-actions admin-wide">
                                <button class="hero-button" type="submit">"Save testimonial"</button>
                                <button id="admin-testimonial-cancel-edit" class="admin-secondary" type="button" hidden>"Cancel edit"</button>
                            </div>
                        </form>
                        <div class="admin-table-wrap">
                            <table class="admin-table">
                                <thead><tr><th>"Client"</th><th>"Story"</th><th>"Permission"</th><th>"Approved"</th><th>"Actions"</th></tr></thead>
                                <tbody id="admin-testimonials"></tbody>
                            </table>
                        </div>
                    </section>
                    <section id="admin-media" class="admin-media-section">
                        <div class="admin-account-heading">
                            <p class="admin-eyebrow">"Media Management"</p>
                            <h2>"Property & Website Media"</h2>
                            <p>"Manage property photos through each listing. Existing brand assets are listed for verification."</p>
                        </div>
                        <div class="admin-media-grid">
                            <article class="admin-media-card"><h3>"Property Photos"</h3><p>"Upload, replace, reorder, and set covers for each property."</p><button class="admin-secondary" type="button" data-admin-target-button="properties">"Manage Property Photos"</button></article>
                            <article class="admin-media-card"><h3>"Agent Photo"</h3><p>"Current asset: /brand/agent-portrait.jpg"</p><img src="/brand/agent-portrait.jpg" alt="Current agent portrait"/></article>
                            <article class="admin-media-card"><h3>"Website Logo"</h3><p>"The official eXp Realty mark is paired with the Najaf Ali Ahmadi editorial wordmark across the site."</p></article>
                        </div>
                    </section>
                    <section id="admin-help" class="admin-help-section">
                        <div class="admin-account-heading">
                            <p class="admin-eyebrow">"Employer Quick Guide"</p>
                            <h2>"Where should I manage this?"</h2>
                        </div>
                        <div class="admin-help-grid">
                            <article><h3>"Add or edit a property"</h3><p>"Property Management → All Properties or Add New Property."</p></article>
                            <article><h3>"Change property photos"</h3><p>"Property Management → All Properties → Edit → Property Photographs."</p></article>
                            <article><h3>"Review customer messages"</h3><p>"Customer Management → Inquiries & Showing Requests."</p></article>
                            <article><h3>"Manage calculator defaults"</h3><p>"Website → Calculator Management → Mortgage Calculator."</p></article>
                            <article><h3>"Manage testimonials"</h3><p>"Website → Testimonials. Publish only with client permission."</p></article>
                            <article><h3>"Change email or password"</h3><p>"Account → Profile & Security."</p></article>
                        </div>
                    </section>
                </section>
            </div>
        </div>
        <script src="/admin.js" defer></script>
    }
}
