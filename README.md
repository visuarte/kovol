<div align="center">
  <h1>🏦 KOVOL MAINFRAME v3.2</h1>
  <p><i>Gestor Transaccional y Base de Datos CRUD en Terminal</i></p>
  
  [![Rust](https://img.shields.io/badge/Rust-1.70+-orange.svg)](https://www.rust-lang.org)
  [![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
  [![Terminal](https://img.shields.io/badge/UI-CLI_Nativa-black.svg)]()
</div>

---

## 🚀 Filosofía del Proyecto

KOVOL está construido bajo una premisa de ingeniería estricta: **Menos es más**. 
Privilegiamos implementaciones cortas y altamente funcionales por encima de arquitecturas de software especulativas o complejas. 
> *Regla base: Las clases son para estado compartido. Si se puede resolver con una función pura, se usa una función pura.*

## ⚙️ Arquitectura del Sistema

El ecosistema opera mediante una estructura de tres capas aisladas y un hub de enrutamiento principal:

1.  **🛡️ Core de Seguridad (Auth):** Motor de autenticación asimétrica utilizando hashes criptográficos deterministas para separación de roles (Boss vs User).
2.  **💰 Motor Bancario:** Gestor de precisión matemática para transacciones (retiros y depósitos) con volcado de logs secuenciales.
3.  **👥 Base de Datos (Clientes):** Gestor CRUD operado en memoria y respaldado físicamente en disco. Implementa mecanismos de baja lógica y destrucción de registros físicos, con un *Ring Buffer* de 100 eventos para auditorías.

## 💾 Persistencia
No hay dependencias de motores SQL pesados. El estado es gestionado de manera atómica mediante:
*   `kovol_db.json` - Datos estructurados de la cartera de clientes.
*   `kovol_state.json` - Estado de cuenta y tarjetas monedero.
*   `kovol_auditoria.log` - Registro inmutable de operaciones con marcas de tiempo (ISO y UTC).

## 💻 Ejecución Local

```bash
# Compilar y ejecutar la suite de Kovol
cargo run

# Lanzar los tests integrados
cargo test
