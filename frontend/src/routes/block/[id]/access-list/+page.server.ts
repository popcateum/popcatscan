import { error } from '@sveltejs/kit';
import { POPCORNSCAN_URL } from '$app/env/private';
import { api } from '#lib/server/api.ts';
import { verifiedAccounts } from '#lib/server/access-list.ts';
import { pageOf } from '#lib/detail/format.ts';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ fetch, params, parent, url }) => {
  const hash = params.id.toLowerCase();
  if (!/^0x[0-9a-f]{64}$/.test(hash) || (await parent()).overview?.chainId !== 1213)
    error(404, 'Unknown Popcateum block.');
  type Header = { blockAccessListHash: string | null; slotNumber: string | number | null };
  const block = await api<Header>(fetch, '/block/' + hash);
  const header = block.blockAccessListHash
    ? block
    : await api<Header | null>(fetch, '/block/' + hash + '/header');
  const base = { hash, root: header?.blockAccessListHash, slot: header?.slotNumber?.toString() };
  if (!base.root || !base.slot) return { ...base, result: null };
  try {
    const res = await fetch(new URL('/access-list/' + hash, POPCORNSCAN_URL), {
      signal: AbortSignal.timeout(6000),
      redirect: 'error',
      credentials: 'omit',
    });
    if (!res.ok) return { ...base, result: null };
    const payload = await res.json();
    if (payload.hash !== hash || String(payload.slot) !== base.slot) return { ...base, result: null };
    const accounts = verifiedAccounts(payload.rlp, base.root);
    const page = pageOf(url);
    return {
      ...base,
      result: {
        page,
        pageSize: 25,
        total: accounts.length,
        items: accounts.slice(25 * (page - 1), 25 * page),
      },
    };
  } catch {
    return { ...base, result: null };
  }
};
