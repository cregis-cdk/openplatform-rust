//! Main SDK client.

use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use serde_json::{json, Map, Value};

use crate::callback::{
    CallbackPayload, CallbackRequest, CallbackService, VerifiedCallback, VerifySignatureParams,
};
use crate::config::SdkConfig;
use crate::error::{Error, ErrorCode, SdkError};
use crate::http::HttpClient;
use crate::signature::{
    build_basic_info, build_basic_info_with_authorization, generate_nonce, get_timestamp,
};
use crate::types::*;

/// Cregis OpenPlatform Rust SDK client.
///
/// All methods are synchronous and the client is `Send + Sync`, so it can be
/// shared across threads (e.g. behind an `Arc`).
pub struct CregisCdkClient {
    config: SdkConfig,
    http: HttpClient,
    callback_service: CallbackService,
}

impl fmt::Debug for CregisCdkClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CregisCdkClient")
            .field("base_url", &self.config.base_url)
            .field("app_id", &self.config.app_id)
            .finish_non_exhaustive()
    }
}

impl CregisCdkClient {
    /// Create a client from a validated [`SdkConfig`].
    pub fn new(config: SdkConfig) -> Result<Self, Error> {
        config.validate()?;
        let http = HttpClient::new(&config)?;
        Ok(Self {
            config,
            http,
            callback_service: CallbackService::new(),
        })
    }

    /// Access the client configuration.
    pub fn config(&self) -> &SdkConfig {
        &self.config
    }

    /// Access the callback service (HMAC-SHA256 signature helpers).
    pub fn callback_service(&self) -> &CallbackService {
        &self.callback_service
    }

    // ============ Request Building Helpers ============

    fn to_value<T: Serialize + ?Sized>(business: &T) -> Result<Value, Error> {
        serde_json::to_value(business)
            .map_err(|err| Error::decode(format!("Failed to serialize request: {err}")))
    }

    /// Build a `{ basic, business }` body with a Basic signature.
    fn with_basic<T: Serialize + ?Sized>(&self, business: &T) -> Result<Value, Error> {
        let business = Self::to_value(business)?;
        let timestamp = get_timestamp();
        let nonce = generate_nonce();
        let basic = build_basic_info(
            &self.config.app_id,
            &self.config.app_secret,
            timestamp,
            &nonce,
            &business,
        );
        let basic = Self::to_value(&basic)?;
        Ok(json!({ "basic": basic, "business": business }))
    }

    /// Build a `{ basic, business }` body with a Resource signature.
    fn with_resource<T: Serialize + ?Sized>(
        &self,
        authorization_id: &str,
        business: &T,
    ) -> Result<Value, Error> {
        let business = Self::to_value(business)?;
        let timestamp = get_timestamp();
        let nonce = generate_nonce();
        let basic = build_basic_info_with_authorization(
            &self.config.app_id,
            &self.config.app_secret,
            authorization_id,
            timestamp,
            &nonce,
            &business,
        );
        let basic = Self::to_value(&basic)?;
        Ok(json!({ "basic": basic, "business": business }))
    }

    // ============ OAuth / Authorization Methods ============

    /// Get authorization URL for OAuth flow.
    ///
    /// `POST /api/thirdparty/oauth/authorizeUrl` (Basic signature).
    pub fn get_authorization_url(
        &self,
        request: &GetAuthorizationUrlRequest,
    ) -> Result<GetAuthorizationUrlResult, Error> {
        let body = self.with_basic(request)?;
        self.http.post("/api/thirdparty/oauth/authorizeUrl", &body)
    }

    // ============ Treasury Unit Methods ============

    /// Create a new treasury unit.
    ///
    /// `POST /api/thirdparty/treasury/create`
    pub fn create_treasury_unit(
        &self,
        authorization_id: &str,
        request: &CreateTreasuryUnitRequest,
    ) -> Result<CreateTreasuryUnitResponse, Error> {
        let body = self.with_resource(authorization_id, request)?;
        self.http.post("/api/thirdparty/treasury/create", &body)
    }

    /// Create a custom treasury unit.
    ///
    /// `POST /api/thirdparty/treasury/create-custom`
    pub fn create_custom_unit(
        &self,
        authorization_id: &str,
        request: &CreateCustomUnitRequest,
    ) -> Result<TreasuryUnit, Error> {
        let body = self.with_resource(authorization_id, request)?;
        self.http
            .post("/api/thirdparty/treasury/create-custom", &body)
    }

