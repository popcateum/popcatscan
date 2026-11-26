-- Keep historical signed PNGs as submitted evidence. Their public derivative
-- and all new uploads use the same WebP column.
ALTER TABLE token_profile_submissions
    ADD COLUMN logo_webp bytea CHECK (octet_length(logo_webp) BETWEEN 1 AND 2097152),
    ADD COLUMN signed_logo_hash text CHECK (signed_logo_hash ~ '^0x[0-9a-f]{64}$');
