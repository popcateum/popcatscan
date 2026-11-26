import type { PageServerLoad } from './$types';
import { api } from '#lib/server/api.ts';
import type { Block } from '#lib/types.ts';
import { clean, lookup } from '#lib/more/services/load.ts';
import type { Listing, Message } from '#lib/more/services/types.ts';
export const load: PageServerLoad = async ({ url, fetch }) => {
  const q = clean(url, ['address', 'q']);
  const [messages, genesis] = await Promise.all([
    lookup<Listing<Message>>(fetch, 'messages', q),
    api<Block>(fetch, '/block/0').catch(() => null),
  ]);
  return {
    ...messages,
    genesisHash: genesis?.hash ?? null,
    params: Object.fromEntries(q),
    path: url.pathname + url.search,
  };
};
