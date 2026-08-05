use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufReader, Write};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode, KeyModifiers, KeyEventKind};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};

#[path = "../ring_buffer.rs"]
mod ring_buffer;
use ring_buffer::RingBuffer;

const VERSION: &str = "3.2";
const ARCHIVO_DB: &str = "kovol_db.json";

#[derive(Serialize, Deserialize, Clone)]
struct Cliente {
    nombre: String,
    empresa: String,
    activo: bool,
}

#[derive(Serialize, Deserialize)]
struct ClienteManager {
    base_datos: HashMap<String, Cliente>,
}

impl ClienteManager {
    fn new() -> Self {
        if let Ok(file) = File::open(ARCHIVO_DB) {
            let reader = BufReader::new(file);
            if let Ok(manager) = serde_json::from_reader(reader) {
                return manager;
            }
        }

        let mut manager = ClienteManager {
            base_datos: HashMap::new(),
        };
        manager.base_datos.insert(
            "1".to_string(),
            Cliente {
                nombre: "visumac".to_string(),
                empresa: "KOVOL Corp".to_string(),
                activo: true,
            },
        );
        manager
    }

    fn guardar_en_disco(&self) -> Result<(), String> {
        let file = File::create(ARCHIVO_DB).map_err(|e| e.to_string())?;
        serde_json::to_writer_pretty(file, &self).map_err(|e| e.to_string())?;
        Ok(())
    }
}

// --- INTERFACES DE USUARIO ---
fn leer_campo_interactivo(prompt: &str) -> Option<String> {
    let mut buffer = String::new();
    disable_raw_mode().unwrap();
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    enable_raw_mode().unwrap();

    loop {
        if let Ok(Event::Key(key_event)) = event::read() {
            if key_event.kind != KeyEventKind::Press { continue; }
            
            match key_event.code {
                KeyCode::Char('s') if key_event.modifiers.contains(KeyModifiers::CONTROL) => {
                    if buffer.trim().is_empty() { continue; } // BLOQUEO: Ignora el guardado si está vacío
                    
                    disable_raw_mode().unwrap();
                    println!(" [GUARDADO]");
                    return Some(buffer.trim().to_string());
                }
                KeyCode::Esc | KeyCode::Char('c') if key_event.modifiers.contains(KeyModifiers::CONTROL) => {
                    disable_raw_mode().unwrap();
                    println!(" [CANCELADO]");
                    return None;
                }
                KeyCode::Enter => {
                    disable_raw_mode().unwrap();
                    print!(" -> Usa [Ctrl + S] para confirmar o [ESC] para salir del campo: ");
                    io::stdout().flush().unwrap();
                    enable_raw_mode().unwrap();
                }
                KeyCode::Backspace => {
                    if !buffer.is_empty() {
                        buffer.pop();
                        print!("\x1b[D \x1b[D");
                        io::stdout().flush().unwrap();
                    }
                }
                KeyCode::Char(c) => {
                    buffer.push(c);
                    print!("{}", c);
                    io::stdout().flush().unwrap();
                }
                _ => {}
            }
        }
    }
}

fn leer_contrasena_oculta() -> String {
    let mut contrasena = String::new();
    enable_raw_mode().unwrap();
    loop {
        if let Ok(Event::Key(key_event)) = event::read() {
            if key_event.kind == KeyEventKind::Press {
                match key_event.code {
                    KeyCode::Enter => {
                        disable_raw_mode().unwrap();
                        println!();
                        break;
                    }
                    KeyCode::Char('c') if key_event.modifiers.contains(KeyModifiers::CONTROL) => {
                        disable_raw_mode().unwrap();
                        return String::new();
                    }
                    KeyCode::Backspace => {
                        if !contrasena.is_empty() {
                            contrasena.pop();
                            print!("\x1b[D \x1b[D");
                            io::stdout().flush().unwrap();
                        }
                    }
                    KeyCode::Char(c) => {
                        contrasena.push(c);
                        print!("*");
                        io::stdout().flush().unwrap();
                    }
                    _ => {}
                }
            }
        }
    }
    contrasena
}

