//! Tests of the API boundary itself: they drive the real router against a
//! real SQLite file, so what is verified is what ships (docs/prisons/
//! product-map/07 X1, X2, X11, X12).

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;

use super::guard::{Ingress, Need, DEVICE_HEADER};
use crate::domain::authz::role_permissions;
use crate::node::{Node, NodeRef};

struct Harness {
    node: NodeRef,
    router: Router,
}

async fn harness() -> Harness {
    let dir = std::env::temp_dir().join(format!("pleadli-prisons-test-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(4)
        .connect_with(crate::db::connect_options(&dir.join("test.db")))
        .await
        .unwrap();
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    let node = Node::new(pool, dir.join("vault"), dir);
    std::fs::create_dir_all(&node.vault_root).unwrap();
    let router = super::router(node.clone());
    Harness { node, router }
}

struct Call<'a> {
    ingress: Ingress,
    method: Method,
    path: &'a str,
    token: Option<&'a str>,
    device: Option<&'a str>,
    body: Option<Value>,
}

impl<'a> Call<'a> {
    fn new(method: Method, path: &'a str) -> Self {
        Call {
            ingress: Ingress::Local,
            method,
            path,
            token: None,
            device: None,
            body: None,
        }
    }
    fn token(mut self, token: &'a str) -> Self {
        self.token = Some(token);
        self
    }
    fn device(mut self, device: &'a str) -> Self {
        self.device = Some(device);
        self
    }
    fn ingress(mut self, ingress: Ingress) -> Self {
        self.ingress = ingress;
        self
    }
    fn body(mut self, body: Value) -> Self {
        self.body = Some(body);
        self
    }
}

async fn send(router: &Router, call: Call<'_>) -> (StatusCode, Value) {
    let mut builder = Request::builder()
        .method(call.method)
        .uri(call.path)
        .header("content-type", "application/json");
    if let Some(token) = call.token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    if let Some(device) = call.device {
        builder = builder.header(DEVICE_HEADER, device);
    }
    let body = call
        .body
        .map(|b| Body::from(b.to_string()))
        .unwrap_or_else(Body::empty);
    let mut request = builder.body(body).unwrap();
    request.extensions_mut().insert(call.ingress);
    let response = router.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 10 * 1024 * 1024)
        .await
        .unwrap();
    let value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, value)
}

