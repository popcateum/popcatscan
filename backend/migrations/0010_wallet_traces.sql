-- Only blocks with transactions can have nested EVM calls. Keep the queue and
-- coverage marker in the same row so that an empty trace is distinguishable
-- from a block that still needs tracing.
CREATE TABLE wallet_trace_blocks (
    block_number bigint PRIMARY KEY REFERENCES blocks(number) ON DELETE CASCADE,
    block_hash text NOT NULL,
    complete boolean NOT NULL DEFAULT false,
    attempts integer NOT NULL DEFAULT 0,
    retry_at timestamptz NOT NULL DEFAULT '-infinity'
);
CREATE INDEX wallet_traces_due ON wallet_trace_blocks (retry_at, block_number DESC) WHERE NOT complete;

CREATE TABLE wallet_internal_calls (
    block_number bigint NOT NULL REFERENCES wallet_trace_blocks(block_number) ON DELETE CASCADE,
    position integer NOT NULL,
    data jsonb NOT NULL,
    PRIMARY KEY (block_number,position)
);
CREATE INDEX wallet_calls_sender ON wallet_internal_calls ((data->>'from'), block_number DESC, position);
CREATE INDEX wallet_calls_recipient ON wallet_internal_calls ((data->>'to'), block_number DESC, position);

CREATE FUNCTION enqueue_wallet_trace_blocks() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    INSERT INTO wallet_trace_blocks (block_number, block_hash)
        SELECT number, hash FROM inserted WHERE transaction_count>0;
    RETURN NULL;
END;
$$;
CREATE TRIGGER wallet_traces_inserted AFTER INSERT ON blocks
    REFERENCING NEW TABLE AS inserted FOR EACH STATEMENT EXECUTE FUNCTION enqueue_wallet_trace_blocks();

CREATE FUNCTION replace_wallet_trace_block() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    DELETE FROM wallet_trace_blocks WHERE block_number=OLD.number;
    IF NEW.transaction_count>0 THEN
        INSERT INTO wallet_trace_blocks (block_number, block_hash) VALUES (NEW.number,NEW.hash);
    END IF;
    RETURN NULL;
END;
$$;
CREATE TRIGGER wallet_traces_replaced AFTER UPDATE OF hash,transaction_count ON blocks
    FOR EACH ROW WHEN (OLD.hash<>NEW.hash OR OLD.transaction_count<>NEW.transaction_count)
    EXECUTE FUNCTION replace_wallet_trace_block();

INSERT INTO wallet_trace_blocks (block_number, block_hash)
    SELECT number,hash FROM blocks WHERE transaction_count>0;
