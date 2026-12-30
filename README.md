# PopcatScan

**English** | [한국어](README.ko.md)

PopcatScan is a self-hosted block explorer for Popcateum and other EVM chains. It indexes blocks and transaction receipts from an Ethereum JSON-RPC endpoint into PostgreSQL. You can search by block number, hash, or wallet address, follow token transfers, and inspect verified contracts.

![PopcatScan dashboard showing the search bar, network statistics, latest blocks, and recent transactions](docs/preview.jpg)

## Try the demo

From the repository root, run the following with Docker and Docker Compose v2 or later. The demo uses synthetic Ethereum data and runs without an RPC endpoint.

```sh
docker compose --profile demo up -d --build
docker compose logs -f demo
```

Once the `demo` service exits with code 0, open a recent transaction and follow its sender address to see the wallet's activity. The seed data also includes ERC-20 transfers, NFT mints, and example sales. [Open the explorer](http://127.0.0.1:3000) · [Browse the API](http://127.0.0.1:3000/api-docs)

```sh
curl -fsS http://127.0.0.1:8080/health
curl -fsS http://127.0.0.1:8080/api/overview
curl -fsS 'http://127.0.0.1:8080/api/blocks?page=1&pageSize=2'
```

The overview returns `"dataMode": "demo"` after seeding. To stop the demo and keep its database for the next run, use `docker compose --profile demo down`.

## Choose the web design

The web server reads `DESIGN_MODE` at startup. Use `classic` for the original PopcatScan layout or `popcateum` for the official site's pixel design. Unset, empty, and unrecognized values select `classic`. Both designs respect admin branding and the browser's color theme. This setting has no effect on the chain or indexer.

For an existing deployment, set `DESIGN_MODE=popcateum` in its environment file. Substitute the file you already use in the following commands. Build the updated web image once.

```sh
docker compose --env-file .env.live.local up -d --build --no-deps web
```

After a mode change, run the following command to recreate just the web container and refresh the browser. A plain `docker compose restart` keeps the old environment.

```sh
docker compose --env-file .env.live.local up -d --no-deps web
```

For Node.js, run `npm ci && npm run build` once in `frontend`. Start the same build with `DESIGN_MODE=popcateum npm start` or `DESIGN_MODE=classic npm start`. The development server also accepts `DESIGN_MODE=popcateum npm run dev`.

## Index a live chain

Each database holds one chain. For a **new** live instance, copy the template to a separate local file. The project name below gives the live index its own PostgreSQL volume, and the ports let it run alongside the demo.

```sh
cp .env.example .env.live.local
```

Edit these entries in `.env.live.local` before the first launch. The chain values in the template are for Ethereum mainnet.

| Setting | Value for the live instance |
| --- | --- |
| `COMPOSE_PROJECT_NAME` and `COMPOSE_PROFILES` | Uncomment `COMPOSE_PROJECT_NAME=popcatscan-live` and `COMPOSE_PROFILES=live`. |
| `WEB_PORT` and `API_PORT` | Set to `3001` and `8081` respectively. |
| `RPC_URL` | Set the HTTP(S) JSON-RPC URL reachable **from the containers**. |
| `CHAIN_ID`, `CHAIN_NAME`, `CURRENCY_SYMBOL` | Match the target network. For Popcateum mainnet use `1213`, `"Popcateum Mainnet"`, and `POP`. |
| `POSTGRES_PASSWORD` | Set a unique password before initializing the volume. Generate it with `openssl rand -hex 32`. The database and role setup job use this administrator password. |
| `START_BLOCK` | Leave empty to start at the node's head minus `CONFIRMATIONS`. Set to `0` for genesis, or enter a decimal height. The node must serve blocks and receipts for the requested range. |

```sh
docker compose --env-file .env.live.local up -d --build
docker compose --env-file .env.live.local logs -f indexer
```

