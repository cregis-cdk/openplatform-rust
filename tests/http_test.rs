mod common;

use std::collections::BTreeMap;
use std::time::Duration;

use serde_json::{json, Value};

use common::{
    error_envelope, ok_envelope, test_config, MockResponse, MockServer, RecordedRequest,
    TEST_APP_ID, TEST_APP_SECRET, TEST_AUTHORIZATION_ID,
};
use openplatform_sdk::{
    calculate_basic_signature, calculate_resource_signature, AccountAddressVO, AddUserRequest,
    CreatePayoutRequest, CreateTreasuryUnitRequest, CreateUnitAddressRequest, CregisCdkClient, Error,
    ErrorCode, GetAuthorizationUrlRequest, GetUnitAddressRequest, MerchantRegisterRequest,
    PaginationQuery, PayTo, QueryCondition, SdkConfig, SubmitTaskRequest, TaskDetailQuery,
    TaskListQuery, UnitAccount, WhiteListCreateRequest,
};

fn assert_sdk_headers(request: &RecordedRequest) {
    assert_eq!(request.method, "POST");
    assert_eq!(
        request.headers.get("content-type").map(String::as_str),
        Some("application/json")
    );
    assert_eq!(
        request.headers.get("user-agent").map(String::as_str),
        Some("github.com/cregis-cdk/openplatform-rust/0.1.0 (rust)")
    );
    assert_eq!(
        request.headers.get("x-sdk-name").map(String::as_str),
        Some("github.com/cregis-cdk/openplatform-rust")
    );
    assert_eq!(
        request.headers.get("x-sdk-version").map(String::as_str),
        Some("0.1.0")
    );
    assert_eq!(
        request.headers.get("x-sdk-language").map(String::as_str),
        Some("rust")
    );
}

fn assert_basic_signature(request: &RecordedRequest) {
    let basic = &request.body["basic"];
    assert!(basic.get("authorizationId").is_none());
    let app_id = basic["appId"].as_str().unwrap();
    let timestamp = basic["timestamp"].as_i64().unwrap();
    let nonce = basic["nonce"].as_str().unwrap();
    let signature = basic["signature"].as_str().unwrap();
    let expected = calculate_basic_signature(
        app_id,
        TEST_APP_SECRET,
        timestamp,
        nonce,
        &request.body["business"],
    );
    assert_eq!(signature, expected);
}

fn assert_resource_signature(request: &RecordedRequest, authorization_id: &str) {
    let basic = &request.body["basic"];
    assert_eq!(basic["appId"], TEST_APP_ID);
    assert_eq!(basic["authorizationId"], authorization_id);
    let app_id = basic["appId"].as_str().unwrap();
    let timestamp = basic["timestamp"].as_i64().unwrap();
    let nonce = basic["nonce"].as_str().unwrap();
    let signature = basic["signature"].as_str().unwrap();
    assert_eq!(nonce.len(), 32);
    let expected = calculate_resource_signature(
        app_id,
        TEST_APP_SECRET,
        authorization_id,
        timestamp,
        nonce,
        &request.body["business"],
    );
    assert_eq!(signature, expected);
}

fn client_for(server: &MockServer) -> CregisCdkClient {
    CregisCdkClient::new(test_config(&server.base_url())).unwrap()
}

