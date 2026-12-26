<p align="center"><a href="./README.en.md">English</a> | 简体中文</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/cregis-cdk/.github/main/assets/logo-horizontal-white.svg">
    <img src="https://raw.githubusercontent.com/cregis-cdk/.github/main/assets/logo-horizontal.svg" width="320" alt="Cregis CDK">
  </picture>
</p>

<p align="center">
  <a href="https://cregis-cdk.github.io">官网</a> ·
  <a href="https://github.com/cregis-cdk">GitHub 组织</a> ·
  <a href="https://github.com/cregis-cdk/openplatform-rust">Rust SDK</a>
</p>

<p align="center">
  <a href="./LICENSE"><img src="https://img.shields.io/badge/license-MIT-green.svg" alt="License: MIT"></a>
  <img src="https://img.shields.io/badge/rust-2021-orange.svg" alt="Rust 2021">
  <img src="https://img.shields.io/badge/crate-openplatform--sdk-blue.svg" alt="crate: openplatform-sdk">
</p>

# Cregis OpenPlatform Rust SDK

## 简介

Cregis Custody OpenPlatform 的官方 Rust SDK，crate 名 `openplatform-sdk`、库名 `openplatform_sdk`，当前版本 `0.1.0`。覆盖 **OAuth 授权、商户 / 用户 / Board、财务单元（Treasury Unit）、地址、币种 / 资金控制 / 白名单、出金 / 归集、任务审批、交易记录查询、回调验签** 全部 26 个业务接口（27 个客户端方法）。

- **纯同步 API**：基于 `reqwest` blocking + rustls，不依赖系统 OpenSSL，无需 async 运行时；`CregisClient` 为 `Send + Sync`，可放入 `Arc` 在多线程中共享
- **自动签名**：Basic（OAuth、无授权注册商户）与 Resource（业务接口，`basic.authorizationId`）；`timestamp`、`nonce` 与签名自动生成
- **规范化与网关一致**：嵌套对象、数组内对象的 key 递归排序（UTF-16 码元顺序），`null` 与整数浮点处理与 Node SDK 一致
- **统一错误模型**：`Error` / `SdkError`，保留网关业务码 `api_code`、`trace_id` 与托管错误表（常量、分类、是否可重试）
- **回调验签**：HMAC-SHA256、时间戳防重放、`X-App-Id` 校验，支持 `verify_callback` / `on_callback`
- **完整封装**：分页响应统一为 `PaginatedResponse<T>`；所有请求 / 响应类型提供 serde 派生与 `Default`

---

## 接入模式与金库环境

开放平台支持三种接入模式。**金库运行环境（TEE）随创建方式与授权主体确定**：

| 接入模式 | 身份关系 | 授权与调用 | 金库环境由谁决定 |
| --- | --- | --- | --- |
| 1. 目标企业授权开发者代操作 | 开发者无 Custody 企业身份，目标企业有 | 目标企业完成授权页授权，开发者用 `authorizationId` 代目标企业创建财务单元、发起出金等 | 目标企业（其在 Custody 的企业环境） |
| 2. 开发者自有企业，创建财务单元供目标客户使用 | 开发者有 Custody 企业身份，目标客户无需有 | 开发者企业授权自己的应用，再创建财务单元直接给目标客户使用 | 开发者企业（DEDICATED 企业使用独立 TEE） |
| 3. 开发者自有企业，代目标客户创建企业 | 开发者有 Custody 企业身份，客户企业由平台代建 | 宿主企业（开发者自己的企业）先完成授权，再调用 `registerMerchant` 代建客户企业、金库与项目 | 宿主企业授权决定共享范围（见下） |

**金库运行环境（TEE）说明**

- 通过 **Custody 平台直接创建**的企业是 **DEDICATED 企业**，拥有独立 TEE 环境。
- 通过**三方平台接口**（`merchant/register`）创建的企业都是 **SHARED 共享 TEE 类型**，分两种共享模式：
  - **公共安全域**：没有独立的 DEDICATED 企业提供 TEE 环境时，企业共享平台公共 TEE 安全环境。
  - **私有安全域**：业务服务商（开发者）在 Custody 注册了 DEDICATED 企业时，其为商户代建的企业共享该独立 TEE（私有安全域）。
- 模式 3 的 `belongToResourceKey` 由网关按授权记录 / 应用绑定自动注入，调用方**不能自行指定 `envMode` / `hostEcode`**（网关会剥离这两个字段）。
- 本 SDK 对应方法：授权 `client.get_authorization_url(...)`；模式 3 代建企业 `client.register_merchant_with_authorization(&request, authorization_id)`。

---

## 目录

