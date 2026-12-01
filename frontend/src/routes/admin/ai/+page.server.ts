import { adminOp } from '#lib/server/admin.ts';
import type { PageServerLoad } from './$types';
export type Connection = {
  id: string;
  version: number;
  name: string;
  scopes: string[];
  enabled: boolean;
  reportActions: string[];
  reportCategories: string[];
  dailyLimit: number;
  redirectUri: string | null;
  expiresAt: string;
  lastUsedAt: string | null;
  tokens: { id: string; expiresAt: string; oauth: boolean }[];
};
export type Connections = {
  enabled: boolean;
  connections: Connection[];
  availableScopes: string[];
  endpoint: string;
  recent: { at: string; name: string; tool: string; status: number }[];
};
export const load: PageServerLoad = async (event) => {
  await event.parent();
  return { operations: await adminOp<Connections>(event, 'mcp_manage_list', {}) };
};