/// First launch as a facility, then the first account (an OIC administrator).
async fn bootstrap(h: &Harness) -> String {
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/system/onboarding/role").body(json!({ "role": "facility" })),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, body) = send(
        &h.router,
        Call::new(Method::POST, "/api/auth/bootstrap").body(json!({ "badgeNumber": "OIC-1", "name": "Officer In Charge", "password": "correct-horse" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["token"].as_str().unwrap().to_string()
}

async fn account(h: &Harness, admin_token: &str, badge: &str, role: &str) -> String {
    let (status, body) = send(
        &h.router,
        Call::new(Method::POST, "/api/auth/accounts")
            .token(admin_token)
            .body(json!({ "badgeNumber": badge, "name": badge, "password": "another-password", "role": role })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = send(
        &h.router,
        Call::new(Method::POST, "/api/auth/login")
            .body(json!({ "badgeNumber": badge, "password": "another-password" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["token"].as_str().unwrap().to_string()
}

fn concrete(path: &str) -> String {
    path.replace("{id}", "x")
}

#[tokio::test]
async fn no_route_lives_outside_the_api_namespace() {
    let h = harness().await;
    for spec in super::route_specs(h.node.clone()) {
        assert!(
            spec.path.starts_with("/api/"),
            "{} is outside /api/**",
            spec.path
        );
    }
    for stray in [
        "/prisoners",
        "/login",
        "/peers/register",
        "/sync/prisoners",
        "/facilities",
        "/cloudflare/config",
    ] {
        let (status, _) = send(&h.router, Call::new(Method::GET, stray)).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{stray} must not exist");
    }
}

/// The routes that may be called without signing in. Adding to this list is a
/// deliberate, reviewed act: anything else that quietly becomes `Public`,
/// `Device` or `Onboarding` would be skipped by the walker below.
const OPEN_BY_DESIGN: &[&str] = &[
    "/api/capture/{token}",
    "/api/capture/{token}/photo",
    // First-run restore from the records folder: there is no officer yet to sign in as.
    "/api/records/found",
    "/api/records/restore",
    "/api/auth/bootstrap",
    "/api/auth/bootstrap-status",
    "/api/auth/desk",
    "/api/auth/devices/enrol",
    "/api/auth/people",
    "/api/auth/login",
    "/api/auth/shared-sign-in",
    // Works once, on this machine only, for an administrator who still signs in with a badge alone; audited.
    "/api/auth/set-first-password",
    "/api/system/dev/activation-code",
    "/api/system/dev/role",
    "/api/system/health",
    "/api/system/local/connection",
    "/api/system/local/disconnect",
    "/api/system/onboarding/activate",
    "/api/system/onboarding/connect",
    "/api/system/onboarding/facility-lookup",
    "/api/system/onboarding/connection/refresh",
    "/api/system/onboarding/facility",
    "/api/system/onboarding/head-office",
    "/api/system/second-factor",
    "/api/system/onboarding/hq-discover",
    "/api/system/onboarding/hq-identity",
    "/api/system/onboarding/numbering-preview",
    "/api/system/onboarding/connection/cancel",
    "/api/system/onboarding/connect-facility",
    "/api/system/onboarding/pair",
    "/api/system/onboarding/role",
    "/api/system/recovery",
    "/api/system/state",
];

#[tokio::test]
async fn only_reviewed_routes_can_be_called_without_signing_in() {
    let h = harness().await;
    let mut open: Vec<&str> = super::route_specs(h.node.clone())
        .into_iter()
        .filter(|s| {
            matches!(
                s.need,
                Need::Public | Need::Device | Need::Onboarding | Need::CaptureToken
            )
        })
        .map(|s| s.path)
        .collect();
    open.sort_unstable();
    let mut expected = OPEN_BY_DESIGN.to_vec();
    // The two development routes exist only in debug builds.
    expected.retain(|p| cfg!(debug_assertions) || !p.contains("/dev/"));
    expected.sort_unstable();
    assert_eq!(
        open, expected,
        "the set of routes reachable without a session changed"
    );
}

/// The regression net for X1, X2 and X12: walks every registered route and
/// proves an anonymous caller is refused, and that a signed-in officer
/// without the route's permission is refused. A route added without a
/// guard cannot be registered at all, and one added with the wrong guard
/// fails here.
#[tokio::test]
async fn every_guarded_route_refuses_anonymous_and_unprivileged_callers() {
    let h = harness().await;
    let admin = bootstrap(&h).await;
    let officer = account(&h, &admin, "OFF-1", "officer").await;
    let facility_admin = account(&h, &admin, "ADM-1", "facility_admin").await;
    let officer_perms = role_permissions("officer", false);
    let admin_perms = role_permissions("facility_admin", true);

    let specs = super::route_specs(h.node.clone());
    assert!(specs.len() > 40, "the route table should not be empty");
    let mut checked = 0;

    for spec in specs {
        let path = concrete(spec.path);
        match spec.need {
            Need::Public | Need::Device | Need::Onboarding | Need::CaptureToken => continue,
            Need::Session => {
                let (status, _) = send(
                    &h.router,
                    Call {
                        method: spec.method.clone(),
                        ..Call::new(Method::GET, &path)
                    },
                )
                .await;
                assert_eq!(
                    status,
                    StatusCode::UNAUTHORIZED,
                    "{} {} must need a session",
                    spec.method,
                    spec.path
                );
                checked += 1;
            }
            Need::Perm(p) | Need::AnyPerm(&[p, ..]) => {
                let (status, _) = send(
                    &h.router,
                    Call {
                        method: spec.method.clone(),
                        ..Call::new(Method::GET, &path)
                    },
                )
                .await;
                assert_eq!(
                    status,
                    StatusCode::UNAUTHORIZED,
                    "{} {} must refuse anonymous callers",
                    spec.method,
                    spec.path
                );

                let all: Vec<&str> = match spec.need {
                    Need::AnyPerm(ps) => ps.to_vec(),
                    _ => vec![p],
                };
                // A caller holding none of the permissions the route accepts.
                // A route accepting a permission of each account has no such
                // test caller here and is covered by its own test.
                let token = if !all.iter().any(|x| officer_perms.contains(x)) {
                    &officer
                } else if !all.iter().any(|x| admin_perms.contains(x)) {
                    &facility_admin
                } else {
                    continue;
                };
                let (status, body) = send(
                    &h.router,
                    Call {
                        method: spec.method.clone(),
                        ..Call::new(Method::GET, &path).token(token)
                    },
                )
                .await;
                assert_eq!(
                    status,
                    StatusCode::FORBIDDEN,
                    "{} {} must refuse a caller without {all:?}: {body}",
                    spec.method,
                    spec.path
                );
                checked += 1;
            }
            Need::AnyPerm(_) => unreachable!("AnyPerm always lists at least one permission"),
        }
    }
    assert!(
        checked > 40,
        "expected to check every protected route, checked {checked}"
    );
}

#[tokio::test]
async fn onboarding_routes_refuse_a_lan_caller_and_lan_needs_an_enrolled_device() {
    let h = harness().await;
    let (status, body) = send(
        &h.router,
        Call::new(Method::POST, "/api/system/onboarding/role")
            .ingress(Ingress::Lan)
            .body(json!({ "role": "facility" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["code"], "LOCAL_ONLY");

    let (status, body) = send(
        &h.router,
        Call::new(Method::GET, "/api/system/state").ingress(Ingress::Lan),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["code"], "DEVICE_NOT_ENROLLED");

    // Liveness stays open so a workstation can tell the node is there.
    let (status, _) = send(
        &h.router,
        Call::new(Method::GET, "/api/system/health").ingress(Ingress::Lan),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn a_workstation_enrols_signs_in_and_its_session_is_bound_to_it() {
    let h = harness().await;
    let admin = bootstrap(&h).await;

    let (status, code) = send(
        &h.router,
        Call::new(Method::POST, "/api/auth/devices/enrolment-codes")
            .token(&admin)
            .body(json!({ "label": "Registry PC" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, enrolled) = send(
        &h.router,
        Call::new(Method::POST, "/api/auth/devices/enrol")
            .ingress(Ingress::Lan)
            .body(json!({ "code": code["code"] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{enrolled}");
    let device = enrolled["deviceToken"].as_str().unwrap().to_string();

    let (status, session) = send(
        &h.router,
        Call::new(Method::POST, "/api/auth/login")
            .ingress(Ingress::Lan)
            .device(&device)
            .body(json!({ "badgeNumber": "OIC-1", "password": "correct-horse" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{session}");
    let token = session["token"].as_str().unwrap().to_string();

    let (status, _) = send(
        &h.router,
        Call::new(Method::GET, "/api/prisons/prisoners")
            .ingress(Ingress::Lan)
            .device(&device)
            .token(&token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // The same session token without the device is refused, and so is a
    // session presented from a different (revoked) device.
    let (status, _) = send(
        &h.router,
        Call::new(Method::GET, "/api/prisons/prisoners")
            .ingress(Ingress::Lan)
            .token(&token),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let device_id = enrolled["deviceId"].as_str().unwrap().to_string();
    let (status, _) = send(
        &h.router,
        Call::new(
            Method::POST,
            &format!("/api/auth/devices/{device_id}/revoke"),
        )
        .token(&admin),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, body) = send(
        &h.router,
        Call::new(Method::GET, "/api/prisons/prisoners")
            .ingress(Ingress::Lan)
            .device(&device)
            .token(&token),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["code"], "DEVICE_NOT_ENROLLED");
}

#[tokio::test]
async fn a_write_is_attributed_and_audited_and_the_chain_verifies() {
    let h = harness().await;
    let admin = bootstrap(&h).await;
    let officer = account(&h, &admin, "OFF-1", "officer").await;

    let reception = json!({
        "decision": "accept", "receivedAt": 1_700_000_000_000i64,
        "person": { "firstName": "Test", "lastName": "Person" },
        "legalStatus": "unconvicted", "highCourtOnlyOffence": false,
        "instrument": { "kind": "remand_warrant", "authenticated": true },
        "searchDone": true, "rulesInformationGiven": true, "property": [], "contacts": []
    });
    let (status, created) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/receptions")
            .token(&officer)
            .body(reception),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{created}");
    let id = created["prisoner"]["id"].as_str().unwrap();

    let (status, rows) = send(
        &h.router,
        Call::new(
            Method::GET,
            &format!("/api/system/audit?entityType=prisoner&entityId={id}"),
        )
        .token(&admin),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let rows = rows.as_array().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["action"], "custody.admit");
    assert_eq!(rows[0]["actorBadge"], "OFF-1");
    assert!(rows[0]["afterJson"].as_str().unwrap().contains("Person"));

    let (_, chain) = send(
        &h.router,
        Call::new(Method::GET, "/api/system/audit/verify").token(&admin),
    )
    .await;
    assert_eq!(chain["ok"], true);
}

#[tokio::test]
async fn a_failed_write_leaves_no_audit_row_behind() {
    let h = harness().await;
    let admin = bootstrap(&h).await;
    let officer = account(&h, &admin, "OFF-1", "officer").await;

    let before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_log")
        .fetch_one(&h.node.pool)
        .await
        .unwrap();
    let visit = json!({
        "prisonerId": "does-not-exist", "visitorName": "Someone", "visitedAt": 1, "visitType": "ordinary", "status": "attended"
    });
    let (status, body) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/visits")
            .token(&officer)
            .body(visit),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["code"], "REFERENCE_INVALID");
    let after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_log")
        .fetch_one(&h.node.pool)
        .await
        .unwrap();
    assert_eq!(
        before, after,
        "a change that did not commit must not appear in the audit trail"
    );
}

#[tokio::test]
async fn sign_out_kills_the_token_and_an_admin_role_cannot_read_records() {
    let h = harness().await;
    let admin = bootstrap(&h).await;
    let facility_admin = account(&h, &admin, "ADM-1", "facility_admin").await;

    let (status, body) = send(
        &h.router,
        Call::new(Method::GET, "/api/prisons/prisoners").token(&facility_admin),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "administering accounts must not imply reading records: {body}"
    );

    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/auth/logout").token(&facility_admin),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = send(
        &h.router,
        Call::new(Method::GET, "/api/auth/session").token(&facility_admin),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn bootstrap_is_a_one_time_step_and_the_role_cannot_be_flipped_afterwards() {
    let h = harness().await;
    bootstrap(&h).await;

    let (status, body) = send(
        &h.router,
        Call::new(Method::POST, "/api/auth/bootstrap")
            .body(json!({ "badgeNumber": "EVIL", "name": "Evil", "password": "evil-password" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");

    // An installation that chose 'facility' can never be activated as Head Office.
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/system/onboarding/role").body(json!({ "role": "facility" })),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let config = crate::domain::session::get_hq_config(&h.node.pool)
        .await
        .unwrap();
    assert_eq!(config.role.as_deref(), Some("facility"));
    assert!(!config.is_head_office);
}

#[tokio::test]
async fn a_facility_account_cannot_be_given_a_head_office_role() {
    let h = harness().await;
    let admin = bootstrap(&h).await;
    let (status, body) = send(
        &h.router,
        Call::new(Method::POST, "/api/auth/accounts")
            .token(&admin)
            .body(json!({ "badgeNumber": "X", "name": "X", "password": "another-password", "role": "hq_admin" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["code"], "INVALID_ROLE");
}

#[tokio::test]
async fn login_failures_are_uniform_and_do_not_reveal_which_part_was_wrong() {
    let h = harness().await;
    bootstrap(&h).await;
    let (s1, b1) = send(
        &h.router,
        Call::new(Method::POST, "/api/auth/login")
            .body(json!({ "badgeNumber": "NOPE", "password": "whatever-1" })),
    )
    .await;
    let (s2, b2) = send(
        &h.router,
        Call::new(Method::POST, "/api/auth/login")
            .body(json!({ "badgeNumber": "OIC-1", "password": "whatever-1" })),
    )
    .await;
    assert_eq!(s1, StatusCode::UNAUTHORIZED);
    assert_eq!((s1, &b1), (s2, &b2));
}

fn reception_body(property: Value) -> Value {
    json!({
        "decision": "accept", "receivedAt": chrono::Utc::now().timestamp_millis() - 86_400_000,
        "person": { "firstName": "Test", "lastName": "Person" },
        "legalStatus": "unconvicted", "highCourtOnlyOffence": false,
        "instrument": { "kind": "remand_warrant", "authenticated": true },
        "searchDone": true, "rulesInformationGiven": true, "property": property, "contacts": []
    })
}

#[tokio::test]
async fn reception_requires_authenticated_authority_for_every_acceptance_path() {
    let h = harness().await;
    let oic = bootstrap(&h).await;
    let records = account(&h, &oic, "REC-AUTH", "records").await;
    for decision in ["accept", "accept_pending", "accept_rectify"] {
        let mut body = reception_body(json!([]));
        body["decision"] = json!(decision);
        body["instrument"]["authenticated"] = json!(false);
        body["instrument"]["verificationNote"] = json!("Document absent; seek the court instrument.");
        body["pendingDocumentType"] = json!("commitment");
        let (status, result) = send(
            &h.router,
            Call::new(Method::POST, "/api/prisons/receptions")
                .token(&records)
                .body(body),
        ).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{decision}: {result}");
    }
    let held: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM prisoners")
        .fetch_one(&h.node.pool).await.unwrap();
    assert_eq!(held, 0, "No acceptance path may create custody without authenticated authority");

    let mut body = reception_body(json!([]));
    body["decision"] = json!("accept_pending");
    body["pendingDocumentType"] = json!("medical_report");
    let (status, result) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/receptions")
            .token(&records)
            .body(body),
    ).await;
    assert_eq!(status, StatusCode::OK, "Authenticated admission can retain supplementary paperwork: {result}");
}

#[tokio::test]
async fn discharge_is_authorised_by_one_officer_and_carried_out_at_the_gate_by_another() {
    let h = harness().await;
    let admin = bootstrap(&h).await;
    let records = account(&h, &admin, "REC-1", "records").await;
    let gate = account(&h, &admin, "GATE-1", "gate").await;
    let officer = account(&h, &admin, "OFF-1", "officer").await;
    let tech = account(&h, &admin, "ADM-1", "facility_admin").await;

    let (_, created) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/receptions")
            .token(&records)
            .body(reception_body(json!(["Phone"]))),
    )
    .await;
    let id = created["prisoner"]["id"].as_str().unwrap().to_string();
    let now = chrono::Utc::now().timestamp_millis();
    let order = |exception: Value| json!({ "prisonerId": id, "releaseType": "bail", "releasedAt": now, "orderedBy": "Court", "exception": exception });

    // The administrator holds neither authority.
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/discharge-orders")
            .token(&tech)
            .body(order(Value::Null)),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "a technical administrator cannot authorise a discharge"
    );
    // Nor does the gate or general duty: they do not verify the authority.
    for t in [&gate, &officer] {
        let (status, _) = send(
            &h.router,
            Call::new(Method::POST, "/api/prisons/discharge-orders")
                .token(t)
                .body(order(Value::Null)),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }
    // Records cannot release in a single step: they authorise, they do not let the person out.
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/releases")
            .token(&records)
            .body(order(Value::Null)),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Property is still out. s.62(3) makes handing it back a duty on release, not a condition of it (s.83 discharges
    // immediately upon entitlement), so it warns and does not block, and nobody has to approve anything.
    let (status, authorised) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/discharge-orders")
            .token(&records)
            .body(order(Value::Null)),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{authorised}");
    assert_eq!(authorised["state"], "authorised");
    let order_id = authorised["id"].as_str().unwrap().to_string();

    // Authorising is not leaving: the person is still in custody.
    let (_, prisoner) = send(
        &h.router,
        Call::new(Method::GET, &format!("/api/prisons/prisoners/{id}")).token(&records),
    )
    .await;
    assert_eq!(prisoner["currentStatus"], "in_custody");
    // A second authority for the same person is refused while one waits at the gate.
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/discharge-orders")
            .token(&records)
            .body(order(Value::Null)),
    )
    .await;
    assert_ne!(status, StatusCode::OK);

    // Records cannot carry it out; the gate can.
    let path = format!("/api/prisons/discharge-orders/{order_id}/execute");
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, &path)
            .token(&records)
            .body(json!({ "releasedAt": now })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, release) = send(
        &h.router,
        Call::new(Method::POST, &path)
            .token(&gate)
            .body(json!({ "releasedAt": now })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{release}");
    assert!(
        release["exceptionGates"].is_null(),
        "unreturned property is not a waived gate"
    );
    // The unreturned property stays on the obligations list until it is handed back.
    let due = crate::domain::obligations::derive(&h.node.pool, now)
        .await
        .unwrap();
    assert!(
        due.iter()
            .any(|o| o.kind == "regularise" && o.title.contains("Return the property")),
        "the handback is followed up after the release"
    );
    // The release names who authorised it, not the officer who opened the gate.
    let authorised_by: Option<String> =
        sqlx::query_scalar("SELECT authorised_by FROM releases WHERE id = ?")
            .bind(release["id"].as_str().unwrap())
            .fetch_one(&h.node.pool)
            .await
            .unwrap();
    assert!(authorised_by.is_some_and(|name| !name.is_empty()));

    let (_, prisoner) = send(
        &h.router,
        Call::new(Method::GET, &format!("/api/prisons/prisoners/{id}")).token(&gate),
    )
    .await;
    assert_eq!(prisoner["currentStatus"], "released");
    // It cannot be carried out twice.
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, &path)
            .token(&gate)
            .body(json!({ "releasedAt": now })),
    )
    .await;
    assert_ne!(status, StatusCode::OK);
}

#[tokio::test]
async fn an_unknown_release_type_cannot_discharge_a_prisoner() {
    let h = harness().await;
    let admin = bootstrap(&h).await;
    let (status, created) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/receptions")
            .token(&admin)
            .body(reception_body(json!([]))),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{created}");
    let id = created["prisoner"]["id"].as_str().unwrap();
    let audit_before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_log")
        .fetch_one(&h.node.pool)
        .await
        .unwrap();

    for release_type in ["", "unknown", "BAIL"] {
        let input = json!({ "prisonerId": id, "releaseType": release_type, "releasedAt": chrono::Utc::now().timestamp_millis() });
        let (status, body) = send(
            &h.router,
            Call::new(Method::POST, "/api/prisons/releases")
                .token(&admin)
                .body(input),
        )
        .await;
        assert_eq!(
            status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{release_type}: {body}"
        );
        assert_eq!(body["code"], "INVALID_RELEASE_TYPE");
    }

    let (_, prisoner) = send(
        &h.router,
        Call::new(Method::GET, &format!("/api/prisons/prisoners/{id}")).token(&admin),
    )
    .await;
    assert_eq!(prisoner["currentStatus"], "in_custody");
    assert!(crate::domain::releases::list_for_prisoner(&h.node.pool, id)
        .await
        .unwrap()
        .is_empty());
    let stays = crate::domain::custody::list_stays(&h.node.pool, id)
        .await
        .unwrap();
    assert_eq!(stays.len(), 1);
    assert!(stays[0].exited_at.is_none());
    let audit_after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_log")
        .fetch_one(&h.node.pool)
        .await
        .unwrap();
    assert_eq!(audit_before, audit_after);
}

#[tokio::test]
async fn bail_granted_is_not_release_and_a_discharge_ends_the_remaining_court_date() {
    let h = harness().await;
    let admin = bootstrap(&h).await;
    let records = account(&h, &admin, "REC-BW", "records").await;
    let gate = account(&h, &admin, "GATE-BW", "gate").await;
    let (_, created) = send(&h.router, Call::new(Method::POST, "/api/prisons/receptions").token(&records).body(reception_body(json!([])))).await;
    let id = created["prisoner"]["id"].as_str().unwrap().to_string();
    let now = chrono::Utc::now().timestamp_millis();

    // A hearing today grants bail; nothing else is scheduled and nobody has been discharged.
    let (_, p) = send(&h.router, Call::new(Method::POST, "/api/prisons/court-productions").token(&records).body(json!({ "prisonerId": id, "courtReference": "CRB 7/2026", "productionDate": now - 3_600_000, "productionMethod": "physical" }))).await;
    let pid = p["id"].as_str().unwrap().to_string();
    let (status, departed) = send(&h.router, Call::new(Method::POST, &format!("/api/prisons/court-productions/{pid}/depart")).token(&gate)).await;
    assert_eq!(status, StatusCode::OK, "{departed}");
    let (status, outcome_body) = send(&h.router, Call::new(Method::PUT, &format!("/api/prisons/court-productions/{}/outcome", p["id"].as_str().unwrap())).token(&records).body(json!({ "outcome": "bail_granted", "notes": "", "nextDate": null }))).await;
    assert_eq!(status, StatusCode::OK, "{outcome_body}");

    // Bail granted is not release: the person is still held with no date, so the prompt stays, worded for what is true.
    let due = crate::domain::obligations::derive(&h.node.pool, now).await.unwrap();
    assert!(due.iter().any(|o| o.kind == "no_court_date" && o.title == "Bail granted, waiting for release"), "a person held after bail is granted stays flagged");

    // A court date still ahead, then the discharge is authorised: the prompt goes quiet at once.
    let (_, ahead) = send(&h.router, Call::new(Method::POST, "/api/prisons/court-productions").token(&records).body(json!({ "prisonerId": id, "courtReference": "CRB 7/2026", "productionDate": now + 86_400_000, "productionMethod": "physical" }))).await;
    let ahead_id = ahead["id"].as_str().unwrap().to_string();
    let (status, order) = send(&h.router, Call::new(Method::POST, "/api/prisons/discharge-orders").token(&records).body(json!({ "prisonerId": id, "releaseType": "bail", "releasedAt": now, "orderedBy": "Court" }))).await;
    assert_eq!(status, StatusCode::OK, "{order}");
    let due = crate::domain::obligations::derive(&h.node.pool, now).await.unwrap();
    assert!(!due.iter().any(|o| o.kind == "no_court_date" && o.prisoner_id.as_deref() == Some(id.as_str())), "an authorised discharge needs no next date");

    // Leaving at the gate cancels the date that was still only scheduled, and says why.
    let path = format!("/api/prisons/discharge-orders/{}/execute", order["id"].as_str().unwrap());
    let (status, _) = send(&h.router, Call::new(Method::POST, &path).token(&gate).body(json!({ "releasedAt": now }))).await;
    assert_eq!(status, StatusCode::OK);
    let (state, note): (String, Option<String>) = sqlx::query_as("SELECT state, outcome_notes FROM court_productions WHERE id = ?").bind(&ahead_id).fetch_one(&h.node.pool).await.unwrap();
    assert_eq!(state, "cancelled");
    assert_eq!(note.as_deref(), Some("Person discharged."));
}

#[tokio::test]
async fn discharge_closes_the_stay_once_and_a_repeat_leaves_no_extra_records() {
    let h = harness().await;
    let admin = bootstrap(&h).await;
    let (status, created) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/receptions")
            .token(&admin)
            .body(reception_body(json!([]))),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{created}");
    let id = created["prisoner"]["id"].as_str().unwrap();
    let before = crate::domain::custody::list_stays(&h.node.pool, id)
        .await
        .unwrap();
    assert_eq!(before.len(), 1);
    assert!(before[0].exited_at.is_none());

    let now = chrono::Utc::now().timestamp_millis();
    let input = json!({ "prisonerId": id, "releaseType": "bail", "releasedAt": now, "orderedBy": "Fictional court", "basis": "Test order" });
    let (status, release) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/releases")
            .token(&admin)
            .body(input.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{release}");
    let stays = crate::domain::custody::list_stays(&h.node.pool, id)
        .await
        .unwrap();
    assert_eq!(stays.len(), 1);
    assert_eq!(stays[0].id, before[0].id);
    assert_eq!(stays[0].exited_at, Some(now));
    assert_eq!(stays[0].exit_kind.as_deref(), Some("discharge"));
    assert_eq!(stays[0].exit_ref.as_deref(), release["id"].as_str());

    let audit_before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_log")
        .fetch_one(&h.node.pool)
        .await
        .unwrap();
    let (status, repeated) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/releases")
            .token(&admin)
            .body(input),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{repeated}");
    assert_eq!(repeated["code"], "NOT_IN_CUSTODY");
    assert_eq!(
        crate::domain::releases::list_for_prisoner(&h.node.pool, id)
            .await
            .unwrap()
            .len(),
        1
    );
    let audit_after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_log")
        .fetch_one(&h.node.pool)
        .await
        .unwrap();
    assert_eq!(
        audit_after, audit_before,
        "a refused repeat must not write an audit event"
    );
    let (_, prisoner) = send(
        &h.router,
        Call::new(Method::GET, &format!("/api/prisons/prisoners/{id}")).token(&admin),
    )
    .await;
    assert_eq!(prisoner["currentStatus"], "released");
}

#[tokio::test]
async fn a_transfer_moves_the_record_between_two_nodes_and_closes_the_sender_only_on_receipt() {
    let a = harness().await;
    let b = harness().await;
    let admin_a = bootstrap(&a).await;
    let admin_b = bootstrap(&b).await;

    let (_, created) = send(
        &a.router,
        Call::new(Method::POST, "/api/prisons/receptions")
            .token(&admin_a)
            .body(reception_body(json!(["Phone"]))),
    )
    .await;
    let id = created["prisoner"]["id"].as_str().unwrap().to_string();
    let episode = created["prisoner"]["episodeId"]
        .as_str()
        .unwrap()
        .to_string();

    let (_, transfer) = send(
        &a.router,
        Call::new(Method::POST, "/api/prisons/transfers").token(&admin_a).body(json!({ "prisonerId": id, "destinationName": "Other Prison", "orderReference": "CGP/1" })),
    )
    .await;
    let tid = transfer["id"].as_str().unwrap().to_string();
    let now = chrono::Utc::now().timestamp_millis();
    let (status, sent) = send(
        &a.router,
        Call::new(
            Method::POST,
            &format!("/api/prisons/transfers/{tid}/dispatch"),
        )
        .token(&admin_a)
        .body(json!({ "departedAt": now, "passphrase": "a-long-passphrase" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{sent}");
    let dossier = sent["file"]["contentBase64"].as_str().unwrap().to_string();

    let (_, p) = send(
        &a.router,
        Call::new(Method::GET, &format!("/api/prisons/prisoners/{id}")).token(&admin_a),
    )
    .await;
    assert_eq!(
        p["currentStatus"], "in_transit",
        "still in custody while in transit"
    );

    let (status, _) = send(
        &b.router,
        Call::new(Method::POST, "/api/prisons/transfers/import")
            .token(&admin_b)
            .body(json!({ "contentBase64": dossier, "passphrase": "the wrong one" })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "the dossier does not open without the passphrase"
    );
    let (status, arrived) = send(
        &b.router,
        Call::new(Method::POST, "/api/prisons/transfers/import")
            .token(&admin_b)
            .body(json!({ "contentBase64": dossier, "passphrase": "a-long-passphrase" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{arrived}");

    let (status, _) = send(
        &b.router,
        Call::new(
            Method::POST,
            &format!("/api/prisons/transfers/{tid}/confirm"),
        )
        .token(&admin_b)
        .body(json!({ "identityVerified": false, "property": [], "receivedAt": now })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "identity must be verified before acceptance"
    );
    let (_, preview) = send(
        &b.router,
        Call::new(
            Method::GET,
            &format!("/api/prisons/transfers/{tid}/dossier"),
        )
        .token(&admin_b),
    )
    .await;
    let line = preview["property"][0]["id"].as_str().unwrap();
    let (status, confirmed) = send(
        &b.router,
        Call::new(Method::POST, &format!("/api/prisons/transfers/{tid}/confirm")).token(&admin_b).body(json!({
            "identityVerified": true, "property": [{ "id": line, "received": true }], "placement": "Ward 1", "receivedAt": now
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{confirmed}");

    let (_, held) = send(
        &b.router,
        Call::new(Method::GET, "/api/prisons/prisoners").token(&admin_b),
    )
    .await;
    assert_eq!(held.as_array().unwrap().len(), 1);
    assert_eq!(
        held[0]["episodeId"],
        episode.as_str(),
        "one custody episode across the transfer"
    );
    assert_eq!(held[0]["currentStatus"], "in_custody");

    let (_, receipt) = send(
        &b.router,
        Call::new(
            Method::GET,
            &format!("/api/prisons/transfers/{tid}/receipt-file"),
        )
        .token(&admin_b),
    )
    .await;
    let receipt = receipt["contentBase64"].as_str().unwrap().to_string();
    let (status, closed) = send(
        &a.router,
        Call::new(Method::POST, "/api/prisons/transfers/import-receipt")
            .token(&admin_a)
            .body(json!({ "contentBase64": receipt })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{closed}");
    let (_, p) = send(
        &a.router,
        Call::new(Method::GET, &format!("/api/prisons/prisoners/{id}")).token(&admin_a),
    )
    .await;
    assert_eq!(p["currentStatus"], "transferred_out");

    let (status, _) = send(
        &a.router,
        Call::new(Method::POST, "/api/prisons/transfers/import-receipt")
            .token(&admin_a)
            .body(json!({ "contentBase64": receipt })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::CONFLICT,
        "a receipt closes a transfer once"
    );
}

fn setup_body(badge: &str, pattern: &str) -> Value {
    json!({
        "profile": { "name": "Luzira Upper Prison", "facilityNumber": "UG-LUZ-001", "location": "Luzira", "region": "Kampala Extra",
                     "approvedCapacity": null, "country": "Uganda", "jurisdiction": "ug", "language": "en",
                     "badgePrefix": "UP-", "documentPrefix": "LUZ" },
        "numbering": { "pattern": pattern, "reset": "yearly" },
        "authMode": "pin",
        "admin": { "badgeNumber": badge, "name": "Officer In Charge", "password": "correct-horse" }
    })
}

#[tokio::test]
async fn first_setup_saves_everything_and_signs_the_administrator_in() {
    let h = harness().await;
    let (status, body) = send(
        &h.router,
        Call::new(Method::POST, "/api/system/onboarding/facility")
            .body(setup_body("UP-0142", "{SEQ:4}/{YEAR}")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let token = body["token"].as_str().unwrap().to_string();

    let (_, profile) = send(
        &h.router,
        Call::new(Method::GET, "/api/prisons/facility").token(&token),
    )
    .await;
    assert_eq!(profile["name"], "Luzira Upper Prison");
    assert_eq!(profile["facilityNumber"], "UG-LUZ-001");
    assert_eq!(profile["badgePrefix"], "UP-");
    assert_eq!(profile["jurisdiction"], "ug");

    let (_, state) = send(&h.router, Call::new(Method::GET, "/api/system/state")).await;
    assert_eq!(state["role"], "facility");
    assert_eq!(state["bootstrap"], false);
    assert_eq!(state["authMode"], "pin");

    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/system/onboarding/facility")
            .body(setup_body("UP-0143", "{SEQ:4}/{YEAR}")),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "setup runs once");
}

fn head_office_body(badge: &str) -> Value {
    json!({
        "profile": { "name": "Uganda Prisons Headquarters", "facilityNumber": "UPS-HQ", "location": "Kampala", "region": null,
                     "approvedCapacity": null, "country": "Uganda", "jurisdiction": "ug", "language": "en",
                     "badgePrefix": "HQ-", "documentPrefix": "UPS" },
        "admin": { "badgeNumber": badge, "name": "Commissioner General", "password": "correct-horse" }
    })
}

#[tokio::test]
async fn head_office_stands_alone_with_no_cloud_code_and_is_all_or_nothing() {
    let h = harness().await;
    // A badge that breaks the organisation's own prefix keeps nothing, not even the role.
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/system/onboarding/head-office")
            .body(head_office_body("XX-1")),
    )
    .await;
    assert!(status.is_client_error(), "{status}");
    let (_, state) = send(&h.router, Call::new(Method::GET, "/api/system/state")).await;
    assert_eq!(state["bootstrap"], true);
    assert!(state["role"].is_null(), "the role was not chosen either");

    let (status, body) = send(
        &h.router,
        Call::new(Method::POST, "/api/system/onboarding/head-office")
            .body(head_office_body("HQ-001")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (_, state) = send(&h.router, Call::new(Method::GET, "/api/system/state")).await;
    assert_eq!(state["role"], "head_office");
    assert_eq!(state["bootstrap"], false);
    assert!(
        state["activatedAt"].is_null(),
        "not verified with Pleadli yet"
    );

    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/system/onboarding/head-office")
            .body(head_office_body("HQ-002")),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "setup runs once");
}

#[tokio::test]
async fn a_facility_cannot_be_set_up_as_head_office_and_lan_callers_are_refused() {
    let h = harness().await;
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/system/onboarding/head-office")
            .ingress(Ingress::Lan)
            .body(head_office_body("HQ-1")),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/system/onboarding/role").body(json!({ "role": "facility" })),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/system/onboarding/head-office")
            .body(head_office_body("HQ-1")),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn first_setup_is_all_or_nothing() {
    let h = harness().await;
    // The administrator's badge breaks the facility's own prefix, after the profile and numbering were saved.
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/system/onboarding/facility")
            .body(setup_body("XX-1", "{SEQ:4}/{YEAR}")),
    )
    .await;
    assert!(status.is_client_error(), "{status}");
    // A pattern the node would refuse.
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/system/onboarding/facility")
            .body(setup_body("UP-1", "{NOPE}")),
    )
    .await;
    assert!(status.is_client_error(), "{status}");

    let (_, state) = send(&h.router, Call::new(Method::GET, "/api/system/state")).await;
    assert_eq!(state["bootstrap"], true, "nothing was kept");
    assert!(state["role"].is_null(), "the role was not chosen either");
    let (_, preview) = send(
        &h.router,
        Call::new(Method::POST, "/api/system/onboarding/numbering-preview").body(
            json!({ "pattern": "{SEQ:4}/{YEAR}", "reset": "yearly", "facilityNumber": null }),
        ),
    )
    .await;
    assert_eq!(preview["valid"], true);
    let (_, preview) = send(
        &h.router,
        Call::new(Method::POST, "/api/system/onboarding/numbering-preview")
            .body(json!({ "pattern": "{SEQ:4}", "reset": "yearly" })),
    )
    .await;
    assert_eq!(
        preview["valid"], false,
        "a yearly counter needs a year in the pattern"
    );
    assert!(preview["message"].as_str().unwrap().contains("YEAR"));
}

#[tokio::test]
async fn setup_and_its_preview_are_local_only_and_the_policy_needs_the_right_permission() {
    let h = harness().await;
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/system/onboarding/facility")
            .ingress(Ingress::Lan)
            .body(setup_body("UP-1", "{SEQ:4}/{YEAR}")),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let admin = bootstrap(&h).await;
    let clerk = account(&h, &admin, "R-1", "records").await;
    let (status, _) = send(
        &h.router,
        Call::new(Method::PUT, "/api/system/auth-policy")
            .token(&clerk)
            .body(json!({ "mode": "pin", "idleTimeoutMinutes": 30, "absoluteLifetimeHours": 8 })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "a records clerk cannot change how the facility signs in"
    );
    let (status, body) = send(
        &h.router,
        Call::new(Method::PUT, "/api/system/auth-policy")
            .token(&admin)
            .body(json!({ "mode": "pin", "idleTimeoutMinutes": 30, "absoluteLifetimeHours": 8 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["idleTimeoutMinutes"], 30);
}

#[tokio::test]
async fn the_inbox_shows_an_officer_only_what_they_may_see_and_tracks_reading() {
    let h = harness().await;
    let admin = bootstrap(&h).await;
    let clerk = account(&h, &admin, "R-1", "records").await;
    let admin_only = account(&h, &admin, "ADM-1", "facility_admin").await;

    let (status, body) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/inbox").token(&admin).body(json!({ "source": "High Court, Kampala", "subject": "Production order", "body": "Produce on 3 Oct" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let id = body["id"].as_str().unwrap().to_string();

    let (_, count) = send(
        &h.router,
        Call::new(Method::GET, "/api/prisons/inbox/unread-count").token(&clerk),
    )
    .await;
    assert_eq!(count["unread"], 1);
    let (_, hidden) = send(
        &h.router,
        Call::new(Method::GET, "/api/prisons/inbox").token(&admin_only),
    )
    .await;
    assert!(
        hidden
            .as_array()
            .unwrap()
            .iter()
            .all(|i| i["id"] != id.as_str()),
        "an administrator without record access does not see it"
    );
    let (status, _) = send(
        &h.router,
        Call::new(Method::GET, &format!("/api/prisons/inbox/{id}")).token(&admin_only),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, &format!("/api/prisons/inbox/{id}/read")).token(&clerk),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, count) = send(
        &h.router,
        Call::new(Method::GET, "/api/prisons/inbox/unread-count").token(&clerk),
    )
    .await;
    assert_eq!(count["unread"], 0);
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, &format!("/api/prisons/inbox/{id}/status"))
            .token(&clerk)
            .body(json!({ "status": "actioned", "note": "Done" })),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, detail) = send(
        &h.router,
        Call::new(Method::GET, &format!("/api/prisons/inbox/{id}")).token(&admin),
    )
    .await;
    assert_eq!(detail["status"], "actioned");
    assert_eq!(detail["actionedByName"], "R-1");
}

#[tokio::test]
async fn the_connection_status_disconnect_and_class_switches_behave_for_an_unconnected_facility() {
    let h = harness().await;
    let admin = bootstrap(&h).await;

    let (status, body) = send(
        &h.router,
        Call::new(Method::GET, "/api/system/network/status").token(&admin),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["state"], "not_connected");
    assert_eq!(body["pending"]["total"], 0);
    assert_eq!(
        body["classes"].as_array().unwrap().len(),
        4,
        "the legacy snapshot is not a class any more"
    );
    assert!(!body["classes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c["class"] == "legacy_snapshot"));
    assert_eq!(body["exchange"]["state"], "idle");
    assert!(body["classes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c["class"] == "returns"
            && c["direction"] == "up"
            && c["label"] == "Attested returns"));

    let (status, body) = send(
        &h.router,
        Call::new(Method::POST, "/api/system/network/disconnect").token(&admin),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");

    let (status, body) = send(
        &h.router,
        Call::new(Method::PUT, "/api/system/network/sync-classes/roster")
            .token(&admin)
            .body(json!({ "enabled": false })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let off = body["classes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["class"] == "roster")
        .unwrap()
        .clone();
    assert_eq!(off["enabled"], false);
    let (status, _) = send(
        &h.router,
        Call::new(Method::PUT, "/api/system/network/sync-classes/nonsense")
            .token(&admin)
            .body(json!({ "enabled": false })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn documents_are_issued_once_reprinted_after_and_verified_against_the_register() {
    let h = harness().await;
    let admin = bootstrap(&h).await;
    let clerk = account(&h, &admin, "R-1", "records").await;
    let admin_only = account(&h, &admin, "ADM-1", "facility_admin").await;

    sqlx::query("UPDATE facility_profile SET facility_number = 'UG-LUZ-001', document_prefix = 'LUZ' WHERE id = 'default'").execute(&h.node.pool).await.unwrap();
    sqlx::query("INSERT INTO transfers (id, direction, state, transferred_at, created_at) VALUES ('t1', 'out', 'planned', 1, 1)").execute(&h.node.pool).await.unwrap();

    let body = json!({ "kind": "transfer_dossier", "recordId": "t1" });
    let (status, first) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/documents/issue")
            .token(&clerk)
            .body(body.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{first}");
    let number = first["number"].as_str().unwrap().to_string();
    assert!(
        number.starts_with("LUZ/") && number.ends_with("/0001"),
        "{number}"
    );
    assert_eq!(first["reprints"], 0);

    let (_, again) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/documents/issue")
            .token(&clerk)
            .body(body),
    )
    .await;
    assert_eq!(
        (
            again["number"].as_str().unwrap(),
            again["reprints"].as_i64().unwrap()
        ),
        (number.as_str(), 1)
    );

    let (_, found) = send(
        &h.router,
        Call::new(
            Method::GET,
            "/api/prisons/documents/issued?kind=transfer_dossier&recordId=t1",
        )
        .token(&clerk),
    )
    .await;
    assert_eq!(found["number"], number.as_str());
    let (_, none) = send(
        &h.router,
        Call::new(
            Method::GET,
            "/api/prisons/documents/issued?kind=transfer_dossier&recordId=zzz",
        )
        .token(&clerk),
    )
    .await;
    assert!(none.is_null());

    let code = first["verification"].as_str().unwrap();
    let (_, ok) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/documents/verify")
            .token(&clerk)
            .body(json!({ "number": number, "code": code })),
    )
    .await;
    assert_eq!(ok["valid"], true);
    let (_, bad) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/documents/verify")
            .token(&clerk)
            .body(json!({ "number": number, "code": "AAAAA-AAAAA" })),
    )
    .await;
    assert_eq!(bad["valid"], false);

    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/documents/issue")
            .token(&admin_only)
            .body(json!({ "kind": "transfer_dossier", "recordId": "t1" })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "an administrator without document access cannot issue"
    );
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/documents/issue")
            .token(&clerk)
            .body(json!({ "kind": "passport", "recordId": "t1" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn only_the_officer_in_charge_attests_and_a_return_is_final() {
    let h = harness().await;
    let oic = bootstrap(&h).await;
    let officer = account(&h, &oic, "OFF-1", "officer").await;

    // A closed period, so the checks can pass: January 2020.
    let (status, generated) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/reports").token(&officer).body(json!({ "kind": "monthly_return", "from": 1577836800000i64, "to": 1580515200000i64 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{generated}");
    let id = generated["id"].as_str().unwrap().to_string();
    assert_eq!(generated["attestedAt"], Value::Null);

    // Anyone who can read reports sees the checks; only the OIC attests or submits.
    let (status, checks) = send(
        &h.router,
        Call::new(Method::GET, &format!("/api/prisons/reports/{id}/checks")).token(&officer),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{checks}");
    assert_eq!(checks["passed"], true, "{checks}");
    assert!(checks["statement"]
        .as_str()
        .unwrap()
        .starts_with("I certify"));
    for action in ["attest", "submit"] {
        let (status, body) = send(
            &h.router,
            Call::new(Method::POST, &format!("/api/prisons/reports/{id}/{action}")).token(&officer),
        )
        .await;
        assert_eq!(
            status,
            StatusCode::FORBIDDEN,
            "an ordinary officer must not {action}: {body}"
        );
    }

    let (status, body) = send(
        &h.router,
        Call::new(Method::POST, &format!("/api/prisons/reports/{id}/submit")).token(&oic),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "not attested yet: {body}"
    );

    let (status, attested) = send(
        &h.router,
        Call::new(Method::POST, &format!("/api/prisons/reports/{id}/attest")).token(&oic),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{attested}");
    assert_eq!(
        (
            attested["attestedByName"].as_str(),
            attested["attestedByBadge"].as_str()
        ),
        (Some("Officer In Charge"), Some("OIC-1"))
    );
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, &format!("/api/prisons/reports/{id}/attest")).token(&oic),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::CONFLICT,
        "attesting twice must be refused"
    );

    // Attested, but this facility is not connected to a Head Office.
    let (status, body) = send(
        &h.router,
        Call::new(Method::POST, &format!("/api/prisons/reports/{id}/submit")).token(&oic),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["code"], "NOT_CONNECTED", "{body}");

    let (_, listed) = send(
        &h.router,
        Call::new(Method::GET, "/api/prisons/reports").token(&officer),
    )
    .await;
    assert_eq!(listed[0]["attestedByName"], "Officer In Charge");
    assert_eq!(listed[0]["submission"], Value::Null);

    // A facility has no received returns to list.
    let (status, _) = send(
        &h.router,
        Call::new(Method::GET, "/api/prisons/returns/received").token(&oic),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn the_estate_is_for_head_office_roles_and_starts_empty_rather_than_zero() {
    let h = harness().await;
    let (status, body) = send(
        &h.router,
        Call::new(Method::POST, "/api/system/onboarding/head-office")
            .body(head_office_body("HQ-001")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let token = body["token"].as_str().unwrap().to_string();

    let (status, estate) = send(
        &h.router,
        Call::new(Method::GET, "/api/hq/estate").token(&token),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{estate}");
    assert_eq!(estate["regions"], json!([]));
    assert_eq!(estate["attention"], json!([]));
    assert_eq!(estate["connectionRequestsWaiting"], 0);
    assert!(
        estate["asOf"].as_i64().unwrap() > 0
            && estate["returnPeriodTo"].as_i64().unwrap()
                > estate["returnPeriodFrom"].as_i64().unwrap()
    );

    // A facility's officer in charge holds no estate permission.
    let facility = harness().await;
    let oic = bootstrap(&facility).await;
    let (status, _) = send(
        &facility.router,
        Call::new(Method::GET, "/api/hq/estate").token(&oic),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn setup_refuses_other_countries_instead_of_applying_uganda_law() {
    let h = harness().await;
    for (country, jurisdiction) in [
        ("Kenya", "ug"),
        ("DR Congo", "ug"),
        ("Kenya", "ke"),
        ("DR Congo", "cd"),
        ("Uganda", "unknown"),
    ] {
        let mut body = setup_body("UP-0142", "{SEQ:4}/{YEAR}");
        body["profile"]["country"] = json!(country);
        body["profile"]["jurisdiction"] = json!(jurisdiction);
        let (status, result) = send(
            &h.router,
            Call::new(Method::POST, "/api/system/onboarding/facility").body(body),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{result}");
        let (_, state) = send(&h.router, Call::new(Method::GET, "/api/system/state")).await;
        assert_eq!(
            state["bootstrap"], true,
            "a refused setup must not initialise the facility"
        );
    }
    let mut body = setup_body("UP-0142", "{SEQ:4}/{YEAR}");
    body["profile"]
        .as_object_mut()
        .unwrap()
        .remove("jurisdiction");
    body["profile"].as_object_mut().unwrap().remove("country");
    let (status, result) = send(
        &h.router,
        Call::new(Method::POST, "/api/system/onboarding/facility").body(body),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{result}");
    let token = result["token"].as_str().unwrap();
    let (_, profile) = send(
        &h.router,
        Call::new(Method::GET, "/api/prisons/facility").token(token),
    )
    .await;
    assert_eq!(profile["jurisdiction"], "ug");
    assert_eq!(profile["country"], "Uganda");
}

#[tokio::test]
async fn unsupported_stored_jurisdiction_cannot_compute_uganda_custody_dates() {
    let h = harness().await;
    for (jurisdiction, country) in [("cd", "DR Congo"), ("ke", "Kenya"), ("ug", "Kenya")] {
        sqlx::query(
            "UPDATE facility_profile SET jurisdiction = ?, country = ? WHERE id = 'default'",
        )
        .bind(jurisdiction)
        .bind(country)
        .execute(&h.node.pool)
        .await
        .unwrap();
        assert!(crate::domain::legal::overview(&h.node.pool).await.is_err());
        assert!(crate::domain::obligations::derive(&h.node.pool, 0)
            .await
            .is_err());
    }
}

#[tokio::test]
async fn full_protection_asks_the_authenticator_code_and_the_old_login_is_closed() {
    let h = harness().await;
    // Setup refuses a wrong code, so a key that was never linked cannot be used.
    let (_, factor) = send(
        &h.router,
        Call::new(Method::POST, "/api/system/second-factor")
            .body(json!({ "account": "Officer In Charge" })),
    )
    .await;
    let key = factor["secret"].as_str().unwrap().to_string();
    let mut body = setup_body("UP-0200", "{SEQ:4}/{YEAR}");
    body["authMode"] = json!("full");
    body["admin"]["secondFactor"] = json!({ "secret": key, "code": "000000" });
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/system/onboarding/facility").body(body.clone()),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::BAD_REQUEST,
        "a wrong code must not finish setup"
    );

    body["admin"]["secondFactor"] =
        json!({ "secret": key, "code": crate::domain::totp::current_code(&key) });
    body["people"] = json!([{ "badgeNumber": "UP-0201", "name": "Warder Atim", "password": "another-horse", "role": "officer" }]);
    let (status, result) = send(
        &h.router,
        Call::new(Method::POST, "/api/system/onboarding/facility").body(body),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{result}");

    // The older badge-and-password route no longer opens a session.
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/auth/login")
            .body(json!({ "badgeNumber": "UP-0200", "password": "correct-horse" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (_, people) = send(&h.router, Call::new(Method::GET, "/api/auth/people")).await;
    let people = people.as_array().unwrap();
    assert_eq!(people.len(), 2);
    let admin_id = people
        .iter()
        .find(|p| p["name"] == "Officer In Charge")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let atim = people.iter().find(|p| p["name"] == "Warder Atim").unwrap();
    assert_eq!(atim["needsEnrolment"], true);
    let atim_id = atim["id"].as_str().unwrap().to_string();

    // Right password, no code: asked for the code. Wrong password: refused.
    let (_, ask) = send(
        &h.router,
        Call::new(Method::POST, "/api/auth/shared-sign-in")
            .body(json!({ "staffId": admin_id, "secret": "correct-horse" })),
    )
    .await;
    assert_eq!(ask["status"], "code");
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/auth/shared-sign-in")
            .body(json!({ "staffId": admin_id, "secret": "wrong-horse-x" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/auth/shared-sign-in")
            .body(json!({ "staffId": admin_id, "secret": "correct-horse", "code": "000000" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, ok) = send(&h.router, Call::new(Method::POST, "/api/auth/shared-sign-in").body(json!({ "staffId": admin_id, "secret": "correct-horse", "code": crate::domain::totp::current_code(&key) }))).await;
    assert_eq!(status, StatusCode::OK, "{ok}");
    assert!(ok["session"]["token"].as_str().is_some());

    // A person with no key yet is shown one on first sign-in, then links it with a code.
    let (_, enrol) = send(
        &h.router,
        Call::new(Method::POST, "/api/auth/shared-sign-in")
            .body(json!({ "staffId": atim_id, "secret": "another-horse" })),
    )
    .await;
    assert_eq!(enrol["status"], "enrol");
    let new_key = enrol["enrolment"]["secret"].as_str().unwrap().to_string();
    let (status, ok) = send(&h.router, Call::new(Method::POST, "/api/auth/shared-sign-in").body(json!({ "staffId": atim_id, "secret": "another-horse", "enrolSecret": new_key, "code": crate::domain::totp::current_code(&new_key) }))).await;
    assert_eq!(status, StatusCode::OK, "{ok}");
}

#[tokio::test]
async fn moving_from_pins_to_passwords_needs_a_real_password_and_retires_old_pins() {
    let h = harness().await;
    let (status, setup) = send(
        &h.router,
        Call::new(Method::POST, "/api/system/onboarding/facility").body({
            let mut b = setup_body("UP-0300", "{SEQ:4}/{YEAR}");
            b["admin"]["password"] = json!("246810");
            b
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{setup}");
    let token = setup["token"].as_str().unwrap().to_string();
    let policy = |mode: &str, secret: Option<&str>| {
        let mut b = json!({ "mode": mode, "idleTimeoutMinutes": 240, "absoluteLifetimeHours": 12 });
        if let Some(s) = secret {
            b["adminSecret"] = json!(s);
        }
        b
    };
    // No new password for the administrator: refused, so nobody is locked out.
    let (status, _) = send(
        &h.router,
        Call::new(Method::PUT, "/api/system/auth-policy")
            .token(&token)
            .body(policy("password", None)),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, body) = send(
        &h.router,
        Call::new(Method::PUT, "/api/system/auth-policy")
            .token(&token)
            .body(policy("password", Some("a-real-password-1"))),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // The old PIN no longer signs in; the new password does.
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/auth/login")
            .body(json!({ "badgeNumber": "UP-0300", "password": "246810" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/auth/login")
            .body(json!({ "badgeNumber": "UP-0300", "password": "a-real-password-1" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn a_workstation_signs_in_with_the_authenticator_code_and_the_session_stays_bound_to_it() {
    let h = harness().await;
    let admin = bootstrap(&h).await;
    let key = crate::domain::totp::enrol("Test", "OIC").unwrap().secret;
    sqlx::query("UPDATE officers SET totp_secret = ? WHERE badge_number = 'OIC-1'")
        .bind(&key)
        .execute(&h.node.pool)
        .await
        .unwrap();
    sqlx::query("UPDATE auth_policy SET mode = 'full'")
        .execute(&h.node.pool)
        .await
        .unwrap();

    let (_, code) = send(
        &h.router,
        Call::new(Method::POST, "/api/auth/devices/enrolment-codes")
            .token(&admin)
            .body(json!({ "label": "Registry PC" })),
    )
    .await;
    let (_, enrolled) = send(
        &h.router,
        Call::new(Method::POST, "/api/auth/devices/enrol")
            .ingress(Ingress::Lan)
            .body(json!({ "code": code["code"] })),
    )
    .await;
    let device = enrolled["deviceToken"].as_str().unwrap().to_string();

    // Not an enrolled workstation: no list of people, no sign-in.
    let (status, _) = send(
        &h.router,
        Call::new(Method::GET, "/api/auth/people").ingress(Ingress::Lan),
    )
    .await;
    assert_ne!(status, StatusCode::OK);

    let (status, people) = send(
        &h.router,
        Call::new(Method::GET, "/api/auth/people")
            .ingress(Ingress::Lan)
            .device(&device),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let id = people[0]["id"].as_str().unwrap().to_string();

    let call = |extra: Value| {
        let mut b = json!({ "staffId": id, "secret": "correct-horse" });
        b.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        b
    };
    let (_, ask) = send(
        &h.router,
        Call::new(Method::POST, "/api/auth/shared-sign-in")
            .ingress(Ingress::Lan)
            .device(&device)
            .body(call(json!({}))),
    )
    .await;
    assert_eq!(ask["status"], "code");
    let (status, ok) = send(
        &h.router,
        Call::new(Method::POST, "/api/auth/shared-sign-in")
            .ingress(Ingress::Lan)
            .device(&device)
            .body(call(
                json!({ "code": crate::domain::totp::current_code(&key) }),
            )),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{ok}");
    let token = ok["session"]["token"].as_str().unwrap().to_string();

    let (status, _) = send(
        &h.router,
        Call::new(Method::GET, "/api/prisons/prisoners")
            .ingress(Ingress::Lan)
            .device(&device)
            .token(&token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = send(
        &h.router,
        Call::new(Method::GET, "/api/prisons/prisoners")
            .ingress(Ingress::Lan)
            .token(&token),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNAUTHORIZED,
        "the session is bound to the workstation"
    );
}

#[tokio::test]
async fn the_gate_records_court_trips_and_the_count_reconciles_against_the_register() {
    let h = harness().await;
    let oic = bootstrap(&h).await;
    let records = account(&h, &oic, "REC-1", "records").await;
    let gate = account(&h, &oic, "GATE-1", "gate").await;
    let officer = account(&h, &oic, "OFF-1", "officer").await;

    let (_, created) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/receptions")
            .token(&records)
            .body(reception_body(json!([]))),
    )
    .await;
    let id = created["prisoner"]["id"].as_str().unwrap().to_string();
    let now = chrono::Utc::now().timestamp_millis();

    // Unconvicted prisoners are kept apart from convicted ones: a convicted ward refuses them.
    let (_, ward) = send(&h.router, Call::new(Method::POST, "/api/prisons/accommodation").token(&officer).body(json!({ "name": "Convicted ward", "kind": "ward", "holds": "convicted", "capacity": 40 }))).await;
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/accommodation/place")
            .token(&officer)
            .body(json!({ "prisonerId": id, "unitId": ward["id"] })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "a remand prisoner cannot be placed with convicted prisoners"
    );
    let (_, remand_ward) = send(&h.router, Call::new(Method::POST, "/api/prisons/accommodation").token(&officer).body(json!({ "name": "Remand ward", "kind": "ward", "holds": "unconvicted", "capacity": 40 }))).await;
    let (status, body) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/accommodation/place")
            .token(&officer)
            .body(json!({ "prisonerId": id, "unitId": remand_ward["id"] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // A court production is an order; leaving and returning are separate facts and custody never changes.
    let (_, production) = send(&h.router, Call::new(Method::POST, "/api/prisons/court-productions").token(&records).body(json!({ "prisonerId": id, "productionDate": now + 86_400_000, "productionMethod": "physical" }))).await;
    let bare = production["id"].as_str().unwrap().to_string();
    let (_, production) = send(&h.router, Call::new(Method::POST, "/api/prisons/court-productions").token(&records).body(json!({ "prisonerId": id, "courtReference": "CRB 114/2026", "productionDate": now + 86_400_000, "productionMethod": "physical" }))).await;
    let pid = production["id"].as_str().unwrap().to_string();
    let (status, _) = send(
        &h.router,
        Call::new(
            Method::POST,
            &format!("/api/prisons/court-productions/{pid}/return"),
        )
        .token(&gate)
        .body(json!({})),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::CONFLICT,
        "nobody can come back who did not leave"
    );
    let (status, _) = send(
        &h.router,
        Call::new(
            Method::POST,
            &format!("/api/prisons/court-productions/{pid}/depart"),
        )
        .token(&records),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "records orders the trip; the gate lets the person out"
    );
    // Missing particulars are an indication, never a block: the officer records them from the paperwork in hand.
    let (status, body) = send(
        &h.router,
        Call::new(
            Method::POST,
            &format!("/api/prisons/court-productions/{bare}/depart"),
        )
        .token(&gate),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "missing particulars never block the gate: {body}"
    );
    let (status, body) = send(
        &h.router,
        Call::new(
            Method::POST,
            &format!("/api/prisons/court-productions/{bare}/return"),
        )
        .token(&gate)
        .body(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = send(
        &h.router,
        Call::new(
            Method::POST,
            &format!("/api/prisons/court-productions/{bare}/particulars"),
        )
        .token(&gate)
        .body(json!({ "courtReference": "CRB 114/2026" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["courtReference"], "CRB 114/2026");
    let (status, _) = send(
        &h.router,
        Call::new(
            Method::POST,
            &format!("/api/prisons/court-productions/{bare}/particulars"),
        )
        .token(&records)
        .body(json!({ "courtReference": "CRB 114/2026 (corrected)" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    // There is no second approval step any more.
    let (status, _) = send(
        &h.router,
        Call::new(
            Method::POST,
            &format!("/api/prisons/court-productions/{pid}/authorise"),
        )
        .token(&records),
    )
    .await;
    assert!(
        status == StatusCode::NOT_FOUND || status == StatusCode::METHOD_NOT_ALLOWED,
        "the authorise step is gone, got {status}"
    );
    let (status, body) = send(
        &h.router,
        Call::new(
            Method::POST,
            &format!("/api/prisons/court-productions/{pid}/depart"),
        )
        .token(&gate),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, _) = send(
        &h.router,
        Call::new(
            Method::POST,
            &format!("/api/prisons/court-productions/{pid}/depart"),
        )
        .token(&gate),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (_, prisoner) = send(
        &h.router,
        Call::new(Method::GET, &format!("/api/prisons/prisoners/{id}")).token(&gate),
    )
    .await;
    assert_eq!(
        prisoner["currentStatus"], "in_custody",
        "temporary absence is not release"
    );

    // The register expects nobody in the ward while they are at court; a count of 0 reconciles, a count of 1 does not.
    let (_, out) = send(
        &h.router,
        Call::new(Method::GET, "/api/prisons/gate/out-at-court").token(&gate),
    )
    .await;
    assert_eq!(out.as_array().unwrap().len(), 1);
    let unit = remand_ward["id"].clone();
    let (status, count) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/counts")
            .token(&officer)
            .body(json!({ "kind": "lock_up", "entries": [{ "unitId": unit, "counted": 1 }] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{count}");
    assert_eq!(count["difference"], 1);
    let cid = count["id"].as_str().unwrap().to_string();
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, &format!("/api/prisons/counts/{cid}/review"))
            .token(&officer)
            .body(json!({})),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "only a supervisor signs off a count"
    );
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, &format!("/api/prisons/counts/{cid}/review"))
            .token(&oic)
            .body(json!({})),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "a difference needs a note"
    );
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, &format!("/api/prisons/counts/{cid}/review"))
            .token(&oic)
            .body(json!({ "note": "Recounted" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = send(
        &h.router,
        Call::new(
            Method::POST,
            &format!("/api/prisons/court-productions/{pid}/return"),
        )
        .token(&gate)
        .body(json!({ "note": "Remanded to next date" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_, out) = send(
        &h.router,
        Call::new(Method::GET, "/api/prisons/gate/out-at-court").token(&gate),
    )
    .await;
    assert!(out.as_array().unwrap().is_empty());
}

#[tokio::test]
async fn a_production_date_arriving_never_records_that_the_person_was_produced() {
    let h = harness().await;
    let oic = bootstrap(&h).await;
    let records = account(&h, &oic, "REC-2", "records").await;
    let gate = account(&h, &oic, "GATE-2", "gate").await;
    let (_, created) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/receptions")
            .token(&records)
            .body(reception_body(json!([]))),
    )
    .await;
    let id = created["prisoner"]["id"].as_str().unwrap().to_string();
    let now = chrono::Utc::now().timestamp_millis();

    // Booked for an hour ago: still only scheduled. Nothing shows that anyone attended.
    let (_, p) = send(&h.router, Call::new(Method::POST, "/api/prisons/court-productions").token(&records).body(json!({ "prisonerId": id, "courtReference": "CRB 201/2026", "productionDate": now - 3_600_000, "productionMethod": "physical" }))).await;
    assert_eq!(p["state"], "scheduled");
    let pid = p["id"].as_str().unwrap().to_string();
    let (_, today) = send(
        &h.router,
        Call::new(Method::GET, "/api/prisons/today").token(&oic),
    )
    .await;
    assert_eq!(
        today["station"]["courtAttention"], 1,
        "a date that has passed needs attention"
    );

    // The court cannot have heard a person who never left.
    let (status, _) = send(
        &h.router,
        Call::new(
            Method::PUT,
            &format!("/api/prisons/court-productions/{pid}/outcome"),
        )
        .token(&records)
        .body(json!({ "outcome": "remanded", "nextDate": now + 14 * 86_400_000 })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    // Not produced needs a reason, and the gate cannot record outcomes.
    let (status, _) = send(
        &h.router,
        Call::new(
            Method::PUT,
            &format!("/api/prisons/court-productions/{pid}/outcome"),
        )
        .token(&records)
        .body(json!({ "outcome": "not_produced" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = send(
        &h.router,
        Call::new(
            Method::PUT,
            &format!("/api/prisons/court-productions/{pid}/outcome"),
        )
        .token(&gate)
        .body(json!({ "outcome": "not_produced", "reason": "unwell" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Left, appeared, outcome, back: each recorded when it happens, by whom.
    let (status, out) = send(
        &h.router,
        Call::new(
            Method::POST,
            &format!("/api/prisons/court-productions/{pid}/depart"),
        )
        .token(&gate),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{out}");
    assert_eq!(out["state"], "scheduled", "left, but not yet heard");
    let (status, res) = send(
        &h.router,
        Call::new(
            Method::PUT,
            &format!("/api/prisons/court-productions/{pid}/outcome"),
        )
        .token(&records)
        .body(json!({ "outcome": "remanded", "nextDate": now + 14 * 86_400_000 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{res}");
    assert_eq!(res["production"]["state"], "produced");
    assert!(res["production"]["attendedAt"].is_number());
    assert!(
        res["production"]["returnedAt"].is_null(),
        "the outcome does not bring the person back"
    );
    let (_, out) = send(
        &h.router,
        Call::new(Method::GET, "/api/prisons/gate/out-at-court").token(&gate),
    )
    .await;
    assert_eq!(
        out.as_array().unwrap().len(),
        1,
        "still out until the gate records the return"
    );
    let (_, prisoner) = send(
        &h.router,
        Call::new(Method::GET, &format!("/api/prisons/prisoners/{id}")).token(&gate),
    )
    .await;
    assert_eq!(prisoner["currentStatus"], "in_custody");
    let (status, _) = send(
        &h.router,
        Call::new(
            Method::POST,
            &format!("/api/prisons/court-productions/{pid}/return"),
        )
        .token(&gate)
        .body(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
}

/// The marking statement of migration 0310, run over rows as the old behaviour left them.
async fn mark_legacy(pool: &sqlx::SqlitePool) {
    let sql = include_str!("../../migrations/0310_court_production_facts.sql");
    let update = &sql[sql.find("UPDATE court_productions").unwrap()..];
    sqlx::query(update).execute(pool).await.unwrap();
}

#[tokio::test]
async fn old_produced_records_are_kept_flagged_and_reconciled_one_at_a_time_without_inventing_outcomes(
) {
    let h = harness().await;
    let oic = bootstrap(&h).await;
    let records = account(&h, &oic, "REC-3", "records").await;
    let officer = account(&h, &oic, "OFF-3", "officer").await;
    let (_, created) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/receptions")
            .token(&records)
            .body(reception_body(json!([]))),
    )
    .await;
    let id = created["prisoner"]["id"].as_str().unwrap().to_string();
    let day = 86_400_000_i64;
    let now = chrono::Utc::now().timestamp_millis();

    // As the old behaviour left them: one with the court's outcome behind it, two with nothing.
    for (cid, date, outcome) in [
        ("old-confirmed", now - 40 * day, Some("remanded")),
        ("old-unbacked-a", now - 30 * day, None),
        ("old-unbacked-b", now - 20 * day, None),
    ] {
        sqlx::query("INSERT INTO court_productions (id, prisoner_id, production_date, production_method, state, outcome) VALUES (?, ?, ?, 'physical', 'produced', ?)")
            .bind(cid).bind(&id).bind(date).bind(outcome).execute(&h.node.pool).await.unwrap();
    }
    mark_legacy(&h.node.pool).await;

    // Nothing was rewritten: states and dates are as they were. Only the unbacked ones carry the flag.
    let rows: Vec<(String, String, i64, Option<String>)> = sqlx::query_as("SELECT id, state, production_date, verification FROM court_productions WHERE id LIKE 'old-%' ORDER BY id").fetch_all(&h.node.pool).await.unwrap();
    assert_eq!(
        rows[0],
        (
            "old-confirmed".into(),
            "produced".into(),
            now - 40 * day,
            None
        )
    );
    assert_eq!(rows[1].1, "produced");
    assert_eq!(rows[1].3.as_deref(), Some("unverified"));
    assert_eq!(rows[2].3.as_deref(), Some("unverified"));

    // They are not new court work: nothing needs attention, and today's picture counts them apart.
    let (_, today) = send(
        &h.router,
        Call::new(Method::GET, "/api/prisons/today").token(&oic),
    )
    .await;
    assert_eq!(today["station"]["courtAttention"], 0);
    assert_eq!(today["station"]["courtUnverified"], 2);
    // The register keeps the latest appearance date, and says it is unverified.
    let (_, remand) = send(
        &h.router,
        Call::new(Method::GET, "/api/prisons/remand").token(&records),
    )
    .await;
    assert_eq!(remand[0]["lastProducedAt"], now - 20 * day);
    assert_eq!(remand[0]["lastProducedUnverified"], true);

    // Only an authorised officer reconciles; a custodial officer cannot even list them.
    let (status, _) = send(
        &h.router,
        Call::new(Method::GET, "/api/prisons/court-productions/unverified").token(&officer),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, list) = send(
        &h.router,
        Call::new(Method::GET, "/api/prisons/court-productions/unverified").token(&records),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list.as_array().unwrap().len(), 2);

    // The paperwork must be named; no court outcome is asked for.
    let (status, _) = send(
        &h.router,
        Call::new(
            Method::POST,
            "/api/prisons/court-productions/old-unbacked-a/verify",
        )
        .token(&records)
        .body(json!({ "finding": "confirmed", "basis": "court_register" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, ok) = send(&h.router, Call::new(Method::POST, "/api/prisons/court-productions/old-unbacked-a/verify").token(&records).body(json!({ "finding": "confirmed", "basis": "court_register", "reference": "Register p.14" }))).await;
    assert_eq!(status, StatusCode::OK, "{ok}");
    assert_eq!(ok["verification"], "confirmed");
    assert_eq!(ok["state"], "produced");
    assert!(
        ok["outcome"].is_null(),
        "clearing the flag does not invent an outcome"
    );
    assert_eq!(ok["verifiedBy"], ok["verifiedBy"]);
    let (status, ok) = send(&h.router, Call::new(Method::POST, "/api/prisons/court-productions/old-unbacked-b/verify").token(&oic).body(json!({ "finding": "did_not_appear", "basis": "court_order", "reference": "CM/55", "note": "Court did not sit that day" }))).await;
    assert_eq!(status, StatusCode::OK, "{ok}");
    assert_eq!(ok["state"], "not_produced");
    // Done already: no second reconciliation, and the original is in the audit trail.
    let (status, _) = send(
        &h.router,
        Call::new(
            Method::POST,
            "/api/prisons/court-productions/old-unbacked-b/verify",
        )
        .token(&oic)
        .body(json!({ "finding": "confirmed", "basis": "other", "note": "x" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    let audited: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'court.history_verified'",
    )
    .fetch_one(&h.node.pool)
    .await
    .unwrap();
    assert_eq!(audited, 2);
    let (_, today) = send(
        &h.router,
        Call::new(Method::GET, "/api/prisons/today").token(&oic),
    )
    .await;
    assert_eq!(today["station"]["courtUnverified"], 0);
}

#[tokio::test]
async fn todays_and_overdue_productions_are_scheduled_work_never_history_to_verify() {
    let h = harness().await;
    let oic = bootstrap(&h).await;
    let records = account(&h, &oic, "REC-4", "records").await;
    let (_, created) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/receptions")
            .token(&records)
            .body(reception_body(json!([]))),
    )
    .await;
    let id = created["prisoner"]["id"].as_str().unwrap().to_string();
    let now = chrono::Utc::now().timestamp_millis();
    for date in [now - 3_600_000, now - 5 * 86_400_000] {
        let (_, p) = send(&h.router, Call::new(Method::POST, "/api/prisons/court-productions").token(&records).body(json!({ "prisonerId": id, "productionDate": date, "productionMethod": "physical" }))).await;
        assert_eq!(p["state"], "scheduled");
        assert!(p["verification"].is_null());
    }
    mark_legacy(&h.node.pool).await; // the marking never touches scheduled rows
    let (_, today) = send(
        &h.router,
        Call::new(Method::GET, "/api/prisons/today").token(&oic),
    )
    .await;
    assert_eq!(today["station"]["courtAttention"], 2);
    assert_eq!(today["station"]["courtUnverified"], 0);
}

#[tokio::test]
async fn the_remand_backfill_takes_the_earliest_warrant_date_marks_it_unverified_and_never_uses_admission(
) {
    let h = harness().await;
    let oic = bootstrap(&h).await;
    let records = account(&h, &oic, "REC-5", "records").await;
    let day = 86_400_000_i64;
    let now = chrono::Utc::now().timestamp_millis();
    let issued = now - 90 * day;

    let mut with_date = reception_body(json!([]));
    with_date["instrument"]["issuedOn"] = json!(issued);
    with_date["person"]["lastName"] = json!("Withdate");
    let mut without_date = reception_body(json!([]));
    without_date["instrument"]["issuedOn"] = Value::Null;
    without_date["person"]["lastName"] = json!("Nodate");
    for body in [with_date, without_date] {
        let (status, r) = send(
            &h.router,
            Call::new(Method::POST, "/api/prisons/receptions")
                .token(&records)
                .body(body),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{r}");
    }
    // Put the data back as it was before 0290 ran, then run the migration's own backfill statement.
    sqlx::query("DELETE FROM remand_proceedings")
        .execute(&h.node.pool)
        .await
        .unwrap();
    let sql = include_str!("../../migrations/0290_remand_proceedings.sql");
    sqlx::query(&sql[sql.find("INSERT INTO remand_proceedings").unwrap()..])
        .execute(&h.node.pool)
        .await
        .unwrap();

    let rows: Vec<(String, Option<i64>, Option<String>, bool)> = sqlx::query_as(
        "SELECT p.last_name, r.first_remand_on, r.first_remand_basis, r.first_remand_verified FROM remand_proceedings r JOIN prisoners p ON p.id = r.prisoner_id ORDER BY p.last_name",
    )
    .fetch_all(&h.node.pool)
    .await
    .unwrap();
    assert_eq!(
        rows.len(),
        2,
        "one proceeding per unconvicted prisoner in custody"
    );
    assert_eq!(rows[0].0, "Nodate");
    assert_eq!(
        (rows[0].1, rows[0].2.clone(), rows[0].3),
        (None, None, false),
        "no warrant date on file: nothing is invented, not even the admission date"
    );
    assert_eq!(rows[1].1, Some(issued));
    assert_eq!(rows[1].2.as_deref(), Some("earliest_warrant_on_file"));
    assert!(!rows[1].3, "a backfilled date is never marked verified");
    let admitted_dates: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM remand_proceedings r JOIN prisoners p ON p.id = r.prisoner_id WHERE r.first_remand_on = p.admitted_at").fetch_one(&h.node.pool).await.unwrap();
    assert_eq!(admitted_dates, 0);
}

#[tokio::test]
async fn reception_places_in_a_lawful_ward_keeps_cash_and_receives_a_clerical_error_for_correction()
{
    let h = harness().await;
    let oic = bootstrap(&h).await;
    let records = account(&h, &oic, "REC-6", "records").await;
    let (_, ward) = send(&h.router, Call::new(Method::POST, "/api/prisons/accommodation").token(&oic).body(json!({ "name": "Convicted ward", "kind": "ward", "holds": "convicted", "capacity": 40 }))).await;
    let (_, remand_ward) = send(&h.router, Call::new(Method::POST, "/api/prisons/accommodation").token(&oic).body(json!({ "name": "Remand ward", "kind": "ward", "holds": "unconvicted", "capacity": 40 }))).await;

    // A remand prisoner cannot be received into the convicted ward: the whole reception is refused, nothing half-saved.
    let mut body = reception_body(json!(["Belt"]));
    body["placementUnitId"] = ward["id"].clone();
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/receptions")
            .token(&records)
            .body(body),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let held: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM prisoners")
        .fetch_one(&h.node.pool)
        .await
        .unwrap();
    assert_eq!(held, 0);

    // A clerical error on the warrant (s.58(4)) is received for correction, not refused; it needs the error described.
    let mut body = reception_body(json!(["Belt"]));
    body["placementUnitId"] = remand_ward["id"].clone();
    body["cash"] = json!({ "currency": "UGX", "amount": "45000" });
    body["decision"] = json!("accept_rectify");
    let (status, _) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/receptions")
            .token(&records)
            .body(body.clone()),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "the error must be described"
    );
    body["instrument"]["verificationNote"] =
        json!("Surname spelt Ssemwogerere on the warrant, Semwogerere on the charge sheet");
    let (status, r) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/receptions")
            .token(&records)
            .body(body),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{r}");
    let id = r["prisoner"]["id"].as_str().unwrap().to_string();
    assert_eq!(r["prisoner"]["currentLocation"], "Remand ward");
    let (_, file) = send(
        &h.router,
        Call::new(Method::GET, &format!("/api/prisons/prisoners/{id}/file")).token(&records),
    )
    .await;
    assert_eq!(file["instruments"][0]["status"], "rectification_pending");
    assert_eq!(file["prisoner"]["documentsPending"], true);
    let property: Vec<String> = sqlx::query_scalar(
        "SELECT description FROM property_records WHERE prisoner_id = ? ORDER BY description",
    )
    .bind(&id)
    .fetch_all(&h.node.pool)
    .await
    .unwrap();
    assert_eq!(
        property,
        vec!["Belt".to_string(), "Cash: UGX 45000".to_string()]
    );
}

/// Two remand proceedings are recorded as active for one person. Nothing but a recorded end clears either: not a typed
/// reason, not the Officer in Charge's password. Uncertainty keeps the authority active and says so.
#[tokio::test]
async fn an_active_detention_authority_ends_only_by_recording_what_ended_it() {
    let h = harness().await;
    let admin = bootstrap(&h).await;
    let records = account(&h, &admin, "REC-1", "records").await;
    let (_, created) = send(
        &h.router,
        Call::new(Method::POST, "/api/prisons/receptions")
            .token(&records)
            .body(reception_body(json!([]))),
    )
    .await;
    let id = created["prisoner"]["id"].as_str().unwrap().to_string();
    let now = chrono::Utc::now().timestamp_millis();
    // A second proceeding, and an administrative paper still missing: the paper must never be what holds them.
    sqlx::query("INSERT INTO remand_proceedings (id, prisoner_id, offence) VALUES ('rp-second', ?, 'Second charge')")
        .bind(&id)
        .execute(&h.node.pool)
        .await
        .unwrap();
    sqlx::query("UPDATE prisoners SET documents_pending = 1, pending_document_type = 'commitment' WHERE id = ?")
        .bind(&id)
        .execute(&h.node.pool)
        .await
        .unwrap();
    let first: String = sqlx::query_scalar(
        "SELECT id FROM remand_proceedings WHERE prisoner_id = ? AND id <> 'rp-second'",
    )
    .bind(&id)
    .fetch_one(&h.node.pool)
    .await
    .unwrap();
    let order = |exception: Value| json!({ "prisonerId": id, "releaseType": "bail", "releasedAt": now, "orderedBy": "Court", "exception": exception });
    let try_authorise = |exception: Value| {
        let (router, token, body) = (h.router.clone(), records.clone(), order(exception));
        async move {
            send(
                &router,
                Call::new(Method::POST, "/api/prisons/discharge-orders")
                    .token(&token)
                    .body(body),
            )
            .await
        }
    };
    let event = |body: Value| {
        let (router, token) = (h.router.clone(), admin.clone());
        async move {
            send(
                &router,
                Call::new(Method::POST, "/api/prisons/authorities/event")
                    .token(&token)
                    .body(body),
            )
            .await
        }
    };

    // Two active authorities: blocked, and the actual authorities are listed.
    let (status, body) = try_authorise(Value::Null).await;
    assert_eq!(
        (status, body["code"].as_str()),
        (StatusCode::CONFLICT, Some("DISCHARGE_GATES_UNMET"))
    );
    let (_, assessment) = send(
        &h.router,
        Call::new(
            Method::GET,
            &format!("/api/prisons/prisoners/{id}/discharge-check"),
        )
        .token(&records),
    )
    .await;
    assert_eq!(assessment["authorities"].as_array().unwrap().len(), 2);
    assert!(assessment["gates"]
        .as_array()
        .unwrap()
        .iter()
        .any(|g| g["key"] == "other_authority" && g["blocking"] == true));
    // The missing administrative document is only a warning.
    assert!(assessment["gates"]
        .as_array()
        .unwrap()
        .iter()
        .any(|g| g["key"] == "documents_pending" && g["blocking"] == false));

    // A typed reason with the Officer in Charge's own credentials does not dismiss it.
    let oic = json!({ "reason": "Other order has ended", "authoriser": { "badgeNumber": "OIC-1", "password": "correct-horse" } });
    let (status, body) = try_authorise(oic).await;
    assert_eq!(
        (status, body["code"].as_str()),
        (StatusCode::CONFLICT, Some("DISCHARGE_GATES_UNMET")),
        "{body}"
    );

    // Nothing is recorded without a date, a basis and its support; a future date is refused.
    let bad = |extra: Value| {
        let mut b = json!({ "authorityKind": "proceeding", "authorityId": "rp-second", "event": "ended", "basis": "court_order", "eventOn": now, "reference": "CO/9/2026", "documentForm": "paper" });
        for (k, v) in extra.as_object().unwrap() {
            b[k] = v.clone();
        }
        b
    };
    for body in [
        bad(json!({ "reference": null })),
        bad(json!({ "eventOn": null })),
        bad(json!({ "basis": "because" })),
        bad(json!({ "eventOn": now + 10 * 86_400_000_i64 })),
    ] {
        let (status, _) = event(body).await;
        assert_ne!(status, StatusCode::NO_CONTENT);
    }

    // Uncertainty: asked for clarification. The authority stays active and the indication shows.
    let (status, _) = event(json!({ "authorityKind": "proceeding", "authorityId": "rp-second", "event": "clarification_requested", "note": "Court file says bail, warrant says remand" })).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, assessment) = send(
        &h.router,
        Call::new(
            Method::GET,
            &format!("/api/prisons/prisoners/{id}/discharge-check"),
        )
        .token(&records),
    )
    .await;
    assert_eq!(
        assessment["authorities"].as_array().unwrap().len(),
        2,
        "uncertainty is not an end"
    );
    assert!(assessment["authorities"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a["clarification"].is_string()));

    // The second authority was recorded in error: end it with the reason, date and document (electronic is as good as paper).
    let (status, _) = event(bad(
        json!({ "basis": "recorded_in_error", "documentForm": "electronic" }),
    ))
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = event(bad(json!({}))).await;
    assert_eq!(status, StatusCode::CONFLICT, "its end is already on record");
    // The proceeding itself is kept, not deleted, and the event names the officer and the real date.
    let kept: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM remand_proceedings WHERE id = 'rp-second' AND closed_on IS NOT NULL",
    )
    .fetch_one(&h.node.pool)
    .await
    .unwrap();
    assert_eq!(kept, 1);
    let (who, on): (String, i64) = sqlx::query_as("SELECT recorded_by, event_on FROM authority_events WHERE authority_id = 'rp-second' AND event = 'ended'")
        .fetch_one(&h.node.pool).await.unwrap();
    assert!(!who.is_empty() && on == now);
    let audited: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM audit_log WHERE action = 'authority.ended'")
            .fetch_one(&h.node.pool)
            .await
            .unwrap();
    assert_eq!(audited, 1);

    // One authority left: the discharge proceeds, with the administrative paper still missing.
    let (status, body) = try_authorise(Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // Ending the last one as well leaves no authority at all, and the first is still on record, not erased.
    let (status, _) = event(json!({ "authorityKind": "proceeding", "authorityId": first, "event": "ended", "basis": "court_order", "eventOn": now, "note": "Bail order read out in court" })).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, assessment) = send(
        &h.router,
        Call::new(
            Method::GET,
            &format!("/api/prisons/prisoners/{id}/discharge-check"),
        )
        .token(&records),
    )
    .await;
    assert_eq!(assessment["authorities"].as_array().unwrap().len(), 0);
    assert_eq!(assessment["blocked"], false);
}