- [简介](#简介)
- [接入模式与金库环境](#接入模式与金库环境)
- [环境要求](#环境要求)
- [安装](#安装)
- [快速开始](#快速开始)
- [配置](#配置)
- [认证与签名](#认证与签名)
  - [两类签名](#两类签名)
  - [business 规范化](#business-规范化)
  - [请求头与版本](#请求头与版本)
  - [签名工具](#签名工具)
- [API Reference](#api-reference)
  - [约定](#约定)
  - [OAuth 授权](#oauth-授权)
  - [商户 / 用户 / Board](#商户--用户--board)
  - [财务单元 Treasury Unit](#财务单元-treasury-unit)
  - [地址](#地址)
  - [币种 / 资金控制 / 白名单](#币种--资金控制--白名单)
  - [出金与归集](#出金与归集)
  - [任务审批](#任务审批)
  - [交易记录](#交易记录)
- [回调验签](#回调验签)
  - [校验并分发](#校验并分发)
  - [仅校验与手动分发](#仅校验与手动分发)
  - [CallbackService](#callbackservice)
- [错误处理](#错误处理)
  - [错误码映射](#错误码映射)
  - [重试建议](#重试建议)
- [数据类型](#数据类型)
- [环境地址](#环境地址)
- [相关链接](#相关链接)
- [License](#license)

---

## 环境要求

- Rust 1.89+（edition 2021；CI 使用 stable 工具链）
- Cargo
- 无需 async 运行时；HTTP 传输使用 `reqwest`（`default-features = false`，启用 `blocking` + `rustls-tls`），不依赖系统 OpenSSL

---

## 安装

在 `Cargo.toml` 中添加依赖：

```toml
[dependencies]
openplatform-sdk = { git = "https://github.com/cregis-cdk/openplatform-rust" }
```

或使用 `cargo add`：

```bash
cargo add openplatform-sdk --git https://github.com/cregis-cdk/openplatform-rust
```

monorepo 内本地开发可使用路径依赖：

```toml
[dependencies]
openplatform-sdk = { path = "openplatform-sdk/rust" }
```

Crate 名 `openplatform-sdk`，库名 `openplatform_sdk`；仓库地址 <https://github.com/cregis-cdk/openplatform-rust>。

---

## 快速开始

完整流程：构建客户端 → 获取授权地址 → 查询财务单元账户 → 发起出金（返回审批任务）→ 提交审批。

```rust
use openplatform_sdk::{
    CreatePayoutRequest, CregisClient, GetAuthorizationUrlRequest, PayTo, SdkConfig,
    SubmitTaskRequest,
};

fn main() -> Result<(), openplatform_sdk::Error> {
    // 1. 配置客户端（SIT）
    let config = SdkConfig::builder()
        .base_url("https://custody-sit.cregis.ae/openplatform")
        .app_id("550e8400-e29b-41d4-a716-446655440000")
        .app_secret("your-app-secret")
        .build()?;
    let client = CregisClient::new(config)?;

    // 2. 获取授权地址（Basic 签名），交给前端打开
    //    注意：permissions 请省略——网关以 JSON 写入 URL，授权页却按逗号拆分，
    //    传入非空数组会导致授权页初始化失败（省略时按默认 ['read'] 处理）。
    let auth = client.get_authorization_url(&GetAuthorizationUrlRequest {
        state: Some("random-state-string".into()),
        callback: Some("https://your-app.com/oauth/callback".into()),
        ..Default::default()
    })?;
    println!("open in browser: {}", auth.authorize_url);

    // 3. 用户在授权页确认后，前端把授权记录 ID（authorizationId）回传后端；
    //    后续所有业务接口统一使用它作为 authorization_id（Resource 签名）。
    let authorization_id = "authorizationId-from-frontend";
    let unit_id = 80;

    // 4. 查询财务单元账户
    let accounts = client.list_unit_account(authorization_id, unit_id)?;
    // 示例：取第一个账户作为出金账户；实际请按 account.r#type 选择
    // （如 PAYOUT / PRIMARY，具体取值以财务单元配置为准）。
    let from_account = accounts.first().expect("unit has at least one account");

    // 5. 发起出金：返回审批任务（WCCIPCmdAuditTask），task_id 用于提交审批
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
            from_address: "0x0000000000000000000000000000000000000000".into(), // 出金账户地址
            order_id: "ORD-20261225-001".into(),
            merchant_type: "NON_FINANCIAL_CORPORATE".into(),
            ..Default::default()
        },
    )?;
    println!("payout task: {} ({})", task.task_id, task.state);

    // 6. 提交审批：confirmed = true 同意，false 拒绝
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

> 授权链路：授权页调用 Custody 内部接口完成授权 → Custody 回调网关写入授权记录 → 授权页把 `authorizationId` 返回给前端。`/api/thirdparty/oauth/verify` 是 Custody 内部接口，SDK 不提供。

---

## 配置

`SdkConfig` 支持 builder 模式，`build()` 时完成与 Node SDK 一致的校验：

```rust
use std::time::Duration;
use openplatform_sdk::{CregisClient, SdkConfig};

fn main() -> Result<(), openplatform_sdk::Error> {
    let config = SdkConfig::builder()
        .base_url("https://custody-sit.cregis.ae/openplatform")
        .app_id("550e8400-e29b-41d4-a716-446655440000") // 必须是合法 UUID（v1–v5）
        .app_secret("your-app-secret")
        .timeout(Duration::from_secs(30))           // 或 .timeout_ms(30_000)
        .debug(true)                                 // 可选：向 stderr 输出调试日志
        .callback_timestamp_tolerance_ms(300_000)    // 可选：回调时间戳容忍窗口（毫秒）
        .build()?;

    let client = CregisClient::new(config)?;
    println!("base_url = {}", client.config().base_url);
    Ok(())
}
```

| 字段 | 类型 | 默认值 | 说明 |
|------|------|--------|------|
| `base_url` | `String` | 无（必填） | 网关基础地址，如 `https://custody-sit.cregis.ae/openplatform`；末尾 `/` 会自动去除 |
| `app_id` | `String` | 无（必填） | 应用 ID，必须是合法 UUID（v1–v5） |
| `app_secret` | `String` | 无（必填） | 应用密钥，用于请求签名 |
| `timeout` | `Duration` | `30s` | 单次请求超时（builder 另有 `timeout_ms(u64)`） |
| `debug` | `bool` | `false` | 输出请求 / 回调调试日志到 stderr |
| `callback_timestamp_tolerance_ms` | `u64` | `300000`（5 分钟） | 回调 `X-Timestamp` 允许的最大时间偏差；`0` 表示关闭重放窗口检查 |

- 校验失败返回 `Error::Config`，错误码为 `CONFIG_MISSING_BASE_URL` / `CONFIG_MISSING_APP_ID` / `CONFIG_INVALID_APP_ID` / `CONFIG_MISSING_APP_SECRET`。
- `SdkConfig::new(base_url, app_id, app_secret)` 可直接构造默认配置，但不会立即校验；`SdkConfig::validate()` 或 `CregisClient::new` 时才校验。
- `CregisClient::config()` 返回 `&SdkConfig`，`CregisClient::callback_service()` 返回内置 `&CallbackService`。
- `Debug` 输出会屏蔽 `app_secret`（`SdkConfig` 显示为 `***`，`CregisClient` 不输出密钥）。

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

`basic` 字段：

| 字段 | 说明 |
|------|------|
| `appId` | 应用 ID（UUID） |
| `timestamp` | Unix 时间戳，**秒** |
| `nonce` | 32 位 `A-Za-z0-9` 随机串（`OsRng` 密码学安全随机数） |
| `signature` | 32 位小写十六进制 MD5 |
| `authorizationId` | 仅 Resource 签名存在，值为授权记录 ID |

### 两类签名

```text
Basic    （OAuth / 无 authorizationId 的商户注册）:
  MD5(appSecret + appId + timestamp + nonce + MD5(sortedBusinessJSON))

Resource （其余全部业务接口）:
  MD5(appSecret + appId + authorizationId + timestamp + nonce + MD5(sortedBusinessJSON))
```

SDK 业务方法会自动生成 `timestamp`、`nonce` 与签名，无需手动处理。

### business 规范化

`sortedBusinessJSON` 为对 `business` 做递归 key 排序后的紧凑 JSON：

1. 对象的 key 按 JavaScript `Array.prototype.sort()` 规则（UTF-16 码元）升序排序，并递归处理嵌套对象；
2. 数组保持元素顺序（顺序有意义），但数组内的对象 / 嵌套数组同样做 key 排序；
3. 对象中值为 `null` 的 key 会被忽略；数组中的 `null` 元素、顶层 `null` 会变成 `{}`（对应 Node `sortKeys` 行为）；
4. 整数值的浮点数在 JS 安全整数范围内按 `JSON.stringify` 输出为整数（如 `100.0` → `100`）。

请求中的可选字段为 `Option<T>`，`None` 不会序列化；请勿传入显式 `null` 字段。

### 请求头与版本

每次请求都会附带与 Node SDK 一致的识别信息：

| 请求头 | 值 |
|--------|-----|
| `Content-Type` | `application/json` |
| `User-Agent` | `github.com/cregis-cdk/openplatform-rust/0.1.0 (rust)` |
| `X-SDK-Name` | `github.com/cregis-cdk/openplatform-rust` |
| `X-SDK-Version` | `0.1.0` |
| `X-SDK-Language` | `rust` |

对应导出常量：`SDK_NAME`、`SDK_VERSION`、`SDK_LANGUAGE` 与 `user_agent()`。

### 签名工具

SDK 导出的底层辅助函数与类型（可单独使用，便于测试或自定义请求）：

- 序列化与签名：`sort_keys`、`serialize_with_sorted_keys`、`calculate_basic_signature`、`calculate_resource_signature`
- 构建 `basic` 块：`build_basic_info`、`build_basic_info_with_authorization`
- 随机数与时间：`generate_nonce`、`generate_nonce_with_length`、`get_timestamp`
- 校验与摘要：`md5`、`is_valid_uuid`、`is_timestamp_valid`
- 类型：`SignatureType::{Basic, Resource}`、`BasicInfo`、`BasicInfoWithAuthorization`

---

## API Reference

### 约定

- 所有业务接口均为 `POST`，路径以 `/api/thirdparty/` 开头；SDK 拼接 `base_url` 时自动处理两端多余的 `/`。
- 方法都定义在 `CregisClient` 上；「签名」列 `Basic` / `Resource` 表示使用的签名类型，参数中的 `authorization_id: &str` 即授权页返回的 `authorizationId`。
- 以下示例中的 `client` 与 `authorization_id` 沿用[快速开始](#快速开始)中已创建的变量。
- 响应信封为 `{ "code": …, "message": …, "data": …, "traceId": … }`；`code` 为 `0` 或 `200` 视为成功，`data` 会被解包为对应返回类型。
- 请求中的可选字段均为 `Option<T>`，`None` 不参与序列化。
- `list_treasury_units` 的 `PageRequest` 按 truthiness 过滤：`page_size` / `page_num` 为 `0` 或 `sort_fields` 为空串时不发送；未提供有效值时 `business` 为 `{}`。
- `PaginationQuery` 字段映射：`page_index` → `pageIndex`（`Some(0)` 也会发送）、`page_size` → `pageSize`（`0` 不发送）、`sort_fields` → `sortFields`（空串不发送）、`query_list` → `queryList`（`Some` 即发送）。
- `submit_task` 为无返回数据接口：只要成功信封即返回 `Ok(())`，不读取 `data`。

### OAuth 授权

| 方法 | HTTP 路径 | 签名 | 返回 |
|------|-----------|------|------|
| `get_authorization_url(&GetAuthorizationUrlRequest)` | `/api/thirdparty/oauth/authorizeUrl` | Basic | `GetAuthorizationUrlResult` |

```rust
use openplatform_sdk::GetAuthorizationUrlRequest;

let auth = client.get_authorization_url(&GetAuthorizationUrlRequest {
    permissions: None, // 当前实现下请省略（见快速开始说明）
    state: Some("random-state".into()),
    callback: Some("https://your-app.com/oauth/callback".into()),
    token: Some("your-identity-token".into()),
})?;
println!("authorize_url = {}", auth.authorize_url);
```

- 请求字段：`permissions`（`Option<Vec<String>>`，当前实现下请省略）、`state`（防 CSRF 状态值，授权页不会回传）、`callback`（授权成功后的回调通知地址）、`token`（业务侧身份映射，回调时原样带回）。
- `GetAuthorizationUrlRequest` 不含已废弃的 `redirectUri`；回调地址请使用 `callback`。
- 返回 `GetAuthorizationUrlResult { authorize_url, expires_in }`，`expires_in` 单位为秒。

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
    app_id: "550e8400-e29b-41d4-a716-446655440000".into(),
    ..Default::default()
};

// 不带 authorizationId：Basic 签名
let result = client.register_merchant(&request)?;
println!("authorizedId = {:?}", result.authorized_id);

// 带 authorizationId：Resource 签名（在 basic.authorizationId 中携带）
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

> **`register_merchant` 的 `authorizationId` 可选**：
> - `register_merchant` 不带 `authorizationId`，使用 Basic 签名；
> - `register_merchant_with_authorization` 传入 `authorizationId`，使用 Resource 签名并在 `basic.authorizationId` 中携带。网关校验授权记录并据此注入 `belongToResourceKey`（`belongToResourceKey` 由网关解析，不能自行指定）。
> - 典型场景：把客户企业金库托管到该企业已开通的 **DEDICATED 企业 TEE** 环境时，只需传该企业对应的 `authorizationId`。`MerchantRegisterRequest` 不包含 `envMode` / `hostEcode` 字段，这些字段即使传入也会被网关剥离，不能自行指定。
> - `MerchantRegisterResult`：`ecode`、`vault_code`、`authorized_id`（首次注册时返回，即 `authorizationId`，可直接作为后续 `authorizationId`）、`resource_access_key`、`already_exists`、`merchant`。
> - `update_board` 走审批流，返回审批任务 `WCCIPCmdAuditTask`（不是更新后的 Board）；`UpdateBoardRequest` 字段全部可选。

### 财务单元 Treasury Unit

| 方法 | HTTP 路径 | 签名 | 返回 |
|------|-----------|------|------|
| `create_treasury_unit(&str, &CreateTreasuryUnitRequest)` | `/api/thirdparty/treasury/create` | Resource | `CreateTreasuryUnitResponse`（`= TreasuryUnit`） |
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

- `create_treasury_unit` 的 `unit_name`、`business_scope`、`topology`、`coin_ids`、`primary_manager`、`payout_manager` 为必填（`coin_ids` / manager 可传空数组）。
- `list_unit_account` 的 `unitId` 在路径中，签名 `business` 为空对象 `{}`。

### 地址

| 方法 | HTTP 路径 | 签名 | 返回 |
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

- `GetUnitAddressRequest` 的可选过滤字段：`unit_id`、`account_type`、`page_size`、`page_num`、`coin_id`、`network`。
- `create_unit_address` / `create_unit_address_by_account` 的参数均在路径中，签名 `business` 为 `{}`；这两处的路径段按 JavaScript `encodeURIComponent` 规则转义（如空格 → `%20`、`/` → `%2F`）。
- `ProjectUnitAccountAddress` 含 `available`、`hold_amount`、`hold_frozen`、`risk_level` / `risk_score` 等地址状态字段；`AccountAddressVO` 含 `balance`（字符串）。

### 币种 / 资金控制 / 白名单

| 方法 | HTTP 路径 | 签名 | 返回 |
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

### 出金与归集

| 方法 | HTTP 路径 | 签名 | 返回 |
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

- `create_payout` 的必填字段：`pay_to`、`from_account_id`、`unit_id`、`coin_id`、`network`、`from_address`、`order_id`、`merchant_type`；`PayTo` 的 `amount` 为 `i64`，可选 `kya_risk_score`（`Option<f64>`）与 `rule_names`。
- `create_payout` 返回审批任务，`task.task_id` 用于 `submit_task`。
- `pooling` 返回归集出金订单 `ProjectUnitTransferOutOrder`；归集来源账户受限（仅 platform 创建的 acquiring 账户可用，否则返回 `120042 ONLY_ACQUIRING_ACCOUNT_ALLOWED`）。

### 任务审批

| 方法 | HTTP 路径 | 签名 | 返回 |
|------|-----------|------|------|
| `submit_task(&str, &str, &SubmitTaskRequest)` | `/api/thirdparty/treasury/submit-task/{taskId}` | Resource | `()` |
| `list_tasks(&str, &TaskListQuery)` | `/api/thirdparty/treasury/tasks` | Resource | `PaginatedResponse<WCCIPCmdAuditTask>` |
| `get_task_detail(&str, &TaskDetailQuery)` | `/api/thirdparty/task/detail` | Resource | `Vec<WCCIPCmdAuditTask>` |

```rust
use std::collections::BTreeMap;
use openplatform_sdk::{SubmitTaskRequest, TaskDetailQuery, TaskListQuery};

// 提交审批：signatures 为可选的「签名人 → 签名列表」映射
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

// 任务列表（分页）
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

// 任务详情：返回普通数组，没有分页信封；business_id / task_type 均必填
let details = client.get_task_detail(
    authorization_id,
    &TaskDetailQuery {
        business_id: "ORD-20261225-001".into(),
        task_type: "orders".into(),
    },
)?;
```

- `SubmitTaskRequest`：`confirmed`（`true` 同意，`false` 拒绝）、`signatures`（`Option<BTreeMap<String, Vec<String>>>`）。
- `list_tasks` 支持 `page_num` / `page_size` / `business_id` / `task_type` / `task_id` / `state` 过滤。
- `get_task_detail` 返回纯数组（不带 `{records,total,…}` 分页信封）。

### 交易记录

| 方法 | HTTP 路径 | 签名 | 返回 |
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

- `PaginationQuery` 字段映射与 Node SDK 一致（见[约定](#约定)）。
- `ProjectUnitFundRecord` 为账户级流水，`ProjectUnitLedgerFundRecord` 为财务单元账本级流水；`ProjectUnitTransferOutOrder` / `ProjectUnitTransferInOrder` 为出金 / 入金订单。

---

## 回调验签

平台回调的元数据在请求头、业务数据在请求体：

| 请求头 | 说明 |
|--------|------|
| `X-App-Id` | 应用 ID，必须与 SDK 配置的 `app_id` 一致 |
| `X-Timestamp` | Unix 时间戳（**毫秒**），需在容忍窗口内（默认 ±5 分钟） |
| `X-Event` | 事件类型（可选），如 `transaction.completed` |
| `X-Signature` | HMAC-SHA256 十六进制签名（小写），通常带 `sha256=` 前缀 |

签名算法：

```text
有事件：signData = appId + "." + event + "." + timestamp + "." + md5(sortedJSON(data))
无事件：signData = appId + "." + timestamp + "." + md5(sortedJSON(data))
signature = lowerHex(HMAC-SHA256(appSecret, signData))
```

- `sortedJSON(data)` 递归排序对象 key（数组保序，数组内对象同样排序），**保留 `null` 值**（与请求签名的区别）；整数值浮点数同样按 `JSON.stringify` 规范化。
- `X-Event` 缺失或为空串时签名串不含事件段。
- `X-Signature` 以 `sha256=` 开头时会自动去掉该前缀后比较（常量时间比较）。

校验顺序与 Node SDK 一致：

1. `X-Signature` / `X-Timestamp` / `X-App-Id` 必须存在且非空；
2. `X-App-Id` 必须等于配置的 `app_id`；
3. `X-Timestamp`（毫秒）必须在 `callback_timestamp_tolerance_ms` 内（默认 5 分钟；配置为 `0` 可关闭重放检查）；
4. HMAC-SHA256 签名必须匹配（签名覆盖解析后的请求体）。

> 验签使用的是解析后的 body（`CallbackPayload`，即 `serde_json::Value`）。请直接使用原始请求体反序列化后的值，不要先做字段增删、类型转换或 `null` 清理，否则签名会不匹配。

### 校验并分发

```rust
use openplatform_sdk::{CallbackHeaders, CallbackRequest};
use serde_json::json;

// 任意 Web 框架（axum / actix-web / poem 等）中：从请求头取出并解析 body 后构造
let body = json!({ "orderId": "ORD-20261225-001", "taskId": "T-1" });
let headers = CallbackHeaders::from_pairs([
    ("X-App-Id", "550e8400-e29b-41d4-a716-446655440000"),
    ("X-Timestamp", "1766620800000"), // 使用请求中的实际毫秒时间戳
    ("X-Event", "transaction.completed"),
    ("X-Signature", "sha256=..."),
]);
let request = CallbackRequest::new(headers, body);
// 也可以用 CallbackRequest::from_parts(app_id, timestamp, event, signature, body) 直接构造

// 校验失败返回 Error::Signature（SIGNATURE_INVALID），handler 不会执行
client.on_callback(&request, |payload, event| {
    println!("event = {event:?}, payload = {payload}");
})?;
```

- `CallbackHeaders::from_pairs` 的 header 名称大小写不敏感（`X-App-Id` / `x-app-id` 均可），未知 header 忽略。
- `on_callback` 的 handler 类型为 `FnOnce(&CallbackPayload, Option<&str>)`；成功时调用一次并返回 `Ok(())`。

### 仅校验与手动分发

```rust
let verified = client.verify_callback(&request)?;
// verified.payload: CallbackPayload（serde_json::Value）
// verified.event:   Option<String>
match verified.event.as_deref() {
    Some("transaction.completed") => println!("completed: {}", verified.payload),
    other => println!("event = {other:?}"),
}
```

### CallbackService

也可以直接使用底层 `CallbackService` 自行计算或验证签名：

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

回调事件名常量见 `openplatform_sdk::callback_event`：

| 常量 | 值 |
|------|----|
| `AUTHORIZATION_CREATED` | `authorization.created` |
| `AUTHORIZATION_REVOKED` | `authorization.revoked` |
| `AUTHORIZATION_EXPIRED` | `authorization.expired` |
| `TRANSACTION_COMPLETED` | `transaction.completed` |
| `TRANSACTION_FAILED` | `transaction.failed` |

---

## 错误处理

所有方法返回 `Result<T, Error>`，统一错误类型为 `openplatform_sdk::Error`：

| 变体 | 含义 |
|------|------|
| `Error::Api(SdkError)` | 网关 / 托管返回非成功业务码（响应信封 `code` 非 `0` / `200`，或 HTTP 错误响应带 `{ code, message }` 信封） |
| `Error::Http(SdkError)` | 传输层失败：超时（`HTTP_TIMEOUT`，`http_status = 408`）、网络错误（`HTTP_NETWORK_ERROR`，`http_status = 0`）、无信封的 HTTP 错误状态（`API_ERROR` / `API_SERVER_ERROR`） |
| `Error::Config(SdkError)` | 配置校验失败 |
| `Error::Signature(SdkError)` | 回调验签失败（`SIGNATURE_INVALID`） |
| `Error::Decode(SdkError)` | 请求序列化 / 响应解析失败：2xx 响应非 JSON、缺少或非法 `code`、缺少 `data`（`submit_task` 等 void 接口除外）、`data` 反序列化失败 |

`SdkError` 字段（`Error` 的每个变体都携带同一个结构）：

| 字段 | 类型 | 说明 |
|------|------|------|
| `code` | `ErrorCode` | SDK 错误码（见[错误码映射](#错误码映射)） |
| `message` | `String` | 人类可读错误信息 |
| `http_status` | `Option<u16>` | HTTP 状态码（超时为 `408`，网络错误为 `0`） |
| `api_code` | `Option<i64>` | 网关 / 托管原始业务码 |
| `api_constant` | `Option<&'static str>` | 托管业务常量名，如 `BOARD_NOT_EXIST` |
| `api_meaning` / `api_meaning_zh` | `Option<&'static str>` | 托管错误英文 / 中文含义 |
| `category` | `Option<CustodyErrorCategory>` | 托管错误分类：`Validation` / `Auth` / `State` / `Capacity` / `Infra` |
| `trace_id` | `Option<String>` | 网关返回的 `traceId` |
| `is_retryable` | `bool` | 是否可重试 |

`Error` 上的便捷方法：`code()`、`message()`、`api_code()`、`trace_id()`、`http_status()`、`constant()`、`category()`、`is_retryable()`、`is_custody_error()`、`sdk_error()`、`into_sdk_error()`。`SdkError` 另有 `constant()`、`retryable()`、`is_custody_error()`。顶层函数：`is_custody_error(&Error)`、`is_retryable_error(&Error)`、`get_custody_error_info(code)`、`custody_error_info(code)`、`custody_errors_for_route(route)`。`Error` 与 `SdkError` 均实现 `std::error::Error` 与 `Display`（`Display` 输出 `message`）。

### 错误码映射

`ErrorCode` 为枚举（`as_str()` 返回大写常量名，`default_message()` 返回默认文案，`Display` 输出常量名）：

- 配置：`CONFIG_MISSING_BASE_URL`、`CONFIG_MISSING_APP_ID`、`CONFIG_MISSING_APP_SECRET`、`CONFIG_INVALID_APP_ID`
- 令牌：`TOKEN_NOT_FOUND`、`TOKEN_EXPIRED`、`TOKEN_REFRESH_FAILED`
- 签名：`SIGNATURE_INVALID`、`SIGNATURE_TIMESTAMP_INVALID`、`SIGNATURE_NONCE_MISSING`
- HTTP：`HTTP_REQUEST_FAILED`、`HTTP_TIMEOUT`、`HTTP_NETWORK_ERROR`
- API：`API_ERROR`、`API_UNAUTHORIZED`、`API_FORBIDDEN`、`API_NOT_FOUND`、`API_CONFLICT`、`API_RATE_LIMITED`、`API_SERVER_ERROR`
- 校验：`VALIDATION_ERROR`、`VALIDATION_MISSING_REQUIRED`、`VALIDATION_INVALID_FORMAT`
- 托管业务：`CUSTODY_VALIDATION_ERROR`、`CUSTODY_STATE_ERROR`、`CUSTODY_RESOURCE_NOT_EXISTS`、`CUSTODY_INSUFFICIENT_FUNDS`、`CUSTODY_BUSINESS_ERROR`

网关业务码映射：`40001` → `VALIDATION_MISSING_REQUIRED`、`40002` → `VALIDATION_INVALID_FORMAT`、`40101`–`40107` → `API_UNAUTHORIZED`、`40301` → `API_FORBIDDEN`、`40401` → `API_NOT_FOUND`、`40901` / `40902` → `API_CONFLICT`、`42901` → `API_RATE_LIMITED`、`500` / `50001` / `50301` → `API_SERVER_ERROR`；其余 `4xxxx` → `API_ERROR`。

托管业务码（`300004`、`120042`、`4xxxx`）保留原始 `api_code` 并填充 `api_constant` / `api_meaning` / `api_meaning_zh` / `category`：

- `400103`（`THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS`）→ `CUSTODY_RESOURCE_NOT_EXISTS`
- `300004` / `400440` → `CUSTODY_INSUFFICIENT_FUNDS`
- `VALIDATION` 类 → `CUSTODY_VALIDATION_ERROR`（如 `400216 NETWORK_NOT_SUPPORT`、`120042 ONLY_ACQUIRING_ACCOUNT_ALLOWED`）
- `STATE` 类 → `CUSTODY_STATE_ERROR`（如 `400030 BOARD_NOT_EXIST`、`400006 ACCOUNT_NOT_EXIST`）
- 其余分类 → `CUSTODY_BUSINESS_ERROR`

完整错误表见 `CUSTODY_ERRORS`、`custody_error_info(code)` 与 `custody_errors_for_route(route)`；数值常量见 `custody_error_code` 模块（如 `custody_error_code::BOARD_NOT_EXIST = 400030`）。

无信封的 HTTP 错误状态映射为固定文案：`400` Bad request、`401` Unauthorized、`403` Forbidden、`404` Not found、`429` Rate limit exceeded、`500` Internal server error、`502` Bad gateway、`503` Service unavailable、`504` Gateway timeout；其余状态中，`>= 500` 映射为 `API_SERVER_ERROR`、其余映射为 `API_ERROR`（`error.message` 为 `HTTP <status>`）。

### 重试建议

- `HTTP_TIMEOUT`、`HTTP_NETWORK_ERROR`、`API_RATE_LIMITED`、`API_SERVER_ERROR` 以及 HTTP `5xx` 状态可重试。
- 托管业务错误以错误码表的 `retryable` 为准（如 `400441 ADDRESS_BALANCE_CHECK_FAILED` 等 `INFRA` 类可重试，`BOARD_NOT_EXIST` 等状态类不可重试）。
- 可重试时请配合退避重试，并注意业务幂等（`orderId` / `businessId`）。

```rust
use openplatform_sdk::{CreatePayoutRequest, CregisClient, Error, ErrorCode};

fn submit_payout(client: &CregisClient, authorization_id: &str, request: &CreatePayoutRequest) {
    match client.create_payout(authorization_id, request) {
        Ok(task) => println!("payout task: {} ({})", task.task_id, task.state),
        Err(Error::Api(err)) if err.code == ErrorCode::CustodyStateError => {
            // 例如 400030 BOARD_NOT_EXIST、400006 ACCOUNT_NOT_EXIST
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

## 数据类型

- 请求 / 响应结构体全部 serde 派生，定义在 `openplatform_sdk::types` 并从 crate 根重导出；字段使用 snake_case，序列化为 camelCase JSON（与 `docs/custody-openplatform-api.yaml` / Node `types.ts` 对齐）。
- 请求中的可选字段为 `Option<T>`，`None` 不会序列化（等价于 JS 中 `undefined` 被 `JSON.stringify` 丢弃）；请求结构体可使用 `..Default::default()` 构造。
- 金额、ID、数量等整数字段使用 `i64`；风险分字段（如 `PayTo::kya_risk_score`、`ProjectUnitTransferOutOrder::kyt_risk_score` / `kya_risk_score`、`ProjectUnitTransferInOrder::kyt_risk_score` / `kya_risk_score`）使用 `Option<f64>`。
- 字符串枚举字段（如 `business_scope`、`topology`、`account_type`、`status`、`direction`、`merchant_type`、`order_state`）保留为 `String`，便于服务端新增枚举值时不导致反序列化失败；常用取值见各字段文档注释与接口说明。
- 响应结构体带有 `#[serde(default)]`，服务端省略字段时会回退为默认值（`Option` 为 `None`，字符串为空串，数组为空，数值为 `0`），响应中未知字段会被忽略。
- 分页响应统一为 `PaginatedResponse<T>`：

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

`PaginatedResponse<T>` 字段：`records: Vec<T>`、`total`、`current`、`size`、`pages: Option<i64>`、`orders: Option<Vec<OrderItem>>`（`OrderItem { column, asc }`）。

特殊字段名与类型（serde 重命名或与网关返回保持一致）：

| 结构体 / 字段 | JSON 字段 | 说明 |
|---------------|-----------|------|
| `CreateTreasuryUnitRequest::primary_whitelist` | `primaryWhiteList` | 注意不是 `primaryWhitelist` |
| `CreateCustomUnitRequest::custom_unit_dtos` | `customUnitDTOs` | 大写 `DTO` |
| `UnitAccount::r#type` | `type` | `String` |
| `ProjectUnitActivity::r#type` | `type` | `String` |
| `ProjectUnitTransferInOrder::r#type` | `type` | `i64` |
| `TreasuryUnit::accounts` 的元素（`TreasuryUnitAccount`） | `account_name` / `account_type` | 保持 snake_case（与网关返回一致） |

---

## 环境地址

| 环境 | Base URL |
|------|----------|
| 本地 | `http://127.0.0.1:1000` |
| SIT 沙箱 | `https://custody-sit.cregis.ae/openplatform` |
| Keyfort 沙箱 | `https://custody.cregis.ae/openplatform` |
| Keyfort 生产 | `https://keyfort.cregis.com/openplatform` |

SDK 会自动拼接 `/api/thirdparty/...` 路径，`base_url` 末尾的 `/` 会被自动去除。跨环境混用 `authorizationId` / `appSecret` 会得到 `40102`、`40301` 或 `400103`。

---

## 相关链接

- 官网：<https://cregis-cdk.github.io>
- GitHub 组织：<https://github.com/cregis-cdk>
- Rust SDK 仓库：<https://github.com/cregis-cdk/openplatform-rust>
- Node SDK：<https://github.com/cregis-cdk/openplatform-node>
- Java SDK：<https://github.com/cregis-cdk/openplatform-java>
- Go SDK：<https://github.com/cregis-cdk/openplatform-go>

---

## License

MIT License，详见 [LICENSE](./LICENSE)。
