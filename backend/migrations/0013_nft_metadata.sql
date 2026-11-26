CREATE TABLE nft_item_metadata (
    contract_address text NOT NULL REFERENCES tokens(address) ON DELETE CASCADE,
    token_id numeric(78,0) NOT NULL CHECK (token_id >= 0),
    checking_since timestamptz,
    checked_at timestamptz,
    updated_at timestamptz,
    source_block_hash text REFERENCES blocks(hash) ON DELETE CASCADE,
    token_uri text,
    metadata jsonb,
    thumbnail bytea,
    error text,
    PRIMARY KEY (contract_address, token_id)
);
CREATE INDEX nft_metadata_source_block ON nft_item_metadata(source_block_hash);
