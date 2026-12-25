//! Request / response types for the Cregis OpenPlatform API.
//!
//! All types map to the Node.js SDK `types.ts` definitions. Field names are
//! serialized as camelCase to match the gateway contract; string-union types
//! (e.g. `BusinessScope`, `Topology`, `AccountType`) are represented as
//! `String` for forward compatibility with new server-side enum values.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

// ============ Core Types ============

/// Response envelope wrapper used by the gateway (internal wire format).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ApiEnvelope {
    #[serde(default)]
    pub code: Option<i64>,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub data: Option<Value>,
    #[serde(default)]
    pub trace_id: Option<String>,
}

/// Generic paginated response.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PaginatedResponse<T> {
    #[serde(default)]
    pub records: Vec<T>,
    #[serde(default)]
    pub total: i64,
    #[serde(default)]
    pub current: i64,
    #[serde(default)]
    pub size: i64,
    #[serde(default)]
    pub pages: Option<i64>,
    #[serde(default)]
    pub orders: Option<Vec<OrderItem>>,
}

/// Sort order item in a paginated response.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct OrderItem {
    #[serde(default)]
    pub column: String,
    #[serde(default)]
    pub asc: bool,
}

// ============ Signature Types ============

/// Basic authentication info for a request.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BasicInfo {
    pub app_id: String,
    pub timestamp: i64,
    pub nonce: String,
    pub signature: String,
}

/// Basic authentication info including `authorizationId` (Resource signature).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BasicInfoWithAuthorization {
    pub app_id: String,
    pub timestamp: i64,
    pub nonce: String,
    pub signature: String,
    pub authorization_id: String,
}

// ============ OAuth Types ============

/// OAuth token response.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OAuthToken {
    #[serde(default)]
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: String,
    #[serde(default)]
    pub expires_in: i64,
    #[serde(default)]
    pub token_type: String,
}

/// Authorization result.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AuthorizationResult {
    #[serde(default)]
    pub authorize_id: String,
    #[serde(default)]
    pub authorize_url: Option<String>,
    #[serde(default)]
    pub expires_in: Option<i64>,
}

/// Request for `get_authorization_url`.
///
/// Note: the deprecated `redirectUri` field is never sent to the gateway; the
/// callback URL travels in `callback`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GetAuthorizationUrlRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Callback URL notified after the user authorizes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callback: Option<String>,
    /// Developer-generated token echoed back in the callback for identity mapping.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

/// Result of `get_authorization_url`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GetAuthorizationUrlResult {
    #[serde(default)]
    pub authorize_url: String,
    #[serde(default)]
    pub expires_in: i64,
}

// ============ Treasury Unit Types ============

/// Coin + network pair.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CoinInfo {
    pub coin_id: String,
    pub network: String,
}

/// Fund control rule.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FundControlRule {
    #[serde(default)]
    pub guardians: Vec<String>,
    #[serde(default)]
    pub threshold: String,
    #[serde(default)]
    pub per_transfer_limit: String,
    #[serde(default)]
    pub daily_transfer_limit: String,
}

/// Fund control configuration for one coin.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FundControl {
    pub coin_id: String,
    #[serde(default)]
    pub fund_control_rules: Vec<FundControlRule>,
}

/// Manager configuration (coin + rules).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ManagerConfig {
    pub coin_id: String,
    #[serde(default)]
    pub fund_control_rules: Vec<FundControlRule>,
}

/// Whitelist entry to create.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WhiteListCreateRequest {
    pub network: String,
    pub address: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
}

/// Any-call rule.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AnyCallRule {
    #[serde(default)]
    pub guardians: Vec<String>,
    #[serde(default)]
    pub threshold: String,
    #[serde(default)]
    pub allowed_commands: Vec<String>,
}

/// Whitelist rule for custom units.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WhitelistRule {
    #[serde(default)]
    pub accounts: Vec<String>,
    #[serde(default)]
    pub addresses: Vec<WhiteListCreateRequest>,
}

