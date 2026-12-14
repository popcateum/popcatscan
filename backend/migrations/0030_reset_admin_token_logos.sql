-- A cleared image retains its revision and explicitly selects the default
-- icon, even when the token has a previously approved project logo.
ALTER TABLE admin_token_logos ALTER COLUMN image DROP NOT NULL;

CREATE OR REPLACE VIEW token_profile_display_source AS
WITH indexed_logos AS NOT MATERIALIZED (
    SELECT l.address, l.image IS NOT NULL AS has_image FROM admin_token_logos l
    WHERE EXISTS (SELECT FROM token_transfers e WHERE e.contract_address=l.address)
)
SELECT p.address, p.website, p.description, (p.has_logo AND l.address IS NULL) AS has_logo,
       p.submission_id, CASE WHEN l.address IS NULL THEN p.logo_submission_id END AS logo_submission_id,
       coalesce(l.has_image,false) AS has_admin_logo
FROM approved_token_profiles p LEFT JOIN indexed_logos l USING (address)
UNION ALL
SELECT l.address, NULL, NULL, false, NULL, NULL, l.has_image FROM indexed_logos l
WHERE NOT EXISTS (SELECT FROM approved_token_profiles p WHERE p.address=l.address);
