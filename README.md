# Cregis OpenPlatform Rust SDK

Cregis 托管开放平台官方 **Rust** SDK（同步），覆盖 **OAuth 授权、财务单元（Treasury Unit）、地址、币种 / 资金控制 / 白名单、出金 / 归集、审批任务、商户与企业用户、Board、交易记录查询、回调验签** 全部业务接口。

**当前版本：0.1.0**

**技术特性**

- 纯同步 API（基于 `reqwest` blocking + rustls，不依赖系统 OpenSSL，无需 async 运行时）
- 自动签名：Basic（OAuth / 商户注册）与 Resource（业务接口，含 `authorizationId`）
- 嵌套对象 / 数组内的 key 递归排序，与网关校验逻辑完全一致（规则见[认证与签名](#认证与签名)）
- 统一错误模型 `Error` / `SdkError`，保留网关业务码 `api_code`、`trace_id` 与托管业务错误表（`BOARD_NOT_EXIST` 等）
- 分页响应统一为 `PaginatedResponse<T>`
- `CregisClient` 为 `Send + Sync`，可在多线程中共享（如放入 `Arc`）
- 回调验签：HMAC-SHA256 + 时间戳防重放 + body 完整性校验

---

## 目录

- [环境要求](#环境要求)
- [安装](#安装)
- [快速开始](#快速开始)
- [配置](#配置)
- [认证与签名](#认证与签名)
- [API Reference](#api-reference)
  - [OAuth 授权](#oauth-授权)
  - [财务单元 Treasury](#财务单元-treasury)
  - [地址](#地址)
  - [商户 / 用户 / Board](#商户--用户--board)
  - [币种 / 资金控制 / 白名单](#币种--资金控制--白名单)
  - [出金 / 归集 / 审批](#出金--归集--审批)
  - [交易记录](#交易记录)
  - [回调验签](#回调验签)
- [数据类型](#数据类型)
- [错误处理](#错误处理)
- [环境](#环境)

---

## 环境要求

- Rust 1.89+（edition 2021）
- Cargo

---

## 安装

在 `Cargo.toml` 中添加依赖：

```toml
[dependencies]
openplatform-sdk = "0.1.0"
```

或使用 `cargo add`：

```bash
cargo add openplatform-sdk
```

也可以直接引用仓库：

```toml
[dependencies]
openplatform-sdk = { git = "https://github.com/cregis-cdk/openplatform-rust" }
```

Crate 名 `openplatform-sdk`，库名 `openplatform_sdk`。

---

## 快速开始

```rust
use openplatform_sdk::{
    CregisClient, GetAuthorizationUrlRequest, SdkConfig,
};

fn main() -> Result<(), openplatform_sdk::Error> {
    let config = SdkConfig::builder()
        .base_url("https://custody-sit.cregis.ae/openplatform") // SIT
        .app_id("your-app-id-uuid")
        .app_secret("your-app-secret")
        .build()?;

    let client = CregisClient::new(config)?;

    // 1. 获取授权地址，交给前端打开
    //    注意：当前网关把 permissions 序列化为 JSON，授权页却按逗号拆分，
    //    传入非空数组会导致授权页初始化失败，因此这里省略 permissions（默认 ['read']）。
    let auth = client.get_authorization_url(&GetAuthorizationUrlRequest {
        state: Some("random-state-string".into()),
        callback: Some("https://your-app.com/oauth/callback".into()),
        ..Default::default()
    })?;

    // 2. 前端打开 authorize_url，用户授权成功后授权页返回 authorizeId
    //    请在你的后端保存该 authorizeId 作为后续所有业务接口的 authorizationId
    let authorization_id = "authorizeId-from-frontend";

    // 3. 查询财务单元账户
    let accounts = client.list_unit_account(authorization_id, 80)?;
    let payin = accounts
        .iter()
        .find(|account| account.r#type == "PAYIN")
        .expect("PAYIN account");
    println!("PAYIN account id = {}", payin.id);

    Ok(())
}
```

---

## 配置

`SdkConfig` 支持 builder 模式，`build()` 时完成与 Node SDK 一致的校验：

```rust
use std::time::Duration;
use openplatform_sdk::SdkConfig;

let config = SdkConfig::builder()
    .base_url("https://custody-sit.cregis.ae/openplatform")
    .app_id("00000000-0000-4000-8000-000000000000")
    .app_secret("your-app-secret")
    .timeout(Duration::from_secs(30))       // 或 .timeout_ms(30_000)
    .debug(true)                            // 可选：向 stderr 输出调试日志
    .callback_timestamp_tolerance_ms(300_000) // 可选：回调时间戳容忍窗口
    .build()?;

let client = openplatform_sdk::CregisClient::new(config)?;
```

| 字段 | 类型 | 默认值 | 说明 |
|------|------|--------|------|
| `base_url` | `String` | 无（必填） | 网关基础地址，如 `https://custody-sit.cregis.ae/openplatform` |
| `app_id` | `String` | 无（必填） | 应用 ID，必须是合法 UUID（v1–v5） |
| `app_secret` | `String` | 无（必填） | 应用密钥，用于请求签名 |
| `timeout` | `Duration` | `30s` | 单次请求超时（Node 中为毫秒 `timeout`） |
| `debug` | `bool` | `false` | 输出请求 / 回调调试日志到 stderr |
| `callback_timestamp_tolerance_ms` | `u64` | `300000`（5 分钟） | 回调 `X-Timestamp` 允许的最大时间偏差；`0` 表示关闭重放窗口检查 |

校验失败会返回 `Error::Config`，错误码为 `CONFIG_MISSING_BASE_URL` / `CONFIG_MISSING_APP_ID` / `CONFIG_INVALID_APP_ID` / `CONFIG_MISSING_APP_SECRET`。

`SdkConfig::new(base_url, app_id, app_secret)` 可直接构造默认配置，`CregisClient::new` 时同样会校验。`Debug` 输出会屏蔽 `app_secret`。

---

## 认证与签名

每个请求体统一为：

```json
{
  "basic": {
    "appId": "550e8400-e29b-41d4-a716-446655440000",
    "timestamp": 1742947200,
    "nonce": "32位字母数字随机串",
    "signature": "32位小写十六进制MD5",
    "authorizationId": "可选，Resource 签名时必填"
  },
  "business": { "…业务参数…" }
}
```

### 两种签名算法

```
Basic（OAuth / 无 authorizationId 的商户注册）:
  signature = MD5(appSecret + appId + timestamp + nonce + MD5(sortedBusinessJSON))

Resource（除上述外全部业务接口）:
  signature = MD5(appSecret + appId + authorizationId + timestamp + nonce + MD5(sortedBusinessJSON))
```

- `timestamp`：Unix **秒**。
- `nonce`：32 位 `A-Za-z0-9` 随机串（`OsRng` 密码学安全随机数）。
- `sortedBusinessJSON`：对 `business` 做递归 key 排序后的紧凑 JSON：

  1. 对象的 key 按 JavaScript `Array.prototype.sort()` 规则（UTF-16 码元）升序排序，并递归处理嵌套对象；
  2. 数组保持元素顺序（顺序有意义），但数组内的对象同样做 key 排序；
  3. 对象中值为 `null` 的 key 会被忽略（对应 Node `sortKeys` 的 `value !== null && value !== undefined`）；数组中的 `null` 元素会变成 `{}`；
  4. 整数值的浮点数按 `JSON.stringify` 输出为整数（如 `100.0` → `100`）。

SDK 内置的 `sort_keys` / `serialize_with_sorted_keys` / `calculate_basic_signature` / `calculate_resource_signature` 函数可单独使用；SDK 业务方法会自动生成 `timestamp`、`nonce` 与签名。

### SDK 识别请求头

每次请求都会附带与 Node SDK 一致的识别信息：

| 请求头 | 值 |
|--------|-----|
| `Content-Type` | `application/json` |
| `User-Agent` | `github.com/cregis-cdk/openplatform-rust/0.1.0 (rust)` |
| `X-SDK-Name` | `github.com/cregis-cdk/openplatform-rust` |
| `X-SDK-Version` | `0.1.0` |
| `X-SDK-Language` | `rust` |

---

## API Reference

所有业务接口均为 `POST`，路径前缀 `/api/thirdparty`。下表方法都定义在 `CregisClient` 上；「签名」列 `Basic` / `Resource` 表示使用的签名类型，参数中的 `authorization_id: &str` 即授权页返回的 `authorizeId`。

### OAuth 授权

| 方法 | HTTP 路径 | 签名 | 返回 |
|------|-----------|------|------|
| `get_authorization_url(&GetAuthorizationUrlRequest)` | `/api/thirdparty/oauth/authorizeUrl` | Basic | `GetAuthorizationUrlResult` |

```rust
let auth = client.get_authorization_url(&GetAuthorizationUrlRequest {
    permissions: None, // 通常留空（见快速开始说明）
    state: Some("random-state".into()),
    callback: Some("https://your-app.com/oauth/callback".into()),
    token: Some("your-identity-token".into()),
})?;
```

> `GetAuthorizationUrlRequest` 中不含已废弃的 `redirectUri`（传给网关时会被忽略）；回调地址使用 `callback`。

### 财务单元 Treasury

| 方法 | HTTP 路径 | 签名 | 返回 |
|------|-----------|------|------|
| `create_treasury_unit(&str, &CreateTreasuryUnitRequest)` | `/api/thirdparty/treasury/create` | Resource | `TreasuryUnit`（别名 `CreateTreasuryUnitResponse`） |
| `create_custom_unit(&str, &CreateCustomUnitRequest)` | `/api/thirdparty/treasury/create-custom` | Resource | `TreasuryUnit` |
| `list_treasury_units(&str, &PageRequest)` | `/api/thirdparty/treasury/list` | Resource | `Vec<TreasuryUnit>` |
| `get_treasury_unit_address(&str, &GetUnitAddressRequest)` | `/api/thirdparty/treasury/address` | Resource | `PaginatedResponse<ProjectUnitAccountAddress>` |
| `get_unit_address_by_account(&str, i64, &GetUnitAddressRequest)` | `/api/thirdparty/treasury/address-by-account/{cusAccountId}` | Resource | `PaginatedResponse<ProjectUnitAccountAddress>` |
| `pooling(&str, &PoolingRequest)` | `/api/thirdparty/treasury/pooling` | Resource | `ProjectUnitTransferOutOrder` |
| `list_unit_account(&str, i64)` | `/api/thirdparty/treasury/list-unit-account/{unitId}` | Resource | `Vec<UnitAccount>` |
| `create_unit_address(&str, &CreateUnitAddressRequest)` | `/api/thirdparty/treasury/create-unit-address/{unitId}/{accountType}/{network}/{coinId}/{number}` | Resource | `Vec<AccountAddressVO>` |
| `create_unit_address_by_account(&str, i64, i64)` | `/api/thirdparty/treasury/create-unit-address-by-account/{cusAccountId}/{number}` | Resource | `Vec<AccountAddressVO>` |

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
```

### 地址

| 方法 | HTTP 路径 | 签名 | 返回 |
|------|-----------|------|------|
| `get_treasury_unit_address(&str, &GetUnitAddressRequest)` | `/api/thirdparty/treasury/address` | Resource | `PaginatedResponse<ProjectUnitAccountAddress>` |
| `get_unit_address_by_account(&str, i64, &GetUnitAddressRequest)` | `/api/thirdparty/treasury/address-by-account/{cusAccountId}` | Resource | `PaginatedResponse<ProjectUnitAccountAddress>` |
| `create_unit_address(&str, &CreateUnitAddressRequest)` | `/api/thirdparty/treasury/create-unit-address/{unitId}/{accountType}/{network}/{coinId}/{number}` | Resource | `Vec<AccountAddressVO>` |
| `create_unit_address_by_account(&str, i64, i64)` | `/api/thirdparty/treasury/create-unit-address-by-account/{cusAccountId}/{number}` | Resource | `Vec<AccountAddressVO>` |

路径参数会按 JavaScript `encodeURIComponent` 规则转义（如空格 → `%20`、`/` → `%2F`）。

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

### 商户 / 用户 / Board

| 方法 | HTTP 路径 | 签名 | 返回 |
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
    app_id: "00000000-0000-4000-8000-000000000000".into(),
    ..Default::default()
};

// 不带 authorizationId：使用 Basic 签名
let result = client.register_merchant(&request)?;

// 带 authorizationId：使用 Resource 签名，网关按授权记录解析 resourceKey
let result = client.register_merchant_with_authorization(&request, authorization_id)?;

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

> `register_merchant` 不带 `authorizationId`（Basic 签名）；`register_merchant_with_authorization` 带 `authorizationId`（Resource 签名）。`update_board` 会走审批流并返回审批任务 `WCCIPCmdAuditTask`。

### 币种 / 资金控制 / 白名单

| 方法 | HTTP 路径 | 签名 | 返回 |
|------|-----------|------|------|
| `add_coins(&str, &AddUnitCoinsRequest)` | `/api/thirdparty/treasury/add-coins` | Resource | `Vec<WCCIPCmdAuditTask>` |
| `update_fund_control(&str, &FundControlUpdateRequest)` | `/api/thirdparty/treasury/fund-control-update` | Resource | `WCCIPCmdAuditTask` |
| `update_whitelist(&str, &WhitelistUpdateRequest)` | `/api/thirdparty/treasury/whitelist-update` | Resource | `WCCIPCmdAuditTask` |

```rust
use openplatform_sdk::{
    AddUnitCoinsRequest, CoinInfo, FundControl, FundControlUpdateRequest,
    WhitelistUpdateRequest, WhiteListCreateRequest,
};

let tasks = client.add_coins(
    authorization_id,
    &AddUnitCoinsRequest {
        treasury_unit_id: 80,
        coin_ids: vec![CoinInfo { coin_id: "USDT".into(), network: "TRC20".into() }],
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

### 出金 / 归集 / 审批

| 方法 | HTTP 路径 | 签名 | 返回 |
|------|-----------|------|------|
| `create_payout(&str, &CreatePayoutRequest)` | `/api/thirdparty/treasury/payout` | Resource | `WCCIPCmdAuditTask` |
| `list_transfer_out_orders(&str, &PaginationQuery)` | `/api/thirdparty/treasury/transfer-out-orders` | Resource | `PaginatedResponse<ProjectUnitTransferOutOrder>` |
| `list_transfer_in_orders(&str, &PaginationQuery)` | `/api/thirdparty/treasury/transfer-in-orders` | Resource | `PaginatedResponse<ProjectUnitTransferInOrder>` |
| `pooling(&str, &PoolingRequest)` | `/api/thirdparty/treasury/pooling` | Resource | `ProjectUnitTransferOutOrder` |
| `submit_task(&str, &str, &SubmitTaskRequest)` | `/api/thirdparty/treasury/submit-task/{taskId}` | Resource | `()` |
| `list_tasks(&str, &TaskListQuery)` | `/api/thirdparty/treasury/tasks` | Resource | `PaginatedResponse<WCCIPCmdAuditTask>` |
| `get_task_detail(&str, &TaskDetailQuery)` | `/api/thirdparty/task/detail` | Resource | `Vec<WCCIPCmdAuditTask>` |

```rust
use openplatform_sdk::{CreatePayoutRequest, PayTo, SubmitTaskRequest};

let task = client.create_payout(
    authorization_id,
    &CreatePayoutRequest {
        pay_to: vec![PayTo {
            to: "0x0000000000000000000000000000000000000000".into(),
            amount: 100,
            ..Default::default()
        }],
        from_account_id: 2,
        unit_id: 80,
        coin_id: "CLCC".into(),
        network: "ethereum-sepolia".into(),
        from_address: "0x...".into(),
        order_id: "ORD-20261225-001".into(),
        merchant_type: "NON_FINANCIAL_CORPORATE".into(),
        ..Default::default()
    },
)?;

client.submit_task(
    authorization_id,
    &task.task_id,
    &SubmitTaskRequest {
        signatures: None,
        confirmed: true,
    },
)?;
```

> `get_task_detail` 返回不带分页信封的普通数组；`list_tasks` 支持 `pageNum` / `pageSize` / `businessId` / `taskType` / `taskId` / `state` 过滤。

### 交易记录

| 方法 | HTTP 路径 | 签名 | 返回 |
|------|-----------|------|------|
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
```

`PaginationQuery` 字段映射与 Node SDK 一致：`page_index` → `pageIndex`（`0` 也会发送）、`page_size` → `pageSize`、`sort_fields` → `sortFields`、`query_list` → `queryList`。

---

## 回调验签

平台回调的元数据在请求头、业务数据在请求体：

| 请求头 | 说明 |
|--------|------|
| `X-App-Id` | 应用 ID，必须与 SDK 配置的 `app_id` 一致 |
| `X-Timestamp` | Unix 时间戳（**毫秒**），需在容忍窗口内（默认 ±5 分钟） |
| `X-Event` | 事件类型（可选），如 `transaction.completed` |
| `X-Signature` | HMAC-SHA256 十六进制签名，通常带 `sha256=` 前缀 |

签名算法：

```
signData  = appId + ["." + event] + "." + timestamp + "." + md5(sortedJSON(data))
signature = HMAC-SHA256(appSecret, signData).hex()
```

其中 `sortedJSON(data)` 对 `data` 递归 key 排序（数组保序、对象内对象同样排序），与请求签名的区别是 **保留 `null` 值**；整数值浮点数同样按 `JSON.stringify` 规范化。`X-Signature` 以 `sha256=` 开头时会自动去掉该前缀后比较（常量时间比较）。

### 校验并分发

```rust
use openplatform_sdk::{CallbackHeaders, CallbackRequest};
use serde_json::json;

// 从任意 Web 框架（axum / actix-web / poem 等）的请求头构造，名称大小写不敏感
let headers = CallbackHeaders::from_pairs([
    ("X-App-Id", "00000000-0000-4000-8000-000000000000"),
    ("X-Timestamp", "1713600000000"),
    ("X-Event", "transaction.completed"),
    ("X-Signature", "sha256=..."),
]);
let request = CallbackRequest::new(headers, body); // body: serde_json::Value

// 校验失败返回 Error::Signature（错误码 SIGNATURE_INVALID），handler 不会执行
client.on_callback(&request, |payload, event| {
    println!("event = {event:?}, payload = {payload}");
})?;
```

### 仅校验 / 手动分发

```rust
let verified = client.verify_callback(&request)?;
// verified.payload: serde_json::Value
// verified.event:   Option<String>
```

校验顺序与 Node SDK 一致：

1. `X-Signature` / `X-Timestamp` / `X-App-Id` 必须存在且非空；
2. `X-App-Id` 必须等于配置的 `app_id`；
3. `X-Timestamp`（毫秒）必须在 `callback_timestamp_tolerance_ms` 内（默认 5 分钟；配置为 `0` 可关闭重放检查）；
4. HMAC-SHA256 签名必须匹配（签名覆盖解析后的请求体）。

> 注意：验签使用的是解析后的 body（`serde_json::Value`）。请直接使用原始请求体反序列化后的值，不要先做字段增删、类型转换或 `null` 清理，否则签名会不匹配。

也可以用底层 `CallbackService`（`build_signature` / `verify_signature`）自行计算或测试签名。

回调事件名常量见 `openplatform_sdk::callback_event`（`AUTHORIZATION_CREATED`、`AUTHORIZATION_REVOKED`、`AUTHORIZATION_EXPIRED`、`TRANSACTION_COMPLETED`、`TRANSACTION_FAILED`）。

---

## 数据类型

- 请求 / 响应结构体全部 serde 派生，字段使用 snake_case，序列化为 camelCase JSON（与 `docs/custody-openplatform-api.yaml` / Node `types.ts` 对齐）。
- 请求中的可选字段为 `Option<T>`，`None` 不会序列化（等价于 JS 中 `undefined` 被 `JSON.stringify` 丢弃）。
- 请求结构体可使用 `..Default::default()` 构造。
- 金额、ID、数量等整数字段使用 `i64`；风险分数字段使用 `Option<f64>`。
- 字符串枚举（`BusinessScope`、`Topology`、`AccountType`、`VaultAccountType`、`TransactionStatus` 等）保留为 `String`，便于服务端新增枚举值时不导致反序列化失败；常用取值见各字段文档注释。
- 响应结构体带有 `#[serde(default)]`，服务端省略字段时会回退为默认值（`Option` 为 `None`，字符串为空串，数组为空，数值为 0），响应中未知字段会被忽略。
- 特殊字段名：`CreateTreasuryUnitRequest::primary_whitelist` 序列化为 `primaryWhiteList`；`CreateCustomUnitRequest::custom_unit_dtos` 序列化为 `customUnitDTOs`；`UnitAccount::r#type` / `ProjectUnitActivity::r#type` / `ProjectUnitTransferInOrder::r#type` 序列化为 `type`；`TreasuryUnit.accounts` 的元素 `account_name` / `account_type` 保持 snake_case（与网关返回一致）。

```rust
use openplatform_sdk::PaginatedResponse;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct MyRecord {
    #[serde(default)]
    id: i64,
}

// PaginatedResponse<T> 可反序列化任意记录类型
```

---

## 错误处理

所有方法返回 `Result<T, Error>`，统一错误类型为 `openplatform_sdk::Error`：

| 变体 | 含义 |
|------|------|
| `Error::Api(SdkError)` | 网关 / 托管返回非成功业务码（响应信封 `{code, message, data, traceId}` 中 `code` 非 `0` / `200`，或 HTTP 错误响应带错误信封） |
| `Error::Http(SdkError)` | 传输层失败：超时（`HTTP_TIMEOUT`）、网络错误（`HTTP_NETWORK_ERROR`）、无信封的 HTTP 错误状态（`API_ERROR` / `API_SERVER_ERROR`） |
| `Error::Config(SdkError)` | 配置校验失败 |
| `Error::Signature(SdkError)` | 回调验签失败（`SIGNATURE_INVALID`） |
| `Error::Decode(SdkError)` | 请求序列化 / 响应解析或反序列化失败 |

`SdkError` 字段：

| 字段 | 说明 |
|------|------|
| `code: ErrorCode` | SDK 错误码（见下表） |
| `message: String` | 人类可读错误信息 |
| `http_status: Option<u16>` | HTTP 状态码（超时为 `408`，网络错误为 `0`） |
| `api_code: Option<i64>` | 网关 / 托管原始业务码 |
| `api_constant: Option<&'static str>` | 托管业务常量名，如 `BOARD_NOT_EXIST` |
| `api_meaning` / `api_meaning_zh` | 托管错误英文 / 中文含义 |
| `category: Option<CustodyErrorCategory>` | 托管错误分类：`Validation` / `Auth` / `State` / `Capacity` / `Infra` |
| `trace_id: Option<String>` | 网关返回的 `traceId` |
| `is_retryable: bool` | 是否可重试 |

`Error` 上的便捷方法：`code()`、`message()`、`api_code()`、`trace_id()`、`http_status()`、`constant()`、`category()`、`is_retryable()`、`is_custody_error()`、`sdk_error()`、`into_sdk_error()`。另有顶层函数 `is_custody_error(&error)`、`is_retryable_error(&error)`、`get_custody_error_info(code)`。

### 错误码

`ErrorCode` 与 Node SDK 的 `SDKErrorCode` 一一对应（`as_str()` 返回大写常量名，如 `API_ERROR`、`CUSTODY_STATE_ERROR`）：

- 配置：`CONFIG_MISSING_BASE_URL`、`CONFIG_MISSING_APP_ID`、`CONFIG_MISSING_APP_SECRET`、`CONFIG_INVALID_APP_ID`
- 令牌：`TOKEN_NOT_FOUND`、`TOKEN_EXPIRED`、`TOKEN_REFRESH_FAILED`
- 签名：`SIGNATURE_INVALID`、`SIGNATURE_TIMESTAMP_INVALID`、`SIGNATURE_NONCE_MISSING`
- HTTP：`HTTP_REQUEST_FAILED`、`HTTP_TIMEOUT`、`HTTP_NETWORK_ERROR`
- API：`API_ERROR`、`API_UNAUTHORIZED`、`API_FORBIDDEN`、`API_NOT_FOUND`、`API_CONFLICT`、`API_RATE_LIMITED`、`API_SERVER_ERROR`
- 校验：`VALIDATION_ERROR`、`VALIDATION_MISSING_REQUIRED`、`VALIDATION_INVALID_FORMAT`
- 托管业务：`CUSTODY_VALIDATION_ERROR`、`CUSTODY_STATE_ERROR`、`CUSTODY_RESOURCE_NOT_EXISTS`、`CUSTODY_INSUFFICIENT_FUNDS`、`CUSTODY_BUSINESS_ERROR`

网关业务码映射示例：`40001` → `VALIDATION_MISSING_REQUIRED`、`40002` → `VALIDATION_INVALID_FORMAT`、`40101`–`40107` → `API_UNAUTHORIZED`、`40301` → `API_FORBIDDEN`、`40401` → `API_NOT_FOUND`、`40901`/`40902` → `API_CONFLICT`、`42901` → `API_RATE_LIMITED`、`500`/`50001`/`50301` → `API_SERVER_ERROR`。

托管业务码（`300004`、`120042`、`4xxxx`）映射到 `CUSTODY_*` 系列，并保留 `api_code` / `api_constant` / `category`（如 `400030 BOARD_NOT_EXIST` → `CUSTODY_STATE_ERROR`；`400103 THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS` → `CUSTODY_RESOURCE_NOT_EXISTS`；`300004`/`400440` → `CUSTODY_INSUFFICIENT_FUNDS`；`400216 NETWORK_NOT_SUPPORT` → `CUSTODY_VALIDATION_ERROR`）。完整错误表见 `CUSTODY_ERRORS`、`custody_error_info(code)` 与 `custody_errors_for_route(route)`。

重试建议：`HTTP_TIMEOUT`、`HTTP_NETWORK_ERROR`、`API_RATE_LIMITED`、`API_SERVER_ERROR` 以及 HTTP 5xx 视为可重试；托管业务错误以注册表的 `retryable` 为准（如 `400441 ADDRESS_BALANCE_CHECK_FAILED` 等 `INFRA` 类可重试，`BOARD_NOT_EXIST` 等状态类不可重试）。可重试时请配合退避重试，并注意业务幂等（`orderId` / `businessId`）。

```rust
use openplatform_sdk::{Error, ErrorCode};

match client.create_payout(authorization_id, &request) {
    Ok(task) => println!("task {}", task.task_id),
    Err(Error::Api(err)) if err.code == ErrorCode::CustodyStateError => {
        // 例如 BOARD_NOT_EXIST / ACCOUNT_NOT_EXIST
        eprintln!(
            "custody [{}] {}: {}",
            err.api_code.unwrap_or_default(),
            err.constant().unwrap_or("-"),
            err.message
        );
    }
    Err(err) if err.is_retryable() => {
        eprintln!("retryable: {}", err.message());
    }
    Err(err) => eprintln!("error: {err}"),
}
```

---

## 环境

| 环境 | Base URL |
|------|----------|
| SIT（测试） | `https://custody-sit.cregis.ae/openplatform` |
| 生产 | 以平台分配的网关地址为准 |

---

## License

MIT
