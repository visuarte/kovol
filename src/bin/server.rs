use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use kovol_rust::kovol::core_system::KovolCore;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;

type AppState = Arc<Mutex<KovolCore>>;

#[derive(Serialize)]
struct ApiResponse {
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

impl ApiResponse {
    fn ok(data: serde_json::Value) -> Self {
        Self { ok: true, data: Some(data), error: None }
    }
    fn err(msg: &str) -> Self {
        Self { ok: false, data: None, error: Some(msg.to_string()) }
    }
}

impl IntoResponse for ApiResponse {
    fn into_response(self) -> axum::response::Response {
        let status = if self.ok { StatusCode::OK } else { StatusCode::BAD_REQUEST };
        (status, Json(self)).into_response()
    }
}

#[derive(Serialize)]
struct SaldoData {
    saldo: String,
    cuenta_iban: String,
    tarjeta_monedero: String,
}

#[derive(Deserialize)]
struct MontoRequest {
    monto: String,
}

async fn get_saldo(State(state): State<AppState>) -> impl IntoResponse {
    let core = state.lock().await;
    ApiResponse::ok(serde_json::to_value(SaldoData {
        saldo: core.saldo.to_string(),
        cuenta_iban: core.cuenta_iban.clone(),
        tarjeta_monedero: core.tarjeta_monedero.clone(),
    }).unwrap())
}

async fn post_depositar(
    State(state): State<AppState>,
    Json(req): Json<MontoRequest>,
) -> impl IntoResponse {
    let mut core = state.lock().await;
    let antes = core.saldo;
    core.depositar(&req.monto);
    if core.saldo > antes {
        ApiResponse::ok(serde_json::json!({
            "saldo": core.saldo.to_string(),
            "depositado": req.monto
        }))
    } else {
        ApiResponse::err("Deposito rechazado: monto invalido o cero")
    }
}

async fn post_retirar(
    State(state): State<AppState>,
    Json(req): Json<MontoRequest>,
) -> impl IntoResponse {
    let mut core = state.lock().await;
    let antes = core.saldo;
    core.retirar(&req.monto);
    if core.saldo < antes {
        ApiResponse::ok(serde_json::json!({
            "saldo": core.saldo.to_string(),
            "retirado": req.monto
        }))
    } else {
        ApiResponse::err("Retiro rechazado: fondos insuficientes o monto invalido")
    }
}

#[tokio::main]
async fn main() {
    let core = KovolCore::new("kovol_auditoria.log", "kovol_state.json");
    let state: AppState = Arc::new(Mutex::new(core));

    let app = Router::new()
        .route("/api/saldo", get(get_saldo))
        .route("/api/depositar", post(post_depositar))
        .route("/api/retirar", post(post_retirar))
        .with_state(state);

    let addr = "0.0.0.0:3000";
    println!("KOVOL API v3.2 — http://{}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
