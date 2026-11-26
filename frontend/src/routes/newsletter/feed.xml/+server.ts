import type { RequestHandler } from './$types';
import { digestArchive, summary } from '#lib/server/digest.ts';
const escape = (v: string) =>
  v.replace(
    /[&<>"']/g,
    (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&apos;' })[c]!,
  );
export const GET: RequestHandler = async ({ url, fetch }) => {
  const { issues } = await digestArchive(fetch);
  const home = escape(new URL('/newsletter', url).href);
  const items = issues
    .map((d) => {
      const link = home + '/' + d.date;
      return (
        '<item><title>Network digest · ' +
        d.date +
        '</title><link>' +
        link +
        '</link><guid>' +
        link +
        '</guid><pubDate>' +
        new Date(d.date + 'T23:59:59Z').toUTCString() +
        '</pubDate><description>' +
        escape(summary(d)) +
        '</description></item>'
      );
    })
    .join('');
  const body =
    '<?xml version="1.0" encoding="UTF-8"?><rss version="2.0"><channel><title>PopcatScan Network Newsletter</title><link>' +
    home +
    '</link><description>Daily indexed network activity.</description>' +
    items +
    '</channel></rss>';
  return new Response(body, {
    headers: {
      'Content-Type': 'application/rss+xml; charset=utf-8',
      'Cache-Control': 'public, max-age=300',
    },
  });
};
