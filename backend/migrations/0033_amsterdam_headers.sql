ALTER TABLE blocks ADD COLUMN slot_number bigint CHECK (slot_number >= 0),
    ADD COLUMN block_access_list_hash text CHECK (block_access_list_hash ~ '^0x[0-9a-f]{64}$');

CREATE TABLE amsterdam_header_queue (
    block_number bigint PRIMARY KEY REFERENCES blocks(number) ON DELETE CASCADE,
    retry_at timestamptz NOT NULL DEFAULT '-infinity'
);
CREATE INDEX amsterdam_header_due ON amsterdam_header_queue(retry_at,block_number DESC);
-- Only the Popcateum mainnet transition has a known historical boundary here.
INSERT INTO amsterdam_header_queue(block_number)
SELECT number FROM blocks WHERE timestamp >= 1798056258 AND number >= 9305523
    AND EXISTS(SELECT FROM explorer_meta WHERE key='chain_id' AND value='1213')
    AND EXISTS(SELECT FROM explorer_meta WHERE key='data_mode' AND value='live');
