CREATE TABLE more_event_logs (
    block_number bigint NOT NULL REFERENCES blocks(number) ON DELETE CASCADE,
    tx_hash text NOT NULL REFERENCES transactions(hash) ON DELETE CASCADE,
    log_index bigint NOT NULL,
    address text NOT NULL,
    topics text[] NOT NULL,
    data text NOT NULL,
    PRIMARY KEY(block_number,log_index)
);
CREATE INDEX more_events_kind ON more_event_logs ((topics[1]),block_number DESC,log_index DESC);
CREATE INDEX more_events_owner ON more_event_logs ((topics[2]),(topics[1]),block_number DESC,log_index DESC);
CREATE INDEX more_events_contract ON more_event_logs (address,(topics[1]),block_number DESC);

-- Only transaction-bearing blocks can contain these events. The live importer
-- removes the marker atomically after saving its receipts; older importers can
-- continue writing while the upgraded indexer drains this queue.
CREATE TABLE more_event_queue (
    block_number bigint PRIMARY KEY REFERENCES blocks(number) ON DELETE CASCADE,
    retry_at timestamptz NOT NULL DEFAULT '-infinity'
);
CREATE INDEX more_event_queue_due ON more_event_queue(retry_at,block_number DESC);
CREATE FUNCTION enqueue_more_event_blocks() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    INSERT INTO more_event_queue(block_number) SELECT number FROM inserted WHERE transaction_count>0
    ON CONFLICT DO NOTHING;
    RETURN NULL;
END;
$$;
CREATE TRIGGER queue_more_events AFTER INSERT ON blocks REFERENCING NEW TABLE AS inserted
    FOR EACH STATEMENT EXECUTE FUNCTION enqueue_more_event_blocks();
INSERT INTO more_event_queue(block_number) SELECT DISTINCT block_number FROM transactions ON CONFLICT DO NOTHING;

CREATE TABLE public_message_signatures (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    chain_id bigint NOT NULL,
    genesis text NOT NULL,
    signer text NOT NULL,
    message text NOT NULL,
    digest text NOT NULL,
    signature text NOT NULL,
    published_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE(chain_id,genesis,signer,digest)
);
CREATE INDEX public_signatures_network ON public_message_signatures(chain_id, genesis, id DESC);

-- Reject binary calldata, incomplete UTF-8, and control characters. A partial
-- index makes listing sparse text messages independent of binary call volume.
CREATE FUNCTION more_input_text(input text) RETURNS text LANGUAGE plpgsql IMMUTABLE STRICT PARALLEL SAFE AS $$
DECLARE body text;
BEGIN
    IF length(input) NOT BETWEEN 4 AND 16386 THEN RETURN NULL; END IF;
    body := convert_from(decode(substr(input,3),'hex'),'UTF8');
    IF btrim(body,E' \t\n\r')='' OR translate(body,E'\t\n\r','') ~ '[[:cntrl:]]' THEN RETURN NULL; END IF;
    RETURN body;
EXCEPTION WHEN character_not_in_repertoire OR untranslatable_character THEN RETURN NULL;
END;
$$;
CREATE INDEX transactions_plain_messages ON transactions(block_number DESC,transaction_index DESC)
    WHERE to_address IS NOT NULL AND more_input_text(input) IS NOT NULL;

CREATE TABLE more_contract_creations (
    address text NOT NULL,
    tx_hash text PRIMARY KEY REFERENCES transactions(hash) ON DELETE CASCADE,
    block_number bigint NOT NULL REFERENCES blocks(number) ON DELETE CASCADE,
    deployer text NOT NULL
);
CREATE INDEX more_creations_address ON more_contract_creations(address,block_number DESC);
CREATE INDEX more_creations_deployer ON more_contract_creations(deployer,block_number DESC);
