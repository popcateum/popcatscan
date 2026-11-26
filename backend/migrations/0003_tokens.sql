CREATE TABLE tokens (
    address TEXT PRIMARY KEY CHECK (address ~ '^0x[0-9a-f]{40}$'),
    standard TEXT NOT NULL CHECK (standard IN ('ERC-20', 'ERC-721', 'ERC-1155')),
    name TEXT,
    symbol TEXT,
    decimals SMALLINT CHECK (decimals BETWEEN 0 AND 255),
    metadata_checked_at TIMESTAMPTZ
);

CREATE TABLE token_transfers (
    tx_hash TEXT NOT NULL REFERENCES transactions(hash) ON DELETE CASCADE,
    log_index BIGINT NOT NULL CHECK (log_index >= 0),
    batch_index BIGINT NOT NULL DEFAULT 0 CHECK (batch_index >= 0),
    block_number BIGINT NOT NULL REFERENCES blocks(number) ON DELETE CASCADE,
    contract_address TEXT NOT NULL REFERENCES tokens(address),
    from_address TEXT NOT NULL CHECK (from_address ~ '^0x[0-9a-f]{40}$'),
    to_address TEXT NOT NULL CHECK (to_address ~ '^0x[0-9a-f]{40}$'),
    token_id NUMERIC(78,0) CHECK (token_id >= 0),
    amount NUMERIC(78,0) NOT NULL CHECK (amount >= 0),
    PRIMARY KEY (tx_hash, log_index, batch_index)
);
CREATE INDEX token_transfers_latest ON token_transfers (block_number DESC, log_index DESC, batch_index DESC);
CREATE INDEX token_transfers_contract ON token_transfers (contract_address, block_number DESC, log_index DESC, batch_index DESC);
CREATE INDEX token_transfers_item ON token_transfers (contract_address, token_id) WHERE token_id IS NOT NULL;
CREATE INDEX token_transfers_mints ON token_transfers (block_number DESC, log_index DESC, batch_index DESC)
    WHERE from_address = '0x0000000000000000000000000000000000000000' AND token_id IS NOT NULL;

CREATE TABLE nft_trades (
    tx_hash TEXT NOT NULL REFERENCES transactions(hash) ON DELETE CASCADE,
    log_index BIGINT NOT NULL CHECK (log_index >= 0),
    block_number BIGINT NOT NULL REFERENCES blocks(number) ON DELETE CASCADE,
    marketplace TEXT NOT NULL,
    contract_address TEXT NOT NULL REFERENCES tokens(address),
    token_id NUMERIC(78,0) NOT NULL CHECK (token_id >= 0),
    amount NUMERIC(78,0) NOT NULL CHECK (amount > 0),
    seller TEXT NOT NULL CHECK (seller ~ '^0x[0-9a-f]{40}$'),
    buyer TEXT NOT NULL CHECK (buyer ~ '^0x[0-9a-f]{40}$'),
    payment_token TEXT CHECK (payment_token ~ '^0x[0-9a-f]{40}$'),
    payment_amount NUMERIC(78,0) NOT NULL CHECK (payment_amount > 0),
    PRIMARY KEY (tx_hash, log_index)
);
CREATE INDEX nft_trades_latest ON nft_trades (block_number DESC, log_index DESC);
CREATE INDEX nft_trades_collection ON nft_trades (contract_address, block_number DESC);

CREATE TABLE token_indexed_blocks (
    block_number BIGINT PRIMARY KEY REFERENCES blocks(number) ON DELETE CASCADE
);
CREATE TABLE token_backfill_queue (
    block_number BIGINT PRIMARY KEY REFERENCES blocks(number) ON DELETE CASCADE,
    retry_at TIMESTAMPTZ NOT NULL DEFAULT '-infinity'
);
CREATE INDEX token_backfill_due ON token_backfill_queue (retry_at, block_number);

-- Older indexer binaries can still commit blocks during rolling upgrades.
LOCK TABLE blocks IN SHARE ROW EXCLUSIVE MODE;
CREATE FUNCTION enqueue_token_receipts() RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.transaction_count = 0 THEN
        INSERT INTO token_indexed_blocks VALUES (NEW.number);
    ELSE
        INSERT INTO token_backfill_queue VALUES (NEW.number);
    END IF;
    RETURN NULL;
END;
$$;
CREATE TRIGGER blocks_queue_receipts AFTER INSERT ON blocks
FOR EACH ROW EXECUTE FUNCTION enqueue_token_receipts();
INSERT INTO token_indexed_blocks SELECT number FROM blocks WHERE transaction_count = 0;
INSERT INTO token_backfill_queue SELECT number FROM blocks WHERE transaction_count > 0;
CREATE INDEX token_transfers_sender ON token_transfers (from_address, block_number DESC);
CREATE INDEX token_transfers_recipient ON token_transfers (to_address, block_number DESC);
