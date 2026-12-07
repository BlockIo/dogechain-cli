//! Response types for the /api/v3 endpoints the CLI renders as text.
//!
//! scripts/check-api-contract.py checks the non-Option fields here against
//! the API's OpenAPI spec; update its list when they change.
//!
//! Only the fields the text output uses are declared; unknown fields are
//! ignored, so the API can add fields without breaking the CLI. `--json`
//! output does not go through these types at all: it is the API's own reply.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::amount::Doge;

/// The DOGE price when a block was mined (or, for unconfirmed transactions,
/// now). `value` is the price of 1 DOGE, as a decimal string.
#[derive(Debug, Clone, Deserialize)]
pub struct Price {
    pub value: String,
    pub currency: String,
}

impl Price {
    /// USD per DOGE, if this is a USD price.
    pub fn usd(&self) -> Option<f64> {
        if self.currency != "USD" {
            return None;
        }
        self.value
            .trim()
            .parse()
            .ok()
            .filter(|p: &f64| p.is_finite() && *p >= 0.0)
    }
}

#[derive(Debug, Deserialize)]
pub struct Block {
    pub height: u64,
    pub hash: String,
    pub time: i64,
    pub num_txs: u64,
    pub size: u64,
    pub confirmations: i64,
    #[serde(default)]
    pub is_orphan: bool,
    pub reward: Doge,
    pub fees: Doge,
    pub value_out: Doge,
    pub difficulty: String,
    pub previous_block_hash: Option<String>,
    pub next_block_hash: Option<String>,
    #[serde(default)]
    pub price: Option<Price>,
}

#[derive(Debug, Deserialize)]
pub struct BlocksReply {
    pub blocks: Vec<BlockSummary>,
}

#[derive(Debug, Deserialize)]
pub struct BlockSummary {
    pub height: u64,
    pub time: i64,
    pub num_txs: u64,
    pub miner: Option<String>,
    pub reward_and_fees: Doge,
}

#[derive(Debug, Deserialize)]
pub struct TxReply {
    pub transaction: Transaction,
    pub explain: Explain,
    #[serde(default)]
    pub warnings: Vec<Warning>,
    /// Present only on post-quantum signature test transactions.
    #[serde(default)]
    pub post_quantum: Option<PostQuantum>,
}

