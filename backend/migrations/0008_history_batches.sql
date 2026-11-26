-- Old binaries insert one header at a time. Historical imports insert many in a
-- statement. Update the singleton and enqueue height ranges once per statement.
DROP TRIGGER blocks_maintain_totals ON blocks;
CREATE TRIGGER blocks_maintain_totals AFTER UPDATE OF transaction_count OR DELETE ON blocks
FOR EACH ROW EXECUTE FUNCTION maintain_chain_totals();

DROP TRIGGER blocks_queue_receipts ON blocks;
DROP FUNCTION enqueue_token_receipts();
DROP TRIGGER blocks_queue_protocol_records ON blocks;
DROP FUNCTION enqueue_blockchain_block();

CREATE FUNCTION index_inserted_blocks() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    UPDATE chain_totals SET total_blocks = total_blocks + batch.blocks,
        total_transactions = total_transactions + batch.txs
    FROM (SELECT count(*) AS blocks, coalesce(sum(transaction_count),0)::bigint AS txs
          FROM inserted) batch WHERE batch.blocks > 0;
    INSERT INTO token_indexed_blocks(block_number) SELECT number FROM inserted WHERE transaction_count=0;

    -- A history writer persists nonempty receipts and all protocol records in
    -- the same transaction. Other writers retain crash-safe background queues.
    IF current_setting('popcatscan.complete_history', true) IS DISTINCT FROM 'on' THEN
        INSERT INTO token_backfill_queue(block_number) SELECT number FROM inserted WHERE transaction_count>0;
        INSERT INTO blockchain_backfill_queue(block_number) SELECT number FROM inserted;
    END IF;
    RETURN NULL;
END;
$$;

CREATE TRIGGER blocks_index_inserted AFTER INSERT ON blocks
REFERENCING NEW TABLE AS inserted FOR EACH STATEMENT EXECUTE FUNCTION index_inserted_blocks();
