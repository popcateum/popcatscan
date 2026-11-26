import type { ActivityDay } from './data';

export const charts = [
  {
    slug: 'tx',
    title: 'Daily Transactions',
    unit: 'Transactions',
    about: 'The number of transactions included in indexed blocks each UTC day.',
  },
  {
    slug: 'tokenerc-20txns',
    title: 'ERC-20 Daily Token Transfers',
    unit: 'ERC-20 transfers',
    about:
      'The number of ERC-20 transfer events observed in indexed transaction receipts each UTC day.',
  },
  {
    slug: 'blocks',
    title: 'Daily Block Count',
    unit: 'Blocks',
    about: 'The number of indexed canonical blocks produced each UTC day.',
  },
  {
    slug: 'nft-transfers',
    title: 'Daily NFT Transfers',
    unit: 'NFT transfers',
    about:
      'The number of indexed ERC-721 and ERC-1155 transfers each UTC day, including mint and batch transfer entries.',
  },
  {
    slug: 'gasused',
    title: 'Daily Gas Used',
    unit: 'Gas used',
    about: 'The total gas consumed by transactions in indexed blocks each UTC day.',
  },
] as const;
export type Chart = (typeof charts)[number];

export function chartValue(day: ActivityDay, slug: Chart['slug']) {
  switch (slug) {
    case 'tx':
      return String(day.transactions);
    case 'tokenerc-20txns':
      return String(day.tokenTransfers - day.nftTransfers);
    case 'blocks':
      return String(day.blocks);
    case 'nft-transfers':
      return String(day.nftTransfers);
    case 'gasused':
      return day.gasUsed;
  }
}

export function chartSeries(history: ActivityDay[], slug: Chart['slug']) {
  return history.map((day) => ({ date: day.date, transactions: chartValue(day, slug) }));
}
