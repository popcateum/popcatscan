-- A self-contained synthetic chain for exploring all screens without an RPC.
BEGIN;
SELECT pg_advisory_xact_lock(1346589528);
LOCK TABLE explorer_meta, blocks, transactions IN SHARE ROW EXCLUSIVE MODE;

DO $guard$
BEGIN
  IF EXISTS (SELECT 1 FROM explorer_meta WHERE key = 'data_mode' AND value <> 'demo')
     OR (EXISTS (SELECT 1 FROM blocks)
         AND NOT EXISTS (SELECT 1 FROM explorer_meta WHERE key = 'data_mode' AND value = 'demo')) THEN
    RAISE EXCEPTION 'Demo data requires a dedicated empty or demo database';
  END IF;
END $guard$;

CREATE FUNCTION pg_temp.demo_hash(key text) RETURNS text LANGUAGE sql IMMUTABLE AS
  'SELECT ''0x'' || md5(key) || md5(''popcatscan:'' || key)';
CREATE FUNCTION pg_temp.demo_addr(key text) RETURNS text LANGUAGE sql IMMUTABLE AS
  'SELECT left(pg_temp.demo_hash(key), 42)';

SELECT NOT EXISTS (SELECT 1 FROM explorer_meta WHERE key = 'data_mode') AS needs_seed \gset
\if :needs_seed
INSERT INTO explorer_meta (key, value) VALUES
  ('data_mode','demo'), ('chain_id','1'), ('chain_name','Ethereum Mainnet')
  ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value;

-- Keep six recent blocks 12 seconds apart. Earlier samples span fourteen UTC dates.
WITH anchor AS (SELECT extract(epoch FROM now())::bigint - 9 AS tip), activity AS (
  SELECT ord::int - 1 AS day_idx, n
  FROM unnest(ARRAY[14,19,16,24,18,26,19,22,17,25,21,30,24,27]) WITH ORDINALITY AS v(n,ord)
), timeline AS (
  SELECT day_idx, i,
    CASE WHEN day_idx = 13 THEN tip - (n-i)*12
         ELSE extract(epoch FROM date_trunc('day', now() AT TIME ZONE 'UTC') AT TIME ZONE 'UTC')::bigint
            - (13-day_idx)*86400 + 3600 + i*1600 END AS ts
  FROM activity CROSS JOIN anchor CROSS JOIN LATERAL generate_series(1,n) i
), numbered AS (
  SELECT 21843970 + row_number() OVER (ORDER BY ts) AS height, ts FROM timeline
), b AS (
  SELECT height, ts, (57 + height * 37 % 125)::int AS qty FROM numbered
)
INSERT INTO blocks(number,hash,parent_hash,timestamp,miner,gas_used,gas_limit,transaction_count,base_fee_per_gas)
SELECT height, pg_temp.demo_hash('block'||height), pg_temp.demo_hash('block'||(height-1)),
  ts, pg_temp.demo_addr('miner'||(height % 11)), qty * 105500, 36000000, qty,
  500000000 + height * 30731 % 1000000000
FROM b;

INSERT INTO transactions(hash, block_number, transaction_index, from_address, to_address, value,
                         gas_price, gas, status, gas_used, input)
SELECT pg_temp.demo_hash('tx'||b.number||':'||i), b.number, i,
  pg_temp.demo_addr('account'||((b.number*17+i*3)%521)),
  CASE WHEN (b.number+i)%113 = 0 THEN NULL ELSE pg_temp.demo_addr('account'||((b.number*3+i*13)%521)) END,
  (ARRAY[0,180000,72800,5320000,12000,6430,50300,3510,4304280,1200000,75000,12503000]::numeric[])[1+((b.number+i)%12)::int] * 1000000000000,
  b.base_fee_per_gas + 1000000000 + (b.number+i)%7 * 100000000, 180000, (b.number+i)%43 <> 0,
  105500, '0x'
FROM blocks b CROSS JOIN LATERAL generate_series(0,b.transaction_count::int - 1) i;
\endif

