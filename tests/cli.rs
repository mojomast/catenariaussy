use assert_cmd::Command;
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::json;
use tower::ServiceExt;

#[test]
fn test_help() {
    let mut cmd = Command::cargo_bin("catenaria").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(predicates::str::contains("Catenary sag mechanics web app"));
}

#[tokio::test]
async fn index_route_serves_web_app() {
    let response = catenaria::app()
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn sample_route_returns_setup() {
    let response = catenaria::app()
        .oneshot(
            Request::builder()
                .uri("/api/sample")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn analyze_route_returns_plan() {
    let payload = json!({
        "title":"Adhesive banner near doorway",
        "setup_type":"banner_garland",
        "consequence":"rental_damage_sensitive",
        "geometry":{"span_m":3.0,"left_height_m":2.2,"right_height_m":2.2,"desired_sag_m":0.08,"minimum_clearance_m":2.0,"crosses_walkway":true},
        "load":{"load_type":"distributed","total_weight_kg":1.2,"item_count":8,"wet_multiplier":1.0,"outdoor":false,"wind_or_dynamic":true,"human_or_pet_load":false},
        "anchor":{"anchor_type":"adhesive_hook","substrate":"painted_surface","install_confidence":"low","user_rating_kg":null},
        "notes":"party setup"
    });
    let response = catenaria::app()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/analyze")
                .header("content-type", "application/json")
                .body(Body::from(payload.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn analyze_route_rejects_bad_input() {
    let mut payload = serde_json::to_value(catenaria::sample_request()).unwrap();
    payload["geometry"]["span_m"] = json!(0.0);
    let response = catenaria::app()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/analyze")
                .header("content-type", "application/json")
                .body(Body::from(payload.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}
