ALTER TABLE blockchain_entries DROP CONSTRAINT blockchain_entries_kind_check,
    ADD CONSTRAINT blockchain_entries_kind_check CHECK (kind IN
        ('deposits','withdrawals','blobs','aa','authorizations','uncles','cross-chain','builder-requests')) NOT VALID;

-- A nested call can enqueue a request, even when tx.to is unrelated.
-- Popsicle installed the queues ten epochs before Amsterdam.
INSERT INTO blockchain_backfill_queue(block_number)
SELECT number FROM blocks WHERE timestamp>=1798054338 AND transaction_count>0
    AND EXISTS(SELECT FROM explorer_meta WHERE key='chain_id' AND value='1213')
    AND EXISTS(SELECT FROM explorer_meta WHERE key='data_mode' AND value='live')
ON CONFLICT DO NOTHING;
