import type { Implementation, VerifiedContract } from '#lib/blockchain/views.ts';

export const contractViews = {
  code: 'Code',
  readContract: 'Read Contract',
  writeContract: 'Write Contract',
  readProxyContract: 'Read as Proxy',
  writeProxyContract: 'Write as Proxy',
} as const;

export type ContractView = keyof typeof contractViews;

export interface ContractInterface {
  address: string;
  abiAddress: string;
  codeHash: string;
  genesisHash: string;
  chainId: number;
  blockNumber: number;
  blockHash: string;
  abi: unknown[];
}

export interface SimilarDeployment {
  address: string;
  name: string;
  matchType: 'Similar Match';
}

export interface ContractWorkspaceData {
  similar?: SimilarDeployment | null;
  verifiedName: string | null;
  contract: VerifiedContract | null;
  implementation: Implementation | null;
  view: ContractView;
  interaction: ContractInterface | null;
  interfaceError: string | null;
}

export function isContractView(value: string | null): value is ContractView {
  return value !== null && Object.hasOwn(contractViews, value);
}

export function asProxy(view: ContractView) {
  return view === 'readProxyContract' || view === 'writeProxyContract';
}

export function contractViewUrl(path: string, view: ContractView, standalone = false) {
  const query = new URLSearchParams();
  if (!standalone) query.set('tab', 'contract');
  if (view !== 'code') query.set('view', view);
  return path + (query.size ? '?' + query : '') + '#' + view;
}

// Fragments are visible only to the browser. Mirror incoming explorer links into
// the route's query so SSR, reload and Back all select the same contract view.
export function contractFragmentRedirect(url: URL, standalone = false): string | null {
  const view = url.hash.slice(1);
  if (!isContractView(view)) return null;
  if ((standalone || url.searchParams.get('tab') === 'contract') &&
      (url.searchParams.get('view') ?? 'code') === view) return null;
  return contractViewUrl(url.pathname, view, standalone);
}
