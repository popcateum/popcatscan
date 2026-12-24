-- Applied as the non-superuser schema owner after migrations.
GRANT SELECT ON native_transfers TO popcatscan_api;
GRANT SELECT, INSERT ON native_transfers TO popcatscan_indexer;
GRANT SELECT ON
    admin_audit, admin_brand_assets, admin_brand_versions, admin_invitations, admin_login_limits,
    admin_policy, admin_profile_operations, admin_runtime, admin_runtime_status, admin_sessions,
    admin_setting_changes, admin_setting_proposals, admin_token_logos, admin_users, approved_token_profiles,
    blockchain_backfill_queue, blockchain_bridges, blockchain_demo_rows, blockchain_deposit_contracts,
    blockchain_entries, blocks, chain_totals, contract_opcode_fingerprints, contract_verification_jobs,
    explorer_meta, explorer_node_samples, forked_blocks, live_verified_contracts,
    mcp_calls, mcp_connections, mcp_consents, mcp_credentials, mcp_policy, mcp_rate,
    more_contract_creations, more_event_logs, more_event_queue, nft_item_metadata, nft_trades,
    observed_heads, public_message_signatures, report_cases, report_challenges, report_entries,
    report_events, report_operation_receipts, report_overlays, token_backfill_queue, token_indexed_blocks,
    token_profile_challenges, token_profile_display_source, token_profile_submissions, token_transfers, tokens, transactions,
    visible_token_profiles, wallet_internal_calls, wallet_trace_blocks
TO popcatscan_api;
GRANT INSERT ON
    admin_audit, admin_brand_assets, admin_brand_versions, admin_invitations, admin_login_limits,
    admin_profile_operations, admin_runtime_status, admin_sessions, admin_setting_changes,
    admin_setting_proposals, admin_token_logos, admin_users, contract_opcode_fingerprints, contract_verification_jobs,
    explorer_node_samples, live_verified_contracts, mcp_calls, mcp_connections, mcp_consents,
    mcp_credentials, mcp_rate, nft_item_metadata, public_message_signatures, report_cases,
    report_challenges, report_entries, report_events, report_operation_receipts,
    token_profile_challenges, token_profile_submissions, wallet_internal_calls
TO popcatscan_api;
GRANT UPDATE ON
    admin_audit, admin_login_limits, admin_policy, admin_runtime, admin_runtime_status,
    admin_setting_proposals, admin_token_logos, admin_users, contract_verification_jobs, live_verified_contracts,
    mcp_connections, mcp_consents, mcp_credentials, mcp_policy, mcp_rate, nft_item_metadata,
    public_message_signatures, report_cases, report_entries, token_profile_submissions, wallet_trace_blocks
TO popcatscan_api;
GRANT DELETE ON admin_invitations, admin_sessions, contract_verification_jobs, explorer_node_samples,
    mcp_consents, report_challenges, token_profile_challenges TO popcatscan_api;
GRANT EXECUTE ON FUNCTION public.lock_canonical_block(text, bigint) TO popcatscan_api;

GRANT SELECT ON admin_runtime, admin_runtime_status, blockchain_backfill_queue, blockchain_bridges,
    blockchain_deposit_contracts, blockchain_entries, blocks, chain_totals, explorer_meta, forked_blocks,
    more_contract_creations, more_event_logs, more_event_queue, nft_trades, observed_heads,
    token_backfill_queue, token_indexed_blocks, token_transfers, tokens, transactions, wallet_trace_blocks
TO popcatscan_indexer;
GRANT INSERT ON admin_runtime_status, blockchain_backfill_queue, blockchain_entries, blocks, explorer_meta,
    forked_blocks, more_contract_creations, more_event_logs, more_event_queue, nft_trades, observed_heads,
    token_backfill_queue, token_indexed_blocks, token_transfers, tokens, transactions, wallet_trace_blocks
TO popcatscan_indexer;
GRANT UPDATE ON admin_runtime_status, blockchain_backfill_queue, blocks, chain_totals, explorer_meta,
    forked_blocks, more_event_queue, observed_heads, token_backfill_queue, tokens TO popcatscan_indexer;
GRANT DELETE ON blockchain_backfill_queue, blockchain_entries, blocks, explorer_meta, more_event_queue,
    observed_heads, token_backfill_queue, tokens, wallet_trace_blocks TO popcatscan_indexer;
GRANT SELECT, UPDATE, DELETE ON amsterdam_header_queue TO popcatscan_indexer;
GRANT SELECT ON system_addresses TO popcatscan_api;
