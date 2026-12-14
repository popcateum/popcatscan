-- Keep operator artwork through a reorg. It becomes visible only while the
-- address has indexed token transfers on this database's chain.
CREATE TABLE admin_token_logos (
    address text PRIMARY KEY CHECK (address ~ '^0x[0-9a-f]{40}$'),
    image bytea NOT NULL CHECK (octet_length(image) BETWEEN 1 AND 131072),
    revision bigint NOT NULL DEFAULT 1 CHECK (revision > 0)
);

CREATE VIEW token_profile_display_source AS
WITH indexed_logos AS NOT MATERIALIZED (
    SELECT l.address FROM admin_token_logos l
    WHERE EXISTS (SELECT FROM token_transfers e WHERE e.contract_address=l.address)
)
SELECT p.address, p.website, p.description, p.has_logo, p.submission_id, p.logo_submission_id,
       l.address IS NOT NULL AS has_admin_logo
FROM approved_token_profiles p LEFT JOIN indexed_logos l USING (address)
UNION ALL
SELECT l.address, NULL, NULL, false, NULL, NULL, true FROM indexed_logos l
WHERE NOT EXISTS (SELECT FROM approved_token_profiles p WHERE p.address=l.address);

CREATE OR REPLACE VIEW visible_token_profiles AS
SELECT p.address, CASE WHEN f.hide_link THEN NULL ELSE p.website END AS website,
       p.description, ((p.has_logo OR p.has_admin_logo) AND NOT f.hide_image) AS has_logo,
       p.submission_id, p.logo_submission_id, p.has_admin_logo
FROM token_profile_display_source p LEFT JOIN tokens t ON t.address=p.address
CROSS JOIN LATERAL (
    SELECT EXISTS (SELECT FROM report_overlays o WHERE o.address=p.address
        AND o.kind=CASE WHEN t.standard IN ('ERC-721','ERC-1155') THEN 'collection' ELSE 'token' END
        AND o.action='hide_link') AS hide_link,
    EXISTS (SELECT FROM report_overlays o WHERE o.address=p.address
        AND o.kind=CASE WHEN t.standard IN ('ERC-721','ERC-1155') THEN 'collection' ELSE 'token' END
        AND o.action='hide_image') AS hide_image
) f;
