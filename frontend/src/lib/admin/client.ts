export async function runAdmin<T = Record<string, any>>(
  name: string,
  args: unknown = {},
): Promise<T> {
  const res = await fetch('/admin/op/' + encodeURIComponent(name), {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(args),
  });
  const data = await res.json();
  if (!res.ok) throw new Error(data.error || 'Operation failed.');
  return data;
}
export const formatDate = (v?: string | null) =>
  v ? new Date(v).toLocaleString('en-GB', { timeZone: 'UTC' }) + ' UTC' : '—';
export const label = (v: string) => v.replaceAll('_', ' ').replace(/^./, (c) => c.toUpperCase());