SELECT NOT EXISTS (SELECT 1 FROM explorer_meta WHERE key='asset_demo_version') AS needs_assets \gset
\if :needs_assets
CREATE TEMP TABLE demo_assets(slot int, address text, standard text, name text, symbol text, decimals smallint) ON COMMIT DROP;
INSERT INTO demo_assets
SELECT slot, pg_temp.demo_addr('demo-asset-'||slot), standard, name, symbol, decimals
FROM (VALUES
  (1,'ERC-20','Harbor Dollar','HUSD',6),
  (2,'ERC-20','Orbit Credit','ORB',18),
  (3,'ERC-20','Atlas Points','ATLP',0),
  (4,'ERC-721','Meridian Atlas','MAP',NULL),
  (5,'ERC-721','Night Sky Archive','SKY',NULL),
  (6,'ERC-1155','Field Notes Editions','NOTE',NULL)
) v(slot,standard,name,symbol,decimals);
INSERT INTO tokens(address,standard,name,symbol,decimals,metadata_checked_at)
SELECT address,standard,name,symbol,decimals,now() FROM demo_assets;

-- Each example is attached to a successful, existing demo transaction.
CREATE TEMP TABLE demo_calls ON COMMIT DROP AS
SELECT a.*, b.number AS height, t.hash, t.from_address AS wallet,
       pg_temp.demo_addr('demo-treasury-'||a.slot) AS treasury,
       pg_temp.demo_addr('account'||(b.number%17)) AS recipient
FROM blocks b CROSS JOIN LATERAL (
  SELECT row_number() OVER (ORDER BY x.transaction_index) AS slot,x.* FROM (
    SELECT hash,transaction_index,from_address FROM transactions
    WHERE block_number=b.number AND status ORDER BY transaction_index LIMIT 6
  ) x
) t JOIN demo_assets a ON a.slot=t.slot
WHERE (a.slot<>3 OR b.number%3=0) AND (a.slot<>5 OR b.number%2=0);

UPDATE transactions t SET to_address=c.address, input='0x' || substr(md5('demo-call-'||c.slot),1,8),
    value=CASE WHEN c.standard='ERC-721' AND c.height%5=0 THEN 250000000000000000 ELSE 0 END
FROM demo_calls c WHERE t.hash=c.hash;

-- Each fungible-token mint funds two subsequent legs in the same receipt.
INSERT INTO token_transfers(tx_hash,log_index,batch_index,block_number,contract_address,from_address,to_address,token_id,amount)
SELECT c.hash,c.slot*10+v.leg,0,c.height,c.address,
  CASE v.leg WHEN 0 THEN '0x0000000000000000000000000000000000000000' WHEN 1 THEN c.treasury ELSE c.wallet END,
  CASE v.leg WHEN 0 THEN c.treasury WHEN 1 THEN c.wallet ELSE c.recipient END,
  NULL, v.qty * (1+c.height%97) * power(10::numeric,c.decimals)
FROM demo_calls c CROSS JOIN (VALUES(0,100),(1,90),(2,20)) v(leg,qty) WHERE c.standard='ERC-20';

INSERT INTO token_transfers(tx_hash,log_index,batch_index,block_number,contract_address,from_address,to_address,token_id,amount)
SELECT c.hash,c.slot*10+v.leg,v.batch,c.height,c.address,
  CASE v.leg WHEN 0 THEN '0x0000000000000000000000000000000000000000' ELSE c.treasury END,
  CASE v.leg WHEN 0 THEN c.treasury ELSE c.wallet END,
  CASE c.standard WHEN 'ERC-721' THEN c.height-21843970 ELSE 100+v.batch END,
  CASE c.standard WHEN 'ERC-721' THEN 1 ELSE 5+v.batch END
FROM demo_calls c CROSS JOIN (VALUES(0,0),(1,0),(0,1),(1,1)) v(leg,batch)
WHERE c.standard='ERC-1155' OR (c.standard='ERC-721' AND v.batch=0);