// --- FUNCIONES DE LÓGICA DE NEGOCIO ---
fn registrar_cliente(manager: &Mutex<ClienteManager>, auditoria: &mut RingBuffer<String>) {
    println!("\n\n=== [1] FORMULARIO DE REGISTRO ===");
    let mut db = manager.lock().unwrap();
    
    if let Some(id) = leer_campo_interactivo("ID único: ") {
        if db.base_datos.contains_key(&id) {
            println!("[ERROR] El ID ya existe.");
        } else if let Some(nombre) = leer_campo_interactivo("Nombre: ") {
            if let Some(empresa) = leer_campo_interactivo("Empresa: ") {
                db.base_datos.insert(id.clone(), Cliente { nombre, empresa, activo: true });
                auditoria.push(format!("Creado cliente ID: {}", id));
                let _ = db.guardar_en_disco();
                println!(">>> [OK] Cliente guardado y consolidado en disco.");
            }
        }
    }
}

fn consultar_cliente(manager: &Mutex<ClienteManager>) {
    println!("\n\n=== [2] CONSULTA DE REGISTROS ===");
    if let Some(id) = leer_campo_interactivo("Introduce el ID a buscar: ") {
        let inicio = Instant::now();
        if let Some(c) = manager.lock().unwrap().base_datos.get(&id) {
            let estado = if c.activo { "ACTIVO" } else { "INACTIVO" };
            println!("\nID: {}\nNombre: {}\nEmpresa: {}\nEstado: {}", id, c.nombre, c.empresa, estado);
            println!("⏱️ [PROFILER] Búsqueda completada en: {} μs", inicio.elapsed().as_micros());
        } else {
            println!("[ERROR 404] No encontrado.");
        }
    }
}

fn actualizar_cliente(manager: &Mutex<ClienteManager>, auditoria: &mut RingBuffer<String>) {
    println!("\n\n=== [3] MODIFICACIÓN DE DATOS ===");
    if let Some(id) = leer_campo_interactivo("ID a modificar: ") {
        let mut db = manager.lock().unwrap();
        if db.base_datos.contains_key(&id) {
            if let Some(nombre) = leer_campo_interactivo("Nuevo nombre: ") {
                if let Some(empresa) = leer_campo_interactivo("Nueva empresa: ") {
                    if let Some(c) = db.base_datos.get_mut(&id) {
                        c.nombre = nombre;
                        c.empresa = empresa;
                        auditoria.push(format!("Actualizado cliente ID: {}", id));
                        let _ = db.guardar_en_disco();
                        println!(">>> [OK] Registro actualizado en disco.");
                    }
                }
            }
        } else {
            println!("[ERROR 404] ID no existe.");
        }
    }
}

fn inactivar_cliente(manager: &Mutex<ClienteManager>, auditoria: &mut RingBuffer<String>) {
    println!("\n\n=== [4] BAJA LÓGICA TEMPORAL ===");
    if let Some(id) = leer_campo_interactivo("ID para inactivar: ") {
        let mut db = manager.lock().unwrap();
        if let Some(c) = db.base_datos.get_mut(&id) {
            c.activo = false;
            auditoria.push(format!("Inactivado cliente ID: {}", id));
            let _ = db.guardar_en_disco();
            println!(">>> [OK] Estado modificado a [INACTIVO] en disco.");
        } else {
            println!("[ERROR 404] No existe.");
        }
    }
}

fn borrar_cliente(manager: &Mutex<ClienteManager>, auditoria: &mut RingBuffer<String>) {
    println!("\n\n⚠️ === [5] DESTRUCCIÓN FÍSICA CRÍTICA ===");
    if let Some(id) = leer_campo_interactivo("ID para purgar del sistema: ") {
        let mut db = manager.lock().unwrap();
        if db.base_datos.remove(&id).is_some() {
            auditoria.push(format!("Borrado físico cliente ID: {}", id));
            let _ = db.guardar_en_disco();
            println!(">>> [💥 CRITICAL OK] Registro destruido en disco.");
        } else {
            println!("[ERROR 404] Registro no encontrado.");
        }
    }
}

fn listar_clientes(manager: &Mutex<ClienteManager>, auditoria: &RingBuffer<String>) {
    println!("\n\n=== [6] ESCANEO MASIVO DE TABLAS ===");
    let inicio = Instant::now();
    for (id, c) in &manager.lock().unwrap().base_datos {
        let estado = if c.activo { "ACTIVO" } else { "INACTIVO" };
        println!("ID: {} | Nombre: {:<12} | Empresa: {:<15} | [{}]", id, c.nombre, c.empresa, estado);
    }
    println!("⏱️ [PROFILER] Tabla mapeada en: {} μs", inicio.elapsed().as_micros());
    
    println!("\n=== AUDITORÍA: ÚLTIMAS ACCIONES ===");
    for accion in auditoria.listar() {
        println!("-> {}", accion);
    }
}

