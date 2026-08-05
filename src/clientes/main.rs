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
                    if buffer.trim().is_empty() { continue; }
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
            auditoria.push(format!("Purgado cliente ID: {}", id));
            let _ = db.guardar_
println!("4. Dar de baja lógica temporal (Inactivar)");
println!("5. Destrucción física crítica (Purgar)");
println!("6. Salir del gestor de clientes");
print!("Selecciona una acción (1-6): ");
io::stdout().flush().unwrap();
let mut input = String::new();
io::stdin().read_line(&mut input).unwrap();
let m_clone = Arc::clone(&manager);
match input.trim() {
"1" => {
if let Ok(mut audit) = auditoria.lock() {
registrar_cliente(&m_clone, &mut audit);
}
}
"2" => consultar_cliente(&m_clone),
"3" => {
if let Ok(mut audit) = auditoria.lock() {
actualizar_cliente(&m_clone, &mut audit);
}
}
"4" => {
if let Ok(mut audit) = auditoria.lock() {
inactivar_cliente(&m_clone, &mut audit);
}
}
"5" => {
if let Ok(mut audit) = auditoria.lock() {
borrar_cliente(&m_clone, &mut audit);
}
}
"6" => {
println!("\n=== CERRANDO GESTOR DE CLIENTES KOVOL ===");
break;
}
_ => println!("[ERROR] Opción inválida en el gestor de subprocesos."),
}
}
}