INSERT INTO nft_trades(tx_hash,log_index,block_number,marketplace,contract_address,token_id,amount,seller,buyer,payment_token,payment_amount)
SELECT hash,slot*10+2,height,'Demo Marketplace',address,height-21843970,1,treasury,wallet,NULL,250000000000000000
FROM demo_calls WHERE standard='ERC-721' AND height%5=0;

INSERT INTO token_indexed_blocks SELECT number FROM blocks ON CONFLICT DO NOTHING;
DELETE FROM token_backfill_queue;
INSERT INTO explorer_meta(key,value) VALUES ('asset_demo_version','1');
\endif

SELECT NOT EXISTS (SELECT FROM explorer_meta WHERE key='blockchain_demo_version') AS needs_protocols \gset
\if :needs_protocols
-- Separate synthetic transaction slots keep each protocol record linked to its own parent.
CREATE TEMP TABLE protocol_examples ON COMMIT DROP AS
SELECT t.*, b.timestamp, (t.block_number-(SELECT min(number) FROM blocks)) AS height_index
FROM transactions t JOIN blocks b ON b.number=t.block_number
WHERE t.block_number%5=0 AND t.transaction_index BETWEEN 10 AND 17 AND t.status AND t.to_address IS NOT NULL;

UPDATE blocks SET withdrawals_enabled = number > (SELECT min(number)+25 FROM blocks),
                  blobs_enabled = number > (SELECT min(number)+100 FROM blocks);

WITH rows AS (
  SELECT t.*, CASE transaction_index
    WHEN 10 THEN 'deposits' WHEN 11 THEN 'withdrawals' WHEN 12 THEN 'blobs'
    WHEN 13 THEN 'aa' WHEN 14 THEN 'authorizations' WHEN 15 THEN 'cross-chain' END AS kind
  FROM protocol_examples t WHERE transaction_index BETWEEN 10 AND 15
)
INSERT INTO blockchain_entries(kind,block_number,position,data)
SELECT kind,block_number,0, CASE kind
  WHEN 'deposits' THEN jsonb_build_object('txHash',hash,'from',from_address,'index',height_index::text,
    'publicKey',pg_temp.demo_hash(hash)||substr(md5(hash),1,32),
    'withdrawalCredentials','0x01'||repeat('0',22)||substr(from_address,3),'amountGwei','32000000000',
    'depositContract','0x00000000219ab540356cbb839cbe05303d7705fa')
  WHEN 'withdrawals' THEN jsonb_build_object('index',height_index::text,'validatorIndex',(7000+height_index)::text,
    'to',to_address,'amountGwei',(5800000+height_index*302)::text)
  WHEN 'blobs' THEN jsonb_build_object('txHash',hash,'from',from_address,'to',to_address,
    'hash','0x01'||substr(pg_temp.demo_hash('blob'||hash),5),'index',0)
  WHEN 'aa' THEN jsonb_build_object('txHash',hash,'userOpHash',pg_temp.demo_hash('op'||hash),
    'entryPoint','0x0000000071727de22e5e9d8baf0edac6f37da032','sender',to_address,'bundler',from_address,
    'nonce',height_index::text,'success',height_index%4<>0,'actualGasCost','132000000000000',
    'actualGasUsed','66000','paymaster',NULL)
  WHEN 'authorizations' THEN jsonb_build_object('txHash',hash,'delegate',to_address,'authority',from_address,
    'from',from_address,'chainId','1','nonce',height_index::text,'index',0)
  WHEN 'cross-chain' THEN jsonb_build_object('txHash',hash,'bridge','0x99c9fc46f92e8a1c0dec1b1747d010903e884be1',
    'from',from_address,'to',from_address,'event','ETHBridgeInitiated','localToken',NULL,'remoteToken',NULL,
    'amount','250000000000000000','remoteChainId',10)
  END
FROM rows WHERE (kind<>'blobs' OR height_index>100) AND (kind<>'withdrawals' OR height_index>25);

