import type { PageServerLoad } from './$types';
import { clean, lookup } from '#lib/more/services/load.ts';
import type { Listing, SignatureRecord } from '#lib/more/services/types.ts';
export const load: PageServerLoad = async ({ url, fetch }) => {
  const q = clean(url, ['q']);
  return {
    ...(await lookup<Listing<SignatureRecord>>(fetch, 'signatures', q)),
    q: q.get('q') ?? '',
    path: url.pathname + url.search,
  };
};
