import type { PageServerLoad } from './$types';
import { digestIssue } from '#lib/server/digest.ts';
export const load: PageServerLoad = ({ fetch, params }) => digestIssue(fetch, params.date);
