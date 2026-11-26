CREATE TABLE token_profile_challenges (
    nonce uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    address text NOT NULL,
    wallet text NOT NULL,
    chain_id bigint NOT NULL,
    genesis_hash text NOT NULL,
    origin text NOT NULL,
    payload_hash text NOT NULL,
    expires_at timestamptz NOT NULL DEFAULT date_trunc('second',now()) + interval '10 minutes'
);
CREATE INDEX token_profile_challenges_expiry ON token_profile_challenges(expires_at);

CREATE TABLE token_profile_submissions (
    id uuid PRIMARY KEY,
    address text NOT NULL CHECK (address ~ '^0x[0-9a-f]{40}$'),
    wallet text NOT NULL CHECK (wallet ~ '^0x[0-9a-f]{40}$'),
    chain_id bigint NOT NULL,
    genesis_hash text NOT NULL,
    creation_tx_hash text,
    message text NOT NULL,
    signature text NOT NULL,
    authority text NOT NULL,
    proof_block_hash text NOT NULL,
    website text,
    description text,
    logo_png bytea CHECK (octet_length(logo_png) <= 2097152),
    status text NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','approved','rejected')),
    created_at timestamptz NOT NULL DEFAULT now(),
    reviewed_at timestamptz,
    approval_block_hash text,
    logo_submission_id uuid REFERENCES token_profile_submissions(id),
    CHECK (status='approved' OR logo_submission_id IS NULL),
    CHECK ((status='pending') = (reviewed_at IS NULL)),
    CHECK ((status='approved') = (approval_block_hash IS NOT NULL))
);
CREATE UNIQUE INDEX token_profile_one_pending
    ON token_profile_submissions(chain_id,genesis_hash,address) WHERE status='pending';
CREATE INDEX token_profile_approved
    ON token_profile_submissions(address,reviewed_at DESC,id DESC) WHERE status='approved';

-- The approval block binds publication to its canonical chain. A replacement
-- under review leaves the most recent canonical approval available.
CREATE VIEW approved_token_profiles AS
SELECT DISTINCT ON (s.address) s.address,s.website,s.description,s.logo_submission_id IS NOT NULL AS has_logo,
    s.id AS submission_id,s.logo_submission_id
FROM token_profile_submissions s
JOIN blocks b ON b.hash=s.approval_block_hash
WHERE s.status='approved'
    AND s.chain_id=(SELECT value::bigint FROM explorer_meta WHERE key='chain_id')
    AND s.genesis_hash=(SELECT value FROM explorer_meta WHERE key='genesis_hash')
    AND EXISTS (SELECT FROM explorer_meta WHERE key='data_mode' AND value='live')
ORDER BY s.address,s.reviewed_at DESC,s.id DESC;
