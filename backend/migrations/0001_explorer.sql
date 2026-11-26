CREATE TABLE explorer_meta (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE blocks (
    number BIGINT PRIMARY KEY CHECK (number >= 0),
    hash TEXT NOT NULL UNIQUE CHECK (hash ~ '^0x[0-9a-f]{64}$'),
    parent_hash TEXT NOT NULL CHECK (parent_hash ~ '^0x[0-9a-f]{64}$'),
    timestamp BIGINT NOT NULL CHECK (timestamp >= 0),
    miner TEXT NOT NULL CHECK (miner ~ '^0x[0-9a-f]{40}$'),
    gas_used BIGINT NOT NULL CHECK (gas_used >= 0),
    gas_limit BIGINT NOT NULL CHECK (gas_limit >= 0),
    transaction_count BIGINT NOT NULL CHECK (transaction_count >= 0),
    base_fee_per_gas NUMERIC(78,0) CHECK (base_fee_per_gas >= 0)
);

CREATE INDEX blocks_timestamp ON blocks (timestamp);
CREATE INDEX blocks_miner ON blocks (miner);

CREATE TABLE transactions (
    hash TEXT PRIMARY KEY CHECK (hash ~ '^0x[0-9a-f]{64}$'),
    block_number BIGINT NOT NULL REFERENCES blocks(number) ON DELETE CASCADE,
    transaction_index BIGINT NOT NULL CHECK (transaction_index >= 0),
    from_address TEXT NOT NULL CHECK (from_address ~ '^0x[0-9a-f]{40}$'),
    to_address TEXT CHECK (to_address ~ '^0x[0-9a-f]{40}$'),
    value NUMERIC(78,0) NOT NULL CHECK (value >= 0),
    gas_price NUMERIC(78,0) CHECK (gas_price >= 0),
    gas BIGINT NOT NULL CHECK (gas >= 0),
    status BOOLEAN,
    gas_used BIGINT CHECK (gas_used >= 0),
    input TEXT NOT NULL CHECK (input ~ '^0x([0-9a-f]{2})*$'),
    UNIQUE (block_number, transaction_index)
);

CREATE INDEX transactions_sender ON transactions (from_address, block_number DESC, transaction_index DESC);
CREATE INDEX transactions_recipient ON transactions (to_address, block_number DESC, transaction_index DESC);
