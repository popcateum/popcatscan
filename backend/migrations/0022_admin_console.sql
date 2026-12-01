CREATE TABLE admin_users (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    login text NOT NULL UNIQUE,
    role text NOT NULL CHECK (role IN ('owner','reviewer','viewer')),
    enabled boolean NOT NULL DEFAULT true,
    salt bytea NOT NULL,
    password_hash bytea NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE TABLE admin_sessions (
    digest bytea PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES admin_users(id),
    expires timestamptz NOT NULL
);
CREATE INDEX ON admin_sessions(user_id);
CREATE TABLE admin_invitations (
    digest bytea PRIMARY KEY, role text NOT NULL CHECK(role IN ('owner','reviewer','viewer')),
    issuer text NOT NULL, expires timestamptz NOT NULL
);
CREATE TABLE admin_login_limits (
    bucket smallint PRIMARY KEY, attempts integer NOT NULL, until_time timestamptz NOT NULL
);
CREATE TABLE admin_audit (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY, actor text NOT NULL, operation text NOT NULL,
    subject text NOT NULL DEFAULT '', status text NOT NULL, reason text NOT NULL DEFAULT '',
    occurred_at timestamptz NOT NULL DEFAULT clock_timestamp()
);
CREATE INDEX ON admin_audit(occurred_at DESC);
ALTER TABLE token_profile_submissions
    ADD COLUMN review_version integer NOT NULL DEFAULT 1,
    ADD COLUMN reviewed_by text, ADD COLUMN decision_reason text, ADD COLUMN review_proposal jsonb;
CREATE TABLE admin_profile_operations (
    actor text NOT NULL, request_key text NOT NULL, argument_hash text NOT NULL, result jsonb NOT NULL,
    PRIMARY KEY (actor,request_key)
);
CREATE TABLE admin_setting_proposals (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(), actor text NOT NULL,
    request_key text NOT NULL, operation text NOT NULL, arguments jsonb NOT NULL,
    reason text NOT NULL, status text NOT NULL DEFAULT 'pending',
    created_at timestamptz NOT NULL DEFAULT now(), decided_by text, decision_reason text,
    decided_at timestamptz, UNIQUE(actor,request_key)
);