/// Fund controls for a specific account.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AccountFundControl {
    pub account_id: i64,
    #[serde(default)]
    pub fund_controls: Vec<FundControl>,
}

/// Custom unit account definition.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CustomUnitDTO {
    pub account_name: String,
    pub account_type: String,
}

/// Request for `create_treasury_unit`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CreateTreasuryUnitRequest {
    pub unit_name: String,
    pub business_scope: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_purpose: Option<String>,
    pub topology: String,
    #[serde(default)]
    pub coin_ids: Vec<CoinInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_sign_url: Option<String>,
    #[serde(default)]
    pub primary_manager: Vec<FundControl>,
    #[serde(rename = "primaryWhiteList", skip_serializing_if = "Option::is_none")]
    pub primary_whitelist: Option<Vec<WhiteListCreateRequest>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_anycall_rules: Option<Vec<AnyCallRule>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub third_party_ecode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remark: Option<String>,
    #[serde(default)]
    pub payout_manager: Vec<FundControl>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payin_anycall_rules: Option<Vec<AnyCallRule>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payout_anycall_rules: Option<Vec<AnyCallRule>>,
}

/// Request for `create_custom_unit`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CreateCustomUnitRequest {
    pub unit_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topology: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_scope: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_smart: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_purpose: Option<String>,
    #[serde(default)]
    pub coin_ids: Vec<CoinInfo>,
    #[serde(rename = "customUnitDTOs", skip_serializing_if = "Option::is_none")]
    pub custom_unit_dtos: Option<Vec<CustomUnitDTO>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whitelist_rules: Option<Vec<WhitelistRule>>,
    #[serde(default)]
    pub fund_controls: Vec<Vec<FundControl>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub third_party_ecode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remark: Option<String>,
}

/// Response of `create_treasury_unit` (identical to `TreasuryUnit`).
pub type CreateTreasuryUnitResponse = TreasuryUnit;

/// Treasury unit account summary.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct TreasuryUnitAccount {
    #[serde(default)]
    pub account_name: String,
    #[serde(default)]
    pub account_type: String,
}

/// Treasury unit.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct TreasuryUnit {
    pub id: i64,
    pub ecode: String,
    pub project_id: i64,
    pub name: String,
    pub ubo: Option<String>,
    pub custody_service_mode: Option<String>,
    pub topology: Option<String>,
    pub coin_ids: Vec<CoinInfo>,
    pub accounts: Vec<TreasuryUnitAccount>,
    pub business_purpose: Option<String>,
    pub status: String,
    pub sort: Option<i64>,
    pub creation_type: String,
    pub developer_id: String,
    pub creator_id: Option<i64>,
    pub remark: String,
    pub create_time: String,
    pub update_time: String,
}

/// Query for `get_treasury_unit_address` / `get_unit_address_by_account`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GetUnitAddressRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_num: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coin_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<String>,
}

/// Request for `create_unit_address`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CreateUnitAddressRequest {
    pub unit_id: i64,
    pub account_type: String,
    pub network: String,
    pub coin_id: String,
    pub number: i64,
}

/// Address returned by the address list queries (`ProjectUnitAccountAddress`).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ProjectUnitAccountAddress {
    pub id: i64,
    pub ecode: String,
    pub vault_code: String,
    pub project_id: i64,
    pub address: String,
    pub vault_account_id: String,
    pub cus_account_id: i64,
    pub treasury_unit_id: i64,
    pub coin_id: String,
    pub network: String,
    pub series: Option<String>,
    pub address_index: i64,
    pub alias: Option<String>,
    pub is_smart: i64,
    pub is_contract: i64,
    /// 地址状态: 1 待部署合约, 2 部署合约中, 3 部署成功可用, 4 冻结
    pub status: i64,
    pub account_type: String,
    /// 是否可用: 1 可用, 0 不可用
    pub available: i64,
    /// 该地址当前被隔离 (hold) 的合计金额，> 0 时禁止归集
    pub hold_amount: i64,
    /// 是否因存在隔离资金而禁止归集: 1 禁止, 0 允许
    pub hold_frozen: i64,
    pub risk_level: Option<String>,
    pub risk_score: Option<String>,
    pub risk_check_time: Option<String>,
    /// 有效时间，单位：小时
    pub expire_time: Option<i64>,
    pub user_id: Option<String>,
    pub last_used_time: Option<String>,
    pub cooling_end_time: Option<String>,
    pub create_time: String,
    pub update_time: String,
}

