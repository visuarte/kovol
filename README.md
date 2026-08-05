<div align="center">
  <h1>🏦 KOVOL MAINFRAME v3.2</h1>
  <p><i>Gestor Transaccional y Base de Datos CRUD — CLI + API REST</i></p>
  
  [![Rust](https://img.shields.io/badge/Rust-1.70+-orange.svg)](https://www.rust-lang.org)
  [![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
  [![CLI](https://img.shields.io/badge/UI-CLI_Nativa-black.svg)]()
  [![API](https://img.shields.io/badge/API-REST-green.svg)]()
</div>

---

## 🎯 Nicho

KOVOL es la caja registradora digital para autónomos y pequeñas pymes españolas.  
Sin suscripción, sin nube, sin dependencias externas. Tus datos en tu máquina.

> **Timing**: Factura electrónica obligatoria en España desde 2027 (Ley Crea y Crece, Verifactu).  
> KOVOL compite con la libreta y el Excel. No con los SaaS de 50€/mes.

## 🚀 Filosofía

**Menos es más**. Implementaciones cortas y funcionales por encima de arquitecturas especulativas.  
> *Regla base: Las clases son para estado compartido. Si se puede resolver con una función pura, se usa una función pura.*

## ⚙️ Arquitectura

Tres capas aisladas + dos modos de ejecución:

| Capa | Descripción |
|---|---|
| 🛡️ **Auth** | Autenticación asimétrica con SHA-256 determinista. Roles Boss vs User. |
| 💰 **Motor Bancario** | Precisión matemática (`rust_decimal`). Depósitos, retiros, logs inmutables. |
| 👥 **Clientes** | CRUD en memoria + disco. Baja lógica, destrucción física. Ring Buffer de 100 eventos. |

| Modo | Binario | Puerto |
|---|---|---|
| 🖥️ **CLI** | `kovol_rust` | — (terminal interactiva) |
| 🌐 **API** | `server` | `:3000` (REST JSON) |

## 💾 Persistencia

Sin SQL. Tres archivos atómicos:

| Archivo | Contiene |
|---|---|
| `kovol_db.json` | Cartera de clientes |
| `kovol_state.json` | Saldo, IBAN, tarjeta monedero |
| `kovol_auditoria.log` | Registro inmutable de operaciones |

## 💻 Ejecución

```bash
# CLI interactiva
cargo run

# API REST
cargo run --bin server

# Tests
cargo test                # 5/5 ✅
```

## 🌐 API REST

```
GET    /api/saldo                    → saldo, IBAN, tarjeta
POST   /api/depositar   {monto}     → ingreso
POST   /api/retirar     {monto}     → retirada

GET    /api/clientes                 → listar todos
GET    /api/clientes/{id}            → consultar uno
POST   /api/clientes     {id,nombre,empresa} → crear
PUT    /api/clientes/{id} {nombre,empresa}   → actualizar
DELETE /api/clientes/{id}            → purgar
POST   /api/clientes/{id}/inactivar  → baja lógica
```

## 🛣️ Roadmap

- [x] CLI interactiva (Boss + User)
- [x] API REST bancaria
- [x] CRUD clientes vía API
- [ ] Frontend web (HTML/JS vanilla)
- [ ] Factura electrónica Verifactu
- [ ] Panel de administración

## 📐 Stack

| Componente | Tecnología |
|---|---|
| Lenguaje | Rust (edition 2024) |
| API | Axum 0.8 + Tokio |
| CLI | Crossterm |
| Precisión | `rust_decimal` |
| Serialización | Serde + Serde JSON |
| Auth | SHA-256 (implementación propia) |
