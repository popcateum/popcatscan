CREATE TABLE explorer_node_samples (
    chain_id bigint NOT NULL,
    genesis text NOT NULL,
    observed bigint NOT NULL,
    block_number bigint NOT NULL,
    client text,
    peers bigint,
    pending bigint,
    quotes jsonb NOT NULL,
    source text NOT NULL,
    PRIMARY KEY(chain_id, genesis, observed)
);
