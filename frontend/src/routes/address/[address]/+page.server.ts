import { reportNotices } from '#lib/server/report-notices.ts';
import { isHttpError } from '@sveltejs/kit';
import type { PageServerLoad } from './$types';
import type { Standard } from '#lib/assets/types.ts';
import { pageOf } from '#lib/detail/format.ts';
import type { BlockchainPage } from '#lib/blockchain/views.ts';
import { loadContractCode } from '#lib/server/contract-code.ts';
import type { Transfer } from '#lib/assets/types.ts';
import type { Block, Tx, PageResult } from '#lib/types.ts';
import { api } from '#lib/server/api.ts';
import {
  directions,
  walletTabs,
  type Activity,
  type WalletAnalytics,
  type WalletTab,
} from '#lib/wallet/types.ts';

const standards: Partial<Record<WalletTab, Standard>> = {
  erc20: 'ERC-20',
  erc721: 'ERC-721',
  erc1155: 'ERC-1155',
};

export const load: PageServerLoad = async ({ fetch, params, url }) => {
  const tab = walletTabs.find((id) => id === url.searchParams.get('tab')) ?? 'transactions';
  const direction =
    directions.find((value) => value === url.searchParams.get('direction')) ?? 'all';
  const block = url.searchParams.get('block')?.trim() || '';
  const query = new URLSearchParams({ page: String(pageOf(url)) });
  const path = '/address/' + encodeURIComponent(params.address.toLowerCase());
  const activeParams = new URLSearchParams();
  if (tab !== 'transactions') activeParams.set('tab', tab);
  if (tab === 'transactions' && direction !== 'all') activeParams.set('direction', direction);
  if (tab === 'internal' && block) activeParams.set('block', block);
  const activityPath = path + (activeParams.size ? '?' + activeParams : '');
  async function loadActivity(): Promise<Activity> {
    try {
      if (tab === 'transactions') {
        query.set('direction', direction);
        return {
          kind: tab,
          result: await api<PageResult<Tx>>(fetch, path + '/transactions?' + query),
        };
      }
      if (tab === 'mined')
        return {
          kind: tab,
          result: await api<PageResult<Block>>(fetch, path + '/blocks?' + query),
        };
      if (tab === 'analytics')
        return { kind: tab, stats: await api<WalletAnalytics>(fetch, path + '/analytics') };
      if (tab === 'assets') return { kind: tab };
      if (tab === 'contract')
        return {
          kind: tab,
          workspace: await loadContractCode(fetch, encodeURIComponent(params.address.toLowerCase()), url.searchParams.get('view')),
        };
      query.set('address', params.address.toLowerCase());
      if (tab === 'internal') {
        if (block && (!/^\d+$/.test(block) || !Number.isSafeInteger(Number(block)))) {
          return { kind: 'error', message: 'Enter a valid nonnegative block number.' };
        }
        if (block) {
          query.set('block', String(Number(block)));
          return {
            kind: tab,
            result: await api<BlockchainPage>(fetch, '/blockchain/internal?' + query),
          };
        }
        return { kind: tab, result: await api<BlockchainPage>(fetch, path + '/internal?' + query) };
      }
      const standard = standards[tab]!;
      query.set('standard', standard);
      return {
        kind: 'transfers',
        standard,
        result: await api<PageResult<Transfer>>(fetch, '/token-transfers?' + query),
      };
    } catch (err) {
      return {
        kind: 'error',
        message: isHttpError(err) ? err.body.message : 'Unable to load wallet activity.',
      };
    }
  }
  const [activity, notices] = await Promise.all([loadActivity(), reportNotices(fetch, 'contract',params.address)]);
  return { tab, activity, notices, activityPath, direction, block };
};
