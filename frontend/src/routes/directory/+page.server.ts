import type { PageServerLoad } from './$types';
import { directory } from '#lib/resources/library.ts';
export const load: PageServerLoad = async ({ url, parent }) => {
  const { overview } = await parent();
  const all = directory.filter((e) => e.chainId == null || e.chainId === overview?.chainId);
  const categories = [...new Set(all.map((e) => e.category))];
  const q = (url.searchParams.get('q') ?? '').trim();
  const category = categories.find((c) => c === url.searchParams.get('category')) ?? '';
  const entries = all.filter(
    (e) =>
      (!category || category === e.category) &&
      [e.title, e.description, e.category].join(' ').toLowerCase().includes(q.toLowerCase()),
  );
  return { entries, q, category, categories };
};
