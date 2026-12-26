<p align="center">English | <a href="./README.md">简体中文</a></p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/cregis-cdk/.github/main/assets/logo-horizontal-white.svg">
    <img src="https://raw.githubusercontent.com/cregis-cdk/.github/main/assets/logo-horizontal.svg" width="320" alt="Cregis CDK">
  </picture>
</p>

<p align="center">
  <a href="https://cregis-cdk.github.io">Website</a> ·
  <a href="https://github.com/cregis-cdk">GitHub Organization</a> ·
  <a href="https://github.com/cregis-cdk/openplatform-rust">Rust SDK</a>
</p>

<p align="center">
  <a href="./LICENSE"><img src="https://img.shields.io/badge/license-MIT-green.svg" alt="License: MIT"></a>
  <img src="https://img.shields.io/badge/rust-2021-orange.svg" alt="Rust 2021">
  <img src="https://img.shields.io/badge/crate-openplatform--sdk-blue.svg" alt="crate: openplatform-sdk">
</p>

# Cregis OpenPlatform Rust SDK

## Introduction

The official Rust SDK for Cregis Custody OpenPlatform. The crate name is `openplatform-sdk`, the library name is `openplatform_sdk`, and the current version is `0.1.0`. It covers all 26 business endpoints (27 client methods) across **OAuth authorization, merchant / user / Board, treasury units, addresses, coins / fund control / whitelist, payout / pooling, task approval, transaction record queries, and callback signature verification**.

- **Purely synchronous API**: built on `reqwest` blocking + rustls, no dependency on system OpenSSL, and no async runtime required; `CregisClient` is `Send + Sync` and can be shared across threads in an `Arc`
- **Automatic signing**: Basic (OAuth, merchant registration without authorization) and Resource (all other business endpoints, `basic.authorizationId`); `timestamp`, `nonce`, and signatures are generated automatically
- **Normalization consistent with the gateway**: recursive key sorting for nested objects and objects inside arrays (UTF-16 code unit order); `null` and integer-valued float handling match the Node SDK
- **Unified error model**: `Error` / `SdkError`, preserving the gateway business code `api_code`, `trace_id`, and the custody error table (constants, categories, retryability)
- **Callback verification**: HMAC-SHA256, timestamp replay protection, `X-App-Id` validation, with `verify_callback` / `on_callback` support
- **Complete wrapping**: paginated responses are uniformly modeled as `PaginatedResponse<T>`; all request / response types provide serde derives and `Default`

---

## Access Modes & Vault Environment

The OpenPlatform supports three access modes. **The vault runtime environment (TEE) is determined by how the enterprise is created and by the authorizing party**:

