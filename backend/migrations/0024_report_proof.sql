-- Keep the verification result after the single-use signing challenge is consumed.
ALTER TABLE report_entries
    ADD COLUMN proof_method text CHECK (proof_method IN ('eip191','eip1271')),
    ADD COLUMN signed_message_hash text CHECK (signed_message_hash ~ '^0x[0-9a-f]{64}$'),
    ADD COLUMN proof_block text CHECK (proof_block ~ '^0x[0-9a-f]{64}$');
