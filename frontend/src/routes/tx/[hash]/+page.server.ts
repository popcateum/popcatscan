import type { PageServerLoad } from './$types';
import type { Tx, PageResult, NativeTransfer } from '#lib/types.ts';
import type { Transfer } from '#lib/assets/types.ts';
import { api } from '#lib/server/api.ts';
import { pns } from '#lib/server/pns.ts';
export const load: PageServerLoad = async ({ fetch, params, parent }) => {
  const hash = encodeURIComponent(params.hash);
  const [tx, events, native] = await Promise.all([
    api<Tx & { protocols: string[]; systemLabel: string | null }>(fetch, '/tx/' + hash),
    api<PageResult<Transfer>>(fetch, '/token-transfers?pageSize=10&tx=' + hash),
    api<PageResult<NativeTransfer>>(fetch, '/native-transfers?pageSize=10&tx=' + hash),
  ]);
  const pnsNames = pns.names((await parent()).overview, [tx, ...native.items, ...events.items]);
  return { tx, events, native, pnsNames };
};
