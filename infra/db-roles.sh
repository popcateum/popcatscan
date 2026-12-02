#!/bin/sh
set -eu
umask 077
for service in api indexer migrator; do
    dir="/credentials/$service"
    if [ ! -f "$dir/password" ]; then
        tmp=$(mktemp "$dir/.password.XXXXXX")
        od -An -N32 -tx1 /dev/urandom | tr -d ' \n' > "$tmp"
        test "$(wc -c < "$tmp")" -eq 64
        chown 65532:65532 "$tmp"
        chmod 0400 "$tmp"
        ln "$tmp" "$dir/password" || test -f "$dir/password"
        rm -f "$tmp"
    fi
done
export API_PASSWORD="$(cat /credentials/api/password)"
export INDEXER_PASSWORD="$(cat /credentials/indexer/password)"
export MIGRATOR_PASSWORD="$(cat /credentials/migrator/password)"
exec psql -X -q -v ON_ERROR_STOP=1 -f /setup/db-roles.sql
