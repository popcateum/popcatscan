-- Serve either end of a producer's canonical block history in height order.
CREATE INDEX blocks_miner_number ON blocks (miner, number);