    /// List treasury units.
    ///
    /// `POST /api/thirdparty/treasury/list`
    pub fn list_treasury_units(
        &self,
        authorization_id: &str,
        options: &PageRequest,
    ) -> Result<Vec<TreasuryUnit>, Error> {
        let business = treasury_list_business(options);
        let body = self.with_resource(authorization_id, &business)?;
        self.http.post("/api/thirdparty/treasury/list", &body)
    }

    /// Get treasury unit addresses.
    ///
    /// `POST /api/thirdparty/treasury/address`
    pub fn get_treasury_unit_address(
        &self,
        authorization_id: &str,
        request: &GetUnitAddressRequest,
    ) -> Result<PaginatedResponse<ProjectUnitAccountAddress>, Error> {
        let body = self.with_resource(authorization_id, request)?;
        self.http.post("/api/thirdparty/treasury/address", &body)
    }

    /// Get unit addresses by account id.
    ///
    /// `POST /api/thirdparty/treasury/address-by-account/{cusAccountId}`
    pub fn get_unit_address_by_account(
        &self,
        authorization_id: &str,
        cus_account_id: i64,
        request: &GetUnitAddressRequest,
    ) -> Result<PaginatedResponse<ProjectUnitAccountAddress>, Error> {
        let body = self.with_resource(authorization_id, request)?;
        self.http.post(
            &format!("/api/thirdparty/treasury/address-by-account/{cus_account_id}"),
            &body,
        )
    }

    /// Pooling request - sweep funds to the primary account.
    ///
    /// `POST /api/thirdparty/treasury/pooling`
    pub fn pooling(
        &self,
        authorization_id: &str,
        request: &PoolingRequest,
    ) -> Result<ProjectUnitTransferOutOrder, Error> {
        let body = self.with_resource(authorization_id, request)?;
        self.http.post("/api/thirdparty/treasury/pooling", &body)
    }

    /// List unit accounts.
    ///
    /// `POST /api/thirdparty/treasury/list-unit-account/{unitId}`
    pub fn list_unit_account(
        &self,
        authorization_id: &str,
        unit_id: i64,
    ) -> Result<Vec<UnitAccount>, Error> {
        let body = self.with_resource(authorization_id, &empty_business())?;
        self.http.post(
            &format!("/api/thirdparty/treasury/list-unit-account/{unit_id}"),
            &body,
        )
    }

    /// Create unit address by unit account type.
    ///
    /// `POST /api/thirdparty/treasury/create-unit-address/{unitId}/{accountType}/{network}/{coinId}/{number}`
    pub fn create_unit_address(
        &self,
        authorization_id: &str,
        request: &CreateUnitAddressRequest,
    ) -> Result<Vec<AccountAddressVO>, Error> {
        let body = self.with_resource(authorization_id, &empty_business())?;
        let path = [
            request.unit_id.to_string(),
            request.account_type.clone(),
            request.network.clone(),
            request.coin_id.clone(),
            request.number.to_string(),
        ]
        .iter()
        .map(|segment| encode_uri_component(segment))
        .collect::<Vec<_>>()
        .join("/");
        self.http.post(
            &format!("/api/thirdparty/treasury/create-unit-address/{path}"),
            &body,
        )
    }

    /// Create unit address by account id.
    ///
    /// `POST /api/thirdparty/treasury/create-unit-address-by-account/{cusAccountId}/{number}`
    pub fn create_unit_address_by_account(
        &self,
        authorization_id: &str,
        cus_account_id: i64,
        number: i64,
    ) -> Result<Vec<AccountAddressVO>, Error> {
        let body = self.with_resource(authorization_id, &empty_business())?;
        let path = [cus_account_id.to_string(), number.to_string()]
            .iter()
            .map(|segment| encode_uri_component(segment))
            .collect::<Vec<_>>()
            .join("/");
        self.http.post(
            &format!("/api/thirdparty/treasury/create-unit-address-by-account/{path}"),
            &body,
        )
    }

    // ============ Merchant / User / Board ============

    /// Register merchant enterprise (Basic signature, no authorizationId).
    ///
    /// `POST /api/thirdparty/merchant/register`
    pub fn register_merchant(
        &self,
        request: &MerchantRegisterRequest,
    ) -> Result<MerchantRegisterResult, Error> {
        let body = self.with_basic(request)?;
        self.http.post("/api/thirdparty/merchant/register", &body)
    }

