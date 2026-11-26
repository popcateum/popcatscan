-- Synthetic live-node views are only queried by the API in demo mode.
CREATE TABLE blockchain_demo_rows (
    kind text NOT NULL CHECK (kind IN ('pending', 'internal', 'accounts')),
    position bigint NOT NULL,
    data jsonb NOT NULL,
    PRIMARY KEY (kind, position)
);

CREATE INDEX blockchain_entry_party ON blockchain_entries USING gin (data jsonb_path_ops);
