//! Custody (`/api/third-party/**`) business error codes.
//!
//! Mirrors the Node.js SDK `custody-errors.ts` registry (generated from
//! `docs/third-party-api-error-codes.md`).

/// Category of a custody business error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CustodyErrorCategory {
    /// Invalid parameters or business rule.
    Validation,
    /// Authentication / resource key problem.
    Auth,
    /// Current state (missing / duplicate / pending).
    State,
    /// Capacity / balance problem.
    Capacity,
    /// Infrastructure / transient problem.
    Infra,
}

impl CustodyErrorCategory {
    /// Uppercase constant name, matching the Node.js SDK.
    pub fn as_str(&self) -> &'static str {
        match self {
            CustodyErrorCategory::Validation => "VALIDATION",
            CustodyErrorCategory::Auth => "AUTH",
            CustodyErrorCategory::State => "STATE",
            CustodyErrorCategory::Capacity => "CAPACITY",
            CustodyErrorCategory::Infra => "INFRA",
        }
    }
}

/// Metadata for a custody business error code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CustodyErrorInfo {
    /// Numeric business code.
    pub code: i64,
    /// Symbolic name as returned in `message` (e.g. `BOARD_NOT_EXIST`).
    pub constant: &'static str,
    /// What the code means / when it is raised (English).
    pub meaning: &'static str,
    /// Chinese wording from `docs/third-party-api-error-codes.md`.
    pub meaning_zh: &'static str,
    /// Category of the error.
    pub category: CustodyErrorCategory,
    /// Whether a plain retry can help. Most custody business errors are sticky
    /// (same request → same error); only infra/transient ones are flagged.
    pub retryable: bool,
}

/// Numeric custody business error code constants.
pub mod custody_error_code {
    pub const ONLY_ACQUIRING_ACCOUNT_ALLOWED: i64 = 120042;
    pub const ACCOUNT_BALANCE_NOT_ENOUGH: i64 = 300004;
    pub const TASK_NOT_FOUND: i64 = 400001;
    pub const INIT_BOARD_FAILED: i64 = 400005;
    pub const ACCOUNT_NOT_EXIST: i64 = 400006;
    pub const BOARD_EXIST: i64 = 400008;
    pub const OPERATION_NOT_SUPPORT: i64 = 400011;
    pub const CREATE_ADDRESS_FAILED: i64 = 400012;
    pub const UPDATE_ACCOUNT_FAILED: i64 = 400013;
    pub const MERCHANT_ACCOUNT_NOT_EXIST: i64 = 400026;
    pub const WHITELIST_UPDATE_IN_PROGRESS: i64 = 400027;
    pub const BOARD_NOT_EXIST: i64 = 400030;
    pub const CREATE_VAULT_FAILED: i64 = 400036;
    pub const ACCOUNT_UNIT_NOT_EXIST: i64 = 400042;
    pub const ACCOUNT_GROUP_NOT_ACTIVATED: i64 = 400048;
    pub const CONTRACT_FACTORY_DEPLOY_FAILED: i64 = 400056;
    pub const ACCOUNT_UNIT_NAME_EXIST: i64 = 400062;
    pub const PUBLIC_KEY_EXIST: i64 = 400067;
    pub const SIGNER_NOT_EXIST_OR_NOT_ENOUGH: i64 = 400070;
    pub const ACCOUNT_POOLING: i64 = 400083;
    pub const PASSWORD_FORMAT_ERROR: i64 = 400099;
    pub const INVALID_PAYOUT_AMOUNT: i64 = 400101;
    pub const ENERGY_PERIOD_NOT_START: i64 = 400102;
    pub const THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS: i64 = 400103;
    pub const MERCHANT_NOT_EXIST: i64 = 400109;
    pub const INIT_TREASURY_UNIT_FAILED: i64 = 400112;
    pub const BOARD_UPDATE_IN_PROGRESS: i64 = 400119;
    pub const FUNDFLOW_UPDATE_IN_PROGRESS: i64 = 400120;
    pub const MERCHANT_PROJECT_NOT_EXIST: i64 = 400127;
    pub const PAY_TO_ADDRESS_EXCEED_LIMIT: i64 = 400214;
    pub const COIN_ACCOUNT_ALREADY_EXISTS: i64 = 400215;
    pub const NETWORK_NOT_SUPPORT: i64 = 400216;
    pub const CREATE_MERCHANT_FAILED: i64 = 400438;
    pub const ADDRESS_BALANCE_NOT_ENOUGH: i64 = 400440;
    pub const ADDRESS_BALANCE_CHECK_FAILED: i64 = 400441;
}

