import type { PageServerLoad } from './$types';
import { loadStream } from '#lib/server/assets/load.ts';

export const load: PageServerLoad = (event) => loadStream(event, 'tokens');
