CREATE TABLE mcp_policy (
    singleton boolean PRIMARY KEY DEFAULT true CHECK (singleton),
    enabled boolean NOT NULL DEFAULT true
);
INSERT INTO mcp_policy DEFAULT VALUES;

CREATE TABLE mcp_connections (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    name text NOT NULL,
    scopes text[] NOT NULL,
    redirect_uri text,
    enabled boolean NOT NULL DEFAULT true,
    version bigint NOT NULL DEFAULT 1,
    daily_limit integer NOT NULL CHECK (daily_limit BETWEEN 0 AND 1000),
    report_actions text[] NOT NULL DEFAULT '{}',
    report_categories text[] NOT NULL DEFAULT '{}',
    expires_at timestamptz NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    last_used_at timestamptz,
    rate_minute timestamptz,
    rate_count integer NOT NULL DEFAULT 0
);

CREATE TABLE mcp_credentials (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    connection_id uuid NOT NULL REFERENCES mcp_connections ON DELETE CASCADE,
    version bigint NOT NULL,
    scopes text[] NOT NULL,
    family text NOT NULL,
    access_hash text NOT NULL UNIQUE,
    refresh_hash text UNIQUE,
    resource text NOT NULL,
    expires_at timestamptz NOT NULL,
    refresh_expires_at timestamptz,
    revoked boolean NOT NULL DEFAULT false,
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX mcp_credentials_family ON mcp_credentials(family);
CREATE INDEX mcp_credentials_connection ON mcp_credentials(connection_id, created_at DESC);

CREATE TABLE mcp_consents (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    connection_id uuid NOT NULL REFERENCES mcp_connections ON DELETE CASCADE,
    version bigint NOT NULL,
    redirect_uri text NOT NULL,
    scopes text[] NOT NULL,
    challenge text NOT NULL,
    state text NOT NULL,
    resource text NOT NULL,
    code_hash text UNIQUE,
    status text NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','approved','denied','consumed')),
    expires_at timestamptz NOT NULL
);
CREATE INDEX mcp_consents_expiry ON mcp_consents(expires_at);

CREATE TABLE mcp_calls (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    connection_id uuid NOT NULL REFERENCES mcp_connections ON DELETE CASCADE,
    credential_id uuid NOT NULL REFERENCES mcp_credentials,
    tool text NOT NULL,
    request_key text,
    args_hash text,
    status integer NOT NULL,
    result jsonb,
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE(connection_id, request_key)
);
CREATE INDEX mcp_calls_usage ON mcp_calls(connection_id, created_at DESC);

CREATE TABLE mcp_rate (
    connection_id uuid PRIMARY KEY REFERENCES mcp_connections ON DELETE CASCADE,
    minute timestamptz NOT NULL,
    hits integer NOT NULL,
    last_used_at timestamptz NOT NULL DEFAULT now()
);
