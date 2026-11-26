import { error } from '@sveltejs/kit';
import type { PageServerLoad } from './$types';
import type { Asset, Flow } from '#lib/assets/types.ts';
import type { PageResult } from '#lib/types.ts';
import { api } from '#lib/server/api.ts';

export const load: PageServerLoad = async ({ fetch, url }) => {
  const options = await api<PageResult<Asset>>(fetch, '/tokens?pageSize=50');
  const requested = url.searchParams.get('contract')?.trim().toLowerCase() || '';
  const days = url.searchParams.get('days') || '14';
  const limit = url.searchParams.get('limit') || '10';
  if (!['all', '1', '7', '14', '30', '90'].includes(days) || !['10', '20', '30'].includes(limit)) {
    error(400, 'Choose a supported period and number of address pairs.');
  }
  let asset = options.items.find((item) => item.address === requested) ?? null;
  if (requested && !asset)
    asset = await api<Asset>(fetch, '/token/' + encodeURIComponent(requested));
  if (!requested) asset = options.items[0] ?? null;
  if (asset && asset.standard !== 'ERC-20')
    error(400, 'Choose an ERC-20 token for the flow visualizer.');
  let flow: Flow | null = null;
  if (asset) {
    flow =
      asset.indexed === false
        ? { days: days === 'all' ? null : Number(days), edges: [] }
        : await api<Flow>(
            fetch,
            '/token/' + asset.address + '/flow?days=' + days + '&limit=' + limit,
          );
  }
  return { options: options.items, asset, flow, days, limit };
};
