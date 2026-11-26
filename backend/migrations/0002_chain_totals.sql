-- Keep list pagination and the dashboard independent of the total chain size.
-- The indexer writes each block and its complete transaction set in one transaction.
LOCK TABLE blocks IN SHARE ROW EXCLUSIVE MODE;

CREATE TABLE chain_totals (
    singleton BOOLEAN PRIMARY KEY DEFAULT TRUE CHECK (singleton),
    total_blocks BIGINT NOT NULL CHECK (total_blocks >= 0),
    total_transactions BIGINT NOT NULL CHECK (total_transactions >= 0)
);

INSERT INTO chain_totals(total_blocks, total_transactions)
SELECT count(*), coalesce(sum(transaction_count), 0)::bigint FROM blocks;

CREATE FUNCTION maintain_chain_totals() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'INSERT' THEN
        UPDATE chain_totals SET total_blocks = total_blocks + 1,
            total_transactions = total_transactions + NEW.transaction_count;
    ELSIF TG_OP = 'DELETE' THEN
        UPDATE chain_totals SET total_blocks = total_blocks - 1,
            total_transactions = total_transactions - OLD.transaction_count;
    ELSIF TG_OP = 'UPDATE' THEN
        UPDATE chain_totals SET
            total_transactions = total_transactions + (NEW.transaction_count - OLD.transaction_count);
    ELSE
        UPDATE chain_totals SET total_blocks = 0, total_transactions = 0;
    END IF;
    RETURN NULL;
END;
$$;

CREATE TRIGGER blocks_maintain_totals
AFTER INSERT OR UPDATE OF transaction_count OR DELETE ON blocks
FOR EACH ROW EXECUTE FUNCTION maintain_chain_totals();

CREATE TRIGGER blocks_reset_totals AFTER TRUNCATE ON blocks
FOR EACH STATEMENT EXECUTE FUNCTION maintain_chain_totals();
