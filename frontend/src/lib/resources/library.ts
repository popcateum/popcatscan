export interface DirectoryEntry {
  title: string;
  category: string;
  description: string;
  href: string;
  chainId?: number;
}
export const directory: DirectoryEntry[] = [
  {
    title: 'Popcateum',
    category: 'Network',
    description: 'The Popcateum network homepage and ecosystem information.',
    href: 'https://popcateum.org/',
    chainId: 1213,
  },
  {
    title: 'Popcateum execution client',
    category: 'Development',
    description: 'Source code and releases for the Go implementation of the Popcateum client.',
    href: 'https://github.com/popcateum/go-popcateum',
    chainId: 1213,
  },
  {
    title: 'Popeye (POPEYE)',
    category: 'Token contracts',
    description:
      'ERC-20 contract observed on Popcateum. Open its tracker to inspect the contract metadata.',
    href: '/token/0x67b21ae3c8d1d1b86c0290b49d854262ac1d9eeb',
    chainId: 1213,
  },
  {
    title: 'Ethereum',
    category: 'Network',
    description: 'Network documentation, wallets and developer guides for Ethereum.',
    href: 'https://ethereum.org/',
    chainId: 1,
  },
  {
    title: 'PopcatScan API',
    category: 'Development',
    description: 'Query the same blocks, addresses and asset transfers displayed by this explorer.',
    href: '/api-docs',
  },
  {
    title: 'ERC-20',
    category: 'Token standards',
    description: 'Contract interface and transfer events for fungible tokens.',
    href: 'https://eips.ethereum.org/EIPS/eip-20',
  },
  {
    title: 'ERC-721',
    category: 'Token standards',
    description: 'Ownership, token identifiers and transfers for non-fungible assets.',
    href: 'https://eips.ethereum.org/EIPS/eip-721',
  },
  {
    title: 'ERC-1155',
    category: 'Token standards',
    description: 'Single and batch transfers for multi-token contracts.',
    href: 'https://eips.ethereum.org/EIPS/eip-1155',
  },
  {
    title: 'Solidity documentation',
    category: 'Development',
    description: 'Language reference for contracts deployed to EVM networks.',
    href: 'https://docs.soliditylang.org/',
  },
  {
    title: 'Seaport',
    category: 'NFT marketplaces',
    description: 'Protocol contracts and event definitions for signed marketplace orders.',
    href: 'https://github.com/ProjectOpenSea/seaport',
  },
];
export const articles = [
  {
    id: 'index-coverage',
    title: 'Which blocks and assets can I find here?',
    category: 'Explorer',
    body: 'PopcatScan follows the configured EVM node and stores confirmed blocks. A new installation can start at a chosen block height. Totals and rankings cover the records in this database. Earlier blocks and transfers may fall outside that range.',
    label: 'View indexed blocks',
    href: '/blocks',
  },
  {
    id: 'find-a-token',
    title: 'How do I find the right token contract?',
    category: 'Tokens',
    body: 'Open the token tracker and search by contract address, name or symbol. A contract address identifies an asset on a particular chain. Names and symbols can be shared by several contracts. When a contract does not expose decimals, the explorer displays integer base units.',
    label: 'Open the token tracker',
    href: '/tokens',
  },
  {
    id: 'transfer-flow',
    title: 'How do I read a token flow?',
    category: 'Tokens',
    body: 'Choose an ERC-20 contract and a time window. Each connection groups transfers between one sender and one recipient. Its amount is the sum of the indexed transfers for that pair. The same units can move through several connections.',
    label: 'Open Token Flow Visualizer',
    href: '/tokenflow',
  },
  {
    id: 'mint-and-transfer',
    title: 'What does an NFT mint represent?',
    category: 'NFTs',
    body: 'An ERC-721 or ERC-1155 transfer from the zero address records a mint. An ERC-721 token ID identifies a single item. An ERC-1155 ID can represent several units. A batch event can therefore appear as several rows in the same transaction.',
    label: 'View the latest mints',
    href: '/nft-latest-mints',
  },
  {
    id: 'marketplace-sales',
    title: 'How are NFT sales identified?',
    category: 'NFTs',
    body: 'The trades page shows supported marketplace orders whose NFT movement matches a transfer in the same receipt. A trade records the buyer, seller and payment asset. A gift or wallet-to-wallet transfer appears in the transfer feed.',
    label: 'View marketplace trades',
    href: '/nft-trades',
  },
  {
    id: 'rankings',
    title: 'What do the rankings measure?',
    category: 'Explorer',
    body: 'The token and collection trackers rank activity observed in indexed blocks. Resource leaderboards count transactions or produced blocks over the selected period. For contract rankings, the explorer counts transactions sent to known token and collection contracts.',
    label: 'Explore the leaderboard',
    href: '/leaderboard',
  },
  {
    id: 'daily-digest',
    title: 'How do I follow the network digest?',
    category: 'Resources',
    body: 'The newsletter summarizes each indexed UTC day. Open an issue for daily block, transaction and transfer counts. Add the RSS feed URL to a feed reader to receive published daily issues.',
    label: 'Open the newsletter',
    href: '/newsletter',
  },
];
