import type { Branding } from '#lib/network.ts';
export type AssetSlot = 'siteLogo' | 'chainLogo' | 'favicon';
export type Runtime = {
  revision: number;
  rpc: string;
  confirmations: number | null;
  pollSeconds: number | null;
  startBlock: number | null;
};
export type Settings = {
  branding: Branding;
  brandHistory: { revision: number; headerTitle: string; actor: string; at: string }[];
  history: {
    at: string;
    actor: string;
    operation: string;
    previous: Record<string, unknown>;
    published: Record<string, unknown>;
  }[];
  defaults: { chainName: string; currencySymbol: string };
  origin: string | null;
  policy: {
    revision: number;
    reportsEnabled: boolean;
    profilesEnabled: boolean;
    logosEnabled: boolean;
    retentionDays: number;
    reportCategories: string[];
  };
  runtime: {
    desired: Runtime;
    services: (Runtime & {
      service: string;
      appliedAt: string;
      lastSeen: string;
      online: boolean;
      error: string | null;
    })[];
    indexed: {
      height: number | null;
      first: number | null;
      genesis: string | null;
      remaining: number;
      mode: string | null;
    };
    chainId: number;
    rpcHeight: number | null;
    lag: number | null;
  };
  rpcCandidates: string[];
};
