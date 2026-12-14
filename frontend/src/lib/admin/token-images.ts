import type { TokenMetadata } from '#lib/assets/types.ts';

export type IndexedToken = TokenMetadata & { address: string };

export type IndexedTokens = {
  items: IndexedToken[];
  page: number;
  hasMore: boolean;
};

export type TokenImage = IndexedToken & {
  revision: number | null;
  logoWebp: string | null;
  hasAdminImage: boolean;
};