#[test]
fn create_treasury_unit_signs_and_posts_expected_body() {
    let server = MockServer::start(vec![ok_envelope(json!({
        "id": 80,
        "ecode": "E1",
        "name": "Unit",
        "status": "ACTIVATED",
        "accounts": [{ "account_name": "PRIMARY", "account_type": "PRIMARY" }]
    }))]);
    let client = client_for(&server);

    let request = CreateTreasuryUnitRequest {
        unit_name: "U".into(),
        business_scope: "DEDICATED_ACCOUNT".into(),
        topology: "ORBIT".into(),
        coin_ids: vec![openplatform_sdk::CoinInfo {
            coin_id: "CLCC".into(),
            network: "ethereum-sepolia".into(),
        }],
        primary_whitelist: Some(vec![WhiteListCreateRequest {
            network: "ethereum-sepolia".into(),
            address: "0xabc".into(),
            alias: None,
        }]),
        third_party_ecode: Some("E-1".into()),
        ..Default::default()
    };

    let unit = client
        .create_treasury_unit(TEST_AUTHORIZATION_ID, &request)
        .unwrap();
    assert_eq!(unit.id, 80);
    assert_eq!(unit.name, "Unit");
    assert_eq!(unit.status, "ACTIVATED");
    assert_eq!(unit.accounts.len(), 1);
    assert_eq!(unit.accounts[0].account_name, "PRIMARY");

    let recorded = server.request(0);
    assert_sdk_headers(&recorded);
    assert_eq!(recorded.path, "/api/thirdparty/treasury/create");
    assert_resource_signature(&recorded, TEST_AUTHORIZATION_ID);

    let business = &recorded.body["business"];
    assert_eq!(business["unitName"], "U");
    assert_eq!(business["businessScope"], "DEDICATED_ACCOUNT");
    assert_eq!(business["topology"], "ORBIT");
    assert_eq!(
        business["coinIds"],
        json!([{ "coinId": "CLCC", "network": "ethereum-sepolia" }])
    );
    assert_eq!(
        business["primaryWhiteList"],
        json!([{ "network": "ethereum-sepolia", "address": "0xabc" }])
    );
    assert!(business.get("primaryWhitelist").is_none());
    assert_eq!(business["thirdPartyEcode"], "E-1");
    // Omitted optional fields are not serialized.
    assert!(business.get("businessPurpose").is_none());
    assert!(business.get("remark").is_none());
    assert!(business.get("autoSignUrl").is_none());
}

#[test]
fn get_authorization_url_uses_basic_signature_and_drops_omitted_fields() {
    let server = MockServer::start(vec![ok_envelope(json!({
        "authorizeUrl": "https://auth.example/authorize?x=1",
        "expiresIn": 600
    }))]);
    let client = client_for(&server);

    let result = client
        .get_authorization_url(&GetAuthorizationUrlRequest {
            state: Some("s".into()),
            callback: Some("https://your-app.example/cb".into()),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(result.authorize_url, "https://auth.example/authorize?x=1");
    assert_eq!(result.expires_in, 600);

    let recorded = server.request(0);
    assert_sdk_headers(&recorded);
    assert_eq!(recorded.path, "/api/thirdparty/oauth/authorizeUrl");
    assert_basic_signature(&recorded);
    assert_eq!(
        recorded.body["business"],
        json!({ "state": "s", "callback": "https://your-app.example/cb" })
    );
}

#[test]
fn list_activities_maps_pagination_options_and_verifies_signature() {
    let server = MockServer::start(vec![ok_envelope(json!({
        "records": [],
        "total": 0,
        "current": 1,
        "size": 10
    }))]);
    let client = client_for(&server);

    let options = PaginationQuery {
        page_index: Some(0),
        page_size: Some(10),
        sort_fields: Some("createTime_d".into()),
        query_list: Some(vec![QueryCondition {
            key: "direction".into(),
            value: json!("IN"),
            oper: Some("=".into()),
            join: Some("and".into()),
        }]),
    };
    let response = client
        .list_activities(TEST_AUTHORIZATION_ID, &options)
        .unwrap();
    assert!(response.records.is_empty());
    assert_eq!(response.total, 0);
    assert_eq!(response.current, 1);
    assert_eq!(response.size, 10);

    let recorded = server.request(0);
    assert_sdk_headers(&recorded);
    assert_eq!(recorded.path, "/api/thirdparty/treasury/activities");
    assert_resource_signature(&recorded, TEST_AUTHORIZATION_ID);
    assert_eq!(
        recorded.body["business"],
        json!({
            "pageIndex": 0,
            "pageSize": 10,
            "sortFields": "createTime_d",
            "queryList": [
                { "key": "direction", "value": "IN", "oper": "=", "join": "and" }
            ]
        })
    );
}

#[test]
fn list_tasks_forwards_every_filter() {
    let server = MockServer::start(vec![ok_envelope(json!({
        "records": [{ "id": 1, "taskId": "T-1", "state": "AUDITING" }],
        "total": 1,
        "current": 1,
        "size": 10,
        "pages": 1
    }))]);
    let client = client_for(&server);

    let options = TaskListQuery {
        page_num: Some(1),
        page_size: Some(10),
        business_id: Some("B-1".into()),
        task_type: Some("orders".into()),
        task_id: Some("T-1".into()),
        state: Some("AUDITING".into()),
    };
    let response = client.list_tasks(TEST_AUTHORIZATION_ID, &options).unwrap();
    assert_eq!(response.records.len(), 1);
    assert_eq!(response.records[0].id, 1);
    assert_eq!(response.records[0].task_id, "T-1");
    assert_eq!(response.pages, Some(1));

    let recorded = server.request(0);
    assert_eq!(recorded.path, "/api/thirdparty/treasury/tasks");
    assert_resource_signature(&recorded, TEST_AUTHORIZATION_ID);
    assert_eq!(
        recorded.body["business"],
        json!({
            "pageNum": 1,
            "pageSize": 10,
            "businessId": "B-1",
            "taskType": "orders",
            "taskId": "T-1",
            "state": "AUDITING"
        })
    );
}

#[test]
fn get_task_detail_returns_plain_array() {
    let server = MockServer::start(vec![ok_envelope(json!([
        { "id": 2, "taskId": "T-2", "taskOperation": "PAYOUT" }
    ]))]);
    let client = client_for(&server);

    let tasks = client
        .get_task_detail(
            TEST_AUTHORIZATION_ID,
            &TaskDetailQuery {
                business_id: "B-1".into(),
                task_type: "issues".into(),
            },
        )
        .unwrap();
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].task_id, "T-2");
    assert_eq!(tasks[0].task_operation, "PAYOUT");

    let recorded = server.request(0);
    assert_eq!(recorded.path, "/api/thirdparty/task/detail");
    assert_resource_signature(&recorded, TEST_AUTHORIZATION_ID);
    assert_eq!(
        recorded.body["business"],
        json!({ "businessId": "B-1", "taskType": "issues" })
    );
}

