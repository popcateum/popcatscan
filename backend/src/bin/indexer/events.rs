use alloy_primitives::{Address, B256, Bytes, U256, address};
use alloy_sol_types::{SolEvent, sol};
use serde::Deserialize;

use crate::rpc::Receipt;

sol! {
    interface Erc20 { event Transfer(address indexed from, address indexed to, uint256 value); }
    interface Erc721 { event Transfer(address indexed from, address indexed to, uint256 indexed id); }
    event TransferSingle(address indexed operator, address indexed from, address indexed to, uint256 id, uint256 value);
    event TransferBatch(address indexed operator, address indexed from, address indexed to, uint256[] ids, uint256[] values);

    struct SpentItem { uint8 itemType; address token; uint256 identifier; uint256 amount; }
    struct ReceivedItem { uint8 itemType; address token; uint256 identifier; uint256 amount; address recipient; }
    event OrderFulfilled(bytes32 orderHash, address indexed offerer, address indexed zone, address recipient, SpentItem[] offer, ReceivedItem[] consideration);
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RpcLog {
    pub address: Address,
    pub topics: Vec<B256>,
    pub data: Bytes,
    #[serde(deserialize_with = "crate::rpc::quantity")]
    pub log_index: i64,
    pub block_hash: B256,
    pub transaction_hash: B256,
    #[serde(deserialize_with = "crate::rpc::quantity")]
    pub block_number: i64,
    #[serde(deserialize_with = "crate::rpc::quantity")]
    pub transaction_index: i64,
    #[serde(default)]
    pub removed: bool,
}

impl RpcLog {
    pub(super) fn decode<E: SolEvent>(&self) -> Option<E> {
        E::decode_raw_log_validate(self.topics.iter().copied(), &self.data).ok()
    }
}

pub struct Transfer {
    pub contract: Address,
    pub standard: &'static str,
    pub log_index: i64,
    pub batch_index: i64,
    pub from: Address,
    pub to: Address,
    pub id: Option<U256>,
    pub amount: U256,
}

pub struct Trade {
    pub log_index: i64,
    pub contract: Address,
    pub id: U256,
    pub amount: U256,
    pub seller: Address,
    pub buyer: Address,
    pub payment_token: Option<Address>,
    pub price: U256,
}

const SYSTEM: Address = address!("fffffffffffffffffffffffffffffffffffffffe");

pub(super) fn native(log: &RpcLog) -> Option<(Address, Address, U256)> {
    if log.address != SYSTEM || log.removed || log.topics.len() != 3 || log.data.len() != 32 {
        return None;
    }
    let e = log.decode::<Erc20::Transfer>()?;
    Some((e.from, e.to, e.value))
}

fn transfers(log: &RpcLog) -> Option<Vec<Transfer>> {
    if log.address == SYSTEM || log.removed {
        return None;
    }
    let entry = |standard, from, to, id, amount, batch_index| Transfer {
        contract: log.address,
        standard,
        log_index: log.log_index,
        batch_index,
        from,
        to,
        id,
        amount,
    };
    match *log.topics.first()? {
        Erc20::Transfer::SIGNATURE_HASH if log.topics.len() == 3 && log.data.len() == 32 => {
            let e = log.decode::<Erc20::Transfer>()?;
            Some(vec![entry("ERC-20", e.from, e.to, None, e.value, 0)])
        }
        Erc721::Transfer::SIGNATURE_HASH if log.topics.len() == 4 && log.data.is_empty() => {
            let e = log.decode::<Erc721::Transfer>()?;
            Some(vec![entry(
                "ERC-721",
                e.from,
                e.to,
                Some(e.id),
                U256::from(1),
                0,
            )])
        }
        TransferSingle::SIGNATURE_HASH if log.topics.len() == 4 && log.data.len() == 64 => {
            let e = log.decode::<TransferSingle>()?;
            Some(vec![entry(
                "ERC-1155",
                e.from,
                e.to,
                Some(e.id),
                e.value,
                0,
            )])
        }
        TransferBatch::SIGNATURE_HASH if log.topics.len() == 4 => {
            let e = log.decode::<TransferBatch>()?;
            if e.ids.len() != e.values.len() {
                return None;
            }
            Some(
                e.ids
                    .into_iter()
                    .zip(e.values)
                    .enumerate()
                    .map(|(i, (id, amount))| {
                        entry("ERC-1155", e.from, e.to, Some(id), amount, i as i64)
                    })
                    .collect(),
            )
        }
        _ => None,
    }
}

const SEAPORT_15: Address = address!("00000000000000adc04c56bf30ac9d3c0aaf14dc");
const SEAPORT_16: Address = address!("0000000000000068f116a894984e2db1123eb395");

// Direct single-asset Seaport listings. Grouped orders, bids and bundles need
// different attribution. Only the protocol's actual settlement event qualifies.
fn listing(log: &RpcLog, transfers: &[Transfer]) -> Option<Trade> {
    if !matches!(log.address, SEAPORT_15 | SEAPORT_16)
        || log.topics.first() != Some(&OrderFulfilled::SIGNATURE_HASH)
    {
        return None;
    }
    let e = log.decode::<OrderFulfilled>()?;
    let [nft] = e.offer.as_slice() else {
        return None;
    };
    let standard = match nft.itemType {
        2 if nft.amount == U256::from(1) => "ERC-721",
        3 if !nft.amount.is_zero() => "ERC-1155",
        _ => return None,
    };
    if nft.token.is_zero()
        || e.recipient.is_zero()
        || e.offerer.is_zero()
        || e.recipient == e.offerer
        || !transfers.iter().any(|t| {
            t.contract == nft.token
                && t.standard == standard
                && t.id == Some(nft.identifier)
                && t.amount == nft.amount
                && t.from == e.offerer
                && t.to == e.recipient
        })
    {
        return None;
    }
    let payment = e.consideration.first()?;
    if !matches!(
        (payment.itemType, payment.token.is_zero()),
        (0, true) | (1, false)
    ) {
        return None;
    }
    let mut gross = U256::ZERO;
    let mut paid_seller = false;
    for leg in &e.consideration {
        if leg.itemType != payment.itemType
            || leg.token != payment.token
            || !leg.identifier.is_zero()
            || leg.recipient.is_zero()
        {
            return None;
        }
        paid_seller |= leg.recipient == e.offerer && !leg.amount.is_zero();
        gross = gross.checked_add(leg.amount)?;
    }
    paid_seller.then(|| Trade {
        log_index: log.log_index,
        contract: nft.token,
        id: nft.identifier,
        amount: nft.amount,
        seller: e.offerer,
        buyer: e.recipient,
        payment_token: (!payment.token.is_zero()).then_some(payment.token),
        price: gross,
    })
}

pub fn decode(receipt: &Receipt) -> (Vec<Transfer>, Vec<Trade>) {
    if receipt.status == Some(false) {
        return (Vec::new(), Vec::new());
    }
    let movements: Vec<_> = receipt
        .logs
        .iter()
        .filter_map(transfers)
        .flatten()
        .collect();
    let trades = receipt
        .logs
        .iter()
        .filter_map(|log| listing(log, &movements))
        .collect();
    (movements, trades)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn log<E: SolEvent>(address: Address, event: E) -> RpcLog {
        let data = event.encode_log_data();
        RpcLog {
            address,
            topics: data.topics().to_vec(),
            data: data.data,
            log_index: 8,
            block_hash: B256::ZERO,
            transaction_hash: B256::ZERO,
            block_number: 1,
            transaction_index: 0,
            removed: false,
        }
    }

    const CONTRACT: Address = address!("1000000000000000000000000000000000000000");
    const BUYER: Address = address!("2000000000000000000000000000000000000000");
    const SELLER: Address = address!("3000000000000000000000000000000000000000");

    #[test]
    fn system_transfers_are_never_tokens() {
        let mut e = log(
            SYSTEM,
            Erc20::Transfer {
                from: BUYER,
                to: SELLER,
                value: U256::MAX,
            },
        );
        assert!(transfers(&e).is_none());
        assert_eq!(native(&e), Some((BUYER, SELLER, U256::MAX)));
        e.removed = true;
        assert!(native(&e).is_none());
        e.removed = false;
        e.address = CONTRACT;
        assert!(native(&e).is_none());
        assert_eq!(transfers(&e).unwrap()[0].standard, "ERC-20");
    }

    #[test]
    fn distinguishes_fungible_and_nonfungible_transfer_signatures() {
        let mint = log(
            CONTRACT,
            Erc20::Transfer {
                from: Address::ZERO,
                to: BUYER,
                value: U256::MAX,
            },
        );
        let burn = log(
            CONTRACT,
            Erc721::Transfer {
                from: BUYER,
                to: Address::ZERO,
                id: U256::MAX,
            },
        );
        assert_eq!(mint.topics[0], burn.topics[0]);
        let row = transfers(&mint).unwrap().remove(0);
        assert_eq!(
            (row.standard, row.amount, row.from, row.id),
            ("ERC-20", U256::MAX, Address::ZERO, None)
        );
        let row = transfers(&burn).unwrap().remove(0);
        assert_eq!(
            (row.standard, row.amount, row.to, row.id),
            ("ERC-721", U256::from(1), Address::ZERO, Some(U256::MAX))
        );
    }

    #[test]
    fn preserves_erc1155_batch_order_quantities_and_zero_transfers() {
        let single = log(
            CONTRACT,
            TransferSingle {
                operator: SELLER,
                from: Address::ZERO,
                to: BUYER,
                id: U256::MAX,
                value: U256::from(7),
            },
        );
        let single = transfers(&single).unwrap().remove(0);
        assert_eq!(
            (single.standard, single.id, single.amount),
            ("ERC-1155", Some(U256::MAX), U256::from(7))
        );
        let batch = |values: Vec<U256>| {
            log(
                CONTRACT,
                TransferBatch {
                    operator: BUYER,
                    from: BUYER,
                    to: Address::ZERO,
                    ids: vec![U256::from(2), U256::MAX],
                    values,
                },
            )
        };
        let rows = transfers(&batch(vec![U256::MAX, U256::ZERO])).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(
            (rows[0].id, rows[0].amount, rows[0].batch_index),
            (Some(U256::from(2)), U256::MAX, 0)
        );
        assert_eq!(
            (rows[1].id, rows[1].amount, rows[1].batch_index),
            (Some(U256::MAX), U256::ZERO, 1)
        );
        assert!(transfers(&batch(vec![U256::from(1)])).is_none());
    }

    #[test]
    fn seaport_listing_requires_matching_nft_movement_and_single_currency() {
        let event = |fee_currency: Address| OrderFulfilled {
            orderHash: B256::ZERO,
            offerer: SELLER,
            zone: Address::ZERO,
            recipient: BUYER,
            offer: vec![SpentItem {
                itemType: 2,
                token: CONTRACT,
                identifier: U256::MAX,
                amount: U256::from(1),
            }],
            consideration: vec![
                ReceivedItem {
                    itemType: 0,
                    token: Address::ZERO,
                    identifier: U256::ZERO,
                    amount: U256::from(95),
                    recipient: SELLER,
                },
                ReceivedItem {
                    itemType: if fee_currency.is_zero() { 0 } else { 1 },
                    token: fee_currency,
                    identifier: U256::ZERO,
                    amount: U256::from(5),
                    recipient: CONTRACT,
                },
            ],
        };
        let nft = log(
            CONTRACT,
            Erc721::Transfer {
                from: SELLER,
                to: BUYER,
                id: U256::MAX,
            },
        );
        let mut moves = transfers(&nft).unwrap();
        let sale = log(SEAPORT_16, event(Address::ZERO));
        assert!(listing(&sale, &[]).is_none());
        assert!(listing(&log(CONTRACT, event(Address::ZERO)), &moves).is_none());
        assert!(listing(&log(SEAPORT_16, event(CONTRACT)), &moves).is_none());
        let trade = listing(&sale, &moves).unwrap();
        assert_eq!(
            (trade.price, trade.payment_token, trade.id),
            (U256::from(100), None, U256::MAX)
        );
        moves[0].amount = U256::from(2);
        assert!(listing(&sale, &moves).is_none());
    }
}
