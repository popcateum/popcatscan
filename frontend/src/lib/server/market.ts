interface Quote {
  usd: number;
  btc: number;
  usd_market_cap: number;
  usd_24h_change: number | null;
  last_updated_at: number;
}
let quote: Quote | null = null;
let expiry = 0;
let pending: Promise<void> | undefined;

async function update() {
  try {
    const query =
      'ids=ethereum&vs_currencies=usd,btc&include_market_cap=true&include_24hr_change=true&include_last_updated_at=true';
    const response = await fetch('https://api.coingecko.com/api/v3/simple/price?' + query, {
      signal: AbortSignal.timeout(2200),
    });
    if (response.ok) {
      const { ethereum } = await response.json();
      if (
        [ethereum?.usd, ethereum?.btc, ethereum?.usd_market_cap, ethereum?.last_updated_at].every(
          Number.isFinite,
        )
      )
        quote = ethereum;
    }
  } catch {
    // Markets are optional and independent of indexed chain data.
  }
  expiry = Date.now() + 120_000;
}
export async function etherQuote() {
  if (Date.now() > expiry) {
    pending ??= update().finally(() => {
      pending = undefined;
    });
    await pending;
  }
  return quote;
}
