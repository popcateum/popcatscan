-- Verification holds a canonical block stable without granting the API UPDATE on blocks.
CREATE FUNCTION public.lock_canonical_block(expected_hash text, expected_number bigint DEFAULT NULL)
RETURNS boolean LANGUAGE sql VOLATILE SECURITY DEFINER
SET search_path = pg_catalog, pg_temp AS $$
    SELECT EXISTS (
        SELECT FROM public.blocks
        WHERE hash = expected_hash AND (expected_number IS NULL OR number = expected_number)
        FOR SHARE
    )
$$;
REVOKE ALL ON FUNCTION public.lock_canonical_block(text, bigint) FROM PUBLIC;