/// Address returned by the create-address APIs (`AccountAddressVO`).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct AccountAddressVO {
    pub id: i64,
    pub ecode: String,
    pub vault_code: String,
    pub project_id: i64,
    pub address: String,
    pub alias: Option<String>,
    /// TrustVault account id
    pub account_id: Option<String>,
    pub cus_account_id: i64,
    pub treasury_unit_id: i64,
    pub coin_id: String,
    pub network: String,
    pub is_smart: i64,
    pub is_contract: i64,
    /// 地址状态: 1 待部署合约, 2 部署合约中, 3 部署成功可用, 4 冻结
    pub status: i64,
    pub hold_amount: i64,
    pub risk_level: Option<String>,
    pub risk_score: Option<String>,
    pub account_type: String,
    pub create_time: String,
    pub update_time: String,
    pub balance: String,
}

/// Unit account.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct UnitAccount {
    pub id: i64,
    pub ecode: String,
    pub vault_code: String,
    pub vault_account_id: String,
    pub project_id: i64,
    pub treasury_unit_id: i64,
    pub account_name: String,
    pub fund_flow_code: Option<String>,
    pub anycall_code: String,
    pub auto_sign_url: Option<String>,
    pub balance: i64,
    pub freeze_balance: i64,
    pub hold_balance: i64,
    pub coin_id: String,
    pub network: String,
    #[serde(rename = "type")]
    pub r#type: String,
    pub account_type: Option<String>,
    pub status: i64,
    pub income: i64,
    pub outcome: i64,
    pub is_smart: bool,
    pub remark: Option<String>,
    pub create_time: String,
    pub update_time: String,
}

// ============ Pooling Types ============

/// Request for `pooling` (sweep funds to primary account).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PoolingRequest {
    pub unit_id: i64,
    pub from_account_id: i64,
    pub address: String,
    pub amount: i64,
    pub coin_id: String,
    pub network: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub includes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excludes: Option<Vec<String>>,
}

// ============ Payout Types ============

/// Payout destination.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PayTo {
    pub to: String,
    pub amount: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kya_risk_score: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_names: Option<Vec<String>>,
}

/// Travel rule beneficiary payload.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TravelRulePayload {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beneficiary_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beneficiary_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beneficiary_dob: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beneficiary_id_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beneficiary_id_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beneficiary_nationality: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beneficiary_legal_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beneficiary_legal_registration_no: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beneficiary_legal_country: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beneficiary_vasp_did: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beneficiary_vasp_name: Option<String>,
}

/// Travel rule request wrapper.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TravelRuleRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<TravelRulePayload>,
}

/// Request for `create_payout`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CreatePayoutRequest {
    #[serde(default)]
    pub pay_to: Vec<PayTo>,
    /// Required by custody since the 2026-10 API revision.
    pub from_account_id: i64,
    pub unit_id: i64,
    pub coin_id: String,
    pub network: String,
    /// Required by custody since the 2026-10 API revision.
    pub from_address: String,
    /// Required by custody since the 2026-10 API revision.
    pub order_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_cus_account_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initiator: Option<String>,
    pub merchant_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub travel_rule: Option<TravelRuleRequest>,
}

// ============ Task Types ============

/// Request for `submit_task`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SubmitTaskRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signatures: Option<BTreeMap<String, Vec<String>>>,
    pub confirmed: bool,
}