UPDATE transactions t SET to_address=CASE x.transaction_index
    WHEN 10 THEN '0x00000000219ab540356cbb839cbe05303d7705fa'
    WHEN 13 THEN '0x0000000071727de22e5e9d8baf0edac6f37da032'
    WHEN 15 THEN '0x99c9fc46f92e8a1c0dec1b1747d010903e884be1' END,
    value=CASE x.transaction_index WHEN 10 THEN 32000000000000000000 WHEN 15 THEN 250000000000000000 ELSE 0 END
FROM protocol_examples x WHERE x.transaction_index IN (10,13,15) AND x.hash=t.hash;

INSERT INTO blockchain_entries(kind,block_number,position,data)
SELECT 'uncles',number,0,jsonb_build_object('hash',pg_temp.demo_hash('uncle'||number),'index',0,
  'uncleNumber',number-1,'miner',pg_temp.demo_addr('uncle producer'),'uncleTimestamp',timestamp-12)
FROM blocks WHERE number%3=0 AND number < (SELECT min(number)+25 FROM blocks);

INSERT INTO forked_blocks(hash,number,parent_hash,timestamp,miner,transaction_count,observed_at)
SELECT pg_temp.demo_hash('orphan'||number),number,parent_hash,timestamp-1,miner,transaction_count-1,to_timestamp(timestamp+15)
FROM blocks WHERE number%37=0;

INSERT INTO blockchain_demo_rows(kind,position,data)
SELECT 'pending',i,jsonb_build_object('hash',pg_temp.demo_hash('pending'||i),'from',pg_temp.demo_addr('account'||i),
  'to',pg_temp.demo_addr('account'||(i+1)),'nonce',i::text,'value',(i::numeric*1000000000000000)::text,
  'gas','21000','gasPrice','2000000000','pool',CASE WHEN i%7=0 THEN 'queued' ELSE 'pending' END)
FROM generate_series(1,36) i;

INSERT INTO blockchain_demo_rows(kind,position,data)
SELECT 'internal',row_number() OVER (ORDER BY block_number DESC),jsonb_build_object('hash',hash,
  'blockNumber',block_number,'timestamp',timestamp,'from',to_address,'to',pg_temp.demo_addr('account'||height_index),
  'type','CALL','value',(height_index::numeric*1000000000000000)::text,'traceAddress',jsonb_build_array(0),
  'success',true,'indexed',true) FROM protocol_examples WHERE transaction_index=16;

INSERT INTO blockchain_demo_rows(kind,position,data)
SELECT 'accounts',i,jsonb_build_object('address',pg_temp.demo_addr('account'||i),
  'balance',((550-i)::numeric*1000000000000000000000)::text,'blockNumber',(SELECT max(number) FROM blocks))
FROM generate_series(1,521) i;


-- The demo's simulated deployment uses the runtime compiled from this exact input.
WITH source AS (SELECT $sol$// SPDX-License-Identifier: MIT
pragma solidity 0.8.30;

contract DemoCounter {
    uint256 public count;

    function increment() external {
        count += 1;
    }
}
$sol$::text AS content),
anchor AS (SELECT number,hash,timestamp FROM blocks ORDER BY number DESC LIMIT 1)
INSERT INTO live_verified_contracts(address,name,compiler,verified_at,block_number,block_hash,
  code_hash,source_path,sources,compiler_input)
SELECT pg_temp.demo_addr('demo-counter'),'DemoCounter','0.8.30+commit.73712a01.Emscripten.clang',to_timestamp(timestamp),number,hash,
  '0xb69b87960039876deb4f87686f5ad89d7f661e53c8378fe7cbb8477d3e7a8585','DemoCounter.sol',jsonb_build_object('DemoCounter.sol',content),
  jsonb_build_object('language','Solidity','sources',jsonb_build_object('DemoCounter.sol',jsonb_build_object('content',content)),
    'settings','{"optimizer":{"enabled":true,"runs":200},"evmVersion":"paris","outputSelection":{"*":{"*":["evm.deployedBytecode.object"]}}}'::jsonb)
FROM source,anchor;

DELETE FROM blockchain_backfill_queue;
INSERT INTO explorer_meta(key,value) VALUES ('blockchain_demo_version','1');
\endif
COMMIT;
