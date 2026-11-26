import type { PageServerLoad } from './$types';
import { loadCatalog } from '#lib/server/assets/load.ts';

export const load: PageServerLoad = (event) => loadCatalog(event, 'collections');
