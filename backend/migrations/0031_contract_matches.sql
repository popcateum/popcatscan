-- Existing records attest only to the runtime at their verification block.
ALTER TABLE live_verified_contracts
    ADD COLUMN creation_tx_hash text CHECK (creation_tx_hash ~ '^0x[0-9a-f]{64}$'),
    ADD COLUMN constructor_arguments text CHECK (constructor_arguments ~ '^0x([0-9a-f]{2})*$'),
    ADD COLUMN creation_prefix text,
    ADD CONSTRAINT complete_creation_match CHECK ((creation_tx_hash IS NULL) = (constructor_arguments IS NULL));

-- Limit Similar Match comparisons to candidates with the same first 32 bytes.
-- A prefix is only a lookup key. The full creation code is compared at read time.
CREATE INDEX live_verified_creation_prefix ON live_verified_contracts(creation_prefix)
    WHERE creation_tx_hash IS NOT NULL;

ALTER TABLE contract_verification_jobs
    ADD COLUMN constructor_arguments text,
    ADD COLUMN exact_match boolean NOT NULL DEFAULT false;

-- Both the web worker and the operator CLI compare the entire input of the
-- latest successful direct creation. Never fall back to an older deployment.
CREATE FUNCTION public.match_contract_creation(target text, height bigint, init_code text, args text)
RETURNS text LANGUAGE sql STABLE STRICT AS $$
    SELECT CASE WHEN t.input = init_code || substr(args, 3) THEN t.hash END
    FROM public.more_contract_creations c JOIN public.transactions t ON t.hash = c.tx_hash
    WHERE c.address = target AND c.block_number <= height AND t.block_number = c.block_number
        AND t.to_address IS NULL AND t.status
    ORDER BY c.block_number DESC, t.transaction_index DESC LIMIT 1
$$;
