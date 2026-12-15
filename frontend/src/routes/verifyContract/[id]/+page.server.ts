import { api } from '#lib/server/api.ts';
import type { PageServerLoad } from './$types';

interface Ticket {
  address: string;
  contract: string;
  compiler: string;
  status: 'queued' | 'running' | 'verified' | 'failed' | 'superseded';
  message: string | null;
  matchType: string | null;
}
export const load: PageServerLoad = async ({ params, fetch, depends }) => {
  depends('explorer:verification');
  return { ticket: await api<Ticket>(fetch, '/verification/' + encodeURIComponent(params.id)) };
};