#[test]
fn submit_task_accepts_void_success_envelope() {
    let server = MockServer::start(vec![MockResponse::json(
        200,
        r#"{"code":0,"message":"ok"}"#,
    )]);
    let client = client_for(&server);

    let mut signatures = BTreeMap::new();
    signatures.insert("guardian1".to_string(), vec!["sig-1".to_string()]);
    client
        .submit_task(
            TEST_AUTHORIZATION_ID,
            "task-1",
            &SubmitTaskRequest {
                signatures: Some(signatures),
                confirmed: true,
            },
        )
        .unwrap();

    let recorded = server.request(0);
    assert_eq!(recorded.path, "/api/thirdparty/treasury/submit-task/task-1");
    assert_resource_signature(&recorded, TEST_AUTHORIZATION_ID);
    assert_eq!(
        recorded.body["business"],
        json!({ "signatures": { "guardian1": ["sig-1"] }, "confirmed": true })
    );
}

#[test]
fn register_merchant_supports_basic_and_resource_signing() {
    let merchant_result = json!({
        "ecode": "E",
        "vaultCode": "V",
        "authorizedId": "AUTH-REC",
        "resourceAccessKey": null,
        "alreadyExists": false,
        "merchant": { "id": 1, "merchantName": "Acme" }
    });
    let server = MockServer::start(vec![
        ok_envelope(merchant_result.clone()),
        ok_envelope(merchant_result),
    ]);
    let client = client_for(&server);

    let request = MerchantRegisterRequest {
        legal_name: "Acme".into(),
        app_id: TEST_APP_ID.into(),
        ..Default::default()
    };

    let result = client.register_merchant(&request).unwrap();
    assert_eq!(result.ecode, "E");
    assert_eq!(result.vault_code, "V");
    assert_eq!(result.authorized_id.as_deref(), Some("AUTH-REC"));
    assert_eq!(result.resource_access_key, None);
    assert!(!result.already_exists);
    assert_eq!(result.merchant.id, 1);
    assert_eq!(result.merchant.merchant_name, "Acme");

    let result = client
        .register_merchant_with_authorization(&request, TEST_AUTHORIZATION_ID)
        .unwrap();
    assert_eq!(result.ecode, "E");

    let basic_call = server.request(0);
    assert_eq!(basic_call.path, "/api/thirdparty/merchant/register");
    assert_basic_signature(&basic_call);
    assert_eq!(
        basic_call.body["business"],
        json!({ "legalName": "Acme", "appId": TEST_APP_ID })
    );

    let resource_call = server.request(1);
    assert_eq!(resource_call.path, "/api/thirdparty/merchant/register");
    assert_resource_signature(&resource_call, TEST_AUTHORIZATION_ID);
}