use custody_error_code::*;

/// Registry of all custody business error codes.
pub const CUSTODY_ERRORS: &[CustodyErrorInfo] = &[
    CustodyErrorInfo {
        code: ONLY_ACQUIRING_ACCOUNT_ALLOWED,
        constant: "ONLY_ACQUIRING_ACCOUNT_ALLOWED",
        meaning: "Only platform-created acquiring accounts can be used as the pooling source",
        meaning_zh: "归集来源账户不是 platform 创建的 acquiring 账户",
        category: CustodyErrorCategory::Validation,
        retryable: false,
    },
    CustodyErrorInfo {
        code: ACCOUNT_BALANCE_NOT_ENOUGH,
        constant: "ACCOUNT_BALANCE_NOT_ENOUGH",
        meaning: "Payout account balance is insufficient (or the freeze-row update matched 0 rows; pooling found no usable address / estimated amount below the requested amount)",
        meaning_zh: "出金账户余额不足；账户冻结行更新影响行数为 0；归集时无可用地址或预估金额不足",
        category: CustodyErrorCategory::Capacity,
        retryable: false,
    },
    CustodyErrorInfo {
        code: TASK_NOT_FOUND,
        constant: "TASK_NOT_FOUND",
        meaning: "taskId is empty, the task does not exist, or the task does not belong to this resource key",
        meaning_zh: "`taskId` 为空、按 taskId / 主键都查不到、或任务 ecode 与当前 key 不一致",
        category: CustodyErrorCategory::State,
        retryable: false,
    },
    CustodyErrorInfo {
        code: INIT_BOARD_FAILED,
        constant: "INIT_BOARD_FAILED",
        meaning: "Board threshold is invalid (<= 0 or greater than the guardian count), or the TrustVault initBoard call failed",
        meaning_zh: "初始化 Board 时门限非法（≤0 或 > 守护人数），或 TrustVault `initBoard` 非 200",
        category: CustodyErrorCategory::State,
        retryable: false,
    },
    CustodyErrorInfo {
        code: ACCOUNT_NOT_EXIST,
        constant: "ACCOUNT_NOT_EXIST",
        meaning: "Account does not exist or does not belong to this company",
        meaning_zh: "账户不存在或不属于当前企业：加币种引用外部账户、创建地址、出金、归集、修改资金流、修改白名单",
        category: CustodyErrorCategory::State,
        retryable: false,
    },
    CustodyErrorInfo {
        code: BOARD_EXIST,
        constant: "BOARD_EXIST",
        meaning: "The company already has an AVAILABLE or PENDING board; duplicate initialization is not allowed",
        meaning_zh: "企业已有 `AVAILABLE` 或 `PENDING` 的 Board，不允许重复初始化",
        category: CustodyErrorCategory::State,
        retryable: false,
    },
    CustodyErrorInfo {
        code: OPERATION_NOT_SUPPORT,
        constant: "OPERATION_NOT_SUPPORT",
        meaning: "Unsupported operation (accountType not PAYIN/PAYOUT/PRIMARY, payout operation not payout/withdraw/allocate, or ecode mismatch when adding a user)",
        meaning_zh: "添加用户时 ecode 与 key 所属企业不一致；地址查询的 accountType 非 PAYIN/PAYOUT/PRIMARY；出金 operation 非 payout/withdraw/allocate",
        category: CustodyErrorCategory::Validation,
        retryable: false,
    },
    CustodyErrorInfo {
        code: CREATE_ADDRESS_FAILED,
        constant: "CREATE_ADDRESS_FAILED",
        meaning: "TrustVault getAddress failed while adding a network or creating an address",
        meaning_zh: "加币种新增网络、或按账户创建地址时，TrustVault `getAddress` 非 200",
        category: CustodyErrorCategory::Infra,
        retryable: true,
    },
    CustodyErrorInfo {
        code: UPDATE_ACCOUNT_FAILED,
        constant: "UPDATE_ACCOUNT_FAILED",
        meaning: "Unexpected error while creating a payout or submitting a task (catch-all)",
        meaning_zh: "出金、提交任务的兜底 catch：任何非 `SparkException` 的异常",
        category: CustodyErrorCategory::Infra,
        retryable: true,
    },
    CustodyErrorInfo {
        code: MERCHANT_ACCOUNT_NOT_EXIST,
        constant: "MERCHANT_ACCOUNT_NOT_EXIST",
        meaning: "Account does not belong to the current ecode / unit when updating the whitelist",
        meaning_zh: "CRM 错误码：白名单变更时账户不属于当前 ecode / unit",
        category: CustodyErrorCategory::State,
        retryable: false,
    },
    CustodyErrorInfo {
        code: WHITELIST_UPDATE_IN_PROGRESS,
        constant: "WHITELIST_UPDATE_IN_PROGRESS",
        meaning: "A whitelist change for this account is already PENDING",
        meaning_zh: "同账户已有 `PENDING` 的白名单变更",
        category: CustodyErrorCategory::State,
        retryable: false,
    },
    CustodyErrorInfo {
        code: BOARD_NOT_EXIST,
        constant: "BOARD_NOT_EXIST",
        meaning: "The company has no AVAILABLE board (required for board update, fund control and whitelist changes)",
        meaning_zh: "修改 Board、资金流、白名单时企业没有 `AVAILABLE` 的 Board",
        category: CustodyErrorCategory::State,
        retryable: false,
    },
    CustodyErrorInfo {
        code: CREATE_VAULT_FAILED,
        constant: "CREATE_VAULT_FAILED",
        meaning: "Project creation returned null or vault initialization failed during merchant registration",
        meaning_zh: "三方注册企业时建项目返回 null，或 `ProjectInitHandler` 创建金库失败",
        category: CustodyErrorCategory::Infra,
        retryable: true,
    },
    CustodyErrorInfo {
        code: ACCOUNT_UNIT_NOT_EXIST,
        constant: "ACCOUNT_UNIT_NOT_EXIST",
        meaning: "Treasury unit does not exist, does not belong to this company, or was not created by this developer",
        meaning_zh: "unit 不存在、不属于当前企业，或不是当前开发者创建的",
        category: CustodyErrorCategory::State,
        retryable: false,
    },
    CustodyErrorInfo {
        code: ACCOUNT_GROUP_NOT_ACTIVATED,
        constant: "ACCOUNT_GROUP_NOT_ACTIVATED",
        meaning: "Payout account is not activated (status = 0)",
        meaning_zh: "出金账户 `status = 0`（未激活）",
        category: CustodyErrorCategory::State,
        retryable: false,
    },
    CustodyErrorInfo {
        code: CONTRACT_FACTORY_DEPLOY_FAILED,
        constant: "CONTRACT_FACTORY_DEPLOY_FAILED",
        meaning: "Contract factory deployment failed for the new network",
        meaning_zh: "创建 unit、加币种时新网络的合约工厂部署失败",
        category: CustodyErrorCategory::Infra,
        retryable: true,
    },
    CustodyErrorInfo {
        code: ACCOUNT_UNIT_NAME_EXIST,
        constant: "ACCOUNT_UNIT_NAME_EXIST",
        meaning: "A custom treasury unit with this name already exists in the company",
        meaning_zh: "自定义 unit 名称在企业内已存在",
        category: CustodyErrorCategory::State,
        retryable: false,
    },
    CustodyErrorInfo {
        code: PUBLIC_KEY_EXIST,
        constant: "PUBLIC_KEY_EXIST",
        meaning: "Public key is already used by another user, or the same email tried to change its public key",
        meaning_zh: "公钥已被其他用户占用；或同一邮箱试图更换公钥",
        category: CustodyErrorCategory::State,
        retryable: false,
    },
    CustodyErrorInfo {
        code: SIGNER_NOT_EXIST_OR_NOT_ENOUGH,
        constant: "SIGNER_NOT_EXIST_OR_NOT_ENOUGH",
        meaning: "No signers available (guardians list empty, or the users have no public key bound)",
        meaning_zh: "初始化 Board 时 guardians 为空；加币种下发资金流任务时 TrustVault 未返回签名人",
        category: CustodyErrorCategory::State,
        retryable: false,
    },
    CustodyErrorInfo {
        code: ACCOUNT_POOLING,
        constant: "ACCOUNT_POOLING",
        meaning: "This account is already being pooled (Redis pooling lock is held)",
        meaning_zh: "该账户正在归集中（Redis 归集锁被占用）",
        category: CustodyErrorCategory::State,
        retryable: false,
    },
    CustodyErrorInfo {
        code: PASSWORD_FORMAT_ERROR,
        constant: "PASSWORD_FORMAT_ERROR",
        meaning: "Password is empty, shorter than 8 characters, or lacks 3 of upper / lower / digit / special",
        meaning_zh: "密码为空、长度不足 8 位，或大小写/数字/特殊字符不足 3 类",
        category: CustodyErrorCategory::Validation,
        retryable: false,
    },
    CustodyErrorInfo {
        code: INVALID_PAYOUT_AMOUNT,
        constant: "INVALID_PAYOUT_AMOUNT",
        meaning: "Aggregated payout amount is <= 0",
        meaning_zh: "出金 payTo 按地址聚合后总金额 ≤ 0",
        category: CustodyErrorCategory::Validation,
        retryable: false,
    },
    CustodyErrorInfo {
        code: ENERGY_PERIOD_NOT_START,
        constant: "ENERGY_PERIOD_NOT_START",
        meaning: "TRON energy rental failed during pooling",
        meaning_zh: "归集时 TRON 能量租赁失败",
        category: CustodyErrorCategory::Infra,
        retryable: true,
    },
    CustodyErrorInfo {
        code: THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS,
        constant: "THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS",
        meaning: "resourceAccessKey is empty, does not exist, or is not ACTIVE",
        meaning_zh: "`resourceAccessKey` 为空、不存在或状态非 `ACTIVE`（除注册企业外所有接口）",
        category: CustodyErrorCategory::Auth,
        retryable: false,
    },
    CustodyErrorInfo {
        code: MERCHANT_NOT_EXIST,
        constant: "MERCHANT_NOT_EXIST",
        meaning: "Merchant ecode is empty or the merchant does not exist",
        meaning_zh: "企业 ecode 为空或企业不存在（注册企业的入驻编排链路）",
        category: CustodyErrorCategory::State,
        retryable: false,
    },
    CustodyErrorInfo {
        code: INIT_TREASURY_UNIT_FAILED,
        constant: "INIT_TREASURY_UNIT_FAILED",
        meaning: "TrustVault treasury unit initialization failed or returned a different account count",
        meaning_zh: "TrustVault 初始化 unit 非 200，或返回账户数与请求不一致",
        category: CustodyErrorCategory::Infra,
        retryable: true,
    },
    CustodyErrorInfo {
        code: BOARD_UPDATE_IN_PROGRESS,
        constant: "BOARD_UPDATE_IN_PROGRESS",
        meaning: "A board change is already PENDING",
        meaning_zh: "已有 `PENDING` 的 Board 变更",
        category: CustodyErrorCategory::State,
        retryable: false,
    },
    CustodyErrorInfo {
        code: FUNDFLOW_UPDATE_IN_PROGRESS,
        constant: "FUNDFLOW_UPDATE_IN_PROGRESS",
        meaning: "A fund-flow change for this vault account is already PENDING",
        meaning_zh: "同金库账户已有 `PENDING` 的资金流变更",
        category: CustodyErrorCategory::State,
        retryable: false,
    },
    CustodyErrorInfo {
        code: MERCHANT_PROJECT_NOT_EXIST,
        constant: "MERCHANT_PROJECT_NOT_EXIST",
        meaning: "No project found for the merchant / treasury unit",
        meaning_zh: "按 key 的企业找不到项目；出金时按 unit 找不到项目",
        category: CustodyErrorCategory::State,
        retryable: false,
    },
    CustodyErrorInfo {
        code: PAY_TO_ADDRESS_EXCEED_LIMIT,
        constant: "PAY_TO_ADDRESS_EXCEED_LIMIT",
        meaning: "Too many payTo addresses (network limit, default 150); one-to-many payouts are not allowed when Travel Rule is enabled",
        meaning_zh: "出金付款地址数超过网络上限（默认 150）；Travel Rule 开启时一对多付款",
        category: CustodyErrorCategory::Validation,
        retryable: false,
    },
    CustodyErrorInfo {
        code: COIN_ACCOUNT_ALREADY_EXISTS,
        constant: "COIN_ACCOUNT_ALREADY_EXISTS",
        meaning: "This coin + network already exists on the unit",
        meaning_zh: "加币种时该币种 + 网络已存在",
        category: CustodyErrorCategory::State,
        retryable: false,
    },
    CustodyErrorInfo {
        code: NETWORK_NOT_SUPPORT,
        constant: "NETWORK_NOT_SUPPORT",
        meaning: "The new network is not supported by the project",
        meaning_zh: "加币种的新网络不在项目支持网络内",
        category: CustodyErrorCategory::Validation,
        retryable: false,
    },
    CustodyErrorInfo {
        code: CREATE_MERCHANT_FAILED,
        constant: "CREATE_MERCHANT_FAILED",
        meaning: "Merchant persistence returned null during merchant registration",
        meaning_zh: "三方注册企业时企业落库返回 null",
        category: CustodyErrorCategory::Infra,
        retryable: true,
    },
    CustodyErrorInfo {
        code: ADDRESS_BALANCE_NOT_ENOUGH,
        constant: "ADDRESS_BALANCE_NOT_ENOUGH",
        meaning: "Source address is empty, or its available amount (excluding held funds and in-flight payouts) cannot cover this payout",
        meaning_zh: "出金来源地址为空；或地址可用额（扣除隔离资金与其他在途出金）不足以覆盖本单",
        category: CustodyErrorCategory::Capacity,
        retryable: false,
    },
    CustodyErrorInfo {
        code: ADDRESS_BALANCE_CHECK_FAILED,
        constant: "ADDRESS_BALANCE_CHECK_FAILED",
        meaning: "Could not acquire the payout address lock (held by another request, or Redis is unavailable)",
        meaning_zh: "出金地址锁获取失败、被其他请求持有，或 Redis 不可用（fail-closed）",
        category: CustodyErrorCategory::Infra,
        retryable: true,
    },
];

