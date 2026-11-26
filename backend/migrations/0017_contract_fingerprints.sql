-- Fingerprints describe content, not a deployment; the canonical verification
-- records determine which addresses can appear in a similarity search.
CREATE TABLE contract_opcode_fingerprints (
    code_hash text PRIMARY KEY,
    shingles bigint[] NOT NULL
);
