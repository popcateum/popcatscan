import { API_BASE_URL } from '$app/env/private';
import { proxyPublicApi } from '#lib/server/public-api.ts';
import type { RequestHandler } from './$types';

export const fallback: RequestHandler = ({ request }) => proxyPublicApi(request, API_BASE_URL);
