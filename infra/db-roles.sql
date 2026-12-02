\set ECHO none
\set SHOW_CONTEXT never
\getenv api_password API_PASSWORD
\getenv indexer_password INDEXER_PASSWORD
\getenv migrator_password MIGRATOR_PASSWORD
BEGIN;
SET LOCAL search_path = pg_catalog;
SET LOCAL log_statement = 'none';
SET LOCAL log_min_error_statement = 'panic';
SET LOCAL password_encryption = 'scram-sha-256';
SELECT pg_advisory_xact_lock(437411021);
SELECT format('CREATE ROLE %I', role_name)
FROM unnest(ARRAY['popcatscan_api','popcatscan_indexer','popcatscan_migrator']) AS role_name
WHERE NOT EXISTS (SELECT FROM pg_roles WHERE rolname = role_name)
\gexec
DO $$
BEGIN
    IF EXISTS (SELECT FROM pg_auth_members m JOIN pg_roles r ON r.oid=m.member
               WHERE r.rolname IN ('popcatscan_api','popcatscan_indexer','popcatscan_migrator')) THEN
        RAISE EXCEPTION 'Unexpected role membership for a PopcatScan service account';
    END IF;
END
$$;
ALTER ROLE popcatscan_api LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD :'api_password';
ALTER ROLE popcatscan_indexer LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD :'indexer_password';
ALTER ROLE popcatscan_migrator LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS PASSWORD :'migrator_password';
REVOKE CREATE ON SCHEMA public FROM PUBLIC;
GRANT USAGE ON SCHEMA public TO popcatscan_api, popcatscan_indexer;
GRANT USAGE, CREATE ON SCHEMA public TO popcatscan_migrator;

-- Adopt only objects from the pre-role-separation migrations in this database.
SELECT format('ALTER %s public.%I OWNER TO popcatscan_migrator',
              CASE relkind WHEN 'v' THEN 'VIEW' ELSE 'TABLE' END, relname)
FROM pg_class
WHERE relnamespace='public'::regnamespace AND relowner=current_user::regrole
  AND relkind IN ('r','v') AND relname IN (
    '_sqlx_migrations', 'admin_audit', 'admin_brand_assets', 'admin_brand_versions',
    'admin_invitations', 'admin_login_limits', 'admin_policy', 'admin_profile_operations',
    'admin_runtime', 'admin_runtime_status', 'admin_sessions', 'admin_setting_changes',
    'admin_setting_proposals', 'admin_users', 'approved_token_profiles', 'blockchain_backfill_queue',
    'blockchain_bridges', 'blockchain_demo_rows', 'blockchain_deposit_contracts', 'blockchain_entries',
    'blocks', 'chain_totals', 'contract_opcode_fingerprints', 'contract_verification_jobs',
    'explorer_meta', 'explorer_node_samples', 'forked_blocks', 'live_verified_contracts', 'mcp_calls',
    'mcp_connections', 'mcp_consents', 'mcp_credentials', 'mcp_policy', 'mcp_rate',
    'more_contract_creations', 'more_event_logs', 'more_event_queue', 'nft_item_metadata',
    'nft_trades', 'observed_heads', 'public_message_signatures', 'report_cases', 'report_challenges',
    'report_entries', 'report_events', 'report_operation_receipts', 'report_overlays',
    'token_backfill_queue', 'token_indexed_blocks', 'token_profile_challenges',
    'token_profile_submissions', 'token_transfers', 'tokens', 'transactions', 'visible_token_profiles',
    'wallet_internal_calls', 'wallet_trace_blocks')
\gexec
SELECT format('ALTER FUNCTION %s OWNER TO popcatscan_migrator', oid::regprocedure)
FROM pg_proc
WHERE pronamespace='public'::regnamespace AND proowner=current_user::regrole
  AND proname IN (
    'enqueue_blockchain_block', 'enqueue_more_event_blocks', 'enqueue_token_receipts',
    'enqueue_wallet_trace_blocks', 'index_inserted_blocks', 'maintain_chain_totals', 'more_input_text',
    'refresh_blockchain_protocols', 'replace_wallet_trace_block', 'withdraw_mcp_setting_proposals')
\gexec
COMMIT;
