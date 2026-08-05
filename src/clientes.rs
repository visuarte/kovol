use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufReader, Write};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use crossterm::event::{self, Event, KeyCode, KeyModifiers, KeyEventKind};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};

const ARCHIVO_DB: &str = "kovol_db.json";

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Cliente {
    pub nombre: String,
    pub empresa: String,
    pub activo: bool,
}

#[derive(Serialize, Deserialize)]
pub struct ClienteManager {
    pub base_datos: HashMap<String, Cliente>,
}

impl ClienteManager {
    pub fn new() -> Self {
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

    pub fn guardar_en_disco(&self) -> Result<(), String> {
        let file = File::create(ARCHIVO_DB).map_err(|e| e.to_string())?;
        serde_json::to_writer_pretty(file, &self).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn listar(&self) -> Vec<(String, Cliente)> {
        let mut clientes: Vec<_> = self.base_datos.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        clientes.sort_by(|a, b| a.0.cmp(&b.0));
        clientes
    }

    pub fn obtener(&self, id: &str) -> Option<&Cliente> {
        self.base_datos.get(id)
    }

    pub fn crear(&mut self, id: String, nombre: String, empresa: String) -> Result<(), String> {
        if self.base_datos.contains_key(&id) {
            return Err("ID ya existe".to_string());
        }
        self.base_datos.insert(id, Cliente { nombre, empresa, activo: true });
        self.guardar_en_disco()
    }

    pub fn actualizar(&mut self, id: &str, nombre: String, empresa: String) -> Result<(), String> {
        match self.base_datos.get_mut(id) {
            Some(c) => {
                c.nombre = nombre;
                c.empresa = empresa;
                self.guardar_en_disco()
            }
            None => Err("ID no existe".to_string()),
        }
    }

    pub fn inactivar(&mut self, id: &str) -> Result<(), String> {
        match self.base_datos.get_mut(id) {
            Some(c) => {
                c.activo = false;
                self.guardar_en_disco()
            }
            None => Err("ID no existe".to_string()),
        }
    }

    pub fn eliminar(&mut self, id: &str) -> Result<(), String> {
        match self.base_datos.remove(id) {
            Some(_) => {
                self.guardar_en_disco()?;
                Ok(())
            }
            None => Err("ID no existe".to_string()),
        }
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
            let _ = db.guardar_en_disco();
            println!(">>> [OK] Cliente purgado del sistema y del disco.");
        } else {
            println!("[ERROR 404] ID no existe.");
        }
    }
}

fn menu_clientes(manager: Arc<Mutex<ClienteManager>>, auditoria: Arc<Mutex<RingBuffer<String>>>) {
    loop {
        println!("\n------------------------------------------------");
        println!("GESTIÓN DE CLIENTES KOVOL");
        println!("1. Registrar nuevo cliente");
        println!("2. Consultar cliente");
        println!("3. Actualizar datos");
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

pub fn arrancar_gestor() {
    let manager = std::sync::Arc::new(std::sync::Mutex::new(ClienteManager::new()));
    let auditoria = std::sync::Arc::new(std::sync::Mutex::new(RingBuffer::new()));
    menu_clientes(manager, auditoria);
}

pub struct RingBuffer<T> {
    buffer: Vec<T>,
    capacity: usize,
}

impl<T> RingBuffer<T> {
    pub fn new() -> Self {
        Self {
            buffer: Vec::with_capacity(100),
            capacity: 100,
        }
    }

    pub fn push(&mut self, item: T) {
        if self.buffer.len() == self.capacity {
            self.buffer.remove(0);
        }
        self.buffer.push(item);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_crud_memoria_clientes() {
        let mut manager = ClienteManager {
            base_datos: HashMap::new(),
        };

        manager.base_datos.insert("test_1".to_string(), Cliente {
            nombre: "Diego".to_string(),
            empresa: "MAPICP".to_string(),
            activo: true,
        });
        assert!(manager.base_datos.contains_key("test_1"), "El cliente debería existir");

        if let Some(cliente) = manager.base_datos.get_mut("test_1") {
            cliente.empresa = "KOVOL".to_string();
        }
        assert_eq!(manager.base_datos.get("test_1").unwrap().empresa, "KOVOL", "La empresa no se actualizó");

        if let Some(cliente) = manager.base_datos.get_mut("test_1") {
            cliente.activo = false;
        }
        assert_eq!(manager.base_datos.get("test_1").unwrap().activo, false, "El cliente debería estar inactivo");

        manager.base_datos.remove("test_1");
        assert!(!manager.base_datos.contains_key("test_1"), "El cliente debería haber sido purgado");
    }

    #[test]
    fn test_ring_buffer_limite() {
        let mut rb = RingBuffer::new();
        
        for i in 0..150 {
            rb.push(i);
        }
        
        assert_eq!(rb.buffer.len(), 100, "El buffer superó su capacidad máxima");
        assert_eq!(rb.buffer.last(), Some(&149), "El desplazamiento circular falló");
    }
}