| Access mode | Identity relationship | Authorization & invocation | Who determines the vault environment |
| --- | --- | --- | --- |
| 1. Target enterprise authorizes the developer to act on its behalf | The developer has no Custody enterprise identity; the target enterprise does | The target enterprise completes authorization on the authorization page; the developer uses `authorizationId` to create treasury units, initiate payouts, etc. on behalf of the target enterprise | The target enterprise (its enterprise environment in Custody) |
| 2. The developer has its own enterprise and creates treasury units for target customers to use | The developer has a Custody enterprise identity; target customers don't need one | The developer's enterprise authorizes its own app, then creates treasury units for target customers to use directly | The developer's enterprise (a DEDICATED enterprise uses an independent TEE) |
| 3. The developer has its own enterprise and creates enterprises on behalf of target customers | The developer has a Custody enterprise identity; customer enterprises are created on their behalf by the platform | The host enterprise (the developer's own enterprise) completes authorization first, then calls `registerMerchant` to create the customer enterprise, vault, and project on its behalf | The host enterprise's authorization determines the sharing scope (see below) |

**Vault runtime environment (TEE) notes**

- Enterprises **created directly through the Custody platform** are **DEDICATED enterprises** and have an independent TEE environment.
- All enterprises created **through third-party platform APIs** (`merchant/register`) are of the **SHARED shared TEE type**, with two sharing modes:
  - **Public security domain**: when there is no independent DEDICATED enterprise providing a TEE environment, the enterprise shares the platform's public TEE security environment.
  - **Private security domain**: when the business service provider (developer) has registered a DEDICATED enterprise in Custody, the enterprises it creates on behalf of merchants share that independent TEE (private security domain).
- Mode 3's `belongToResourceKey` is automatically injected by the gateway based on the authorization record / application binding; callers **cannot specify `envMode` / `hostEcode` themselves** (the gateway strips these two fields).
- Corresponding SDK methods: authorization via `client.get_authorization_url(...)`; creating an enterprise on behalf in mode 3 via `client.register_merchant_with_authorization(&request, authorization_id)`.

---

## Table of Contents

- [Introduction](#introduction)
- [Access Modes & Vault Environment](#access-modes--vault-environment)
- [Requirements](#requirements)
- [Installation](#installation)
- [Quick Start](#quick-start)
- [Configuration](#configuration)
- [Authentication & Signing](#authentication--signing)
  - [Two Signature Types](#two-signature-types)
  - [business Normalization](#business-normalization)
  - [Request Headers & Version](#request-headers--version)
  - [Signing Utilities](#signing-utilities)
- [API Reference](#api-reference)
  - [Conventions](#conventions)
  - [OAuth Authorization](#oauth-authorization)
  - [Merchant / User / Board](#merchant--user--board)
  - [Treasury Unit](#treasury-unit)
  - [Addresses](#addresses)
  - [Coins / Fund Control / Whitelist](#coins--fund-control--whitelist)
  - [Payouts & Pooling](#payouts--pooling)
  - [Task Approval](#task-approval)
  - [Transaction Records](#transaction-records)
- [Callback Verification](#callback-verification)
  - [Verify and Dispatch](#verify-and-dispatch)
  - [Verify Only and Manual Dispatch](#verify-only-and-manual-dispatch)
  - [CallbackService](#callbackservice)
- [Error Handling](#error-handling)
  - [Error Code Mapping](#error-code-mapping)
  - [Retry Guidance](#retry-guidance)
- [Data Types](#data-types)
- [Environment URLs](#environment-urls)
- [Related Links](#related-links)
- [License](#license)

---

## Requirements

- Rust 1.89+ (edition 2021; CI uses the stable toolchain)
- Cargo
- No async runtime required; HTTP transport uses `reqwest` (`default-features = false`, enabling `blocking` + `rustls-tls`) with no dependency on system OpenSSL

---

## Installation

Add the dependency to `Cargo.toml`:

```toml
[dependencies]
openplatform-sdk = { git = "https://github.com/cregis-cdk/openplatform-rust" }
```

Or use `cargo add`:

```bash
cargo add openplatform-sdk --git https://github.com/cregis-cdk/openplatform-rust
```

For local development within the monorepo, you can use a path dependency:

```toml
[dependencies]
openplatform-sdk = { path = "openplatform-sdk/rust" }
```

Crate name `openplatform-sdk`, library name `openplatform_sdk`; repository URL <https://github.com/cregis-cdk/openplatform-rust>.

---

## Quick Start

Complete flow: build the client → get the authorization URL → query treasury unit accounts → initiate a payout (returns an approval task) → submit the approval.

```rust
use openplatform_sdk::{
    CreatePayoutRequest, CregisClient, GetAuthorizationUrlRequest, PayTo, SdkConfig,
    SubmitTaskRequest,
};

fn main() -> Result<(), openplatform_sdk::Error> {
    // 1. Configure the client (SIT)
    let config = SdkConfig::builder()
        .base_url("https://custody-sit.cregis.ae/openplatform")
        .app_id("550e8400-e29b-41d4-a716-446655440000")
        .app_secret("your-app-secret")
        .build()?;
    let client = CregisClient::new(config)?;

    // 2. Get the authorization URL (Basic signature) to be opened by the frontend
    //    Note: omit `permissions` — the gateway writes it to the URL as JSON,
    //    but the authorization page splits it by commas, so passing a non-empty
    //    array causes the authorization page to fail to initialize (omitting it
    //    defaults to ['read']).
    let auth = client.get_authorization_url(&GetAuthorizationUrlRequest {
        state: Some("random-state-string".into()),
        callback: Some("https://your-app.com/oauth/callback".into()),
        ..Default::default()
    })?;
    println!("open in browser: {}", auth.authorize_url);

    // 3. After the user confirms on the authorization page, the frontend passes the
    //    authorization record ID (authorizationId) back to the backend;
    //    all subsequent business endpoints use it as authorization_id (Resource signature).
    let authorization_id = "authorizationId-from-frontend";
    let unit_id = 80;

    // 4. Query treasury unit accounts
    let accounts = client.list_unit_account(authorization_id, unit_id)?;
    // Example: take the first account as the payout account; in practice pick by account.r#type
    // (e.g. PAYOUT / PRIMARY; the exact values depend on the treasury unit configuration).
    let from_account = accounts.first().expect("unit has at least one account");

    // 5. Initiate a payout: returns an approval task (WCCIPCmdAuditTask), task_id is used to submit approval
    let task = client.create_payout(
        authorization_id,
        &CreatePayoutRequest {
            pay_to: vec![PayTo {
                to: "0x0000000000000000000000000000000000000001".into(),
                amount: 100,
                ..Default::default()
            }],
            from_account_id: from_account.id,
            unit_id,
            coin_id: from_account.coin_id.clone(),
            network: from_account.network.clone(),
            from_address: "0x0000000000000000000000000000000000000000".into(), // payout account address
            order_id: "ORD-20261225-001".into(),
            merchant_type: "NON_FINANCIAL_CORPORATE".into(),
            ..Default::default()
        },
    )?;
    println!("payout task: {} ({})", task.task_id, task.state);

    // 6. Submit approval: confirmed = true approves, false rejects
    client.submit_task(
        authorization_id,
        &task.task_id,
        &SubmitTaskRequest {
            signatures: None,
            confirmed: true,
        },
    )?;

    Ok(())
}
```

> Authorization flow: the authorization page calls Custody's internal API to complete authorization → Custody calls the gateway to write the authorization record → the authorization page returns `authorizationId` to the frontend. `/api/thirdparty/oauth/verify` is a Custody internal API and is not provided by the SDK.

---

## Configuration

`SdkConfig` supports the builder pattern, and `build()` performs the same validation as the Node SDK:

```rust
use std::time::Duration;
use openplatform_sdk::{CregisClient, SdkConfig};

fn main() -> Result<(), openplatform_sdk::Error> {
    let config = SdkConfig::builder()
        .base_url("https://custody-sit.cregis.ae/openplatform")
        .app_id("550e8400-e29b-41d4-a716-446655440000") // must be a valid UUID (v1–v5)
        .app_secret("your-app-secret")
        .timeout(Duration::from_secs(30))           // or .timeout_ms(30_000)
        .debug(true)                                 // optional: output debug logs to stderr
        .callback_timestamp_tolerance_ms(300_000)    // optional: callback timestamp tolerance window (ms)
        .build()?;

    let client = CregisClient::new(config)?;
    println!("base_url = {}", client.config().base_url);
    Ok(())
}
```

| Field | Type | Default | Description |
|------|------|--------|------|
| `base_url` | `String` | none (required) | Gateway base URL, e.g. `https://custody-sit.cregis.ae/openplatform`; a trailing `/` is stripped automatically |
| `app_id` | `String` | none (required) | Application ID, must be a valid UUID (v1–v5) |
| `app_secret` | `String` | none (required) | Application secret, used for request signing |
| `timeout` | `Duration` | `30s` | Per-request timeout (the builder also provides `timeout_ms(u64)`) |
| `debug` | `bool` | `false` | Output request / callback debug logs to stderr |
| `callback_timestamp_tolerance_ms` | `u64` | `300000` (5 minutes) | Maximum allowed time deviation of the callback `X-Timestamp`; `0` disables the replay window check |

- Validation failures return `Error::Config` with error codes `CONFIG_MISSING_BASE_URL` / `CONFIG_MISSING_APP_ID` / `CONFIG_INVALID_APP_ID` / `CONFIG_MISSING_APP_SECRET`.
- `SdkConfig::new(base_url, app_id, app_secret)` directly constructs a default config without immediate validation; validation happens on `SdkConfig::validate()` or `CregisClient::new`.
- `CregisClient::config()` returns `&SdkConfig`, and `CregisClient::callback_service()` returns the built-in `&CallbackService`.
- `Debug` output masks `app_secret` (`SdkConfig` displays `***`, and `CregisClient` does not output the secret).

---

## Authentication & Signing

Every request body has the unified shape:

```json
{
  "basic": {
    "appId": "550e8400-e29b-41d4-a716-446655440000",
    "timestamp": 1742947200,
    "nonce": "32-character alphanumeric random string",
    "signature": "32-character lowercase hex MD5",
    "authorizationId": "optional, required for Resource signing"
  },
  "business": { "…business parameters…" }
}
```

`basic` fields:

| Field | Description |
|------|------|
| `appId` | Application ID (UUID) |
| `timestamp` | Unix timestamp, **seconds** |
| `nonce` | 32-character `A-Za-z0-9` random string (cryptographically secure via `OsRng`) |
| `signature` | 32-character lowercase hex MD5 |
| `authorizationId` | Present only for Resource signing; the authorization record ID |

### Two Signature Types

```text
Basic    (OAuth / merchant registration without authorizationId):
  MD5(appSecret + appId + timestamp + nonce + MD5(sortedBusinessJSON))

Resource (all other business endpoints):
  MD5(appSecret + appId + authorizationId + timestamp + nonce + MD5(sortedBusinessJSON))
```

SDK business methods generate `timestamp`, `nonce`, and the signature automatically, so you don't need to handle them manually.

### business Normalization

`sortedBusinessJSON` is the compact JSON produced by recursively key-sorting `business`:

1. Object keys are sorted in ascending order following JavaScript `Array.prototype.sort()` rules (UTF-16 code units), recursively for nested objects;
2. Arrays preserve element order (order is significant), but objects / nested arrays inside arrays are key-sorted as well;
3. Object keys whose value is `null` are ignored; `null` elements in arrays and a top-level `null` become `{}` (matching the Node `sortKeys` behavior);
4. Integer-valued floats within the JS safe integer range are output as integers by `JSON.stringify` (e.g. `100.0` → `100`).

Optional request fields are `Option<T>`, and `None` is not serialized; do not pass explicit `null` fields.

### Request Headers & Version

Each request carries identification information consistent with the Node SDK:

| Header | Value |
|--------|-------|
| `Content-Type` | `application/json` |
| `User-Agent` | `github.com/cregis-cdk/openplatform-rust/0.1.0 (rust)` |
| `X-SDK-Name` | `github.com/cregis-cdk/openplatform-rust` |
| `X-SDK-Version` | `0.1.0` |
| `X-SDK-Language` | `rust` |

Corresponding exported constants: `SDK_NAME`, `SDK_VERSION`, `SDK_LANGUAGE`, and `user_agent()`.

### Signing Utilities

Low-level helper functions and types exported by the SDK (usable standalone for testing or custom requests):

- Serialization & signing: `sort_keys`, `serialize_with_sorted_keys`, `calculate_basic_signature`, `calculate_resource_signature`
- Building the `basic` block: `build_basic_info`, `build_basic_info_with_authorization`
- Nonce & time: `generate_nonce`, `generate_nonce_with_length`, `get_timestamp`
- Validation & digests: `md5`, `is_valid_uuid`, `is_timestamp_valid`
- Types: `SignatureType::{Basic, Resource}`, `BasicInfo`, `BasicInfoWithAuthorization`

---

## API Reference

### Conventions

- All business endpoints use `POST` and path prefix `/api/thirdparty/`; the SDK handles redundant `/` on either side when joining `base_url`.
- All methods are defined on `CregisClient`; the "Signature" column shows `Basic` / `Resource`, indicating the signature type used. The `authorization_id: &str` parameter is the `authorizationId` returned by the authorization page.
- The `client` and `authorization_id` in the examples below reuse the variables created in [Quick Start](#quick-start).
- The response envelope is `{ "code": …, "message": …, "data": …, "traceId": … }`; `code` of `0` or `200` is treated as success, and `data` is unwrapped into the corresponding return type.
- Optional request fields are `Option<T>`; `None` is not serialized.
- `list_treasury_units`'s `PageRequest` filters by truthiness: `page_size` / `page_num` of `0` or an empty `sort_fields` string is not sent; when no valid values are provided, `business` is `{}`.
- `PaginationQuery` field mapping: `page_index` → `pageIndex` (`Some(0)` is still sent), `page_size` → `pageSize` (`0` is not sent), `sort_fields` → `sortFields` (empty string is not sent), `query_list` → `queryList` (sent whenever `Some`).
- `submit_task` is a void endpoint: as long as the success envelope is received, it returns `Ok(())` without reading `data`.

### OAuth Authorization

| Method | HTTP Path | Signature | Returns |
|------|-----------|------|------|
| `get_authorization_url(&GetAuthorizationUrlRequest)` | `/api/thirdparty/oauth/authorizeUrl` | Basic | `GetAuthorizationUrlResult` |

```rust
use openplatform_sdk::GetAuthorizationUrlRequest;

let auth = client.get_authorization_url(&GetAuthorizationUrlRequest {
    permissions: None, // omit in the current implementation (see the Quick Start note)
    state: Some("random-state".into()),
    callback: Some("https://your-app.com/oauth/callback".into()),
    token: Some("your-identity-token".into()),
})?;
println!("authorize_url = {}", auth.authorize_url);
```

- Request fields: `permissions` (`Option<Vec<String>>`, omit in the current implementation), `state` (anti-CSRF state value; not echoed back by the authorization page), `callback` (callback notification URL after successful authorization), `token` (business-side identity mapping, echoed back unchanged in callbacks).
- `GetAuthorizationUrlRequest` does not contain the deprecated `redirectUri`; use `callback` for the callback URL.
- Returns `GetAuthorizationUrlResult { authorize_url, expires_in }`, where `expires_in` is in seconds.

### Merchant / User / Board

| Method | HTTP Path | Signature | Returns |
|------|-----------|------|------|
| `register_merchant(&MerchantRegisterRequest)` | `/api/thirdparty/merchant/register` | Basic | `MerchantRegisterResult` |
| `register_merchant_with_authorization(&MerchantRegisterRequest, &str)` | `/api/thirdparty/merchant/register` | Resource | `MerchantRegisterResult` |
| `add_user(&str, &AddUserRequest)` | `/api/thirdparty/user/add` | Resource | `ConsoleUser` |
| `init_board(&str, &InitBoardRequest)` | `/api/thirdparty/board/init` | Resource | `MerchantBoard` |
| `update_board(&str, &UpdateBoardRequest)` | `/api/thirdparty/board/update` | Resource | `WCCIPCmdAuditTask` |

```rust
use openplatform_sdk::{AddUserRequest, InitBoardRequest, MerchantRegisterRequest};

let request = MerchantRegisterRequest {
    legal_name: "Acme Ltd".into(),
    app_id: "550e8400-e29b-41d4-a716-446655440000".into(),
    ..Default::default()
};

// Without authorizationId: Basic signature
let result = client.register_merchant(&request)?;
println!("authorizedId = {:?}", result.authorized_id);

// With authorizationId: Resource signature (carried in basic.authorizationId)
let result = client.register_merchant_with_authorization(&request, authorization_id)?;
println!("ecode = {}, alreadyExists = {}", result.ecode, result.already_exists);

let user = client.add_user(
    authorization_id,
    &AddUserRequest {
        email: "user@acme.com".into(),
        password: "Str0ng!Password".into(),
        public_key: Some("0x...".into()),
        ..Default::default()
    },
)?;

let board = client.init_board(
    authorization_id,
    &InitBoardRequest {
        guardians: vec!["user-1".into()],
        threshold: 1,
        ..Default::default()
    },
)?;
```

> **`authorizationId` is optional for `register_merchant`**:
> - `register_merchant` is called without `authorizationId` and uses Basic signing;
> - `register_merchant_with_authorization` takes an `authorizationId` and uses Resource signing, carrying it in `basic.authorizationId`. The gateway verifies the authorization record and injects `belongToResourceKey` accordingly (`belongToResourceKey` is resolved by the gateway and cannot be specified by the caller).
> - Typical scenario: hosting a customer enterprise's vault in the **DEDICATED enterprise TEE** environment already enabled for that enterprise — just pass that enterprise's `authorizationId`. `MerchantRegisterRequest` does not contain `envMode` / `hostEcode` fields; even if passed, these fields are stripped by the gateway and cannot be specified by the caller.
> - `MerchantRegisterResult`: `ecode`, `vault_code`, `authorized_id` (returned on first registration; it is the `authorizationId` and can be used directly as the `authorizationId` afterward), `resource_access_key`, `already_exists`, `merchant`.
> - `update_board` goes through the approval flow and returns an approval task `WCCIPCmdAuditTask` (not the updated Board); all `UpdateBoardRequest` fields are optional.

### Treasury Unit

| Method | HTTP Path | Signature | Returns |
|------|-----------|------|------|
| `create_treasury_unit(&str, &CreateTreasuryUnitRequest)` | `/api/thirdparty/treasury/create` | Resource | `CreateTreasuryUnitResponse` (`= TreasuryUnit`) |
| `create_custom_unit(&str, &CreateCustomUnitRequest)` | `/api/thirdparty/treasury/create-custom` | Resource | `TreasuryUnit` |
| `list_treasury_units(&str, &PageRequest)` | `/api/thirdparty/treasury/list` | Resource | `Vec<TreasuryUnit>` |
| `list_unit_account(&str, i64)` | `/api/thirdparty/treasury/list-unit-account/{unitId}` | Resource | `Vec<UnitAccount>` |

```rust
use openplatform_sdk::{
    CoinInfo, CreateTreasuryUnitRequest, FundControl, FundControlRule, PageRequest,
};

let unit = client.create_treasury_unit(
    authorization_id,
    &CreateTreasuryUnitRequest {
        unit_name: "My Treasury".into(),
        business_scope: "DEDICATED_ACCOUNT".into(),
        topology: "ORBIT".into(),
        coin_ids: vec![CoinInfo {
            coin_id: "CLCC".into(),
            network: "ethereum-sepolia".into(),
        }],
        primary_manager: vec![FundControl {
            coin_id: "CLCC".into(),
            fund_control_rules: vec![FundControlRule {
                guardians: vec!["user-1".into()],
                threshold: "1".into(),
                per_transfer_limit: "1000000".into(),
                daily_transfer_limit: "10000000".into(),
            }],
        }],
        payout_manager: vec![],
        ..Default::default()
    },
)?;

let units = client.list_treasury_units(
    authorization_id,
    &PageRequest {
        page_size: Some(10),
        page_num: Some(1),
        sort_fields: Some("createTime_d".into()),
    },
)?;

let accounts = client.list_unit_account(authorization_id, unit.id)?;
```

- `create_treasury_unit` requires `unit_name`, `business_scope`, `topology`, `coin_ids`, `primary_manager`, and `payout_manager` (`coin_ids` / manager may be passed as empty arrays).
- For `list_unit_account`, `unitId` is in the path and the signature `business` is the empty object `{}`.

### Addresses

| Method | HTTP Path | Signature | Returns |
|------|-----------|------|------|
| `get_treasury_unit_address(&str, &GetUnitAddressRequest)` | `/api/thirdparty/treasury/address` | Resource | `PaginatedResponse<ProjectUnitAccountAddress>` |
| `get_unit_address_by_account(&str, i64, &GetUnitAddressRequest)` | `/api/thirdparty/treasury/address-by-account/{cusAccountId}` | Resource | `PaginatedResponse<ProjectUnitAccountAddress>` |
| `create_unit_address(&str, &CreateUnitAddressRequest)` | `/api/thirdparty/treasury/create-unit-address/{unitId}/{accountType}/{network}/{coinId}/{number}` | Resource | `Vec<AccountAddressVO>` |
| `create_unit_address_by_account(&str, i64, i64)` | `/api/thirdparty/treasury/create-unit-address-by-account/{cusAccountId}/{number}` | Resource | `Vec<AccountAddressVO>` |

```rust
use openplatform_sdk::{CreateUnitAddressRequest, GetUnitAddressRequest};

let addresses = client.get_unit_address_by_account(
    authorization_id,
    42,
    &GetUnitAddressRequest {
        account_type: Some("PAYOUT".into()),
        page_size: Some(20),
        ..Default::default()
    },
)?;

let created = client.create_unit_address(
    authorization_id,
    &CreateUnitAddressRequest {
        unit_id: 80,
        account_type: "PAYOUT".into(),
        network: "ethereum-sepolia".into(),
        coin_id: "CLCC".into(),
        number: 5,
    },
)?;
```

- Optional filter fields of `GetUnitAddressRequest`: `unit_id`, `account_type`, `page_size`, `page_num`, `coin_id`, `network`.
- For `create_unit_address` / `create_unit_address_by_account`, the arguments are all in the path and the signature `business` is `{}`; path segments in both are percent-encoded following JavaScript `encodeURIComponent` rules (e.g. space → `%20`, `/` → `%2F`).
- `ProjectUnitAccountAddress` contains address status fields such as `available`, `hold_amount`, `hold_frozen`, `risk_level` / `risk_score`; `AccountAddressVO` contains `balance` (string).

### Coins / Fund Control / Whitelist

| Method | HTTP Path | Signature | Returns |
|------|-----------|------|------|
| `add_coins(&str, &AddUnitCoinsRequest)` | `/api/thirdparty/treasury/add-coins` | Resource | `Vec<WCCIPCmdAuditTask>` |
| `update_fund_control(&str, &FundControlUpdateRequest)` | `/api/thirdparty/treasury/fund-control-update` | Resource | `WCCIPCmdAuditTask` |
| `update_whitelist(&str, &WhitelistUpdateRequest)` | `/api/thirdparty/treasury/whitelist-update` | Resource | `WCCIPCmdAuditTask` |

```rust
use openplatform_sdk::{
    AddUnitCoinsRequest, CoinInfo, FundControl, FundControlUpdateRequest, WhiteListCreateRequest,
    WhitelistUpdateRequest,
};

let tasks = client.add_coins(
    authorization_id,
    &AddUnitCoinsRequest {
        treasury_unit_id: 80,
        coin_ids: vec![CoinInfo {
            coin_id: "USDT".into(),
            network: "TRC20".into(),
        }],
        ..Default::default()
    },
)?;

let task = client.update_fund_control(
    authorization_id,
    &FundControlUpdateRequest {
        cus_account_id: 123,
        treasury_unit_id: 80,
        fund_controls: vec![FundControl {
            coin_id: "USDT".into(),
            fund_control_rules: vec![],
        }],
        ..Default::default()
    },
)?;

let task = client.update_whitelist(
    authorization_id,
    &WhitelistUpdateRequest {
        add_items: Some(vec![WhiteListCreateRequest {
            network: "TRC20".into(),
            address: "T...".into(),
            alias: Some("treasury".into()),
        }]),
        treasury_unit_id: 80,
        cus_account_id: 123,
        ..Default::default()
    },
)?;
```

### Payouts & Pooling

| Method | HTTP Path | Signature | Returns |
|------|-----------|------|------|
| `pooling(&str, &PoolingRequest)` | `/api/thirdparty/treasury/pooling` | Resource | `ProjectUnitTransferOutOrder` |
| `create_payout(&str, &CreatePayoutRequest)` | `/api/thirdparty/treasury/payout` | Resource | `WCCIPCmdAuditTask` |

```rust
use openplatform_sdk::{CreatePayoutRequest, PayTo};

let task = client.create_payout(
    authorization_id,
    &CreatePayoutRequest {
        pay_to: vec![PayTo {
            to: "0x0000000000000000000000000000000000000001".into(),
            amount: 100,
            ..Default::default()
        }],
        from_account_id: 2,
        unit_id: 80,
        coin_id: "CLCC".into(),
        network: "ethereum-sepolia".into(),
        from_address: "0x0000000000000000000000000000000000000000".into(),
        order_id: "ORD-20261225-001".into(),
        merchant_type: "NON_FINANCIAL_CORPORATE".into(),
        ..Default::default()
    },
)?;
println!("task_id = {}", task.task_id);
```

- Required fields of `create_payout`: `pay_to`, `from_account_id`, `unit_id`, `coin_id`, `network`, `from_address`, `order_id`, `merchant_type`; `PayTo`'s `amount` is `i64`, with optional `kya_risk_score` (`Option<f64>`) and `rule_names`.
- `create_payout` returns an approval task, and `task.task_id` is used with `submit_task`.
- `pooling` returns the pooling payout order `ProjectUnitTransferOutOrder`; the pooling source account is restricted (only platform-created acquiring accounts are allowed, otherwise `120042 ONLY_ACQUIRING_ACCOUNT_ALLOWED` is returned).

### Task Approval

| Method | HTTP Path | Signature | Returns |
|------|-----------|------|------|
| `submit_task(&str, &str, &SubmitTaskRequest)` | `/api/thirdparty/treasury/submit-task/{taskId}` | Resource | `()` |
| `list_tasks(&str, &TaskListQuery)` | `/api/thirdparty/treasury/tasks` | Resource | `PaginatedResponse<WCCIPCmdAuditTask>` |
| `get_task_detail(&str, &TaskDetailQuery)` | `/api/thirdparty/task/detail` | Resource | `Vec<WCCIPCmdAuditTask>` |

```rust
use std::collections::BTreeMap;
use openplatform_sdk::{SubmitTaskRequest, TaskDetailQuery, TaskListQuery};

// Submit approval: signatures is an optional "signer → list of signatures" map
let mut signatures = BTreeMap::new();
signatures.insert("guardian1".to_string(), vec!["sig-1".to_string()]);
client.submit_task(
    authorization_id,
    &task.task_id,
    &SubmitTaskRequest {
        signatures: Some(signatures),
        confirmed: true,
    },
)?;

// Task list (paginated)
let tasks = client.list_tasks(
    authorization_id,
    &TaskListQuery {
        page_num: Some(1),
        page_size: Some(10),
        business_id: Some("ORD-20261225-001".into()),
        task_type: Some("orders".into()),
        task_id: None,
        state: Some("AUDITING".into()),
    },
)?;

// Task detail: returns a plain array without a pagination envelope; both business_id / task_type are required
let details = client.get_task_detail(
    authorization_id,
    &TaskDetailQuery {
        business_id: "ORD-20261225-001".into(),
        task_type: "orders".into(),
    },
)?;
```

- `SubmitTaskRequest`: `confirmed` (`true` approves, `false` rejects), `signatures` (`Option<BTreeMap<String, Vec<String>>>`).
- `list_tasks` supports filtering by `page_num` / `page_size` / `business_id` / `task_type` / `task_id` / `state`.
- `get_task_detail` returns a plain array (without the `{records,total,…}` pagination envelope).

### Transaction Records

| Method | HTTP Path | Signature | Returns |
|------|-----------|------|------|
| `list_transfer_out_orders(&str, &PaginationQuery)` | `/api/thirdparty/treasury/transfer-out-orders` | Resource | `PaginatedResponse<ProjectUnitTransferOutOrder>` |
| `list_transfer_in_orders(&str, &PaginationQuery)` | `/api/thirdparty/treasury/transfer-in-orders` | Resource | `PaginatedResponse<ProjectUnitTransferInOrder>` |
| `list_activities(&str, &PaginationQuery)` | `/api/thirdparty/treasury/activities` | Resource | `PaginatedResponse<ProjectUnitActivity>` |
| `list_fund_records(&str, &PaginationQuery)` | `/api/thirdparty/treasury/fund-records` | Resource | `PaginatedResponse<ProjectUnitFundRecord>` |
| `list_unit_fund_records(&str, &PaginationQuery)` | `/api/thirdparty/treasury/unit-fund-records` | Resource | `PaginatedResponse<ProjectUnitLedgerFundRecord>` |

```rust
use openplatform_sdk::{PaginationQuery, QueryCondition};
use serde_json::json;

let options = PaginationQuery {
    page_index: Some(0),
    page_size: Some(20),
    sort_fields: Some("createTime_d".into()),
    query_list: Some(vec![QueryCondition {
        key: "direction".into(),
        value: json!("IN"),
        oper: Some("=".into()),
        join: Some("and".into()),
    }]),
};

let activities = client.list_activities(authorization_id, &options)?;
let fund_records = client.list_fund_records(authorization_id, &options)?;
let unit_fund_records = client.list_unit_fund_records(authorization_id, &options)?;
let out_orders = client.list_transfer_out_orders(authorization_id, &options)?;
let in_orders = client.list_transfer_in_orders(authorization_id, &options)?;
```

- `PaginationQuery` field mapping matches the Node SDK (see [Conventions](#conventions)).
- `ProjectUnitFundRecord` is account-level ledger data, and `ProjectUnitLedgerFundRecord` is treasury-unit-level ledger data; `ProjectUnitTransferOutOrder` / `ProjectUnitTransferInOrder` are payout / deposit orders.

---

## Callback Verification

Platform callback metadata is in the request headers, and the business data is in the request body:

| Header | Description |
|--------|------|
| `X-App-Id` | Application ID; must match the configured `app_id` |
| `X-Timestamp` | Unix timestamp (**milliseconds**), must be within the tolerance window (default ±5 minutes) |
| `X-Event` | Event type (optional), e.g. `transaction.completed` |
| `X-Signature` | HMAC-SHA256 hex signature (lowercase), typically prefixed with `sha256=` |

Signing algorithm:

```text
with event:    signData = appId + "." + event + "." + timestamp + "." + md5(sortedJSON(data))
without event: signData = appId + "." + timestamp + "." + md5(sortedJSON(data))
signature = lowerHex(HMAC-SHA256(appSecret, signData))
```

- `sortedJSON(data)` recursively sorts object keys (arrays keep their order, objects inside arrays are sorted as well) and **preserves `null` values** (a difference from request signing); integer-valued floats are normalized the same way as `JSON.stringify`.
- When `X-Event` is missing or an empty string, the signing string does not contain an event segment.
- When `X-Signature` starts with `sha256=`, the prefix is stripped automatically before comparison (constant-time comparison).

The verification order matches the Node SDK:

1. `X-Signature` / `X-Timestamp` / `X-App-Id` must be present and non-empty;
2. `X-App-Id` must equal the configured `app_id`;
3. `X-Timestamp` (milliseconds) must be within `callback_timestamp_tolerance_ms` (default 5 minutes; set to `0` to disable the replay check);
4. The HMAC-SHA256 signature must match (covering the parsed request body).

> Verification uses the parsed body (`CallbackPayload`, i.e. `serde_json::Value`). Use the value deserialized directly from the raw request body — do not add/remove fields, convert types, or strip `null` first, otherwise the signature will not match.

### Verify and Dispatch

```rust
use openplatform_sdk::{CallbackHeaders, CallbackRequest};
use serde_json::json;

// In any web framework (axum / actix-web / poem, etc.): extract headers and parse the body, then construct
let body = json!({ "orderId": "ORD-20261225-001", "taskId": "T-1" });
let headers = CallbackHeaders::from_pairs([
    ("X-App-Id", "550e8400-e29b-41d4-a716-446655440000"),
    ("X-Timestamp", "1766620800000"), // use the actual millisecond timestamp from the request
    ("X-Event", "transaction.completed"),
    ("X-Signature", "sha256=..."),
]);
let request = CallbackRequest::new(headers, body);
// You can also construct it directly with CallbackRequest::from_parts(app_id, timestamp, event, signature, body)

// Verification failure returns Error::Signature (SIGNATURE_INVALID), and the handler is not executed
client.on_callback(&request, |payload, event| {
    println!("event = {event:?}, payload = {payload}");
})?;
```

- `CallbackHeaders::from_pairs` matches header names case-insensitively (`X-App-Id` / `x-app-id` both work); unknown headers are ignored.
- The `on_callback` handler has type `FnOnce(&CallbackPayload, Option<&str>)`; on success it is called once and returns `Ok(())`.

### Verify Only and Manual Dispatch

```rust
let verified = client.verify_callback(&request)?;
// verified.payload: CallbackPayload (serde_json::Value)
// verified.event:   Option<String>
match verified.event.as_deref() {
    Some("transaction.completed") => println!("completed: {}", verified.payload),
    other => println!("event = {other:?}"),
}
```

### CallbackService

You can also use the lower-level `CallbackService` directly to compute or verify signatures:

```rust
use openplatform_sdk::{CallbackService, VerifySignatureParams};
use serde_json::json;

let service = CallbackService::new();
let data = json!({ "taskId": "T-1", "amount": "100" });
let timestamp = "1766620800000";

let signature = service.build_signature(
    "your-app-secret",
    "550e8400-e29b-41d4-a716-446655440000",
    timestamp,
    Some("transaction.completed"),
    Some(&data),
);
let ok = service.verify_signature(&VerifySignatureParams {
    app_secret: "your-app-secret",
    app_id: "550e8400-e29b-41d4-a716-446655440000",
    event: Some("transaction.completed"),
    timestamp,
    signature: &signature,
    data: Some(&data),
});
assert!(ok);
```

Callback event name constants are available under `openplatform_sdk::callback_event`:

| Constant | Value |
|------|----|
| `AUTHORIZATION_CREATED` | `authorization.created` |
| `AUTHORIZATION_REVOKED` | `authorization.revoked` |
| `AUTHORIZATION_EXPIRED` | `authorization.expired` |
| `TRANSACTION_COMPLETED` | `transaction.completed` |
| `TRANSACTION_FAILED` | `transaction.failed` |

---

## Error Handling

All methods return `Result<T, Error>`, with the unified error type `openplatform_sdk::Error`:

| Variant | Meaning |
|------|------|
| `Error::Api(SdkError)` | Gateway / custody returned a non-success business code (response envelope `code` not `0` / `200`, or an HTTP error response with a `{ code, message }` envelope) |
| `Error::Http(SdkError)` | Transport failures: timeout (`HTTP_TIMEOUT`, `http_status = 408`), network error (`HTTP_NETWORK_ERROR`, `http_status = 0`), HTTP error status without an envelope (`API_ERROR` / `API_SERVER_ERROR`) |
| `Error::Config(SdkError)` | Configuration validation failure |
| `Error::Signature(SdkError)` | Callback signature verification failure (`SIGNATURE_INVALID`) |
| `Error::Decode(SdkError)` | Request serialization / response parsing failure: 2xx response that is not JSON, missing or invalid `code`, missing `data` (except void endpoints such as `submit_task`), `data` deserialization failure |

`SdkError` fields (every `Error` variant carries the same struct):

| Field | Type | Description |
|------|------|------|
| `code` | `ErrorCode` | SDK error code (see [Error Code Mapping](#error-code-mapping)) |
| `message` | `String` | Human-readable error message |
| `http_status` | `Option<u16>` | HTTP status code (`408` for timeouts, `0` for network errors) |
| `api_code` | `Option<i64>` | Original gateway / custody business code |
| `api_constant` | `Option<&'static str>` | Custody business constant name, e.g. `BOARD_NOT_EXIST` |
| `api_meaning` / `api_meaning_zh` | `Option<&'static str>` | Custody error meaning in English / Chinese |
| `category` | `Option<CustodyErrorCategory>` | Custody error category: `Validation` / `Auth` / `State` / `Capacity` / `Infra` |
| `trace_id` | `Option<String>` | `traceId` returned by the gateway |
| `is_retryable` | `bool` | Whether the error is retryable |

Convenience methods on `Error`: `code()`, `message()`, `api_code()`, `trace_id()`, `http_status()`, `constant()`, `category()`, `is_retryable()`, `is_custody_error()`, `sdk_error()`, `into_sdk_error()`. `SdkError` additionally has `constant()`, `retryable()`, `is_custody_error()`. Top-level functions: `is_custody_error(&Error)`, `is_retryable_error(&Error)`, `get_custody_error_info(code)`, `custody_error_info(code)`, `custody_errors_for_route(route)`. Both `Error` and `SdkError` implement `std::error::Error` and `Display` (`Display` outputs `message`).

### Error Code Mapping

`ErrorCode` is an enum (`as_str()` returns the uppercase constant name, `default_message()` returns the default text, `Display` outputs the constant name):

- Configuration: `CONFIG_MISSING_BASE_URL`, `CONFIG_MISSING_APP_ID`, `CONFIG_MISSING_APP_SECRET`, `CONFIG_INVALID_APP_ID`
- Token: `TOKEN_NOT_FOUND`, `TOKEN_EXPIRED`, `TOKEN_REFRESH_FAILED`
- Signature: `SIGNATURE_INVALID`, `SIGNATURE_TIMESTAMP_INVALID`, `SIGNATURE_NONCE_MISSING`
- HTTP: `HTTP_REQUEST_FAILED`, `HTTP_TIMEOUT`, `HTTP_NETWORK_ERROR`
- API: `API_ERROR`, `API_UNAUTHORIZED`, `API_FORBIDDEN`, `API_NOT_FOUND`, `API_CONFLICT`, `API_RATE_LIMITED`, `API_SERVER_ERROR`
- Validation: `VALIDATION_ERROR`, `VALIDATION_MISSING_REQUIRED`, `VALIDATION_INVALID_FORMAT`
- Custody business: `CUSTODY_VALIDATION_ERROR`, `CUSTODY_STATE_ERROR`, `CUSTODY_RESOURCE_NOT_EXISTS`, `CUSTODY_INSUFFICIENT_FUNDS`, `CUSTODY_BUSINESS_ERROR`

Gateway business code mapping: `40001` → `VALIDATION_MISSING_REQUIRED`, `40002` → `VALIDATION_INVALID_FORMAT`, `40101`–`40107` → `API_UNAUTHORIZED`, `40301` → `API_FORBIDDEN`, `40401` → `API_NOT_FOUND`, `40901` / `40902` → `API_CONFLICT`, `42901` → `API_RATE_LIMITED`, `500` / `50001` / `50301` → `API_SERVER_ERROR`; all other `4xxxx` → `API_ERROR`.

Custody business codes (`300004`, `120042`, `4xxxx`) keep the original `api_code` and populate `api_constant` / `api_meaning` / `api_meaning_zh` / `category`:

- `400103` (`THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS`) → `CUSTODY_RESOURCE_NOT_EXISTS`
- `300004` / `400440` → `CUSTODY_INSUFFICIENT_FUNDS`
- `VALIDATION` category → `CUSTODY_VALIDATION_ERROR` (e.g. `400216 NETWORK_NOT_SUPPORT`, `120042 ONLY_ACQUIRING_ACCOUNT_ALLOWED`)
- `STATE` category → `CUSTODY_STATE_ERROR` (e.g. `400030 BOARD_NOT_EXIST`, `400006 ACCOUNT_NOT_EXIST`)
- All other categories → `CUSTODY_BUSINESS_ERROR`

For the full error table see `CUSTODY_ERRORS`, `custody_error_info(code)`, and `custody_errors_for_route(route)`; numeric constants are in the `custody_error_code` module (e.g. `custody_error_code::BOARD_NOT_EXIST = 400030`).

HTTP error statuses without an envelope map to fixed messages: `400` Bad request, `401` Unauthorized, `403` Forbidden, `404` Not found, `429` Rate limit exceeded, `500` Internal server error, `502` Bad gateway, `503` Service unavailable, `504` Gateway timeout; for other statuses, `>= 500` maps to `API_SERVER_ERROR` and the rest map to `API_ERROR` (`error.message` is `HTTP <status>`).

### Retry Guidance

- `HTTP_TIMEOUT`, `HTTP_NETWORK_ERROR`, `API_RATE_LIMITED`, `API_SERVER_ERROR`, and HTTP `5xx` statuses are retryable.
- For custody business errors, rely on the `retryable` flag in the error table (e.g. `INFRA`-category errors such as `400441 ADDRESS_BALANCE_CHECK_FAILED` are retryable, while state-category errors such as `BOARD_NOT_EXIST` are not).
- When retrying, use backoff and be mindful of business idempotency (`orderId` / `businessId`).

```rust
use openplatform_sdk::{CreatePayoutRequest, CregisClient, Error, ErrorCode};

fn submit_payout(client: &CregisClient, authorization_id: &str, request: &CreatePayoutRequest) {
    match client.create_payout(authorization_id, request) {
        Ok(task) => println!("payout task: {} ({})", task.task_id, task.state),
        Err(Error::Api(err)) if err.code == ErrorCode::CustodyStateError => {
            // e.g. 400030 BOARD_NOT_EXIST, 400006 ACCOUNT_NOT_EXIST
            eprintln!(
                "custody [{}] {}: {} (trace_id={})",
                err.api_code.unwrap_or_default(),
                err.constant().unwrap_or("-"),
                err.message,
                err.trace_id.as_deref().unwrap_or("-"),
            );
        }
        Err(err) if err.is_retryable() => {
            // HTTP_TIMEOUT / HTTP_NETWORK_ERROR / API_RATE_LIMITED / API_SERVER_ERROR / HTTP 5xx
            eprintln!("retryable ({}): {}", err.code(), err.message());
        }
        Err(err) => eprintln!("error ({}): {}", err.code(), err.message()),
    }
}
```

---

## Data Types

- All request / response structs derive serde, are defined in `openplatform_sdk::types`, and are re-exported from the crate root; fields use snake_case and serialize to camelCase JSON (aligned with `docs/custody-openplatform-api.yaml` / Node `types.ts`).
- Optional request fields are `Option<T>`, and `None` is not serialized (equivalent to `undefined` being dropped by `JSON.stringify` in JS); request structs can be constructed with `..Default::default()`.
- Integer fields such as amounts, IDs, and quantities use `i64`; risk score fields (e.g. `PayTo::kya_risk_score`, `ProjectUnitTransferOutOrder::kyt_risk_score` / `kya_risk_score`, `ProjectUnitTransferInOrder::kyt_risk_score` / `kya_risk_score`) use `Option<f64>`.
- String enum fields (e.g. `business_scope`, `topology`, `account_type`, `status`, `direction`, `merchant_type`, `order_state`) remain `String`, so that new server-side enum values won't cause deserialization failures; common values can be found in each field's doc comments and the endpoint documentation.
- Response structs carry `#[serde(default)]`, so fields omitted by the server fall back to defaults (`Option` becomes `None`, strings become empty, arrays become empty, numbers become `0`), and unknown fields in responses are ignored.
- Paginated responses are uniformly modeled as `PaginatedResponse<T>`:

```rust
use openplatform_sdk::{PaginatedResponse, ProjectUnitAccountAddress};

fn print_addresses(page: &PaginatedResponse<ProjectUnitAccountAddress>) {
    println!(
        "total={} current={} size={} pages={:?}",
        page.total, page.current, page.size, page.pages
    );
    for address in &page.records {
        println!(
            "address {} {} (available={})",
            address.id, address.address, address.available
        );
    }
}
```

`PaginatedResponse<T>` fields: `records: Vec<T>`, `total`, `current`, `size`, `pages: Option<i64>`, `orders: Option<Vec<OrderItem>>` (`OrderItem { column, asc }`).

Special field names and types (serde renames or kept consistent with gateway responses):

| Struct / Field | JSON Field | Description |
|---------------|-----------|------|
| `CreateTreasuryUnitRequest::primary_whitelist` | `primaryWhiteList` | Note: not `primaryWhitelist` |
| `CreateCustomUnitRequest::custom_unit_dtos` | `customUnitDTOs` | Uppercase `DTO` |
| `UnitAccount::r#type` | `type` | `String` |
| `ProjectUnitActivity::r#type` | `type` | `String` |
| `ProjectUnitTransferInOrder::r#type` | `type` | `i64` |
| Elements of `TreasuryUnit::accounts` (`TreasuryUnitAccount`) | `account_name` / `account_type` | Keep snake_case (consistent with gateway responses) |

---

## Environment URLs

| Environment | Base URL |
|------|----------|
| Local | `http://127.0.0.1:1000` |
| SIT Sandbox | `https://custody-sit.cregis.ae/openplatform` |
| Keyfort Sandbox | `https://custody.cregis.ae/openplatform` |
| Keyfort Production | `https://keyfort.cregis.com/openplatform` |

The SDK automatically appends `/api/thirdparty/...` paths, and a trailing `/` on `base_url` is stripped automatically. Mixing `authorizationId` / `appSecret` across environments results in `40102`, `40301`, or `400103`.

---

## Related Links

- Website: <https://cregis-cdk.github.io>
- GitHub Organization: <https://github.com/cregis-cdk>
- Rust SDK repository: <https://github.com/cregis-cdk/openplatform-rust>
- Node SDK: <https://github.com/cregis-cdk/openplatform-node>
- Java SDK: <https://github.com/cregis-cdk/openplatform-java>
- Go SDK: <https://github.com/cregis-cdk/openplatform-go>

---

## License

MIT License, see [LICENSE](./LICENSE) for details.
