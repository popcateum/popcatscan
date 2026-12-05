DO $$
DECLARE
    deposit_address CONSTANT text := '0x909ca70000000000000000000000000000000001';
BEGIN
    -- Even an empty INSERT fires the registry's statement-level backfill trigger.
    IF EXISTS (SELECT FROM explorer_meta WHERE key = 'chain_id' AND value <> '1213')
        OR EXISTS (SELECT FROM blockchain_deposit_contracts WHERE chain_id = 1213 AND address = deposit_address)
    THEN
        RETURN;
    END IF;

    INSERT INTO blockchain_deposit_contracts (chain_id, address)
    VALUES (1213, deposit_address)
    ON CONFLICT (chain_id, address) DO NOTHING;
END;
$$;
