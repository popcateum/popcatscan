-- A short window of sampled canonical headers includes blocks still awaiting confirmations.
CREATE TABLE observed_heads (
    number bigint PRIMARY KEY,
    hash text NOT NULL,
    parent_hash text NOT NULL,
    timestamp bigint NOT NULL,
    miner text NOT NULL,
    transaction_count bigint NOT NULL
);