/// Look up registry metadata for a custody business error code.
pub fn custody_error_info(code: i64) -> Option<&'static CustodyErrorInfo> {
    CUSTODY_ERRORS.iter().find(|info| info.code == code)
}

/// Custody paths → the error codes that path can return, keyed by gateway
/// `routeId` (mirrors `CustodyErrorsByRoute` in the Node.js SDK).
pub fn custody_errors_for_route(route: &str) -> Option<&'static [i64]> {
    use custody_error_code::*;
    let codes: &'static [i64] = match route {
        "treasury-list" => &[THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS],
        "treasury-list-unit-account" => &[THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS],
        "treasury-address-by-account" => {
            &[ACCOUNT_UNIT_NOT_EXIST, THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS]
        }
        "treasury-address" => &[OPERATION_NOT_SUPPORT, THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS],
        "treasury-activities" => &[THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS],
        "treasury-transfer-out" => &[THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS],
        "treasury-transfer-in" => &[THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS],
        "treasury-fund-records" => &[THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS],
        "treasury-unit-fund-records" => &[THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS],
        "treasury-create-unit-address-by-account" => {
            &[CREATE_ADDRESS_FAILED, THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS]
        }
        "treasury-create-unit-address" => &[
            ACCOUNT_NOT_EXIST,
            CREATE_ADDRESS_FAILED,
            THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS,
        ],
        "treasury-create" => &[
            CONTRACT_FACTORY_DEPLOY_FAILED,
            THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS,
            INIT_TREASURY_UNIT_FAILED,
            MERCHANT_PROJECT_NOT_EXIST,
        ],
        "treasury-create-custom" => &[
            CONTRACT_FACTORY_DEPLOY_FAILED,
            ACCOUNT_UNIT_NAME_EXIST,
            THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS,
            INIT_TREASURY_UNIT_FAILED,
            MERCHANT_PROJECT_NOT_EXIST,
        ],
        "merchant-register" => &[
            CREATE_VAULT_FAILED,
            PUBLIC_KEY_EXIST,
            PASSWORD_FORMAT_ERROR,
            THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS,
            MERCHANT_NOT_EXIST,
            CREATE_MERCHANT_FAILED,
        ],
        "user-add" => &[
            OPERATION_NOT_SUPPORT,
            PUBLIC_KEY_EXIST,
            PASSWORD_FORMAT_ERROR,
            THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS,
        ],
        "board-init" => &[
            INIT_BOARD_FAILED,
            BOARD_EXIST,
            SIGNER_NOT_EXIST_OR_NOT_ENOUGH,
            THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS,
            MERCHANT_PROJECT_NOT_EXIST,
        ],
        "board-update" => &[
            BOARD_NOT_EXIST,
            THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS,
            BOARD_UPDATE_IN_PROGRESS,
            MERCHANT_PROJECT_NOT_EXIST,
        ],
        "treasury-add-coins" => &[
            ACCOUNT_NOT_EXIST,
            CREATE_ADDRESS_FAILED,
            ACCOUNT_UNIT_NOT_EXIST,
            CONTRACT_FACTORY_DEPLOY_FAILED,
            SIGNER_NOT_EXIST_OR_NOT_ENOUGH,
            THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS,
            MERCHANT_PROJECT_NOT_EXIST,
            COIN_ACCOUNT_ALREADY_EXISTS,
            NETWORK_NOT_SUPPORT,
        ],
        "treasury-payout" => &[
            ACCOUNT_BALANCE_NOT_ENOUGH,
            ACCOUNT_NOT_EXIST,
            OPERATION_NOT_SUPPORT,
            UPDATE_ACCOUNT_FAILED,
            ACCOUNT_UNIT_NOT_EXIST,
            ACCOUNT_GROUP_NOT_ACTIVATED,
            INVALID_PAYOUT_AMOUNT,
            THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS,
            MERCHANT_PROJECT_NOT_EXIST,
            PAY_TO_ADDRESS_EXCEED_LIMIT,
            ADDRESS_BALANCE_NOT_ENOUGH,
            ADDRESS_BALANCE_CHECK_FAILED,
        ],
        "treasury-pooling" => &[
            ACCOUNT_BALANCE_NOT_ENOUGH,
            ACCOUNT_NOT_EXIST,
            ACCOUNT_UNIT_NOT_EXIST,
            ACCOUNT_POOLING,
            ENERGY_PERIOD_NOT_START,
            THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS,
        ],
        "treasury-submit-task" => &[
            TASK_NOT_FOUND,
            UPDATE_ACCOUNT_FAILED,
            THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS,
        ],
        "treasury-fund-control-update" => &[
            ACCOUNT_NOT_EXIST,
            BOARD_NOT_EXIST,
            FUNDFLOW_UPDATE_IN_PROGRESS,
            THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS,
        ],
        "treasury-whiltlist-update" => &[
            MERCHANT_ACCOUNT_NOT_EXIST,
            WHITELIST_UPDATE_IN_PROGRESS,
            BOARD_NOT_EXIST,
            THIRD_PARTY_RESOURCE_KEY_NOT_EXISTS,
        ],
        _ => return None,
    };
    Some(codes)
}
