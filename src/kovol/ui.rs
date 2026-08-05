use chrono::Local;
use std::io::{self, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use crossterm::{execute, terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode}};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crate::kovol::core_system::KovolCore;

pub fn leer_teclado() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Error al leer teclado");
    input.trim().to_string()
}

pub fn limpiar_pantalla() {
    let _ = execute!(io::stdout(), Clear(ClearType::All));
}

fn arrancar_hilo_reloj_live() -> Arc<AtomicBool> {
    let ejecutan_reloj = Arc::new(AtomicBool::new(true));
    let reloj_clonado = Arc::clone(&ejecutan_reloj);
    thread::spawn(move || {
        while reloj_clonado.load(Ordering::Relaxed) {
            let ts = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
            print!("\x1b[s\x1b[1;50H\x1b[36m⏱️  MAINFRAME TIME: {}\x1b[0m\x1b[u", ts);
            io::stdout().flush().unwrap();
            thread::sleep(Duration::from_millis(500));
        }
    });
    ejecutan_reloj
}

pub fn leer_contrasena_oculta() -> String {
    let mut contrasena = String::new();
    let token_control = arrancar_hilo_reloj_live();
    enable_raw_mode().unwrap();
    loop {
        if let Ok(Event::Key(key_event)) = event::read() {
            if key_event.kind == KeyEventKind::Press {
                match key_event.code {
                    KeyCode::Enter => { disable_raw_mode().unwrap(); println!(); break; }
                    KeyCode::Backspace => {
                        if !contrasena.is_empty() {
                            contrasena.pop();
                            print!("\x1b[D \x1b[D"); io::stdout().flush().unwrap();
                        }
                    }
                    KeyCode::Char(c) => { contrasena.push(c); print!("*"); io::stdout().flush().unwrap(); }
                    _ => {}
                }
            }
        }
    }
    token_control.store(false, Ordering::Relaxed);
    contrasena
}

pub fn mostrar_banner_inicio() {
    limpiar_pantalla();
    println!("  _  ______     _____  _      ");
    println!(" | |/ / __ \\   / / __ \\| |     ");
    println!(" | ' / |  | | / / |  | | |     ");
    println!(" |  <| |  | |/ /| |  | | |     ");
    println!(" | . \\ || / / | || | |____ ");
    println!(" ||\\\\//   \\/|_____|");
    println!("      CORE SYSTEM MAINFRAME CLI v2.1\n");
    println!("      DIEGO GOMEZ GARCIA\n");
}

pub fn procesar_flujo_jefe(core: &KovolCore) {
    core.write_log("diego_gomez", "BOSS_LOGIN");
    limpiar_pantalla();
    println!("[ROL ASIGNADO] Presidente General de Infraestructura Bancaria.");
    loop {
        core.mostrar_dashboard_jefe();
        println!("\n1. Forzar Refresco de Métricas de Negocio");
        println!("2. Cerrar Consola Presidencial de Forma Segura");
        print!("Selecciona una opción (1-2): ");
        io::stdout().flush().unwrap();
        match leer_teclado().as_str() {
            "1" => { limpiar_pantalla(); println!("[SINCRO] Analizando registro inmutable..."); }
            "2" => { println!("\n=== SESIÓN DE DIRECCIÓN GENERAL CERRADA ==="); break; }
            _ => println!("[AVISO] Comando de control no reconocido."),
        }
    }
}

pub fn procesar_flujo_usuario(core: &mut KovolCore) {
    core.write_log("visumac", "CONCEDID");
    println!("\n[ACCESO CONCEDIDO] Bienvenido al Core Bancario CICS.");
    println!("\x1b[32m💳 CUENTA ASIGNADA: {}\x1b[0m", core.cuenta_iban);
    println!("\x1b[32m📱 TARJETA MONEDERO: {}\x1b[0m", core.tarjeta_monedero);
    loop {
        println!("\n------------------------------------------------");
        println!("MENU PRINCIPAL KOVOL | SALDO ACTUAL: {:.2}", core.saldo);
        println!("1. Depositar fondos");
        println!("2. Retirar fondos");
        println!("3. Salir del sistema");
        print!("Selecciona una opcion (1-3): ");
        io::stdout().flush().unwrap();
        match leer_teclado().as_str() {
            "1" => {
                print!("Monto a depositar: "); io::stdout().flush().unwrap();
                let monto = leer_teclado();
                core.depositar(&monto);
            }
            "2" => {
                print!("Monto a retirar: "); io::stdout().flush().unwrap();
                let monto = leer_teclado();
                core.retirar(&monto);
            }
            "3" => { println!("\n=== APAGANDO MAINFRAME KOVOL ==="); break; }
            _ => println!("[ERROR] Opcion no valida en la arquitectura."),
        }
    }
}
