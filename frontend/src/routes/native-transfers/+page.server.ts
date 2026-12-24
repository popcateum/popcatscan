import type { PageServerLoad } from './$types';
import type { NativeTransfer, PageResult } from '#lib/types.ts';
import { api } from '#lib/server/api.ts';
import { pageOf } from '#lib/detail/format.ts';

export const load: PageServerLoad = async ({ fetch, url }) => {
  const filter = new URLSearchParams();
  for (const key of ['address', 'tx']) {
    const value = url.searchParams.get(key);
    if (value) filter.set(key, value);
  }
  const result = await api<PageResult<NativeTransfer>>(
    fetch,
    '/native-transfers?page=' + pageOf(url) + '&' + filter,
  );
  return { result, path: '/native-transfers?' + filter, filter: filter.toString() };
};
