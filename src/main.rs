mod kovol;
mod clientes;

use kovol::auth::{AuthManager, UserRole};
use kovol::core_system::KovolCore;
use kovol::ui::{mostrar_banner_inicio, leer_contrasena_oculta, leer_teclado, procesar_flujo_jefe, procesar_flujo_usuario, limpiar_pantalla};
use std::io::{self, Write};

fn menu_maestro(core: &mut KovolCore) {
    loop {
        limpiar_pantalla();
        println!("\n================================================");
        println!("      SISTEMA CENTRAL KOVOL - MENÚ MAESTRO      ");
        println!("================================================");
        println!("1. 🏦 Acceder al Core Bancario (Transacciones)");
        println!("2. 👥 Acceder al Gestor de Clientes (CRUD)");
        println!("3. 🚪 Salir del Sistema Central");
        print!("Selecciona un módulo (1-3): ");
        io::stdout().flush().unwrap();

        match leer_teclado().as_str() {
            "1" => procesar_flujo_usuario(core),
            "2" => clientes::arrancar_gestor(),
            "3" => {
                println!("\n=== CERRANDO SISTEMA CENTRAL KOVOL ===");
                break;
            }
            _ => println!("[ERROR] Opción no válida."),
        }
    }
}

fn main() {
    mostrar_banner_inicio();
    
    // He ajustado las rutas al directorio actual para que no falle al ejecutar cargo run
    let mut core = KovolCore::new("kovol_auditoria.log", "kovol_state.json");
    let auth = AuthManager::new();
    
    core.guardar_estado();
    print!("Introduce tus credenciales de Acceso: ");
    io::stdout().flush().unwrap();
    let password = leer_contrasena_oculta();
    
    match auth.verificar_credenciales(&password) {
        UserRole::Boss => procesar_flujo_jefe(&core),
        UserRole::StandardUser => menu_maestro(&mut core),
        UserRole::Unauthorized => {
            core.write_log("desconocido", "DENIED");
            println!("[ACCESO DENEGADO] Intrusión detectada. Apagando mainframe...");
        }
    }
}
