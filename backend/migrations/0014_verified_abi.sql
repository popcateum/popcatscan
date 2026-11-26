ALTER TABLE live_verified_contracts ADD COLUMN abi jsonb
    CHECK (jsonb_typeof(abi) = 'array');