#[test]
fn create_unit_address_encodes_path_segments() {
    let server = MockServer::start(vec![
        ok_envelope(json!([{ "id": 1, "address": "0xabc", "balance": "0" }])),
        ok_envelope(json!([{ "id": 2, "address": "0xdef", "balance": "0" }])),
    ]);
    let client = client_for(&server);

    let addresses: Vec<AccountAddressVO> = client
        .create_unit_address(
            TEST_AUTHORIZATION_ID,
            &CreateUnitAddressRequest {
                unit_id: 1,
                account_type: "PAYOUT".into(),
                network: "eth sepolia".into(),
                coin_id: "USDT".into(),
                number: 3,
            },
        )
        .unwrap();
    assert_eq!(addresses.len(), 1);
    assert_eq!(addresses[0].address, "0xabc");

    let first = server.request(0);
    assert_eq!(
        first.path,
        "/api/thirdparty/treasury/create-unit-address/1/PAYOUT/eth%20sepolia/USDT/3"
    );
    assert_resource_signature(&first, TEST_AUTHORIZATION_ID);
    assert_eq!(first.body["business"], json!({}));

    let addresses = client
        .create_unit_address_by_account(TEST_AUTHORIZATION_ID, 5, 2)
        .unwrap();
    assert_eq!(addresses[0].id, 2);

    let second = server.request(1);
    assert_eq!(
        second.path,
        "/api/thirdparty/treasury/create-unit-address-by-account/5/2"
    );
    assert_resource_signature(&second, TEST_AUTHORIZATION_ID);
    assert_eq!(second.body["business"], json!({}));
}

