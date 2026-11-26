LOCK TABLE blocks IN SHARE ROW EXCLUSIVE MODE;
ALTER TABLE blocks
    ADD COLUMN withdrawals_enabled BOOLEAN,
    ADD COLUMN blobs_enabled BOOLEAN;

CREATE TABLE blockchain_entries (
    kind TEXT NOT NULL CHECK (kind IN ('deposits','withdrawals','blobs','aa','authorizations','uncles','cross-chain')),
    block_number BIGINT NOT NULL REFERENCES blocks(number) ON DELETE CASCADE,
    position BIGINT NOT NULL CHECK (position >= 0),
    data JSONB NOT NULL CHECK (jsonb_typeof(data) = 'object'),
    PRIMARY KEY (kind,block_number,position)
);
CREATE INDEX blockchain_entries_height ON blockchain_entries(block_number);
CREATE TABLE forked_blocks (
    hash TEXT PRIMARY KEY,
    number BIGINT NOT NULL,
    parent_hash TEXT NOT NULL,
    timestamp BIGINT NOT NULL,
    miner TEXT NOT NULL,
    transaction_count BIGINT NOT NULL,
    observed_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX forked_blocks_height ON forked_blocks(number DESC,hash);

CREATE TABLE blockchain_backfill_queue (
    block_number BIGINT PRIMARY KEY REFERENCES blocks(number) ON DELETE CASCADE,
    retry_at TIMESTAMPTZ NOT NULL DEFAULT '-infinity'
);
CREATE INDEX blockchain_backfill_due ON blockchain_backfill_queue(retry_at,block_number);
CREATE FUNCTION enqueue_blockchain_block() RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    INSERT INTO blockchain_backfill_queue (block_number) VALUES (NEW.number);
    RETURN NULL;
END;
$$;
CREATE TRIGGER blocks_queue_protocol_records AFTER INSERT ON blocks
    FOR EACH ROW EXECUTE FUNCTION enqueue_blockchain_block();
INSERT INTO blockchain_backfill_queue (block_number) SELECT number FROM blocks;

CREATE TABLE blockchain_bridges (
    chain_id BIGINT NOT NULL CHECK (chain_id > 0),
    address TEXT NOT NULL CHECK (address ~ '^0x[0-9a-f]{40}$'),
    remote_chain_id BIGINT NOT NULL CHECK (remote_chain_id > 0 AND remote_chain_id <> chain_id),
    PRIMARY KEY (chain_id,address)
);
CREATE TABLE blockchain_deposit_contracts (
    chain_id BIGINT NOT NULL CHECK (chain_id > 0),
    address TEXT NOT NULL CHECK (address ~ '^0x[0-9a-f]{40}$'),
    PRIMARY KEY (chain_id,address)
);
INSERT INTO blockchain_bridges VALUES
    (1, '0x99c9fc46f92e8a1c0dec1b1747d010903e884be1', 10),
    (10, '0x4200000000000000000000000000000000000010', 1);
INSERT INTO blockchain_deposit_contracts VALUES (1,'0x00000000219ab540356cbb839cbe05303d7705fa');

-- Configuration changes can add, reattribute, or remove previously indexed events.
CREATE FUNCTION refresh_blockchain_protocols() RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    PERFORM pg_advisory_xact_lock(1346589528);
    INSERT INTO blockchain_backfill_queue(block_number)
        SELECT number FROM blocks WHERE transaction_count > 0
        ON CONFLICT (block_number) DO UPDATE SET retry_at = '-infinity';
    RETURN NULL;
END;
$$;
CREATE TRIGGER bridge_registry_changed AFTER INSERT OR UPDATE OR DELETE OR TRUNCATE ON blockchain_bridges
    FOR EACH STATEMENT EXECUTE FUNCTION refresh_blockchain_protocols();
CREATE TRIGGER deposit_registry_changed AFTER INSERT OR UPDATE OR DELETE OR TRUNCATE ON blockchain_deposit_contracts
    FOR EACH STATEMENT EXECUTE FUNCTION refresh_blockchain_protocols();