/// Query filters for `list_tasks`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TaskListQuery {
    /// 页码，从 1 开始
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_num: Option<i64>,
    /// 每页数量
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// 订单 id
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_id: Option<String>,
    /// 任务类型：资金 orders / 系统操作 issues
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_type: Option<String>,
    /// 任务 id
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_id: Option<String>,
    /// 任务状态
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
}

/// Query filters for `get_task_detail`. Both fields are required.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TaskDetailQuery {
    /// 业务标识（与任务列表的 businessId 同义）
    pub business_id: String,
    /// 任务类型：资金 orders / 系统操作 issues
    pub task_type: String,
}

/// Audit / signature task (`WCCIPCmdAuditTask`).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct WCCIPCmdAuditTask {
    pub id: i64,
    pub task_id: String,
    pub vault_code: String,
    pub project_id: i64,
    pub account_id: String,
    pub account_type: String,
    pub submitter: String,
    pub ecode: String,
    pub cmd_type: String,
    pub cmd_basic: Option<Value>,
    pub cmd_form: Option<Value>,
    pub business_id: String,
    pub state: String,
    pub business_type: String,
    pub task_type: String,
    pub create_time: String,
    pub update_time: String,
    pub sign_content: String,
    pub sign_content_key_mapping: String,
    pub total: i64,
    pub threshold: i64,
    pub signers: Vec<String>,
    pub algo_type: String,
    pub initiator: String,
    pub task_operation: String,
    pub signers_level: i64,
    pub coin_id: String,
    pub unit_name: String,
    pub account_name: String,
    pub includes: Vec<String>,
    pub sponsored: bool,
    pub remark: String,
}

/// Payout result is an audit task (`MessageResultWCCIPCmdAuditTask`).
pub type AuditTask = WCCIPCmdAuditTask;

// ============ Query Types ============

/// Query condition for `queryList`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct QueryCondition {
    pub key: String,
    pub value: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oper: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub join: Option<String>,
}

/// Pagination / query options.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PaginationQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_index: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_fields: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query_list: Option<Vec<QueryCondition>>,
}

/// Page request options (pageNum/pageSize/sortFields).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PageRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_num: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_fields: Option<String>,
}

// ============ Activity Types ============

/// Activity record (`ProjectUnitActivity`).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ProjectUnitActivity {
    pub id: i64,
    pub ecode: String,
    pub project_id: i64,
    pub treasury_unit_id: i64,
    pub ledger_id: Option<i64>,
    pub cus_account_id: i64,
    pub account_type: String,
    pub cp_account_id: Option<i64>,
    pub coin_id: String,
    pub network: String,
    #[serde(rename = "type")]
    pub r#type: String,
    pub amount: i64,
    pub direction: String,
    pub order_id: String,
    pub business_id: Option<String>,
    pub status: String,
    pub travel_rule_status: String,
    pub kyt_status: String,
    pub kya_status: Option<String>,
    pub create_time: String,
    pub update_time: String,
}

// ============ Transfer Order Types ============