    /// Register merchant enterprise using the Resource signature for the given
    /// `authorization_id`.
    ///
    /// When the gateway sees an authorizationId it derives `belongToResourceKey`
    /// from that authorization record. `POST /api/thirdparty/merchant/register`
    pub fn register_merchant_with_authorization(
        &self,
        request: &MerchantRegisterRequest,
        authorization_id: &str,
    ) -> Result<MerchantRegisterResult, Error> {
        let body = self.with_resource(authorization_id, request)?;
        self.http.post("/api/thirdparty/merchant/register", &body)
    }

    /// Add a user.
    ///
    /// `POST /api/thirdparty/user/add`
    pub fn add_user(
        &self,
        authorization_id: &str,
        request: &AddUserRequest,
    ) -> Result<ConsoleUser, Error> {
        let body = self.with_resource(authorization_id, request)?;
        self.http.post("/api/thirdparty/user/add", &body)
    }

    /// Initialize the guardian board.
    ///
    /// `POST /api/thirdparty/board/init`
    pub fn init_board(
        &self,
        authorization_id: &str,
        request: &InitBoardRequest,
    ) -> Result<MerchantBoard, Error> {
        let body = self.with_resource(authorization_id, request)?;
        self.http.post("/api/thirdparty/board/init", &body)
    }

    /// Update an existing board (goes through the approval flow and returns the
    /// resulting audit task).
    ///
    /// `POST /api/thirdparty/board/update`
    pub fn update_board(
        &self,
        authorization_id: &str,
        request: &UpdateBoardRequest,
    ) -> Result<WCCIPCmdAuditTask, Error> {
        let body = self.with_resource(authorization_id, request)?;
        self.http.post("/api/thirdparty/board/update", &body)
    }

    // ============ Coins / Rules ============

    /// Add coins to a unit.
    ///
    /// `POST /api/thirdparty/treasury/add-coins`
    pub fn add_coins(
        &self,
        authorization_id: &str,
        request: &AddUnitCoinsRequest,
    ) -> Result<Vec<WCCIPCmdAuditTask>, Error> {
        let body = self.with_resource(authorization_id, request)?;
        self.http.post("/api/thirdparty/treasury/add-coins", &body)
    }

    /// Update fund control rules (returns an audit task).
    ///
    /// `POST /api/thirdparty/treasury/fund-control-update`
    pub fn update_fund_control(
        &self,
        authorization_id: &str,
        request: &FundControlUpdateRequest,
    ) -> Result<WCCIPCmdAuditTask, Error> {
        let body = self.with_resource(authorization_id, request)?;
        self.http
            .post("/api/thirdparty/treasury/fund-control-update", &body)
    }

    /// Update whitelist.
    ///
    /// `POST /api/thirdparty/treasury/whitelist-update`
    pub fn update_whitelist(
        &self,
        authorization_id: &str,
        request: &WhitelistUpdateRequest,
    ) -> Result<WCCIPCmdAuditTask, Error> {
        let body = self.with_resource(authorization_id, request)?;
        self.http
            .post("/api/thirdparty/treasury/whitelist-update", &body)
    }

    // ============ Payout Methods ============

    /// Create a payout order.
    ///
    /// `POST /api/thirdparty/treasury/payout`
    pub fn create_payout(
        &self,
        authorization_id: &str,
        request: &CreatePayoutRequest,
    ) -> Result<WCCIPCmdAuditTask, Error> {
        let body = self.with_resource(authorization_id, request)?;
        self.http.post("/api/thirdparty/treasury/payout", &body)
    }

    /// List transfer-out orders.
    ///
    /// `POST /api/thirdparty/treasury/transfer-out-orders`
    pub fn list_transfer_out_orders(
        &self,
        authorization_id: &str,
        options: &PaginationQuery,
    ) -> Result<PaginatedResponse<ProjectUnitTransferOutOrder>, Error> {
        let business = pagination_business(options);
        let body = self.with_resource(authorization_id, &business)?;
        self.http
            .post("/api/thirdparty/treasury/transfer-out-orders", &body)
    }

    /// List transfer-in orders.
    ///
    /// `POST /api/thirdparty/treasury/transfer-in-orders`
    pub fn list_transfer_in_orders(
        &self,
        authorization_id: &str,
        options: &PaginationQuery,
    ) -> Result<PaginatedResponse<ProjectUnitTransferInOrder>, Error> {
        let business = pagination_business(options);
        let body = self.with_resource(authorization_id, &business)?;
        self.http
            .post("/api/thirdparty/treasury/transfer-in-orders", &body)
    }

