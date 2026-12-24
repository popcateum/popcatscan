-- EIP-7708. One row per protocol log. Never merge with call traces or tx.value.
CREATE TABLE native_transfers (
    tx_hash text NOT NULL REFERENCES transactions(hash) ON DELETE CASCADE,
    log_index bigint NOT NULL CHECK (log_index >= 0),
    block_number bigint NOT NULL REFERENCES blocks(number) ON DELETE CASCADE,
    from_address text NOT NULL,
    to_address text NOT NULL,
    amount numeric(78,0) NOT NULL CHECK (amount >= 0),
    PRIMARY KEY (tx_hash,log_index)
);
CREATE INDEX native_latest ON native_transfers(block_number DESC,log_index DESC);
CREATE INDEX native_sender ON native_transfers(from_address,block_number DESC,log_index DESC);
CREATE INDEX native_recipient ON native_transfers(to_address,block_number DESC,log_index DESC);

-- Preserve the original transaction/log identity, including internal value transfers.
WITH moved AS (
    DELETE FROM token_transfers e USING tokens t
    WHERE e.contract_address='0xfffffffffffffffffffffffffffffffffffffffe'
      AND t.address=e.contract_address AND t.standard='ERC-20'
      AND e.token_id IS NULL AND e.batch_index=0
    RETURNING e.tx_hash,e.log_index,e.block_number,e.from_address,e.to_address,e.amount
)
INSERT INTO native_transfers SELECT * FROM moved;
DELETE FROM tokens t WHERE t.address='0xfffffffffffffffffffffffffffffffffffffffe'
    AND t.standard='ERC-20'
    AND NOT EXISTS (SELECT FROM token_transfers WHERE contract_address=t.address)
    AND NOT EXISTS (SELECT FROM nft_trades WHERE contract_address=t.address);