/// Transfer-out (payout / withdraw / allocate) order.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ProjectUnitTransferOutOrder {
    pub id: i64,
    pub ecode: String,
    pub vault_code: String,
    pub project_id: i64,
    pub treasury_unit_id: i64,
    pub ledger_id: Option<i64>,
    pub cus_account_id: i64,
    pub address: Option<String>,
    pub coin_id: String,
    pub network: String,
    pub business_scope: Option<String>,
    pub travel_rule_reference_id: Option<String>,
    pub travel_rule_payload: Option<String>,
    pub travel_rule_status: Option<String>,
    pub travel_rule_check_status: Option<String>,
    pub travel_rule_check_payload: Option<String>,
    pub kyt_status: Option<String>,
    pub kyt_risk_score: Option<f64>,
    pub kyt_payload: Option<String>,
    pub kya_risk_score: Option<f64>,
    pub compliance_provider: Option<String>,
    pub order_id: String,
    pub tx_id: Option<String>,
    pub fee: Option<String>,
    pub callback_status: Option<String>,
    pub create_time: String,
    pub update_time: String,
    pub task_id: Option<String>,
    pub input_amount: String,
    pub total_amount: i64,
    pub fund_flow_code: Option<String>,
    pub order_state: String,
    pub pay_to_list: Vec<PayTo>,
    pub note: Option<String>,
    pub business_id: Option<String>,
    pub tx_count: Option<i64>,
    pub fail_reason: Option<String>,
    pub task_initiator: Option<String>,
    pub source: Option<String>,
    pub task_operation: Option<String>,
    // Travel Rule / VASP counterparty info (2026-10 API revision)
    pub vasp_did: Option<String>,
    pub vasp_name: Option<String>,
    pub vasp_review_status: Option<String>,
    pub vasp_reviewed_by: Option<String>,
    pub vasp_reviewed_at: Option<String>,
}

/// Transfer-in (deposit) order.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ProjectUnitTransferInOrder {
    pub id: i64,
    pub ecode: String,
    pub vault_code: String,
    pub project_id: i64,
    pub treasury_unit_id: Option<i64>,
    pub ledger_id: Option<i64>,
    pub cus_account_id: i64,
    pub address: String,
    pub coin_id: String,
    pub network: String,
    pub business_scope: Option<String>,
    pub travel_rule_reference_id: Option<String>,
    pub travel_rule_payload: Option<String>,
    pub travel_rule_status: Option<String>,
    pub travel_rule_check_status: Option<String>,
    pub travel_rule_check_payload: Option<String>,
    pub kyt_status: Option<String>,
    pub kyt_risk_score: Option<f64>,
    pub kyt_payload: Option<String>,
    pub kya_risk_score: Option<f64>,
    pub compliance_provider: Option<String>,
    pub order_id: String,
    pub tx_id: String,
    pub fee: Option<String>,
    pub callback_status: Option<String>,
    pub create_time: String,
    pub update_time: String,
    pub cp_address: String,
    pub amount: i64,
    pub order_state: String,
    #[serde(rename = "type")]
    pub r#type: i64,
    pub note: Option<String>,
    pub initiator: i64,
}

// ============ Fund Record Types ============

/// Account-level fund record (`ProjectUnitFundRecord`).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ProjectUnitFundRecord {
    pub id: i64,
    pub ecode: String,
    pub project_id: i64,
    pub treasury_unit_id: i64,
    pub cus_account_id: i64,
    pub tx_id: String,
    pub order_id: String,
    pub coin_id: String,
    pub network: String,
    /// 出金地址 (source address)
    pub from_addr: String,
    /// 入金地址 (destination address)
    pub to_addr: String,
    pub direction: String,
    pub amount: i64,
    pub pre_balance: i64,
    pub post_balance: i64,
    pub fee: String,
    pub tx_type: String,
    pub create_time: String,
}

/// Unit-level fund record (`ProjectUnitLedgerFundRecord`).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ProjectUnitLedgerFundRecord {
    pub id: i64,
    pub ecode: String,
    pub project_id: i64,
    pub treasury_unit_id: i64,
    pub ledger_id: i64,
    pub tx_id: String,
    pub order_id: String,
    pub coin_id: String,
    pub network: String,
    pub amount: i64,
    pub pre_balance: i64,
    pub post_balance: i64,
    pub fee: String,
    pub tx_type: String,
    pub create_time: String,
}

// ============ Merchant & User Types ============

/// Owner user for merchant registration.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OwnerUser {
    pub email: String,
    pub password: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_key: Option<String>,
}

/// Request for `register_merchant` / `register_merchant_with_authorization`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MerchantRegisterRequest {
    pub legal_name: String,
    pub app_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dba_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jurisdiction: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registration_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_of_incorporation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub networks: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<OwnerUser>,
}

