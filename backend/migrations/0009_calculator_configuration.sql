CREATE TABLE IF NOT EXISTS calculator_configs (
    id BIGSERIAL PRIMARY KEY,
    calculator_key VARCHAR(80) NOT NULL UNIQUE,
    title VARCHAR(160) NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    enabled BOOLEAN NOT NULL DEFAULT TRUE,
    position INTEGER NOT NULL DEFAULT 0,
    default_home_price BIGINT NOT NULL DEFAULT 500000 CHECK (default_home_price >= 0),
    default_down_payment_percent REAL NOT NULL DEFAULT 20 CHECK (default_down_payment_percent >= 0 AND default_down_payment_percent <= 100),
    default_interest_rate REAL NOT NULL DEFAULT 6.5 CHECK (default_interest_rate >= 0 AND default_interest_rate <= 30),
    default_term_years INTEGER NOT NULL DEFAULT 30 CHECK (default_term_years >= 1 AND default_term_years <= 40),
    default_property_tax BIGINT NOT NULL DEFAULT 0 CHECK (default_property_tax >= 0),
    default_insurance BIGINT NOT NULL DEFAULT 0 CHECK (default_insurance >= 0),
    default_hoa BIGINT NOT NULL DEFAULT 0 CHECK (default_hoa >= 0),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO calculator_configs (
    calculator_key, title, description, enabled, position,
    default_home_price, default_down_payment_percent, default_interest_rate,
    default_term_years, default_property_tax, default_insurance, default_hoa
) VALUES (
    'mortgage',
    'Mortgage Calculator',
    'Estimate principal, interest, taxes, insurance, HOA fees, PMI, and total loan interest. Results are estimates only.',
    TRUE,
    10,
    500000,
    20,
    6.5,
    30,
    0,
    0,
    0
) ON CONFLICT (calculator_key) DO NOTHING;

CREATE INDEX IF NOT EXISTS idx_calculator_configs_enabled_position
ON calculator_configs (enabled, position);
