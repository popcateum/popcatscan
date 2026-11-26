CREATE TABLE live_verified_contracts (
    address text PRIMARY KEY CHECK (address ~ '^0x[0-9a-f]{40}$'),
    name text NOT NULL,
    compiler text NOT NULL,
    verified_at timestamptz NOT NULL DEFAULT now(),
    block_number bigint NOT NULL CHECK (block_number >= 0),
    block_hash text NOT NULL CHECK (block_hash ~ '^0x[0-9a-f]{64}$'),
    code_hash text NOT NULL CHECK (code_hash ~ '^0x[0-9a-f]{64}$'),
    source_path text NOT NULL,
    sources jsonb NOT NULL CHECK (jsonb_typeof(sources) = 'object'),
    compiler_input jsonb NOT NULL CHECK (jsonb_typeof(compiler_input) = 'object'),
    immutable_values jsonb NOT NULL DEFAULT '{}' CHECK (jsonb_typeof(immutable_values) = 'object')
);
CREATE INDEX live_verified_recent ON live_verified_contracts (verified_at DESC, address);
CREATE INDEX blocks_with_transactions ON blocks (number DESC) WHERE transaction_count > 0;
