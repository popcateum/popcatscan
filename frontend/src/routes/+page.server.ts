import type { PageServerLoad } from './$types';
import { feedCookie, feedPair, type FeedKind } from '#lib/dashboard.ts';
import { api } from '#lib/server/api.ts';
import type { Transfer } from '#lib/assets/types.ts';
import type { PageResult } from '#lib/types.ts';

export const load: PageServerLoad = async ({ cookies, fetch, depends }) => {
  depends('explorer:overview', 'explorer:dashboard');
  const feeds = feedPair(cookies.get(feedCookie));
  async function events(kind: FeedKind) {
    if (kind !== 'mints' && kind !== 'transfers') return null;
    const path =
      kind === 'mints' ? '/nfts/mints?pageSize=6' : '/token-transfers?standard=ERC-20&pageSize=6';
    return api<PageResult<Transfer>>(fetch, path)
      .then((r) => r.items)
      .catch(() => null);
  }
  return { feeds, feedEvents: await Promise.all(feeds.map(events)) };
};
