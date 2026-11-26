CREATE TABLE contract_verification_jobs (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    address text NOT NULL CHECK (address ~ '^0x[0-9a-f]{40}$'),
    compiler text NOT NULL,
    target text NOT NULL,
    fingerprint text NOT NULL,
    compiler_input jsonb,
    status text NOT NULL DEFAULT 'queued' CHECK (status IN ('queued','running','verified','failed')),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    lease uuid,
    code_hash text,
    message text
);
CREATE INDEX contract_verification_pending ON contract_verification_jobs(created_at)
    WHERE status IN ('queued','running');
CREATE UNIQUE INDEX contract_verification_dedup ON contract_verification_jobs(fingerprint)
    WHERE status IN ('queued','running');
CREATE INDEX contract_verification_expiry ON contract_verification_jobs(updated_at)
    WHERE status IN ('verified','failed');
