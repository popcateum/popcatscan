CREATE TABLE report_challenges (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    chain_id bigint NOT NULL, genesis text NOT NULL, wallet text NOT NULL,
    purpose text NOT NULL, digest text NOT NULL, message text NOT NULL,
    expires_at timestamptz NOT NULL
);
CREATE INDEX report_challenge_expiry ON report_challenges(expires_at);

CREATE TABLE report_cases (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    chain_id bigint NOT NULL, genesis text NOT NULL,
    kind text NOT NULL CHECK(kind IN ('token','collection','nft','contract')),
    address text NOT NULL, token_id text NOT NULL DEFAULT '', category text NOT NULL,
    status text NOT NULL DEFAULT 'open' CHECK(status IN ('open','reviewing','proposed','needs_info','resolved','dismissed')),
    version bigint NOT NULL DEFAULT 1,
    assignee text, lease_until timestamptz,
    snapshot jsonb NOT NULL, snapshot_image bytea, snapshot_mime text,
    proposal jsonb, action text, public_reason text, action_until timestamptz,
    created_at timestamptz NOT NULL DEFAULT now(), updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX report_active_case ON report_cases(chain_id, genesis, kind,address,token_id,category)
WHERE status IN ('open','reviewing','proposed','needs_info');
CREATE INDEX report_queue ON report_cases(chain_id,genesis,status,updated_at DESC);
CREATE INDEX report_target ON report_cases(chain_id,genesis,kind,address,token_id);

CREATE TABLE report_entries (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    case_id uuid NOT NULL REFERENCES report_cases(id),
    wallet text NOT NULL, digest text NOT NULL, email text, description text NOT NULL,
    evidence_url text, tx_hash text, block_number bigint, screenshot bytea,
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE(case_id,wallet,digest)
);
CREATE INDEX report_entries_wallet ON report_entries(wallet,created_at DESC);
CREATE INDEX report_entries_case ON report_entries(case_id);

CREATE TABLE report_events (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    case_id uuid NOT NULL REFERENCES report_cases(id), actor text NOT NULL,
    operation text NOT NULL, action text, reason text, version bigint NOT NULL, at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX report_event_case ON report_events(case_id,id);
CREATE TABLE report_operation_receipts (
    actor text NOT NULL, request_key text NOT NULL, digest text NOT NULL, result jsonb NOT NULL,
    PRIMARY KEY(actor,request_key)
);

-- Display restrictions are reversible and scoped to the source chain and individual asset.
CREATE VIEW report_overlays AS SELECT id AS case_id,kind,address,token_id,action,action_until
FROM report_cases WHERE action IN ('warn','hide_image','hide_link')
AND (action_until IS NULL OR action_until>now())
AND chain_id=(SELECT value::bigint FROM explorer_meta WHERE key='chain_id')
AND genesis=(SELECT value FROM explorer_meta WHERE key='genesis_hash');

-- This view supplies public asset lists, search and logo endpoints. Preserve the original
-- approval view for historical provenance and subsequent logo inheritance.
CREATE VIEW visible_token_profiles AS SELECT p.address,
    CASE WHEN f.hide_link THEN NULL ELSE p.website END AS website,
    p.description, (p.has_logo AND NOT f.hide_image) AS has_logo, p.submission_id,p.logo_submission_id
FROM approved_token_profiles p LEFT JOIN tokens t ON t.address=p.address
CROSS JOIN LATERAL (SELECT EXISTS(SELECT FROM report_overlays o WHERE o.address=p.address AND o.kind=CASE WHEN t.standard IN ('ERC-721','ERC-1155') THEN 'collection' ELSE 'token' END AND o.action='hide_link') AS hide_link,
EXISTS(SELECT FROM report_overlays o WHERE o.address=p.address AND o.kind=CASE WHEN t.standard IN ('ERC-721','ERC-1155') THEN 'collection' ELSE 'token' END AND o.action='hide_image') AS hide_image) f;
