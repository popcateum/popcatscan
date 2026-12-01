CREATE TABLE admin_brand_assets (
    digest text PRIMARY KEY CHECK (digest ~ '^[0-9a-f]{64}$'),
    image bytea NOT NULL CHECK (octet_length(image) BETWEEN 1 AND 131072)
);
CREATE TABLE admin_brand_versions (
    revision bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    display_name text,
    currency_symbol text,
    site_logo text REFERENCES admin_brand_assets,
    chain_logo text REFERENCES admin_brand_assets,
    favicon text REFERENCES admin_brand_assets,
    actor text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);
INSERT INTO admin_brand_versions(actor) VALUES ('installation');
CREATE TABLE admin_policy (
    id integer PRIMARY KEY CHECK (id=1),
    revision bigint NOT NULL DEFAULT 1,
    profiles_enabled boolean NOT NULL DEFAULT true,
    logos_enabled boolean NOT NULL DEFAULT true,
    reports_enabled boolean NOT NULL DEFAULT true,
    retention_days integer NOT NULL DEFAULT 90 CHECK (retention_days BETWEEN 1 AND 730)
);
INSERT INTO admin_policy(id) VALUES (1);
CREATE TABLE admin_runtime (
    id integer PRIMARY KEY CHECK (id=1),
    revision bigint NOT NULL DEFAULT 1,
    rpc text NOT NULL DEFAULT 'default',
    confirmations bigint CHECK (confirmations BETWEEN 0 AND 65535),
    poll_seconds bigint CHECK (poll_seconds BETWEEN 1 AND 3600),
    start_block bigint CHECK (start_block>=0)
);
INSERT INTO admin_runtime(id) VALUES (1);
CREATE TABLE admin_runtime_status (
    service text PRIMARY KEY CHECK (service IN ('api','indexer')),
    revision bigint NOT NULL,
    rpc text NOT NULL,
    confirmations bigint,
    poll_seconds bigint,
    start_block bigint,
    error text,
    applied_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    seen_at timestamptz NOT NULL DEFAULT clock_timestamp()
);
CREATE TABLE admin_setting_changes (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    operation text NOT NULL,
    actor text NOT NULL,
    previous jsonb NOT NULL,
    published jsonb NOT NULL,
    created_at timestamptz NOT NULL DEFAULT clock_timestamp()
);