    // ============ Signature Task Methods ============

    /// Submit task approval / rejection.
    ///
    /// `POST /api/thirdparty/treasury/submit-task/{taskId}`
    pub fn submit_task(
        &self,
        authorization_id: &str,
        task_id: &str,
        request: &SubmitTaskRequest,
    ) -> Result<(), Error> {
        let body = self.with_resource(authorization_id, request)?;
        self.http.post_void(
            &format!("/api/thirdparty/treasury/submit-task/{task_id}"),
            &body,
        )
    }

    /// List audit tasks.
    ///
    /// `POST /api/thirdparty/treasury/tasks`
    pub fn list_tasks(
        &self,
        authorization_id: &str,
        options: &TaskListQuery,
    ) -> Result<PaginatedResponse<WCCIPCmdAuditTask>, Error> {
        let body = self.with_resource(authorization_id, options)?;
        self.http.post("/api/thirdparty/treasury/tasks", &body)
    }

    /// Get task detail.
    ///
    /// `POST /api/thirdparty/task/detail` — returns a plain array with no
    /// pagination envelope.
    pub fn get_task_detail(
        &self,
        authorization_id: &str,
        query: &TaskDetailQuery,
    ) -> Result<Vec<WCCIPCmdAuditTask>, Error> {
        let body = self.with_resource(authorization_id, query)?;
        self.http.post("/api/thirdparty/task/detail", &body)
    }

    // ============ Transaction Methods ============

    /// List activities.
    ///
    /// `POST /api/thirdparty/treasury/activities`
    pub fn list_activities(
        &self,
        authorization_id: &str,
        options: &PaginationQuery,
    ) -> Result<PaginatedResponse<ProjectUnitActivity>, Error> {
        let business = pagination_business(options);
        let body = self.with_resource(authorization_id, &business)?;
        self.http.post("/api/thirdparty/treasury/activities", &body)
    }

    /// List fund records (account-level).
    ///
    /// `POST /api/thirdparty/treasury/fund-records`
    pub fn list_fund_records(
        &self,
        authorization_id: &str,
        options: &PaginationQuery,
    ) -> Result<PaginatedResponse<ProjectUnitFundRecord>, Error> {
        let business = pagination_business(options);
        let body = self.with_resource(authorization_id, &business)?;
        self.http
            .post("/api/thirdparty/treasury/fund-records", &body)
    }

    /// List fund records (unit-level).
    ///
    /// `POST /api/thirdparty/treasury/unit-fund-records`
    pub fn list_unit_fund_records(
        &self,
        authorization_id: &str,
        options: &PaginationQuery,
    ) -> Result<PaginatedResponse<ProjectUnitLedgerFundRecord>, Error> {
        let business = pagination_business(options);
        let body = self.with_resource(authorization_id, &business)?;
        self.http
            .post("/api/thirdparty/treasury/unit-fund-records", &body)
    }

    // ============ Callback Methods ============

    /// Verify a callback request.
    ///
    /// Defences applied before returning:
    /// - `X-Signature`, `X-Timestamp` and `X-App-Id` headers must be present
    /// - `X-App-Id` must match the configured `app_id`
    /// - `X-Timestamp` (epoch milliseconds) must be within
    ///   `callback_timestamp_tolerance_ms` (default 5 minutes; `0` disables)
    /// - the HMAC-SHA256 signature must verify over the parsed body
    pub fn verify_callback(&self, request: &CallbackRequest) -> Result<VerifiedCallback, Error> {
        let headers = &request.headers;
        let signature = headers.signature.as_deref().map(strip_sha256_prefix);
        let timestamp = headers.timestamp.as_deref();
        let app_id = headers.app_id.as_deref();
        let event = headers.event.as_deref();

        let signature = match signature {
            Some(value) if !value.is_empty() => value,
            _ => {
                return Err(callback_error(
                    "Missing required signature, timestamp or appId headers",
                ))
            }
        };
        let timestamp = match timestamp {
            Some(value) if !value.is_empty() => value,
            _ => {
                return Err(callback_error(
                    "Missing required signature, timestamp or appId headers",
                ))
            }
        };
        let app_id = match app_id {
            Some(value) if !value.is_empty() => value,
            _ => {
                return Err(callback_error(
                    "Missing required signature, timestamp or appId headers",
                ))
            }
        };

        if app_id != self.config.app_id {
            return Err(callback_error(
                "Callback appId does not match the configured appId",
            ));
        }

        let tolerance = self.config.callback_timestamp_tolerance_ms;
        if tolerance > 0 {
            let now_ms = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_millis() as f64)
                .unwrap_or(0.0);
            let valid = match timestamp.trim().parse::<f64>() {
                Ok(ts) if ts.is_finite() => (now_ms - ts).abs() <= tolerance as f64,
                _ => false,
            };
            if !valid {
                return Err(callback_error(
                    "Callback timestamp outside the allowed window",
                ));
            }
        }

