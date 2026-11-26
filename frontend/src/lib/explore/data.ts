export type Sample = {
  time: number;
  height: number;
  client: string | null;
  peers: number | null;
  pending: number | null;
  quotes: [string, string, string] | null;
  source: string;
};
export type NodeData = {
  node: Sample | null;
  days: number;
  history: { time: number; peers: number; samples: number }[];
};
export type Rank = {
  address: string;
  fee: string;
  recent: string;
  share3: number | null;
  share: number | null;
};
export type GasData = {
  actions: { label: string; gas: number; count: number }[];
  summary: {
    block: number | null;
    time: number | null;
    base: string | null;
    txPerBlock: number | null;
    utilization: number | null;
  };
  quote: Sample | null;
  history: { time: number; low: string; average: string; high: string }[];
  heat: { time: number; wei: string; count: number }[];
  observations: { block: number; time: number; low: string; average: string; high: string }[];
  prices: { block: number; time: number; low: string; average: string; high: string }[];
  guzzlers: Rank[];
  spenders: Rank[];
};
export type LabelData = {
  labels: { label: string; count: number }[];
  rows: { address: string; name: string }[];
  count: number;
  page: number;
};
export type NameData = {
  registry: string | null;
  block?: number;
  q: string;
  name?: string | null;
  addresses?: string[];
  issue?: string | null;
  rows: { owner: string; name: string; sender: string; tx: string; block: number; time: number }[];
  count: number;
  page: number;
};
export type PoolRow = {
  fee: number | null;
  pool: string;
  proto: string;
  token0: string | null;
  token1: string | null;
  decimals0: number | null;
  decimals1: number | null;
  symbol0: string | null;
  symbol1: string | null;
  created: number | null;
  swaps: number;
  today: number;
  tx?: string;
  block?: number;
  log?: number;
  time?: number;
  recipient?: string;
  amounts?: [string, string] | null;
};
export type DexData = { rows: PoolRow[]; count: number; page: number; pending: number };
export const utc = (s: number) =>
  new Date(s * 1000).toISOString().slice(0, 19).replace('T', ' ') + ' UTC';
export function gwei(s: string | undefined | null) {
  if (s == null) return '—';
  const n = BigInt(s),
    whole = n / 1000000000n,
    frac = (n % 1000000000n).toString().padStart(9, '0').replace(/0+$/, '');
  return whole.toLocaleString('en-US') + (frac ? '.' + frac : '');
}
export function href(
  path: string,
  params: { toString(): string },
  changes: Record<string, string | number | null>,
) {
  const copy = new URLSearchParams(params.toString());
  for (const [key, v] of Object.entries(changes)) {
    if (v == null || v === '') copy.delete(key);
    else copy.set(key, String(v));
  }
  return path + (copy.size ? '?' + copy : '');
}
