# PopcatScan

[English](README.md) | **한국어**

PopcatScan은 EVM 체인의 블록과 트랜잭션을 직접 수집하는 블록 탐색기다. 블록 번호·해시, 트랜잭션 해시 또는 주소를 검색해 저장된 데이터를 조회할 수 있다. 홈은 Etherscan의 검색창, 네트워크 지표, 최근 블록과 트랜잭션 목록 배치를 따랐다.

![PopcatScan 데모의 검색창, 네트워크 통계, 최신 블록과 트랜잭션 목록](docs/preview.jpg)

## 구현 계획과 구조

| 단계 | 구현 내용 |
| --- | --- |
| 1. 저장 구조 | PostgreSQL에 체인 식별 정보, 블록, 트랜잭션을 보관한다. 블록 높이, 해시, 송수신 주소로 조회하며 금액과 가스 가격은 정수로 저장한다. |
| 2. 수집과 조회 | Rust 인덱서가 EVM JSON-RPC에서 블록과 영수증을 수집한다. Rust/Axum API가 검색, 상세 조회, 페이지 단위 목록과 최근 14일 통계를 제공한다. |
| 3. 탐색 화면 | SvelteKit과 TypeScript로 반응형 대시보드, 블록·트랜잭션·주소 상세 화면, 차트와 API 사용 안내를 구현했다. |
| 4. 실행과 검증 | Docker Compose로 데모와 실체인 환경을 구성했다. 독립된 PostgreSQL에서 실제 이더리움 데이터 조회와 테스트 체인의 재시작·재구성을 검증했다. |

수집기는 `backend/src/bin/indexer.rs`, 조회 API는 `backend/src/api.rs`, 화면은 `frontend/src/routes`에 있다. SvelteKit 서버는 Rust API에서 데이터를 읽으며 브라우저에 RPC 접속 정보를 전달하지 않는다.

## 데모 실행

Docker와 Compose v2가 필요하다. 저장소 루트에서 실행한다.

```sh
docker compose --profile demo up -d --build
docker compose logs demo
```