// --- NÚCLEO ---
fn main() {
    println!("=== SISTEMA DE GESTION DE CLIENTES KOVOL v{} ===", VERSION);
    let contrasena_maestra = "KovolCorp2026";
    
    print!("Introduce la contraseña alfanumerica de acceso: ");
    io::stdout().flush().unwrap();
    
    if leer_contrasena_oculta() != contrasena_maestra {
        println!("[ACCESO DENEGADO]");
        return;
    }

    let manager = Arc::new(Mutex::new(ClienteManager::new()));
    let ejecucion_activa = Arc::new(Mutex::new(true));
    let mut log_auditoria: RingBuffer<String> = RingBuffer::new(5);

    let reloj_activa = Arc::clone(&ejecucion_activa);
    thread::spawn(move || {
        while *reloj_activa.lock().unwrap() {
            let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S");
            print!("\x1b[s\x1b[1;1H\x1b[2K[MAINFRAME LIVE CLOCK: {}]\x1b[u", timestamp);
            io::stdout().flush().unwrap();
            thread::sleep(Duration::from_secs(1));
        }
    });

    enable_raw_mode().unwrap();

    loop {
        // LIMPIEZA DE PANTALLA: Borra todo y mueve el cursor a la fila 3
        print!("\x1b[2J\x1b[3;1H"); 
        
        disable_raw_mode().unwrap();
        println!("------------------------------------------------");
        println!("MENU PRINCIPAL KOVOL v{} | NAVEGACIÓN NUMÉRICA:", VERSION);
        println!("1. Registrar Cliente        | 2. Consultar Cliente por ID");
        println!("3. Actualizar Cliente       | 4. Inactivación Lógica");
        println!("5. Borrado Físico Crítico   | 6. Listar Base de Datos + Profiler");
        println!("7. Salir del Sistema");
        println!("------------------------------------------------");
        println!("💡 Dentro de un formulario: [Ctrl + S] Guardar | [ESC] Cancelar");
        print!("Selecciona una opción (1-7): ");
        io::stdout().flush().unwrap();
        enable_raw_mode().unwrap();

        if let Ok(Event::Key(key_event)) = event::read() {
            if key_event.kind != KeyEventKind::Press { continue; }

            match key_event.code {
                KeyCode::Char('1') => {
                    disable_raw_mode().unwrap();
                    registrar_cliente(&manager, &mut log_auditoria);
                    enable_raw_mode().unwrap();
                }
                KeyCode::Char('2') => {
                    disable_raw_mode().unwrap();
                    consultar_cliente(&manager);
                    enable_raw_mode().unwrap();
                }
                KeyCode::Char('3') => {
                    disable_raw_mode().unwrap();
                    actualizar_cliente(&manager, &mut log_auditoria);
                    enable_raw_mode().unwrap();
                }
                KeyCode::Char('4') => {
                    disable_raw_mode().unwrap();
                    inactivar_cliente(&manager, &mut log_auditoria);
                    enable_raw_mode().unwrap();
                }
                KeyCode::Char('5') => {
                    disable_raw_mode().unwrap();
                    borrar_cliente(&manager, &mut log_auditoria);
                    enable_raw_mode().unwrap();
                }
                KeyCode::Char('6') => {
                    disable_raw_mode().unwrap();
                    listar_clientes(&manager, &log_auditoria);
                    
                    // Pausa para que puedas leer el escaneo antes de que limpie la pantalla en la siguiente vuelta
                    println!("\nPresiona [Enter] para continuar...");
                    let mut dummy = String::new();
                    io::stdin().read_line(&mut dummy).unwrap();
                    
                    enable_raw_mode().unwrap();
                }
                KeyCode::Char('7') | KeyCode::Esc => {
                    disable_raw_mode().unwrap();
                    *ejecucion_activa.lock().unwrap() = false;
                    let db = manager.lock().unwrap();
                    let _ = db.guardar_en_disco();
                    println!("\n\n=== BASE DE DATOS GUARDADA EN DISCO ===");
                    println!("=== APAGANDO MAINFRAME KOVOL v{} ===", VERSION);
                    break;
                }
                _ => {}
            }
        }
    }
}
