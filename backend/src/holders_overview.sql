WITH positive AS ({balances}),
ranked AS (
    SELECT sum(quantity) AS balance,
           row_number() OVER (ORDER BY sum(quantity) DESC, owner) AS rank,
           sum(sum(quantity)) OVER () AS total
    FROM positive GROUP BY owner
),
units AS (
    SELECT CASE WHEN page.standard = 'ERC-20' THEN power(10::numeric, page.decimals) ELSE 1 END AS scale,
           ARRAY[0,10,50,100,250,500,1000,10000,100000,1000000] AS thresholds
),
bands AS (
    SELECT thresholds, scale, ARRAY(SELECT n * scale FROM unnest(thresholds) n) AS raw_thresholds
    FROM units
),
-- Raw balances are integers. Subtract one before binning so a wallet holding
-- exactly 100 tokens is excluded from the “more than 100” threshold.
segments AS (
    SELECT CASE WHEN rank <= 5 THEN 5 WHEN rank <= 10 THEN 10 WHEN rank <= 25 THEN 25
                WHEN rank <= 50 THEN 50 WHEN rank <= 100 THEN 100 END AS max_rank,
           CASE WHEN scale IS NOT NULL THEN thresholds[width_bucket(balance - 1, raw_thresholds)] END AS lower_bound,
           count(*) AS holders, sum(balance) AS quantity, sum(rank * balance) AS rank_weighted,
           count(*) FILTER (WHERE balance * 100 >= total) AS one_percent_holders
    FROM ranked CROSS JOIN bands GROUP BY 1, 2
),
totals AS (
    SELECT coalesce(sum(holders), 0)::bigint AS holders, coalesce(sum(quantity), 0) AS quantity,
           sum(rank_weighted) AS rank_weighted, coalesce(sum(one_percent_holders), 0) AS one_percent_holders
    FROM segments
)
SELECT t.holders AS holder_count, (SELECT count(DISTINCT token_id) FROM positive) AS item_count,
       jsonb_build_object(
           'totalQuantity', t.quantity::text, 'onePercentHolders', t.one_percent_holders,
           -- Population Gini using ranks ordered from the largest balance to the smallest.
           'gini', ((t.holders + 1::numeric) * t.quantity - 2 * t.rank_weighted)
                   / nullif(t.holders * t.quantity, 0),
           'completeHistory', NOT EXISTS (SELECT FROM token_backfill_queue) AND EXISTS (
               SELECT FROM chain_totals WHERE total_blocks - 1 = (SELECT max(number) FROM blocks)
           ),
           'cohorts', (
               SELECT jsonb_agg(jsonb_build_object('maxRank', cap, 'holders', coalesce(s.holders, 0),
                          'quantity', coalesce(s.quantity, 0)::text) ORDER BY cap NULLS LAST)
               FROM unnest(ARRAY[5,10,25,50,100,NULL]) cap
               CROSS JOIN LATERAL (
                   SELECT sum(holders) AS holders, sum(quantity) AS quantity FROM segments
                   WHERE max_rank IS NOT DISTINCT FROM cap
               ) s
           ),
           'tiers', CASE WHEN b.scale IS NOT NULL THEN (
               SELECT jsonb_agg(jsonb_build_object('minExclusive', lo, 'holders', coalesce(s.holders, 0),
                          'quantity', coalesce(s.quantity, 0)::text) ORDER BY lo DESC)
               FROM (VALUES (0,10),(10,100),(100,1000),(1000,10000),(10000,100000),(100000,NULL)) thresholds(lo, hi)
               CROSS JOIN LATERAL (
                   SELECT sum(holders) AS holders, sum(quantity) AS quantity FROM segments
                   WHERE lower_bound >= lo AND (hi IS NULL OR lower_bound < hi)
               ) s
           ) END,
           'depth', CASE WHEN b.scale IS NOT NULL THEN (
               SELECT jsonb_agg(jsonb_build_object('minExclusive', lo, 'holders', coalesce(s.holders, 0)) ORDER BY lo)
               FROM unnest(b.thresholds) lo
               CROSS JOIN LATERAL (SELECT sum(holders) AS holders FROM segments WHERE lower_bound >= lo) s
               WHERE lo > 0
           ) END
       ) AS holders_overview
FROM totals t CROSS JOIN bands b