#[test]
fn list_unit_account_handles_type_field_and_empty_business() {
    let server = MockServer::start(vec![ok_envelope(json!([{
        "id": 1,
        "accountName": "PAYIN-1",
        "type": "PAYIN",
        "isSmart": true,
        "balance": 100,
        "freezeBalance": 0,
        "holdBalance": 0
    }]))]);
    let client = client_for(&server);

    let accounts: Vec<UnitAccount> = client.list_unit_account(TEST_AUTHORIZATION_ID, 7).unwrap();
    assert_eq!(accounts.len(), 1);
    assert_eq!(accounts[0].r#type, "PAYIN");
    assert_eq!(accounts[0].account_name, "PAYIN-1");
    assert!(accounts[0].is_smart);
    assert_eq!(accounts[0].balance, 100);

    let recorded = server.request(0);
    assert_eq!(
        recorded.path,
        "/api/thirdparty/treasury/list-unit-account/7"
    );
    assert_resource_signature(&recorded, TEST_AUTHORIZATION_ID);
    assert_eq!(recorded.body["business"], json!({}));
}

#[test]
fn get_treasury_unit_address_serializes_only_provided_filters() {
    let server = MockServer::start(vec![ok_envelope(json!({
        "records": [{
            "id": 9,
            "address": "0xabc",
            "available": 1,
            "holdAmount": 5,
            "holdFrozen": 0,
            "vaultAccountId": "VA-1"
        }],
        "total": 1,
        "current": 1,
        "size": 10
    }))]);
    let client = client_for(&server);

    let response = client
        .get_treasury_unit_address(
            TEST_AUTHORIZATION_ID,
            &GetUnitAddressRequest {
                unit_id: Some(1),
                account_type: Some("PRIMARY".into()),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(response.records.len(), 1);
    assert_eq!(response.records[0].address, "0xabc");
    assert_eq!(response.records[0].hold_amount, 5);
    assert_eq!(response.records[0].vault_account_id, "VA-1");

    let recorded = server.request(0);
    assert_eq!(recorded.path, "/api/thirdparty/treasury/address");
    assert_resource_signature(&recorded, TEST_AUTHORIZATION_ID);
    assert_eq!(
        recorded.body["business"],
        json!({ "unitId": 1, "accountType": "PRIMARY" })
    );
}

#[test]
fn create_payout_signs_nested_pay_to() {
    let server = MockServer::start(vec![ok_envelope(json!({
        "id": 7,
        "taskId": "TASK-1",
        "state": "AUDITING"
    }))]);
    let client = client_for(&server);

    let request = CreatePayoutRequest {
        pay_to: vec![PayTo {
            to: "0xabc".into(),
            amount: 100,
            kya_risk_score: Some(0.5),
            rule_names: None,
        }],
        from_account_id: 2,
        unit_id: 1,
        coin_id: "CLCC".into(),
        network: "ethereum-sepolia".into(),
        from_address: "0xdef".into(),
        order_id: "ORD-1".into(),
        merchant_type: "NON_FINANCIAL_CORPORATE".into(),
        ..Default::default()
    };
    let task = client
        .create_payout(TEST_AUTHORIZATION_ID, &request)
        .unwrap();
    assert_eq!(task.id, 7);
    assert_eq!(task.task_id, "TASK-1");
    assert_eq!(task.state, "AUDITING");

    let recorded = server.request(0);
    assert_eq!(recorded.path, "/api/thirdparty/treasury/payout");
    assert_resource_signature(&recorded, TEST_AUTHORIZATION_ID);
    assert_eq!(
        recorded.body["business"]["payTo"],
        json!([{ "to": "0xabc", "amount": 100, "kyaRiskScore": 0.5 }])
    );
    assert_eq!(recorded.body["business"]["fromAccountId"], 2);
    assert_eq!(recorded.body["business"]["fromAddress"], "0xdef");
    assert_eq!(recorded.body["business"]["orderId"], "ORD-1");
    assert_eq!(
        recorded.body["business"]["merchantType"],
        "NON_FINANCIAL_CORPORATE"
    );
}

#[test]
fn add_user_builds_expected_business() {
    let server = MockServer::start(vec![ok_envelope(json!({
        "id": 3,
        "username": "u",
        "email": "u@b.com",
        "pk": "pk-1",
        "state": "ACTIVE"
    }))]);
    let client = client_for(&server);

    let user = client
        .add_user(
            TEST_AUTHORIZATION_ID,
            &AddUserRequest {
                email: "u@b.com".into(),
                password: "pw".into(),
                public_key: Some("pk-1".into()),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(user.email, "u@b.com");
    assert_eq!(user.pk, "pk-1");

    let recorded = server.request(0);
    assert_eq!(recorded.path, "/api/thirdparty/user/add");
    assert_resource_signature(&recorded, TEST_AUTHORIZATION_ID);
    assert_eq!(
        recorded.body["business"],
        json!({ "email": "u@b.com", "password": "pw", "publicKey": "pk-1" })
    );
}

#[test]
fn error_envelope_on_http_200_maps_to_custody_error() {
    let server = MockServer::start(vec![error_envelope(
        200,
        400030,
        "BOARD_NOT_EXIST",
        Some("trace-1"),
    )]);
    let client = client_for(&server);

    let err = client
        .list_unit_account(TEST_AUTHORIZATION_ID, 7)
        .unwrap_err();
    assert!(matches!(err, Error::Api(_)));
    assert_eq!(err.code(), ErrorCode::CustodyStateError);
    assert_eq!(err.api_code(), Some(400030));
    assert_eq!(err.constant(), Some("BOARD_NOT_EXIST"));
    assert_eq!(err.trace_id(), Some("trace-1"));
    assert_eq!(err.http_status(), Some(200));
    assert!(err.is_custody_error());
    assert!(!err.is_retryable());
    assert!(err.message().contains("BOARD_NOT_EXIST"));
}

#[test]
fn error_envelope_on_http_400_maps_to_gateway_error() {
    let server = MockServer::start(vec![error_envelope(400, 40001, "unitId", Some("trace-9"))]);
    let client = client_for(&server);

    let err = client
        .list_unit_account(TEST_AUTHORIZATION_ID, 7)
        .unwrap_err();
    assert!(matches!(err, Error::Api(_)));
    assert_eq!(err.code(), ErrorCode::ValidationMissingRequired);
    assert_eq!(err.message(), "Missing required parameter: unitId");
    assert_eq!(err.api_code(), Some(40001));
    assert_eq!(err.http_status(), Some(400));
    assert_eq!(err.trace_id(), Some("trace-9"));
}

#[test]
fn http_502_without_envelope_maps_to_server_error() {
    let server = MockServer::start(vec![MockResponse::json(502, "Bad Gateway")]);
    let client = client_for(&server);

    let err = client
        .list_unit_account(TEST_AUTHORIZATION_ID, 7)
        .unwrap_err();
    assert!(matches!(err, Error::Http(_)));
    assert_eq!(err.code(), ErrorCode::ApiServerError);
    assert_eq!(err.message(), "Bad gateway");
    assert_eq!(err.http_status(), Some(502));
    assert!(err.is_retryable());
    assert_eq!(err.api_code(), None);
}

#[test]
fn http_404_without_envelope_maps_to_api_error() {
    let server = MockServer::start(vec![MockResponse::json(404, "<html>nope</html>")]);
    let client = client_for(&server);

    let err = client
        .list_unit_account(TEST_AUTHORIZATION_ID, 7)
        .unwrap_err();
    assert!(matches!(err, Error::Http(_)));
    assert_eq!(err.code(), ErrorCode::ApiError);
    assert_eq!(err.message(), "Not found");
    assert_eq!(err.http_status(), Some(404));
    assert!(!err.is_retryable());
}

#[test]
fn malformed_json_response_is_a_decode_error() {
    let server = MockServer::start(vec![MockResponse::json(200, "not json at all")]);
    let client = client_for(&server);

    let err = client
        .list_unit_account(TEST_AUTHORIZATION_ID, 7)
        .unwrap_err();
    assert!(matches!(err, Error::Decode(_)));
    assert!(err.message().contains("Failed to parse API response"));
}

#[test]
fn missing_data_is_a_decode_error() {
    let server = MockServer::start(vec![MockResponse::json(
        200,
        r#"{"code":0,"message":"ok"}"#,
    )]);
    let client = client_for(&server);

    let err = client
        .list_unit_account(TEST_AUTHORIZATION_ID, 7)
        .unwrap_err();
    assert!(matches!(err, Error::Decode(_)));
    assert!(err.message().contains("missing `data`"));
}

#[test]
fn timeout_maps_to_retryable_http_error() {
    let server = MockServer::start(vec![
        ok_envelope(json!([])).with_delay(Duration::from_millis(500))
    ]);
    let config = SdkConfig::builder()
        .base_url(server.base_url())
        .app_id(TEST_APP_ID)
        .app_secret(TEST_APP_SECRET)
        .timeout_ms(100)
        .build()
        .unwrap();
    let client = CregisCdkClient::new(config).unwrap();

    let err = client
        .list_unit_account(TEST_AUTHORIZATION_ID, 7)
        .unwrap_err();
    assert!(matches!(err, Error::Http(_)));
    assert_eq!(err.code(), ErrorCode::HttpTimeout);
    assert_eq!(err.message(), "Request timeout");
    assert_eq!(err.http_status(), Some(408));
    assert!(err.is_retryable());
}

#[test]
fn connection_failure_maps_to_retryable_network_error() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);

    let client = CregisCdkClient::new(test_config(&format!("http://{addr}"))).unwrap();
    let err = client
        .list_unit_account(TEST_AUTHORIZATION_ID, 7)
        .unwrap_err();
    assert!(matches!(err, Error::Http(_)));
    assert_eq!(err.code(), ErrorCode::HttpNetworkError);
    assert_eq!(err.http_status(), Some(0));
    assert!(err.is_retryable());
    assert!(err.message().contains("Network error"));
}

#[test]
fn client_is_send_and_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<CregisCdkClient>();
    assert_send_sync::<openplatform_sdk::CallbackService>();
}

#[test]
fn response_data_can_be_null_but_present() {
    let server = MockServer::start(vec![ok_envelope(Value::Null)]);
    let client = client_for(&server);
    let err = client
        .list_unit_account(TEST_AUTHORIZATION_ID, 7)
        .unwrap_err();
    // `data: null` is present but cannot be deserialized into Vec<UnitAccount>.
    assert!(matches!(err, Error::Decode(_)));
}
