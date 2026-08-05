use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use kovol_rust::clientes::{ClienteManager, RingBuffer};
use kovol_rust::kovol::core_system::KovolCore;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;

struct AppState {
    bancario: Mutex<KovolCore>,
    clientes: Mutex<ClienteManager>,
    auditoria: Mutex<RingBuffer<String>>,
}

type SharedState = Arc<AppState>;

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

#[derive(Deserialize)]
struct ClienteRequest {
    id: String,
    nombre: String,
    empresa: String,
}

async fn get_saldo(State(state): State<SharedState>) -> impl IntoResponse {
    let core = state.bancario.lock().await;
    ApiResponse::ok(serde_json::to_value(SaldoData {
        saldo: core.saldo.to_string(),
        cuenta_iban: core.cuenta_iban.clone(),
        tarjeta_monedero: core.tarjeta_monedero.clone(),
    }).unwrap())
}

async fn post_depositar(
    State(state): State<SharedState>,
    Json(req): Json<MontoRequest>,
) -> impl IntoResponse {
    let mut core = state.bancario.lock().await;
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
    State(state): State<SharedState>,
    Json(req): Json<MontoRequest>,
) -> impl IntoResponse {
    let mut core = state.bancario.lock().await;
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

async fn get_clientes(State(state): State<SharedState>) -> impl IntoResponse {
    let db = state.clientes.lock().await;
    let clientes: Vec<serde_json::Value> = db.listar().into_iter().map(|(id, c)| {
        serde_json::json!({
            "id": id,
            "nombre": c.nombre,
            "empresa": c.empresa,
            "activo": c.activo
        })
    }).collect();
    ApiResponse::ok(serde_json::json!(clientes))
}

async fn get_cliente(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let db = state.clientes.lock().await;
    match db.obtener(&id) {
        Some(c) => ApiResponse::ok(serde_json::json!({
            "id": id,
            "nombre": c.nombre,
            "empresa": c.empresa,
            "activo": c.activo
        })),
        None => ApiResponse::err("Cliente no encontrado"),
    }
}

async fn post_cliente(
    State(state): State<SharedState>,
    Json(req): Json<ClienteRequest>,
) -> impl IntoResponse {
    let mut db = state.clientes.lock().await;
    match db.crear(req.id.clone(), req.nombre, req.empresa) {
        Ok(()) => {
            let mut audit = state.auditoria.lock().await;
            audit.push(format!("Creado cliente ID: {}", req.id));
            ApiResponse::ok(serde_json::json!({"id": req.id}))
        }
        Err(e) => ApiResponse::err(&e),
    }
}

async fn put_cliente(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<ClienteRequest>,
) -> impl IntoResponse {
    let mut db = state.clientes.lock().await;
    match db.actualizar(&id, req.nombre, req.empresa) {
        Ok(()) => {
            let mut audit = state.auditoria.lock().await;
            audit.push(format!("Actualizado cliente ID: {}", id));
            ApiResponse::ok(serde_json::json!({"id": id}))
        }
        Err(e) => ApiResponse::err(&e),
    }
}

async fn delete_cliente(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let mut db = state.clientes.lock().await;
    match db.eliminar(&id) {
        Ok(()) => {
            let mut audit = state.auditoria.lock().await;
            audit.push(format!("Purgado cliente ID: {}", id));
            ApiResponse::ok(serde_json::json!({"id": id}))
        }
        Err(e) => ApiResponse::err(&e),
    }
}

async fn post_inactivar(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let mut db = state.clientes.lock().await;
    match db.inactivar(&id) {
        Ok(()) => {
            let mut audit = state.auditoria.lock().await;
            audit.push(format!("Inactivado cliente ID: {}", id));
            ApiResponse::ok(serde_json::json!({"id": id}))
        }
        Err(e) => ApiResponse::err(&e),
    }
}

#[tokio::main]
async fn main() {
    let state = Arc::new(AppState {
        bancario: Mutex::new(KovolCore::new("kovol_auditoria.log", "kovol_state.json")),
        clientes: Mutex::new(ClienteManager::new()),
        auditoria: Mutex::new(RingBuffer::new()),
    });

    let app = Router::new()
        .route("/api/saldo", get(get_saldo))
        .route("/api/depositar", post(post_depositar))
        .route("/api/retirar", post(post_retirar))
        .route("/api/clientes", get(get_clientes).post(post_cliente))
        .route("/api/clientes/{id}", get(get_cliente).put(put_cliente).delete(delete_cliente))
        .route("/api/clientes/{id}/inactivar", post(post_inactivar))
        .with_state(state);

    let addr = "0.0.0.0:3000";
    println!("KOVOL API v3.2 — http://{}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
