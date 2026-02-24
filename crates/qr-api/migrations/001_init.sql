CREATE TABLE IF NOT EXISTS qr_codes (
    id UUID PRIMARY KEY,
    code TEXT NOT NULL UNIQUE,
    destination_url TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS qr_events_raw (
    id BIGSERIAL PRIMARY KEY,
    code TEXT NOT NULL,
    ts TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    ip_hash TEXT,
    user_agent TEXT,
    referer TEXT
);

CREATE INDEX IF NOT EXISTS idx_qr_events_raw_code_ts ON qr_events_raw (code, ts DESC);
CREATE INDEX IF NOT EXISTS idx_qr_events_raw_code_ip ON qr_events_raw (code, ip_hash);