        let is_valid = self
            .callback_service
            .verify_signature(&VerifySignatureParams {
                app_secret: &self.config.app_secret,
                app_id,
                event,
                timestamp,
                signature,
                data: Some(&request.body),
            });
        if !is_valid {
            return Err(callback_error("Invalid callback signature"));
        }

        if self.config.debug {
            eprintln!("[CregisSDK] Callback verified: event={event:?} timestamp={timestamp}");
        }

        Ok(VerifiedCallback {
            payload: request.body.clone(),
            event: event.map(str::to_string),
        })
    }

    /// Verify a callback and dispatch to the business handler.
    ///
    /// See [`CregisCdkClient::verify_callback`] for the checks performed before
    /// the handler runs.
    pub fn on_callback<F>(&self, request: &CallbackRequest, handler: F) -> Result<(), Error>
    where
        F: FnOnce(&CallbackPayload, Option<&str>),
    {
        let verified = self.verify_callback(request)?;
        handler(&verified.payload, verified.event.as_deref());
        Ok(())
    }
}

fn empty_business() -> Value {
    Value::Object(Map::new())
}

fn strip_sha256_prefix(signature: &str) -> &str {
    signature.strip_prefix("sha256=").unwrap_or(signature)
}

fn callback_error(message: &str) -> Error {
    Error::signature(SdkError::new(ErrorCode::SignatureInvalid, message))
}

/// Build the `business` payload for `list_treasury_units`, matching Node's
/// truthiness checks (`pageSize` / `pageNum` / `sortFields` are only included
/// when truthy).
fn treasury_list_business(options: &PageRequest) -> Value {
    let mut map = Map::new();
    if let Some(page_size) = options.page_size {
        if page_size != 0 {
            map.insert("pageSize".to_string(), json!(page_size));
        }
    }
    if let Some(page_num) = options.page_num {
        if page_num != 0 {
            map.insert("pageNum".to_string(), json!(page_num));
        }
    }
    if let Some(sort_fields) = &options.sort_fields {
        if !sort_fields.is_empty() {
            map.insert("sortFields".to_string(), json!(sort_fields));
        }
    }
    Value::Object(map)
}

/// Build the `business` payload for pagination queries, matching Node's
/// `buildQueryOptions` truthiness checks.
fn pagination_business(options: &PaginationQuery) -> Value {
    let mut map = Map::new();
    if let Some(page_index) = options.page_index {
        map.insert("pageIndex".to_string(), json!(page_index));
    }
    if let Some(page_size) = options.page_size {
        if page_size != 0 {
            map.insert("pageSize".to_string(), json!(page_size));
        }
    }
    if let Some(sort_fields) = &options.sort_fields {
        if !sort_fields.is_empty() {
            map.insert("sortFields".to_string(), json!(sort_fields));
        }
    }
    if let Some(query_list) = &options.query_list {
        let value = serde_json::to_value(query_list).unwrap_or_else(|_| json!([]));
        map.insert("queryList".to_string(), value);
    }
    Value::Object(map)
}

/// Percent-encode a path segment exactly like JavaScript `encodeURIComponent`.
fn encode_uri_component(value: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(value.len());
    for &byte in value.as_bytes() {
        match byte {
            b'A'..=b'Z'
            | b'a'..=b'z'
            | b'0'..=b'9'
            | b'-'
            | b'_'
            | b'.'
            | b'!'
            | b'~'
            | b'*'
            | b'\''
            | b'('
            | b')' => out.push(byte as char),
            _ => {
                out.push('%');
                out.push(HEX[(byte >> 4) as usize] as char);
                out.push(HEX[(byte & 0x0f) as usize] as char);
            }
        }
    }
    out
}