/// Details of a phase-1 post-quantum signature test: a commitment
/// transaction followed by a reveal. Dogecoin's consensus rules do not check
/// these signatures; Dogechain.com does.
#[derive(Debug, Deserialize)]
pub struct PostQuantum {
    pub algorithm_label: String,
    /// `commitment` or `reveal`.
    pub role: String,
    pub status: String,
    pub consensus_enforced: bool,
    pub note: String,
    #[serde(default)]
    pub commitment_txid: Option<String>,
    #[serde(default)]
    pub reveal_txid: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Transaction {
    pub hash: String,
    pub confirmations: i64,
    pub block_height: Option<u64>,
    /// None for a few seconds while the transaction's block is being added.
    pub time: Option<i64>,
    pub fee: Doge,
    pub size: u64,
    pub inputs: Vec<Input>,
    pub outputs: Vec<Output>,
    #[serde(default)]
    pub price: Option<Price>,
}

#[derive(Debug, Deserialize)]
pub struct Input {
    pub address: Option<String>,
    /// Absent for coinbase inputs (newly mined coins).
    pub value: Option<Doge>,
}

#[derive(Debug, Deserialize)]
pub struct Output {
    pub index: u32,
    pub address: Option<String>,
    pub value: Doge,
}

#[derive(Debug, Deserialize)]
pub struct Explain {
    pub headline: String,
    pub detail: String,
    /// What the sender paid out, excluding change and fee.
    #[serde(default)]
    pub sent: Option<Doge>,
    #[serde(default)]
    pub change_outputs: Vec<u32>,
}

#[derive(Debug, Deserialize)]
pub struct Warning {
    pub kind: String,
    pub sender: Option<String>,
    pub imitates: Option<String>,
    pub receiver: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AddressReply {
    pub address: String,
    pub page: u32,
    pub label: Option<LabelField>,
    pub summary: AddressSummary,
    pub transactions: Vec<AddressTx>,
    #[serde(default)]
    pub key_exposure: Option<KeyExposure>,
}

/// Whether the address's public key is visible on the chain (which a large
/// enough quantum computer could use to find the private key).
#[derive(Debug, Deserialize)]
pub struct KeyExposure {
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub summary: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AddressSummary {
    pub confirmed_balance: Doge,
    pub unconfirmed_balance: Doge,
    pub confirmed_received: Doge,
    pub txs_total: u64,
}

#[derive(Debug, Deserialize)]
pub struct AddressTx {
    pub hash: String,
    /// None while the transaction is still in the mempool.
    pub block: Option<u64>,
    pub time: i64,
    pub balance_change: Doge,
    #[serde(default)]
    pub price: Option<Price>,
    /// The coins were paid to the address's public key (P2PK), not to the
    /// address itself. The API sends it only when true.
    #[serde(default)]
    pub p2pk: bool,
}

#[derive(Debug, Deserialize)]
pub struct Label {
    /// None when mining pools' tags for the address conflict.
    pub label: Option<String>,
    pub kind: Option<String>,
}

/// Shown when the API has a label entry but no single name for it.
pub const CONFLICTING_LABELS: &str = "conflicting pool labels";

/// A label given either as plain text or as a full label object.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum LabelField {
    Text(String),
    Full(Label),
}

impl LabelField {
    pub fn text(&self) -> &str {
        match self {
            LabelField::Text(s) => s,
            LabelField::Full(l) => l.label.as_deref().unwrap_or(CONFLICTING_LABELS),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct LabelsReply {
    pub labels: BTreeMap<String, Label>,
}

#[derive(Debug, Deserialize)]
pub struct NetworkReply {
    pub info: NetworkInfo,
    pub price_usd: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct NetworkInfo {
    pub block_count: u64,
    pub best_block_hash: String,
    pub hashrate: String,
    pub mempool: Mempool,
}

#[derive(Debug, Deserialize)]
pub struct Mempool {
    pub mempool_txs: u64,
    pub mempool_size: u64,
    #[serde(default)]
    pub blocks: Vec<ProjectedBlock>,
}

/// A projected upcoming block. Fee rates are in koinu per byte.
#[derive(Debug, Deserialize)]
pub struct ProjectedBlock {
    pub num_txs: u64,
    pub median_fee_rate: f64,
}

#[derive(Debug, Deserialize)]
pub struct FeesReply {
    pub fee_rate_koinu_per_byte: FeeRates,
    pub simple_payment: SimplePayment,
    pub median_fee_paid: Option<Doge>,
    pub median_fee_paid_blocks: Option<u64>,
    pub mempool: FeesMempool,
    pub price_usd: Option<f64>,
    /// Why the suggested fee is what it is, in plain English.
    #[serde(default)]
    pub suggested_fee_basis: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct FeeRates {
    pub min: f64,
    /// None when there is too little data, e.g. an empty mempool.
    pub median: Option<f64>,
    pub max: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct SimplePayment {
    pub bytes: u64,
    /// The least any pool has recently mined (never below the relay floor).
    pub min_fee: Doge,
    /// What recent blocks show gets mined within a few minutes.
    #[serde(default)]
    pub suggested_fee: Option<Doge>,
}

#[derive(Debug, Deserialize)]
pub struct FeesMempool {
    pub txs: u64,
    pub bytes: u64,
    pub next_block_txs: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct SupplyReply {
    pub supply: Doge,
    pub height: u64,
    pub per_block: Doge,
    /// Assumes a block every 60 seconds.
    pub per_year: Doge,
    pub inflation_next_12_months: f64,
    /// The same figures at the past 365 days' actual block pace.
    #[serde(default)]
    pub recent_pace: Option<RecentPace>,
}

#[derive(Debug, Deserialize)]
pub struct RecentPace {
    pub block_seconds: f64,
    pub per_year: Doge,
    pub inflation_next_12_months: f64,
}

#[derive(Debug, Deserialize)]
pub struct RichlistReply {
    pub height: u64,
    pub supply: Doge,
    pub page: u32,
    pub total_rows: u64,
    pub rows: Vec<RichRow>,
}

#[derive(Debug, Deserialize)]
pub struct RichRow {
    pub rank: u64,
    pub address: Option<String>,
    pub balance: Doge,
    pub share_of_supply: f64,
    pub label: Option<LabelField>,
    /// Sent only when true; see `AddressTx::p2pk`.
    #[serde(default)]
    pub p2pk: bool,
}

#[derive(Debug, Deserialize)]
pub struct ChartReply {
    pub series: String,
    pub interval: String,
    pub points: Vec<ChartPoint>,
}

#[derive(Debug, Deserialize)]
pub struct ChartPoint {
    /// Unix seconds at the start of the bucket.
    pub t: i64,
    /// Empty or absent for some intervals and series; derived from `t` then.
    #[serde(default)]
    pub label: String,
    /// A number for most series, an object for breakdowns (e.g. pool_share),
    /// null where there is no data.
    #[serde(default)]
    pub v: serde_json::Value,
}

/// `/pq/exposure`: how much spendable DOGE has a public key visible on the chain.
#[derive(Debug, Deserialize)]
pub struct PqExposureReply {
    pub range: String,
    pub as_of: String,
    pub latest: ExposureShares,
    pub points: Vec<ExposurePoint>,
}

/// Amounts in DOGE and shares in percent (0 to 100). The spec leaves these
/// open, so each is optional.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ExposureShares {
    pub total_doge: Option<Doge>,
    pub exposed_doge: Option<Doge>,
    pub exposed_pct: Option<f64>,
    pub hidden_doge: Option<Doge>,
    pub hidden_pct: Option<f64>,
    pub reused_doge: Option<Doge>,
    pub reused_pct: Option<f64>,
    pub p2pk_doge: Option<Doge>,
    pub p2pk_pct: Option<f64>,
    pub bare_ms_doge: Option<Doge>,
    pub bare_ms_pct: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct ExposurePoint {
    pub t: i64,
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub exposed_pct: Option<f64>,
}

/// `/pq/transactions`: phase-1 post-quantum signature test transactions.
#[derive(Debug, Deserialize)]
pub struct PqTxsReply {
    pub total_txs: u64,
    pub total_tests: u64,
    pub filtered_total: u64,
    pub verified_count: u64,
    pub consensus_enforced_count: u64,
    pub page: u32,
    pub limit: u32,
    pub transactions: Vec<PqTxRow>,
}

#[derive(Debug, Deserialize)]
pub struct PqTxRow {
    pub txid: String,
    pub scheme_label: String,
    pub role: String,
    pub status: String,
    #[serde(default)]
    pub height: Option<u64>,
}

/// `/find`: `kind` is `block`, `transaction`, `address` or `none`.
#[derive(Debug, Deserialize)]
pub struct Found {
    pub kind: String,
    #[serde(default)]
    pub value: serde_json::Value,
}

impl Found {
    /// The value as a path segment: a block height arrives as a number.
    pub fn id(&self) -> String {
        match &self.value {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        }
    }
}
