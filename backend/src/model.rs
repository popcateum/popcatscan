use serde::Serialize;
use sqlx::FromRow;

#[derive(Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Block {
    pub number: i64,
    pub hash: String,
    pub parent_hash: String,
    pub timestamp: i64,
    pub miner: String,
    pub gas_used: i64,
    pub gas_limit: i64,
    pub slot_number: Option<i64>,
    pub block_access_list_hash: Option<String>,
    pub charged_gas: Option<i64>,
    pub transaction_count: i64,
    pub base_fee_per_gas: Option<String>,
}

#[derive(Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Tx {
    pub hash: String,
    pub block_number: i64,
    pub transaction_index: i64,
    pub from: String,
    pub to: Option<String>,
    pub contract_address: Option<String>,
    pub contract_token_name: Option<String>,
    pub contract_token_symbol: Option<String>,
    pub value: String,
    pub gas_price: Option<String>,
    pub gas: i64,
    pub status: Option<bool>,
    pub gas_used: Option<i64>,
    pub timestamp: i64,
    pub input: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Address {
    pub system_label: Option<String>,
    pub address: String,
    pub verified_contract: bool,
    pub token_standard: Option<String>,
    pub transaction_count: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Page<T> {
    pub items: Vec<T>,
    pub page: i64,
    pub page_size: i64,
    pub total: i64,
}

#[derive(Serialize, FromRow)]
pub struct Activity {
    pub date: String,
    pub transactions: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub chain_id: i64,
    pub chain_name: String,
    pub data_mode: String,
    pub latest_block: Option<i64>,
    pub asset_indexed_blocks: i64,
    pub total_transactions: i64,
    pub total_blocks: i64,
    pub gas_price_gwei: Option<String>,
    pub history: Vec<Activity>,
    pub latest_blocks: Vec<Block>,
    pub latest_transactions: Vec<Tx>,
}