시드 입력이 끝나면 [탐색기](http://127.0.0.1:3000), [API 응답](http://127.0.0.1:8080/api/overview), [API 사용 안내](http://127.0.0.1:3000/api-docs)를 열 수 있다. 데모는 `infra/demo.sql`이 최초 실행 시 생성하는 합성 데이터다. 최근 블록에서 트랜잭션을 열고 송신 주소를 누르면 해당 주소의 다른 거래로 이동할 수 있다.

아래 명령은 데모를 종료한다. PostgreSQL 볼륨은 다음 실행에서 다시 사용한다.

```sh
docker compose --profile demo down
```

## 웹 디자인 선택

웹 서버가 시작할 때 `DESIGN_MODE`를 읽는다. `classic`은 기존 PopcatScan 화면이고 `popcateum`은 공식 사이트의 픽셀 디자인이다. 값을 비워 두거나 지원하지 않는 값을 넣으면 `classic`이 적용된다. 네트워크와 인덱싱 설정은 바뀌지 않는다. 두 디자인 모두 관리자 브랜딩과 브라우저에서 선택한 색상 테마를 유지한다.

기존 배포는 사용 중인 환경 파일에 `DESIGN_MODE=popcateum`을 설정한다. 아래 예시에서 파일명은 해당 배포의 환경 파일명으로 바꾼다. 처음 한 번은 새 코드로 웹 이미지를 빌드한다.

```sh
docker compose --env-file .env.popcateum.local up -d --build --no-deps web
```

이후에는 환경 파일의 값을 바꾸고 아래 명령으로 웹 컨테이너만 다시 생성한 뒤 브라우저를 새로고침한다. `docker compose restart`는 변경된 환경변수를 반영하지 않는다.

```sh
docker compose --env-file .env.popcateum.local up -d --no-deps web
```

Node.js로 직접 실행할 때는 `frontend`에서 `npm ci && npm run build`를 한 번 실행한다. 이후 `DESIGN_MODE=popcateum npm start` 또는 `DESIGN_MODE=classic npm start`로 실행한다. 개발 서버도 `DESIGN_MODE=popcateum npm run dev`처럼 선택할 수 있다.

## 실제 EVM 체인 연결

처음 설정할 때 `.env.example`을 `.env`로 복사하고 RPC와 네트워크 정보를 입력한다. 아래 예시는 이더리움 메인넷 설정이다. `RPC_URL`에는 컨테이너에서 접근할 수 있는 노드 또는 공급자의 HTTP(S) JSON-RPC 주소를 넣는다.

```dotenv
RPC_URL=https://your-evm-node.example
CHAIN_ID=1
CHAIN_NAME="Ethereum Mainnet"
CURRENCY_SYMBOL=ETH
CONFIRMATIONS=6
POLL_INTERVAL_SECS=5
START_BLOCK=
```

`popcatscan-live`라는 별도 Compose 프로젝트로 시작하면 실체인용 볼륨을 만든다. 아래 포트를 사용하면 데모와 함께 실행할 수 있다.

```sh
WEB_PORT=3001 API_PORT=8081 docker compose -p popcatscan-live --profile live up -d --build
docker compose -p popcatscan-live logs -f indexer
```

[실체인 탐색기](http://127.0.0.1:3001)와 [실체인 API](http://127.0.0.1:8081/api/overview)에서 수집 결과를 확인한다. 종료할 때도 같은 프로젝트 이름을 사용한다.

```sh
docker compose -p popcatscan-live --profile live down
```

- **수집 시작점** — 새 데이터베이스에서 `START_BLOCK`을 비우면 첫 수집 높이는 노드의 최신 높이에서 `CONFIRMATIONS`를 뺀 값이다. 과거 데이터가 필요하면 첫 실행 전에 시작 높이를 10진수로 지정한다. 제네시스부터 수집하려면 `0`을 설정하고 해당 구간의 블록과 영수증을 제공하는 RPC를 사용한다. 이미 운영 중인 실체인에서 `START_BLOCK`을 기존 시작점보다 낮추고 인덱서를 재시작하면 최근 블록 수집을 유지하면서 과거 블록을 앞에서부터 채운다. 커밋한 블록 다음 높이부터 재개하며, 두 구간의 부모 해시가 연결돼야 완료된다.
- **운영 DB 계정** — `explorer` 슈퍼유저는 DB 관리와 역할 설정에 사용한다. API, 인덱서, 마이그레이션 계정은 각자 다른 비밀번호를 사용하며 모두 일반 역할이다. Compose는 세 비밀번호를 자동 생성해 프로젝트별 볼륨에 보관하고 각 서비스에는 해당 파일만 읽기 전용으로 연결한다.
- **기존 DB 전환** — 기존 환경 파일과 Compose 프로젝트명을 유지한다. 먼저 `docker compose build migrate api indexer`로 이미지를 준비하고 `docker compose stop api indexer` 후 `docker compose up -d api indexer`를 실행한다. 최초 전환 시 기존 탐색기 테이블 소유권이 마이그레이션 계정으로 이전되고 저장된 블록부터 인덱싱을 이어간다.
- **재시작과 체인 재구성** — Compose는 역할 설정 작업인 `db-roles`와 스키마 변경 작업인 `migrate`가 성공한 후 API와 인덱서를 시작한다. 인덱서는 체인 ID와 제네시스 해시를 확인한 뒤 저장된 높이에서 수집을 이어 간다. 블록과 영수증은 함께 커밋하며, 분기 발생 시 공통 조상 이후의 블록과 거래를 제거하고 다시 수집한다.
- **집계 범위** — 데이터베이스 하나에 체인 하나를 저장한다. 총 블록 수, 총 트랜잭션 수, 주소별 송수신 내역, 14일 차트는 해당 네트워크에서 이 인스턴스가 수집한 구간을 기준으로 한다. `Latest block`은 저장된 최신 높이이며 가스 가격은 저장된 최근 거래에서 가져온다.
- **지원 데이터** — 블록과 트랜잭션, 실행 상태, 가스, 입력 데이터, 영수증의 자산 이동을 제공한다. 대기 거래·내부 호출·계정 잔액은 연결된 노드에서 조회한다. 네이티브 금액은 18자리 소수로 표시하고 API에서는 wei 정수 문자열로 반환한다.
- **시장 지표** — 체인 ID가 1일 때 SvelteKit 서버가 CoinGecko에서 ETH 시세와 시가총액을 조회한다. 외부 시세 조회가 실패하면 이전 시세가 있을 때는 그 값을, 처음 조회할 때는 `—`를 표시한다. 블록과 거래 조회는 PostgreSQL 데이터로 계속 동작한다.

### 제네시스 수집 진행 확인

블록 목록과 `GET /api/indexing`에서 저장된 블록 수와 남은 과거 블록 수를 확인할 수 있다. 전체 정규 체인이 연결되면 `fromGenesis`가 `true`이고 `backfill`은 `null`이다. [Popcateum 블록](http://127.0.0.1:3001/blocks) · [수집 상태](http://127.0.0.1:8081/api/indexing)

로컬 gpop freezer를 함께 사용하려면 라이브 환경 파일에 `COMPOSE_FILE=compose.yaml:compose.archive.yaml`과 `HISTORY_ARCHIVE_DIR`의 절대 경로를 설정한다. 인덱서는 해당 디렉터리를 읽기 전용으로 마운트한다. 헤더 해시와 부모 연결을 검증하고, RPC에서 배치 마지막 블록의 해시 및 거래 블록의 영수증을 확인한다. 아카이브가 없는 구간은 RPC에서 읽는다.

## 지갑 주소

주소 페이지는 마지막으로 인덱싱한 정규 블록을 기준으로 네이티브 잔액과 논스를 조회하고, 직접 거래·내부 호출·ERC-20/721/1155 전송·생산 블록을 주소별로 표시한다. 자산 탭의 토큰 수량은 전송 이벤트로 계산한다. 최초 자금 제공자는 성공한 직접 송금 중 처음으로 네이티브 코인을 보낸 주소다. [Popcateum 주소 예시](http://127.0.0.1:3001/address/0x6e12011f8d60b7d3525e1e01a735b6d66d8698f5)

라이브 API는 거래가 포함된 블록의 내부 호출을 백그라운드에서 추적해 PostgreSQL에 저장한다. 주소별 내부 호출 API의 `completedTraceBlocks`와 `pendingTraceBlocks`로 추적 범위를 확인할 수 있다. 블록 번호를 지정하면 해당 블록의 실행을 RPC에서 직접 조회한다. [주소 API 목록](http://127.0.0.1:3001/api-docs#address-api)

## Blockchain

메뉴의 세 그룹에서 거래, 블록, 계정·컨트랙트를 조회한다. 목록을 페이지 단위로 넘길 수 있고, 프로토콜별 목록은 전체 주소·해시 또는 블록 높이로 검색할 수 있다. [원본 Blockchain 메뉴](https://etherscan.io/) · [원본 EIP-7702 목록](https://etherscan.io/txnAuthList) · [원본 포크 목록](https://etherscan.io/blocks_forked)

| 화면 | 데이터와 범위 |
| --- | --- |
| Transactions · View Blocks | PostgreSQL에 저장한 정규 체인의 블록과 거래. 상세 화면에서 해당 블록이나 거래의 프로토콜 기록으로 이동한다. |
| Pending Transactions | 연결한 노드의 대기·대기열 거래. 노드에서 풀 조회를 제공하지 않으면 지원 범위에 따라 pending 블록을 조회한다. |
| Contract Internal Transactions | 최근 거래가 포함된 수집 블록 또는 지정한 과거 블록의 중첩 호출. 실행 중 상위 호출이 되돌려진 경우 하위 호출의 상태도 반영한다. [Popcateum 내부 호출 예시](http://127.0.0.1:3001/txsInternal?block=4153668) |
| Cross-Chain Transactions · Beacon Deposits | 등록한 OP Standard Bridge의 로컬 전송 시작·완료 이벤트와 비콘 입금 컨트랙트의 이벤트. 브리지는 각 체인의 기록만 표시한다. |
| Beacon Withdrawals · View Blobs | 실행 블록의 검증자 출금과 블롭 거래의 버전 해시를 표시한다. 블롭 본문은 비콘 노드의 별도 데이터다. |
| AA Transactions · EIP-7702 Authorizations | 표준 ERC-4337 EntryPoint의 사용자 작업과 EIP-7702 거래에 담긴 서명 항목. 서명 복구 결과와 실제 위임 적용 여부는 구분한다. |
| Forked Blocks (Reorgs) · Uncles | 노드의 최근 헤드를 주기적으로 비교해 확인 대기 중 바뀐 블록도 기록한다. 확정 구간에서 교체된 블록도 보관한다. 언클은 정규 블록에 포함된 참조를 따라 조회한다. |
| Top Accounts | 하나의 상태 루트에서 잔액이 양수인 계정을 잔액순으로 정렬한다. 노드가 상태 열거를 제한하면 조회한 범위를 표시한다. |
| Verified Contracts | Solidity 소스, 컴파일러 설정, 런타임 해시, 검증 블록과 생성자가 채운 immutable 값을 조회한다. 실체인 목록에는 바이트코드를 재현하고 검증 블록의 해시가 정규 체인과 일치하는 컨트랙트를 표시한다. |

업그레이드하면 기존 블록도 백그라운드에서 재처리한다. 조회 API는 `/api/blockchain/{kind}`의 `status`와 `note`에 수집 진행, 노드 지원, 설정 여부를 제공한다. Popcateum에는 검증한 배포 주소만 등록한다. 프로젝트가 지원하는 OP Standard Bridge를 추가할 때는 `blockchain_bridges(chain_id,address,remote_chain_id)`, 비콘 입금 컨트랙트는 `blockchain_deposit_contracts(chain_id,address)`에 소문자 주소를 입력한다. 등록 정보가 바뀌면 기존 거래 블록도 다시 처리한다.

컨트랙트 소스를 등록하려면 배포 당시 Solidity Standard JSON 입력 파일과 정확한 컴파일러 버전을 사용한다. 아래 예시는 실제 Popcateum PNS 컨트랙트와 그 배포 입력 파일을 사용한다. `--check-only`로 로컬 노드의 배포 코드와 먼저 비교하고, 일치하면 옵션을 빼고 같은 명령을 실행해 이 탐색기에 등록한다. 검증기는 Python 3 및 Docker Compose를 사용한다.

```sh
python3 backend/src/blockchain_live/verify.py --env-file .env.popcateum.local \
  --compiler 0.8.5 --address 0x1149dba023cee0d895ad19060d91bfe28954debd --contract contracts/PNS.sol:PNS \
  --input pns-standard-input.json --check-only
```

배포 시 메타데이터 해시를 생략했다면 Standard JSON의 `settings.metadata.bytecodeHash: "none"` 또는 `appendCBOR: false` 설정을 그대로 사용한다. 검증기는 컴파일러가 지정한 immutable 위치만 채운 후 메타데이터를 포함한 전체 런타임을 비교한다. 해시가 없으면 서로 다른 소스가 같은 바이트코드를 만들 수 있다.

- **Exact Match**는 인덱싱한 직접 배포 거래의 입력 전체까지 일치한 경우다. 생성자가 인자를 받으면 ABI로 인코딩한 16진수를 웹 폼, API의 `constructorArguments` 또는 CLI의 `--constructor-args`로 제출한다. 제출한 인자가 배포 거래와 일치해야 한다.
- **Runtime Match**는 실행 코드만 확인한 경우다. 내부 배포, 직접 배포 거래 미수집, 필수 생성자 인자 생략 등이 해당한다. 나중에 다시 제출해 Exact Match로 갱신할 수 있다.
- **Similar Match**는 생성자 인자를 제외한 생성 코드가 같은 Exact Match 배포의 소스 링크를 제공한다. 해당 주소에 검증 표시나 ABI를 부여하지 않는다.

현재 Popcateum 인스턴스에 등록한 PNS, Canopener, MintV1은 공개 소스를 다시 컴파일해 런타임 코드와 메타데이터가 일치함을 확인했다. [검증된 컨트랙트 목록](http://127.0.0.1:3001/contractsVerified) · [PNS 소스](https://github.com/popcateum/PNS) · [Canopener·MintV1 소스](https://github.com/popcateum/canopener-contracts)

### 웹에서 소스·프로젝트 정보 등록

순환 참조가 있는 소스에서 [Solidity의 상속 선언 순서 오류](https://github.com/argotorg/solidity/issues/12932)가 발생하면 모든 소스의 의존 관계를 읽어 한 번 더 컴파일한다. 두 시도 모두 요청한 컨트랙트의 결과만 생성하고 동일한 바이트코드 및 생성자 검사를 적용한다. 웹 검증의 전체 컴파일 제한 시간은 두 시도를 합해 45초다.

Solidity 컴파일러는 Etherscan의 정식 릴리스 목록에 맞춰 0.4.11부터 0.8.39까지 97개 빌드를 최신순으로 제공한다. 선택 항목에는 `v0.8.39+commit.ce47f2c8`처럼 커밋까지 표시하며, 같은 릴리스의 서로 다른 빌드도 구분한다. Nightly 및 사전 릴리스는 포함하지 않는다. `backend/compiler/catalog.json`에 공식 solc-bin 파일과 SHA-256을 고정하고 이미지 빌드 시 설치하므로 실행 중 외부 다운로드 없이 검증한다. 컴파일러 목록 변경 후에는 `compiler` 서비스를 다시 빌드한다.

성공한 직접 배포 거래의 생성 영수증에서 저장한 CA를 주소·블록·전체 거래 목록과 홈 피드에 표시한다. 거래 상세의 **To**에는 `[ CA Created ]`와 주소 링크·복사 버튼을 제공한다. 생성된 ERC-20·ERC-721·ERC-1155 컨트랙트의 메타데이터가 수집되어 있으면 이름과 티커도 함께 표시하며, 이름이나 티커 중 하나만 있어도 표시한다. 메타데이터가 없으면 CA를 유지한다. 실패한 생성 거래나 영수증을 아직 수집하지 않은 거래에는 생성 주소를 추정해서 표시하지 않는다.

- 미검증 주소의 **Contract → Verify & Publish**에서 배포 주소, 컴파일러 버전, `파일.sol:컨트랙트명`, Solidity Standard JSON을 제출한다. 요청 상세에서 처리 결과를 확인하고 성공하면 소스 파일을 열 수 있다. 컴파일러 목록은 실행 중인 라이브 검증 서비스에서 읽는다. ERC-1967 프록시의 Code 탭은 구현 주소와 구현의 런타임 검증 여부도 표시한다. [웹 검증 폼](http://127.0.0.1:3001/verifyContract)
- 토큰·NFT 컬렉션의 **Update project information**에서 공식 웹사이트, 설명, 프로젝트 로고를 제출한다. PNG, JPEG, GIF, WebP 중 하나를 선택하면 브라우저가 원본 비율과 투명도를 유지해 정사각형 WebP로 변환한다. 서명 전에 미리보기로 결과를 확인할 수 있다.
- 신청 지갑은 체인·도메인·컨트랙트·변경 내용에 연결된 일회용 메시지에 서명한다. 소유자 지갑, 지원되는 관리자 역할, 직접 배포한 지갑의 생성 영수증을 확인하며 컨트랙트 지갑은 ERC-1271 서명을 사용할 수 있다. 공개 도메인에 배포할 때는 API의 `PROFILE_ORIGIN`을 실제 웹 origin으로 설정한다. 신청 후 받은 링크에서 검토 상태를 확인할 수 있다.
- 운영자는 아래 명령으로 신청을 검토한다. `show`에 컨테이너 내부의 새 `.webp` 파일 경로를 추가하면 신청 이미지를 확인할 수 있다. 승인 시점에 지갑 권한을 다시 확인한 후 상세·목록·검색의 로고와 프로젝트 정보를 갱신한다.

```sh
docker compose --env-file .env.popcateum.local exec api popcatscan profile-review list
docker compose --env-file .env.popcateum.local exec api popcatscan profile-review show REQUEST_ID
docker compose --env-file .env.popcateum.local exec api popcatscan profile-review approve REQUEST_ID
# 반려할 때는 approve 대신 reject를 사용한다.
```

### 검증된 컨트랙트의 함수 사용

주소·토큰의 **Contract** 탭과 **Verified Contracts** 상세 화면에서 함수를 선택할 수 있다. **Read Contract**는 지갑 연결 없이 현재 정규 블록에서 `view`·`pure` 함수를 호출하고 결과를 해석한다. 호출자가 결과에 영향을 주는 함수는 `From address`에 주소를 넣어 조회할 수 있다. **Write Contract**에서는 Popcateum 지갑을 연결하고 함수 인자와 필요한 POP 수량을 입력한 다음 지갑에서 거래를 승인한다. 전송 후 트랜잭션 해시로 진행 상태를 확인할 수 있다. [Canopener 함수 조회](http://127.0.0.1:3001/address/0x6c7739c6bff4f51174484a7fe74ad04b7d14fd76?tab=contract&view=readContract#readContract)

검증된 ERC-1967 구현이 있는 프록시는 **Read as Proxy**와 **Write as Proxy**를 제공한다. 함수 정의는 구현 컨트랙트에서 가져오고 호출 대상은 프록시 주소로 유지한다. 새로 검증하는 컨트랙트는 컴파일러의 ABI를 함께 저장한다. 이전 버전의 검증 기록은 배포 후 다음 명령으로 원본 소스를 다시 컴파일해 ABI를 채울 수 있다.

```sh
docker compose --env-file .env.popcateum.local --profile live exec -T api popcatscan backfill-contract-abis
```

## Tokens, NFTs, Resources

| 메뉴 | 제공 기능 | 집계 기준 |
| --- | --- | --- |
| Tokens | ERC-20 목록, 전송 내역, 컨트랙트 상세, 주소 간 전송 흐름 | 선택한 기간에 저장된 전송 이벤트. 흐름은 같은 토큰의 송신·수신 주소 쌍별 수량 합계다. |
| NFTs | 컬렉션 순위, 민팅 순위, 거래·전송·민팅 피드, 토큰 ID별 이력 | ERC-721 및 ERC-1155 이벤트. 배치의 각 항목을 구분하고 0번 주소에서 시작한 전송을 민팅으로 집계한다. |
| Resources | 기간·지표별 차트, 상위 통계, 리더보드, 검색 가능한 디렉터리, 일간 뉴스레터와 RSS, 지식 가이드 | 선택한 인스턴스에서 수집한 블록·거래·자산 이벤트를 기준으로 한다. 뉴스레터는 UTC 일자별로 발행한다. |

원본의 메뉴와 정보 구성을 참고했다. [Etherscan](https://etherscan.io/) · [Token Tracker](https://etherscan.io/tokens) · [NFT Transfers](https://etherscan.io/nft-transfers) · [Charts](https://etherscan.io/charts) · [Directory](https://etherscan.io/directory)

NFT 전송·민팅 목록의 토큰 ID를 누르면 개별 NFT 화면으로 이동한다. **Refresh Metadata**를 누르면 ERC-721 `tokenURI(id)` 또는 ERC-1155 `uri(id)`가 가리키는 이름·속성·이미지를 갱신한다. 외부 원본을 읽지 못하면 마지막으로 가져온 데이터와 최신 시도의 상태를 표시한다. 컬렉션 대표 로고는 별도의 프로젝트 정보 승인본에서 읽는다. [Can Opener #15](http://127.0.0.1:3001/nft/0x6c7739c6bff4f51174484a7fe74ad04b7d14fd76/15)

- 인덱서 업그레이드 시 기존 블록의 영수증을 백그라운드에서 처리한다. `/api/overview`의 `assetIndexedBlocks`와 `totalBlocks`를 비교해 진행률을 확인한다. 재시작 후에도 진행 상태가 유지된다.
- 순위는 수집 구간의 전송 또는 민팅 건수 기준이다. 가격·시가총액·NFT 바닥가에는 별도 시장 데이터가 필요하다. 보유자 수는 수집된 전송에서 재구성한 수치다.
- 거래 피드는 Seaport 1.5·1.6의 지원되는 단일 자산 주문에서 결제와 NFT 이동을 대조한다. 송금액이 포함된 NFT 전송만으로 매매 가격을 추정하지 않는다.
- 라이브 인스턴스에서 컨트랙트 주소로 직접 검색하면 과거에 발행된 자산의 메타데이터를 RPC로 조회할 수 있다. 목록과 전송 흐름은 인덱싱된 블록 범위를 사용한다. [Popcateum 토큰 조회 예시](http://127.0.0.1:3001/token/0x67b21ae3c8d1d1b86c0290b49d854262ac1d9eeb)
- 데모에는 ERC-20, ERC-721, ERC-1155 배치 전송 및 결제가 포함된 예제가 있다. 기존 데모에서도 `docker compose --profile demo up -d --build`로 업그레이드할 수 있다. 실체인과 데모는 개별 볼륨을 사용한다.

## More

상단 **More** 메뉴는 Etherscan의 Developer Tools, Smart Contract Tools, Explore, Services 순서를 따른다. 데스크톱에서는 네 열로 펼쳐지고 모바일에서는 상단 메뉴 안에서 탐색할 수 있다. [Etherscan 원본 메뉴](https://etherscan.io/gastracker)

- **Developer Tools**에서 ABI 입력값 인코딩·디코딩, 네이티브 단위 변환, CSV 내보내기, 과거 시점의 잔액 조회, 서명된 거래 전파, 바이트코드 디스어셈블을 사용할 수 있다.
- **Smart Contract Tools**는 검증된 소스·배포자 검색, 런타임 유사도 검색, 소스 파일 비교, 소스 검증, Code Reader와 Vyper 0.4.2·0.4.3 컴파일을 제공한다. Code Reader는 선택한 파일을 직접 읽을 수 있고, AI 질의는 사용자가 입력한 제공자 키로 브라우저에서 전송한다. Vyper는 내부 컴파일러 컨테이너에서 실행한다.
- **Explore**는 가스 가격, DEX 거래와 거래쌍, RPC 노드 통계, 주소 라벨, PNS 도메인을 조회한다. 가스 오라클과 피어 수 이력은 서비스가 관측을 시작한 시점부터 쌓인다. DEX는 인덱싱된 V2·V3 형식의 이벤트를 사용한다.
- **Services**는 토큰 사용 승인 조회·철회, 메시지 서명 검증·게시, 온체인 텍스트 메시지, 거래와 자산 이동의 상세 필터를 제공한다. Blockscan Chat은 원본과 동일하게 외부 서비스로 열린다.

## 관리자 콘솔과 AI 연결

공개 웹과 같은 주소의 `/admin`에서 운영한다. 최초 소유자는 서버에서 30분간 유효한 일회용 가입 링크를 발급하고 브라우저에서 로그인 이름과 비밀번호를 설정한다. 이미 소유자가 있으면 콘솔의 **Administrators**에서 운영자를 초대한다. Owner는 연결·설정·계정을 관리하고 Reviewer는 프로젝트 신청과 신고를 심사하며 Viewer는 대시보드를 조회한다.

```sh
docker compose --env-file .env.popcateum.local --profile live exec -T api popcatscan admin bootstrap
```

- **Project submissions**에서 현행·신청 WebP와 프로젝트 정보를 비교하고 승인·반려한다. 승인할 때 Rust 서비스가 서명과 현재 온체인 지갑 권한을 다시 확인한다. 기존 `profile-review` CLI와 동일한 처리 로직을 쓴다.
- 토큰·컬렉션·개별 NFT·컨트랙트 상세의 **⋯ → Report**에서 지갑으로 메시지에 서명해 신고한다. 신청 당시의 대상 정보와 증거를 보존한다. 같은 문제의 추가 제보는 한 사건에 모이며 **My reports**에서 자신의 처리 상태와 보완·재검토 절차를 확인할 수 있다.
- **Report center**에서 대상·주소·사유·상태로 검색한다. 경고, 프로젝트 링크 또는 이미지 숨김, 반려, 보완 요청, 복구를 개별 범위에 적용한다. 케이스 정보에 신고 당시의 증거와 현재 상태, 결정 사유, 처리자가 남는다.
- **Branding**에서 상단 바 제목(Header title), 사이트 로고, 네트워크 로고, 파비콘을 미리 보고 게시하거나 이전 버전을 복원한다. **Chain & policies**에서 접수 유형과 신고 사유, 증거 보관 기간, 인덱싱 동작을 관리한다. 기본 RPC는 `RPC_URL`이며 배포 환경의 `POPCATSCAN_RPC_ENDPOINTS`에 이름별 추가 URL을 설정할 수 있다. 엔드포인트의 체인 ID와 제네시스를 검사한 뒤 API·인덱서별 실제 적용 버전과 시각을 표시한다. 과거 수집 시작점을 낮추면 그 구간을 추가 수집한다. DB 접속 자격 증명·포트는 배포 환경에서 관리한다.
- **AI connections**에서 연결별 권한, 만료, 변경 한도와 직접 처리할 수 있는 신고 사유·조치를 설정한다. 수동 Bearer 토큰은 발급할 때 한 번 표시된다. 읽기, 분류, 제안과 직접 처리는 개별 권한이다. AI에는 배정된 사건의 증거와 가명 식별 정보를 전달한다. 관리자 화면에서 개별 토큰·연결을 폐기하거나 전체 AI 연결을 중지할 수 있다.
- 로컬 MCP URL은 [PopcatScan MCP](http://127.0.0.1:3001/mcp)다. AI 클라이언트에 Streamable HTTP 방식과 발급된 Bearer 토큰을 설정한다. OAuth 클라이언트는 **AI connections**에 콜백 주소를 등록한 뒤 표시된 Client ID를 사용한다. 외부 서비스 연결에는 해당 클라이언트에서 접근 가능한 HTTPS 도메인과 일치하는 `PROFILE_ORIGIN`이 필요하다. 브라우저에서 다른 출처로 호출해야 하면 `MCP_ALLOWED_ORIGINS`에 허용할 출처를 등록한다. OAuth 동의는 소유자가 하며 PKCE S256, 토큰 갱신·폐기를 지원한다.

### Cloudflare Access로 관리자 콘솔 보호

탐색기의 공개 호스트와 `/admin` 경로를 대상으로 자체 호스팅 Access 앱을 만들고, 관리자 허용 정책과 로그인 수단을 설정한다. 관리자 로그인·초대·OAuth 동의 화면에 이 정책이 적용된다. Access 인증을 마치면 기존 PopcatScan 계정으로 로그인한다. 탐색기는 공개되며 MCP 클라이언트는 기존 인증 방식을 사용한다. [Cloudflare 경로 정책](https://developers.cloudflare.com/cloudflare-one/access-controls/policies/app-paths/)

이 배포용 원격 관리 터널을 만들고 공개 호스트를 `http://web:3000`에 연결한다. 마지막 규칙은 `http_status:404`로 지정한다. 비공개 배포 환경 파일에 공개 HTTPS 주소 `PROFILE_ORIGIN`, 팀 호스트명 `CF_ACCESS_TEAM_DOMAIN`, 해당 Access 앱의 대상 값 `CF_ACCESS_AUD`, 터널 연결 토큰 `CLOUDFLARE_TUNNEL_TOKEN`을 설정한다. 웹 서버는 관리자 요청마다 Access 토큰을 검증한다. [Cloudflare 토큰 검증](https://developers.cloudflare.com/cloudflare-one/access-controls/applications/http-apps/authorization-cookie/validating-json/)

기존 `COMPOSE_FILE`에 `compose.cloudflare.yaml`을 추가한다. Linux·macOS에서 아카이브 인덱싱을 사용한다면 `compose.yaml:compose.archive.yaml:compose.cloudflare.yaml`이 된다. 기존 메인넷을 업데이트할 때는 아래 명령의 환경 파일명을 현재 배포의 파일명으로 바꾼다. 터널 연결이 정상이면 공개 호스트의 프록시 CNAME을 `<터널 ID>.cfargotunnel.com`으로 연결한다.

```sh
docker compose --env-file .env.live.local build web
docker compose --env-file .env.live.local up -d web cloudflared
```

## 검증

데모를 실행한 상태에서 API 연결, 페이지 단위 조회, 시드 적용 여부를 확인할 수 있다. `/api/overview`의 `dataMode`에는 데모에서 `demo`, 실체인 인덱서가 초기화된 뒤에는 `live`가 표시된다.

```sh
curl -fsS http://127.0.0.1:8080/health
curl -fsS http://127.0.0.1:8080/api/overview
curl -fsS 'http://127.0.0.1:8080/api/blocks?page=1&pageSize=2'
```

Rust와 Node.js 개발 환경에서는 다음 명령으로 백엔드와 프론트엔드를 각각 검증한다.

```sh
cargo test --locked --manifest-path backend/Cargo.toml
(cd frontend && npm ci && npm run check && npm run build)
```

## Amsterdam 적용과 기존 데이터 복구

Popcateum 메인넷은 9,305,523번 블록부터 Amsterdam 규칙을 사용한다. `/native-transfers`는 시스템 주소의 EIP-7708 로그 한 건을 한 행으로 표시한다. 같은 송금을 거래 금액과 내부 호출에서도 볼 수 있으므로 세 목록의 합계를 더하지 않는다. 블록 사용률은 헤더의 `gasUsed`를 사용한다. 기본 수수료 소각량은 영수증 합계 `chargedGas`에 `baseFeePerGas`를 곱한다. 영수증이 부족하면 합계를 비워 둔다.

1. PopcornScan을 먼저 업데이트한다. 웹 서버의 `POPCORNSCAN_URL` 기본값은 `https://popcornscan.popcateum.org`다. 별도 배포에서는 PopcornScan 웹 서비스의 루트 URL을 설정한다. 접근 목록은 실행 블록 해시, 슬롯, RLP의 Keccak 해시를 모두 확인한 뒤 표시한다.
2. 기존 DB를 백업하고 이전 인덱서의 쓰기를 중지한다. 기존 Compose 프로젝트와 볼륨을 유지한 채 `docker compose --profile live up -d --build`로 마이그레이션, API, 인덱서, 웹을 함께 갱신한다. 수동 배포에서는 스키마 소유자로 `popcatscan migrate --service-roles`를 실행한다.
3. 0032는 시스템 주소의 ERC-20 오분류 행을 트랜잭션 해시와 로그 순번 그대로 `native_transfers`로 옮긴다. 0033은 Amsterdam 헤더를, 0034는 Popsicle 시점부터 거래가 있는 블록의 프로토콜 기록을 다시 수집한다. 0035는 메인넷 시스템 주소 검색과 라벨을 제공한다. 새 블록은 수집 시 바로 처리한다.
4. `SELECT count(*) FROM amsterdam_header_queue`로 남은 헤더를 확인한다. `SELECT count(*) FROM blockchain_backfill_queue`는 기존 백필까지 포함한다. 복구 중에는 일부 링크와 빌더 요청이 누락될 수 있다.

검증 예시로 블록 9,314,416은 슬롯 361,213에 대응한다. 헤더 가스는 183,600, 영수증 가스는 204,600, 기본 수수료 합계는 1,432,200 wei다. `/txsBuilderRequests`는 예치와 종료가 큐에 들어간 내역이다. 실제 합의 처리 여부는 공개키 링크로 PopcornScan에서 확인한다.
