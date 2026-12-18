//! Integration tests for GĐ1 couple planning (features #15-#34) through
//! the real router with an in-memory store.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use std::sync::Arc;
use tower::ServiceExt;
use wedding_hub_backend::cache::memory_cache;
use wedding_hub_backend::config::AppConfig;
use wedding_hub_backend::store::{MemoryStore, SharedStore};
use wedding_hub_backend::{build_app, AppState};

fn test_app() -> Router {
    let store: SharedStore = Arc::new(MemoryStore::new());
    build_app(AppState {
        config: Arc::new(AppConfig::for_tests()),
        store,
        cache: memory_cache(),
    })
}

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    let request = match body {
        Some(body) => builder
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .expect("request builds"),
        None => builder.body(Body::empty()).expect("request builds"),
    };
    let response = app.clone().oneshot(request).await.expect("app responds");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body reads");
    let value: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, value)
}

async fn register(app: &Router, email: &str) -> String {
    let (status, body) = call(
        app,
        "POST",
        "/api/v1/auth/register",
        None,
        Some(json!({
            "email": email,
            "password": "Matkhau123",
            "displayName": "Người Dùng Thử",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "register: {body}");
    body["data"]["accessToken"]
        .as_str()
        .expect("access token")
        .to_owned()
}

async fn create_project(app: &Router, token: &str) -> String {
    let (status, body) = call(
        app,
        "POST",
        "/api/v1/wedding-projects",
        Some(token),
        Some(json!({
            "title": "Đám cưới An và Bình",
            "groomName": "An",
            "brideName": "Bình",
            "weddingDate": "2026-12-20",
            "region": "mien-bac",
            "religion": "khong",
            "scale": "vua",
            "budgetTotal": 300_000_000,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "create project: {body}");
    body["data"]["id"].as_str().expect("project id").to_owned()
}

async fn create_event(
    app: &Router,
    token: &str,
    project: &str,
    kind: &str,
    starts: &str,
) -> String {
    let (status, body) = call(
        app,
        "POST",
        &format!("/api/v1/wedding-projects/{project}/events"),
        Some(token),
        Some(json!({
            "kind": kind,
            "title": format!("Lễ {kind}"),
            "startsAt": starts,
            "venueName": "Nhà riêng",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "create event: {body}");
    body["data"]["id"].as_str().expect("event id").to_owned()
}

#[tokio::test]
async fn checklist_template_and_date_shift() {
    let app = test_app();
    let token = register(&app, "checklist@example.com").await;
    let project = create_project(&app, &token).await;
    let an_hoi = create_event(&app, &token, &project, "an_hoi", "2026-12-06T09:00:00Z").await;

    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/wedding-projects/{project}/checklist/apply-template"),
        Some(&token),
        Some(json!({ "region": "mien-bac", "religion": "phat-giao", "scale": "vua" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let created = body["data"]["created"].as_u64().expect("created count");
    assert!(created >= 15, "template items: {created}");

    // Applying again does not duplicate.
    let (_, body) = call(
        &app,
        "POST",
        &format!("/api/v1/wedding-projects/{project}/checklist/apply-template"),
        Some(&token),
        Some(json!({ "region": "mien-bac", "religion": "phat-giao", "scale": "vua" })),
    )
    .await;
    assert_eq!(body["data"]["created"], 0);

    let (_, body) = call(
        &app,
        "GET",
        &format!("/api/v1/wedding-projects/{project}/checklist"),
        Some(&token),
        None,
    )
    .await;
    let items = body["data"].as_array().expect("items").clone();
    let anchored = items
        .iter()
        .find(|item| item["eventId"] == json!(an_hoi))
        .expect("an_hoi anchored item")
        .clone();
    let anchored_due = anchored["dueDate"].as_str().expect("due").to_owned();
    let wedding_item = items
        .iter()
        .find(|item| item["eventId"].is_null() && item["status"] == "todo")
        .expect("wedding anchored item")
        .clone();
    let wedding_due = wedding_item["dueDate"].as_str().expect("due").to_owned();

    // Mark the wedding-anchored item done; it must not shift.
    let (status, _) = call(
        &app,
        "PATCH",
        &format!(
            "/api/v1/wedding-projects/{project}/checklist/items/{}",
            wedding_item["id"].as_str().expect("id")
        ),
        Some(&token),
        Some(json!({ "status": "done" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // Move the wedding +7 days and the ăn hỏi +3 days.
    let (status, _) = call(
        &app,
        "PATCH",
        &format!("/api/v1/wedding-projects/{project}"),
        Some(&token),
        Some(json!({ "weddingDate": "2026-12-27" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = call(
        &app,
        "PATCH",
        &format!("/api/v1/wedding-projects/{project}/events/{an_hoi}"),
        Some(&token),
        Some(json!({ "startsAt": "2026-12-09T09:00:00Z" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (_, body) = call(
        &app,
        "GET",
        &format!("/api/v1/wedding-projects/{project}/checklist"),
        Some(&token),
        None,
    )
    .await;
    let items = body["data"].as_array().expect("items");
    let shifted_anchored = items
        .iter()
        .find(|item| item["id"] == anchored["id"])
        .expect("anchored still there");
    assert_ne!(
        shifted_anchored["dueDate"].as_str().expect("due"),
        anchored_due,
        "event-anchored item shifts with its ceremony"
    );
    let done_item = items
        .iter()
        .find(|item| item["id"] == wedding_item["id"])
        .expect("done item");
    assert_eq!(
        done_item["dueDate"].as_str().expect("due"),
        wedding_due,
        "completed item keeps its history"
    );
}

#[tokio::test]
async fn budget_totals_by_payer_and_over_budget_warning() {
    let app = test_app();
    let token = register(&app, "budget@example.com").await;
    let project = create_project(&app, &token).await;
    for (title, payer, estimated, signed, paid) in [
        ("Nhà hàng", "shared", 150_000_000, 140_000_000, 50_000_000),
        ("Studio", "couple", 30_000_000, 28_000_000, 28_000_000),
        ("Tráp ăn hỏi", "groom_family", 20_000_000, 0, 0),
    ] {
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/wedding-projects/{project}/budget/categories"),
            Some(&token),
            Some(json!({
                "title": title, "payer": payer, "estimated": estimated,
                "quoted": estimated, "signed": signed, "paid": paid,
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
    }
    let (status, body) = call(
        &app,
        "GET",
        &format!("/api/v1/wedding-projects/{project}/budget"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["totals"]["estimated"], 200_000_000);
    assert_eq!(body["data"]["totals"]["signed"], 168_000_000);
    assert_eq!(body["data"]["totals"]["paid"], 78_000_000);
    assert_eq!(body["data"]["totals"]["owed"], 90_000_000);
    assert_eq!(
        body["data"]["byPayer"]["groom_family"]["estimated"],
        20_000_000
    );
    assert_eq!(body["data"]["overBudget"], false);

    // Push estimated over the 300M ceiling -> warning.
    let (status, _) = call(
        &app,
        "POST",
        &format!("/api/v1/wedding-projects/{project}/budget/categories"),
        Some(&token),
        Some(json!({
            "title": "Trang trí", "payer": "bride_family",
            "estimated": 150_000_000,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (_, body) = call(
        &app,
        "GET",
        &format!("/api/v1/wedding-projects/{project}/budget"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(body["data"]["overBudget"], true);
    assert!(body["data"]["warning"].is_string());
}

#[tokio::test]
async fn rsvp_flow_and_seating_scenarios() {
    let app = test_app();
    let token = register(&app, "rsvp@example.com").await;
    let project = create_project(&app, &token).await;
    let tiec = create_event(
        &app,
        &token,
        &project,
        "tiec_nha_trai",
        "2026-12-20T11:00:00Z",
    )
    .await;
    let an_hoi = create_event(&app, &token, &project, "an_hoi", "2026-12-06T09:00:00Z").await;

    let mut household_ids = Vec::new();
    for (name, invited) in [("Hộ A", 4), ("Hộ B", 2), ("Hộ C", 6)] {
        let (status, body) = call(
            &app,
            "POST",
            &format!("/api/v1/wedding-projects/{project}/guest-households"),
            Some(&token),
            Some(json!({
                "name": name, "side": "groom", "invitedCount": invited,
                "eventIds": [tiec],
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        household_ids.push(body["data"]["id"].as_str().expect("id").to_owned());
    }

    // Invitation link for household A: sees only the tiệc, not ăn hỏi.
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/wedding-projects/{project}/invitation-links"),
        Some(&token),
        Some(json!({ "householdId": household_ids[0] })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let invite_token = body["data"]["token"].as_str().expect("token").to_owned();

    let (status, body) = call(
        &app,
        "GET",
        &format!("/api/v1/public/invitations/{invite_token}"),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let events = body["data"]["events"].as_array().expect("events");
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["id"], json!(tiec));

    // RSVP to an event the household is not invited to is forbidden.
    let (status, _) = call(
        &app,
        "POST",
        &format!("/api/v1/public/invitations/{invite_token}/rsvp"),
        None,
        Some(json!({ "responses": [{
            "eventId": an_hoi, "status": "attending", "attendingCount": 2,
        }]})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/public/invitations/{invite_token}/rsvp"),
        None,
        Some(json!({ "responses": [{
            "eventId": tiec, "status": "attending", "attendingCount": 4,
            "childrenCount": 1, "vegetarianCount": 1,
        }]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // Household B declines via its own link; C stays pending.
    let (_, body) = call(
        &app,
        "POST",
        &format!("/api/v1/wedding-projects/{project}/invitation-links"),
        Some(&token),
        Some(json!({ "householdId": household_ids[1] })),
    )
    .await;
    let token_b = body["data"]["token"].as_str().expect("token").to_owned();
    let (status, _) = call(
        &app,
        "POST",
        &format!("/api/v1/public/invitations/{token_b}/rsvp"),
        None,
        Some(json!({ "responses": [{
            "eventId": tiec, "status": "declined", "attendingCount": 0,
        }]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // Guest summary reflects RSVP.
    let (_, body) = call(
        &app,
        "GET",
        &format!("/api/v1/wedding-projects/{project}/guest-summary"),
        Some(&token),
        None,
    )
    .await;
    let by_event = body["data"]["byEvent"].as_array().expect("byEvent");
    let tiec_summary = by_event
        .iter()
        .find(|entry| entry["eventId"] == json!(tiec))
        .expect("tiec summary");
    assert_eq!(tiec_summary["attending"], 4);
    assert_eq!(tiec_summary["declined"], 2);
    assert_eq!(tiec_summary["pending"], 6);

    // Seating scenarios: expected 4 -> 1 table of 10; guaranteed 4+3=7;
    // reserve 4+6=10.
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/wedding-projects/{project}/table-plans/scenarios"),
        Some(&token),
        Some(json!({ "eventId": tiec, "seatsPerTable": 10 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["expected"]["people"], 4);
    assert_eq!(body["data"]["guaranteed"]["people"], 7);
    assert_eq!(body["data"]["reserve"]["people"], 10);
    assert_eq!(body["data"]["reserve"]["tables"], 1);

    // Revoking the link kills public access.
    let (_, body) = call(
        &app,
        "GET",
        &format!("/api/v1/wedding-projects/{project}/invitation-links"),
        Some(&token),
        None,
    )
    .await;
    let link_id = body["data"]
        .as_array()
        .expect("links")
        .iter()
        .find(|link| link["householdId"] == json!(household_ids[0]))
        .expect("link A")["id"]
        .as_str()
        .expect("link id")
        .to_owned();
    let (status, _) = call(
        &app,
        "DELETE",
        &format!("/api/v1/wedding-projects/{project}/invitation-links/{link_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = call(
        &app,
        "GET",
        &format!("/api/v1/public/invitations/{invite_token}"),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn cross_project_denial_and_family_section_permissions() {
    let app = test_app();
    let owner = register(&app, "owner@example.com").await;
    let outsider = register(&app, "outsider@example.com").await;
    let family = register(&app, "family@example.com").await;
    let project = create_project(&app, &owner).await;

    // Outsider cannot read anything of the project.
    for uri in [
        format!("/api/v1/wedding-projects/{project}"),
        format!("/api/v1/wedding-projects/{project}/overview"),
        format!("/api/v1/wedding-projects/{project}/guest-households"),
        format!("/api/v1/wedding-projects/{project}/budget"),
        format!("/api/v1/wedding-projects/{project}/gift-records"),
    ] {
        let (status, body) = call(&app, "GET", &uri, Some(&outsider), None).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{uri}: {body}");
        assert_eq!(body["error"]["code"], "NOT_A_MEMBER");
    }

    // Invite family with default permissions: guests/checklist/schedule
    // view-only, budget and gift book hidden.
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/wedding-projects/{project}/members/invite"),
        Some(&owner),
        Some(json!({ "identifier": "family@example.com", "role": "family" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["data"]["permissions"]["budget"], "none");
    assert_eq!(body["data"]["permissions"]["giftBook"], "none");

    let (status, _) = call(
        &app,
        "GET",
        &format!("/api/v1/wedding-projects/{project}/guest-households"),
        Some(&family),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    for uri in [
        format!("/api/v1/wedding-projects/{project}/budget"),
        format!("/api/v1/wedding-projects/{project}/gift-records"),
        format!("/api/v1/wedding-projects/{project}/documents"),
    ] {
        let (status, _) = call(&app, "GET", &uri, Some(&family), None).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{uri}");
    }
    // Family cannot edit guests with view permission.
    let (status, _) = call(
        &app,
        "POST",
        &format!("/api/v1/wedding-projects/{project}/guest-households"),
        Some(&family),
        Some(json!({ "name": "Hộ X" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Overview hides budget from family instead of erroring.
    let (status, body) = call(
        &app,
        "GET",
        &format!("/api/v1/wedding-projects/{project}/overview"),
        Some(&family),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["data"]["budget"].is_null());
}

#[tokio::test]
async fn guest_import_preview_duplicates_and_confirm() {
    let app = test_app();
    let token = register(&app, "import@example.com").await;
    let project = create_project(&app, &token).await;
    let (status, _) = call(
        &app,
        "POST",
        &format!("/api/v1/wedding-projects/{project}/guest-households"),
        Some(&token),
        Some(json!({ "name": "Hộ Nguyễn Văn A", "phone": "0901234567" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let csv = "Tên hộ,SĐT,Phía,Số người\n\
               Hộ Nguyễn Văn A,0901234567,trai,4\n\
               Hộ Trần Thị B,0912345678,gai,2\n\
               ,0923456789,trai,2\n";
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/wedding-projects/{project}/guest-households/import/preview"),
        Some(&token),
        Some(json!({ "format": "csv", "content": csv })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["duplicateCount"], 1);
    assert_eq!(body["data"]["errorCount"], 1);
    assert_eq!(body["data"]["validCount"], 2);

    let rows: Vec<Value> = body["data"]["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .map(|row| row["data"].clone())
        .collect();
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/wedding-projects/{project}/guest-households/import/confirm"),
        Some(&token),
        Some(json!({ "rows": rows, "skipDuplicates": true })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["data"]["created"], 1);
    assert_eq!(body["data"]["skipped"], 2);
}

#[tokio::test]
async fn website_public_wishes_moderation_and_gift_book() {
    let app = test_app();
    let token = register(&app, "website@example.com").await;
    let project = create_project(&app, &token).await;
    create_event(
        &app,
        &token,
        &project,
        "tiec_nha_gai",
        "2026-12-19T11:00:00Z",
    )
    .await;

    let (status, body) = call(
        &app,
        "PUT",
        &format!("/api/v1/wedding-projects/{project}/wedding-website"),
        Some(&token),
        Some(json!({
            "slug": "an-va-binh",
            "template": "floral",
            "published": true,
            "privacy": "public",
            "headline": "An và Bình sắp cưới",
            "loveStory": "Gặp nhau năm 2020",
            "dressCode": "Tông pastel",
            "giftQr": { "enabled": true, "bankName": "VCB",
                        "accountName": "NGUYEN VAN AN", "accountNumber": "0123456789" },
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let (status, body) = call(
        &app,
        "GET",
        "/api/v1/public/wedding-websites/an-va-binh",
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["project"]["groomName"], "An");
    assert_eq!(body["data"]["events"].as_array().map(Vec::len), Some(1));
    assert!(body["data"]["countdownDays"].is_number());

    // Wish starts pending and is invisible until approved.
    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/public/wedding-websites/an-va-binh/wishes",
        None,
        Some(json!({ "name": "Bạn C", "message": "Chúc mừng hạnh phúc!" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let wish_id = body["data"]["id"].as_str().expect("wish id").to_owned();
    let (_, body) = call(
        &app,
        "GET",
        "/api/v1/public/wedding-websites/an-va-binh",
        None,
        None,
    )
    .await;
    assert_eq!(body["data"]["wishes"].as_array().map(Vec::len), Some(0));
    let (status, _) = call(
        &app,
        "PATCH",
        &format!("/api/v1/wedding-projects/{project}/wishes/{wish_id}"),
        Some(&token),
        Some(json!({ "status": "approved" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_, body) = call(
        &app,
        "GET",
        "/api/v1/public/wedding-websites/an-va-binh",
        None,
        None,
    )
    .await;
    assert_eq!(body["data"]["wishes"].as_array().map(Vec::len), Some(1));

    // Gift book totals by side.
    for (name, side, kind, amount) in [
        ("Bác D", "groom", "cash", 2_000_000),
        ("Cô E", "bride", "transfer", 1_000_000),
        ("Chú F", "groom", "gold", 0),
    ] {
        let (status, _) = call(
            &app,
            "POST",
            &format!("/api/v1/wedding-projects/{project}/gift-records"),
            Some(&token),
            Some(json!({
                "giverName": name, "side": side, "kind": kind,
                "amount": amount, "description": "1 chỉ vàng",
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
    }
    let (_, body) = call(
        &app,
        "GET",
        &format!("/api/v1/wedding-projects/{project}/gift-records"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(body["data"]["totals"]["totalCash"], 3_000_000);
    assert_eq!(body["data"]["totals"]["cashBySide"]["groom"], 2_000_000);
}

#[tokio::test]
async fn run_of_show_cascade_checkin_idempotent_and_reminders() {
    let app = test_app();
    let token = register(&app, "ops@example.com").await;
    let project = create_project(&app, &token).await;
    let ruoc_dau = create_event(&app, &token, &project, "ruoc_dau", "2026-12-20T07:00:00Z").await;

    let (status, body) = call(
        &app,
        "PUT",
        &format!("/api/v1/wedding-projects/{project}/events/{ruoc_dau}/run-of-show"),
        Some(&token),
        Some(json!({ "items": [
            { "time": "07:00", "title": "Tập trung nhà trai", "ownerName": "Anh G" },
            { "time": "07:30", "title": "Xuất phát rước dâu", "cue": "Xe hoa dẫn đầu" },
            { "time": "08:15", "title": "Lễ gia tiên nhà gái" },
        ]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let second_id = body["data"]["items"][1]["id"]
        .as_str()
        .expect("cue id")
        .to_owned();
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/wedding-projects/{project}/events/{ruoc_dau}/run-of-show/shift"),
        Some(&token),
        Some(json!({ "fromItemId": second_id, "deltaMinutes": 20 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let times: Vec<&str> = body["data"]["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|item| item["time"].as_str().expect("time"))
        .collect();
    assert_eq!(times, vec!["07:00", "07:50", "08:35"]);

    // Check-in is idempotent per household+event and per offline clientId.
    let (_, body) = call(
        &app,
        "POST",
        &format!("/api/v1/wedding-projects/{project}/guest-households"),
        Some(&token),
        Some(json!({ "name": "Hộ H", "invitedCount": 3, "eventIds": [ruoc_dau] })),
    )
    .await;
    let household_id = body["data"]["id"].as_str().expect("id").to_owned();
    let checkin = json!({
        "householdId": household_id, "eventId": ruoc_dau,
        "method": "qr", "arrivedCount": 3, "clientId": "offline-1",
    });
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/wedding-projects/{project}/check-ins"),
        Some(&token),
        Some(checkin.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["data"]["duplicate"], false);
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/wedding-projects/{project}/check-ins/sync"),
        Some(&token),
        Some(json!({ "items": [checkin] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["duplicates"], 1);
    assert_eq!(body["data"]["synced"], 0);

    // Reminders come from real deadlines and dedupe on re-run.
    let today = chrono::Utc::now().date_naive();
    let due = (today + chrono::Days::new(2))
        .format("%Y-%m-%d")
        .to_string();
    let (status, _) = call(
        &app,
        "POST",
        &format!("/api/v1/wedding-projects/{project}/checklist/items"),
        Some(&token),
        Some(json!({ "title": "Chốt số bàn", "dueDate": due })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/wedding-projects/{project}/reminders/run"),
        Some(&token),
        Some(json!({ "withinDays": 7 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["created"], 1);
    let (_, body) = call(
        &app,
        "POST",
        &format!("/api/v1/wedding-projects/{project}/reminders/run"),
        Some(&token),
        Some(json!({ "withinDays": 7 })),
    )
    .await;
    assert_eq!(body["data"]["created"], 0);
    assert_eq!(body["data"]["skipped"], 1);
    let (_, body) = call(&app, "GET", "/api/v1/me/notifications", Some(&token), None).await;
    assert!(
        body["data"]
            .as_array()
            .expect("notifications")
            .iter()
            .any(|notification| notification["eventType"] == "planning_reminder"),
        "reminder notification delivered in-app: {body}"
    );
}

#[tokio::test]
async fn lunar_endpoint_and_exports() {
    let app = test_app();
    let (status, body) = call(
        &app,
        "GET",
        "/api/v1/calendar/lunar?date=2026-02-17",
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["lunar"]["day"], 1);
    assert_eq!(body["data"]["lunar"]["month"], 1);
    assert_eq!(body["data"]["canChiYear"], "Bính Ngọ");

    let token = register(&app, "export@example.com").await;
    let project = create_project(&app, &token).await;
    for format in ["csv", "xlsx", "pdf"] {
        let request = Request::builder()
            .method("GET")
            .uri(format!(
                "/api/v1/wedding-projects/{project}/exports/guests?format={format}"
            ))
            .header("authorization", format!("Bearer {token}"))
            .body(Body::empty())
            .expect("request builds");
        let response = app.clone().oneshot(request).await.expect("app responds");
        assert_eq!(response.status(), StatusCode::OK, "format {format}");
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body reads");
        assert!(!bytes.is_empty(), "format {format} non-empty");
        if format == "pdf" {
            assert!(bytes.starts_with(b"%PDF"));
        }
        if format == "xlsx" {
            assert!(bytes.starts_with(b"PK"));
        }
    }
}
