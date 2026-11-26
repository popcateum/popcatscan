import type { PageServerLoad } from './$types';
import { digestArchive } from '#lib/server/digest.ts';
export const load: PageServerLoad = ({ fetch }) => digestArchive(fetch);
