import type { PageServerLoad } from './$types';
import { articles } from '#lib/resources/library.ts';

export const load: PageServerLoad = ({ url }) => {
  const q = (url.searchParams.get('q') ?? '').trim();
  const categories = [...new Set(articles.map((a) => a.category))].map((name) => ({
    name,
    count: articles.filter((a) => a.category === name).length,
  }));
  const category = categories.find((c) => c.name === url.searchParams.get('category'))?.name ?? '';
  return {
    q,
    category,
    categories,
    open: url.searchParams.get('article'),
    articles: articles.filter(
      (a) =>
        (!category || a.category === category) &&
        [a.title, a.category, a.body].join(' ').toLowerCase().includes(q.toLowerCase()),
    ),
  };
};