After the indexer connects, the overview reports `"dataMode": "live"`. Counts and charts cover the blocks this instance has indexed. [Live explorer](http://127.0.0.1:3001) · [Overview API](http://127.0.0.1:8081/api/overview) · [Indexing progress](http://127.0.0.1:8081/api/indexing)

### Resume, backfill, and upgrade

The indexer checks the chain ID and genesis hash, then resumes from the last committed block. It commits each block with its receipts. If the chain reorganizes, the indexer finds the common ancestor and replaces the affected blocks.

To extend an existing index, lower its start height in **Admin → Chain & policies**, or lower `START_BLOCK` and recreate the indexer when using the environment defaults. Historical backfill runs alongside new block collection. In `GET /api/indexing`, `fromGenesis: true` and `backfill: null` indicate a continuous index from genesis.

To use a local gpop freezer for historical blocks, enable the archive settings in the environment file and point `HISTORY_ARCHIVE_DIR` at the existing ancient directory. The indexer mounts it read-only and uses RPC for missing blocks and transaction receipts. [Archive Compose configuration](compose.archive.yaml)

For an **existing deployment**, reuse its environment file and Compose project name on every build. Compose runs `db-roles` and then `migrate` before starting the API and indexer. During the first upgrade from a shared database login, stop the old writers before transferring table ownership. Keep the existing data volume.

```sh
docker compose --env-file .env.live.local build migrate api indexer web
docker compose --env-file .env.live.local stop api indexer
docker compose --env-file .env.live.local up -d web indexer
```

The API and indexer each use a non-superuser login and a separate read-only credential mount. The setup job generates and persists their passwords and the migration password in three project-scoped volumes. Only the migration login owns the explorer schema objects. The `explorer` superuser is reserved for database administration and role provisioning. For deployments outside Compose, provision your roles first and run `popcatscan migrate --service-roles` with the schema owner's connection before starting the services. Set `DATABASE_PASSWORD_FILE` to supply a password separately from `DATABASE_URL`.

To stop the live instance, use `docker compose --env-file .env.live.local down`. Adding `-v` deletes its indexed database volume.

## Explore the data

| Area | What you can inspect |
| --- | --- |
| Blocks and transactions | Canonical blocks, receipts, gas, input data, reorgs, and protocol activity. Pending transactions and internal calls depend on the RPC methods your node supports. |
| Addresses | Native balance and nonce, sent and received transactions, internal calls, blocks produced, and ERC-20/721/1155 transfers. Token holdings are reconstructed from indexed events. |
| Tokens and NFTs | Token rankings and flows, collection activity, mints, transfers, and supported Seaport sales. Open a token ID to inspect the NFT and refresh its on-chain metadata URI. |
| Contracts | Submit Solidity Standard JSON and the compiler version through **Verify & Publish**. Read verified functions, sign writes in a connected wallet, or interact with an ERC-1967 proxy using its verified implementation's ABI. |
| Resources and tools | Charts, leaderboards, gas statistics, DEX activity, CSV export, ABI encoding and decoding, Vyper compilation, token approvals, and signature verification. |

The live profile starts an isolated compiler service for web verification. Operators can also use the [Python verification CLI](backend/src/blockchain_live/verify.py) with the original Solidity Standard JSON input, compiler version, and deployed address. Its `--check-only` option compares the compiled runtime with the on-chain bytecode before registration.

If Solidity reports a base declaration order error, the verifier retries once with all source units included in dependency traversal. This addresses [solc #12932](https://github.com/argotorg/solidity/issues/12932) for circular imports. Both attempts emit artifacts only for the requested contract and share the web worker’s 45-second compilation budget. The bytecode and constructor checks are identical.

The web verifier offers 97 official Solidity builds from 0.4.11 through 0.8.39, matching Etherscan's stable release list in descending order, including commit identifiers and alternate release builds. Nightly and prerelease builds are excluded. `backend/compiler/catalog.json` pins official solc-bin files and SHA-256 checksums; the compiler image installs them at build time and needs no runtime downloads. Rebuild the `compiler` service after updating the catalog. To exercise every advertised build locally, run `npm ci && python3 download.py && python3 -B test_compilers.py` from `backend/compiler`.

Use the original Standard JSON metadata settings, including `settings.metadata.bytecodeHash: "none"` or `appendCBOR: false` when applicable. The verifier compares the entire runtime, including any compiler trailer, after filling only compiler-reported immutable slots. Without a metadata hash, multiple sources can produce the same bytecode.

- **Exact Match** also checks the complete input of the indexed direct deployment. If the constructor takes arguments, enter the ABI-encoded hex in the form, the API’s `constructorArguments` field or the CLI’s `--constructor-args` option. Supplied arguments must match.
- **Runtime Match** covers the deployed runtime alone. This includes internal creations, unavailable deployment transactions and omitted required constructor arguments. Resubmit to upgrade to Exact Match.
- **Similar Match** links an unverified address to an Exact Match with identical creation code, excluding constructor arguments. It does not certify the address or import the reference ABI.

Successful direct deployments show the receipt-indexed contract address in address, block and transaction lists, the home feed, and the transaction detail's **To** field (`[ CA Created ]`, linked and copyable). Indexed ERC-20, ERC-721 and ERC-1155 metadata adds the token or collection name and symbol; either field works on its own, with the address as the fallback when both are missing. Failed creations and receipts awaiting indexing do not display a guessed contract address.

For an existing index that predates ABI storage, run `docker compose --env-file .env.live.local exec -T api popcatscan backfill-contract-abis` to populate ABIs from previously verified source.

## Admin console and integrations

To create the first owner, run the following on the host and open the one-time setup link within 30 minutes. After setup, the owner can invite reviewers and viewers from **Administrators**. [Local admin console](http://127.0.0.1:3001/admin)

```sh
docker compose --env-file .env.live.local exec -T api popcatscan admin bootstrap
```

- **Project submissions and reports.** Token and NFT project maintainers can sign requests to update a logo, website, or description. Reviewers can compare a submission with the published profile and review signed reports about explorer records. Approving a profile update rechecks the submitting wallet's on-chain authority. To list submissions from the host, run `docker compose --env-file .env.live.local exec api popcatscan profile-review list`.
- **Branding and chain settings.** Owners can change the explorer title, logos, report policies, and indexing settings. To make an alternate RPC endpoint available for testing and selection, add its alias and URL to `POPCATSCAN_RPC_ENDPOINTS` in the deployment environment.
- **MCP clients.** Create a scoped connection under **AI connections**. Clients connect to `/mcp` over Streamable HTTP with a bearer token or a registered OAuth client using PKCE. For a public deployment, set `PROFILE_ORIGIN` to the explorer's external HTTPS origin. Set `MCP_ALLOWED_ORIGINS` for browser clients hosted on additional origins.

### Protect the admin console with Cloudflare Access

Create a self-hosted Access application for the explorer hostname and the path `/admin`. Give it an Allow policy for your administrators and configure the sign-in method. The policy covers the login page, invitations, and the OAuth consent screen. After Access authentication, users sign in with their PopcatScan account. The explorer remains public and MCP clients use their existing credentials. [Cloudflare application paths](https://developers.cloudflare.com/cloudflare-one/access-controls/policies/app-paths/)

Create a remotely managed tunnel for this deployment. Route the explorer hostname to `http://web:3000` with a final `http_status:404` rule. In the private deployment environment file, set `PROFILE_ORIGIN` to the external HTTPS origin, `CF_ACCESS_TEAM_DOMAIN` to the team hostname, `CF_ACCESS_AUD` to this Access application's audience, and `CLOUDFLARE_TUNNEL_TOKEN` to the connector token. The web server checks the Access assertion on every admin request. [Cloudflare token validation](https://developers.cloudflare.com/cloudflare-one/access-controls/applications/http-apps/authorization-cookie/validating-json/)

Append `compose.cloudflare.yaml` to the existing `COMPOSE_FILE`. For a Linux or macOS instance with archive indexing, the value is `compose.yaml:compose.archive.yaml:compose.cloudflare.yaml`. For an existing live deployment, use its environment file in both commands below. Once the connector is healthy, point a proxied CNAME for the public hostname at `<tunnel-id>.cfargotunnel.com`.

```sh
docker compose --env-file .env.live.local build web
docker compose --env-file .env.live.local up -d web cloudflared
```

## Development

| Component | Entry point |
| --- | --- |
| Rust indexer | [Block and receipt collection](backend/src/bin/indexer.rs) |
| Rust / Axum API | [API routes](backend/src/api.rs) and [SQLx migrations](backend/migrations) |
| SvelteKit / TypeScript web app | [Frontend routes](frontend/src/routes) |
| Docker Compose | [Services and profiles](compose.yaml), [environment template](.env.example), and [demo seed](infra/demo.sql) |

Run the backend tests and frontend checks from the repository root. The Dockerfiles use Rust 1.97 and Node.js 24.

```sh
cargo test --locked --manifest-path backend/Cargo.toml
(cd frontend && npm ci && npm run check && npm run build)
```

## Amsterdam

Back up the database and stop the old indexer before running migrations 0032–0035 with the existing service roles. Restart the API, indexer and web together. The migration moves EIP-7708 logs out of ERC-20 history. The indexer repairs Popcateum headers from block 9,305,523 and replays transaction-bearing blocks from Popsicle for builder requests. Keep the existing volume. Monitor `amsterdam_header_queue` and `blockchain_backfill_queue`.

Use `/native-transfers` for protocol transfers and `/txsBuilderRequests` for queued builder requests. Block utilization uses header gas. Base fee totals use gas charged in receipts. Deploy the updated PopcornScan first and set `POPCORNSCAN_URL` to its web origin if different from `https://popcornscan.popcateum.org`. Access lists are checked against the canonical execution header before display.
