import type { PageServerLoad } from './$types';
import type { NativeTransfer, PageResult } from '#lib/types.ts';
import { api } from '#lib/server/api.ts';
import { pns } from '#lib/server/pns.ts';
import { pageOf } from '#lib/detail/format.ts';

export const load: PageServerLoad = async ({ fetch, url, parent }) => {
  const filter = new URLSearchParams();
  for (const key of ['address', 'tx']) {
    const value = url.searchParams.get(key);
    if (value) filter.set(key, value);
  }
  const result = await api<PageResult<NativeTransfer>>(
    fetch,
    '/native-transfers?page=' + pageOf(url) + '&' + filter,
  );
  const pnsNames = pns.names((await parent()).overview, result.items);
  return { result, path: '/native-transfers?' + filter, filter: filter.toString(), pnsNames };
};