/// Merchant enterprise.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct Merchant {
    pub id: i64,
    pub code: String,
    pub merchant_name: String,
    pub source: String,
    pub alias: String,
    pub status: String,
    pub kyb_status: String,
    pub email: String,
    pub sumsub_applicant_id: String,
    pub jurisdiction: String,
    pub registration_number: String,
    pub date_of_incorporation: String,
    pub tax_id: String,
    pub entity_type: String,
    pub dba_name: String,
    pub creator_id: i64,
    pub create_time: String,
    pub update_time: String,
}

/// Result of `register_merchant`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct MerchantRegisterResult {
    pub ecode: String,
    pub vault_code: String,
    /// Gateway-side authorization record id (same value as `authorizationId`),
    /// usable directly as `basic.authorizationId` for subsequent resource calls.
    pub authorized_id: Option<String>,
    /// Enterprise resource key returned by the upstream custody service.
    pub resource_access_key: Option<String>,
    pub already_exists: bool,
    pub merchant: Merchant,
}

/// Request for `add_user`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AddUserRequest {
    pub email: String,
    pub password: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ecode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
}

/// Console user created by `add_user`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct ConsoleUser {
    pub id: i64,
    pub username: String,
    pub password: String,
    pub email: String,
    pub phone: String,
    /// Public key
    pub pk: String,
    pub state: String,
    pub api_flag: bool,
    pub ecode: String,
    pub is_set_password: bool,
    pub login_time: String,
    pub logout_time: String,
    pub create_time: String,
    pub update_time: String,
}

// ============ Board Types ============

/// Board staff member.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct StaffDTO {
    pub user_id: i64,
    pub user_name: String,
    pub user_email: String,
    pub public_key: String,
}

/// Merchant board.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct MerchantBoard {
    pub id: i64,
    pub ecode: String,
    pub project_id: i64,
    pub user_infos: Vec<StaffDTO>,
    pub threshold: i64,
    pub status: String,
    pub creator_user_id: i64,
    pub create_time: String,
    pub update_time: String,
}

/// Request for `init_board`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InitBoardRequest {
    #[serde(default)]
    pub guardians: Vec<String>,
    pub threshold: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// Request for `update_board`. All fields are optional so callers can change
/// one attribute at a time.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateBoardRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guardians: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threshold: Option<i64>,
    /// 三方业务 id；不传由 custody 生成
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Signature-window in **minutes** (custody name `validUntilTime`, default 1440).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_until_time: Option<i64>,
}

// ============ Add Coins / Fund Control / Whitelist ============

/// Request for `add_coins`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AddUnitCoinsRequest {
    pub treasury_unit_id: i64,
    #[serde(default)]
    pub coin_ids: Vec<CoinInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_fund_controls: Option<Vec<AccountFundControl>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// Request for `update_fund_control`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FundControlUpdateRequest {
    pub cus_account_id: i64,
    pub treasury_unit_id: i64,
    /// 三方业务 id；不传由 custody 生成
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_id: Option<String>,
    #[serde(default)]
    pub fund_controls: Vec<FundControl>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// Request for `update_whitelist`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WhitelistUpdateRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub add_items: Option<Vec<WhiteListCreateRequest>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remove_items: Option<Vec<WhiteListCreateRequest>>,
    pub treasury_unit_id: i64,
    pub cus_account_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_list_enabled: Option<String>,
    /// 三方业务 id；不传由 custody 生成
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

// ============ Webhook Types ============

/// Webhook registration input.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WebhookRegisterInput {
    pub url: String,
    #[serde(default)]
    pub event_types: Vec<String>,
}

/// Registered webhook.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct Webhook {
    pub id: String,
    pub url: String,
    pub event_types: Vec<String>,
    pub is_active: bool,
    pub secret: Option<String>,
}

/// Webhook update input.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WebhookUpdateInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_types: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
}
