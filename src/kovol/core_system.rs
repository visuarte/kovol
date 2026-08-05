use chrono::Local;
use rust_decimal::Decimal;
use serde::{Serialize, Deserialize};
use std::fs::{OpenOptions, File};
use std::io::{Read, Write, BufReader, BufRead};
use std::str::FromStr;

pub fn get_ts_iso() -> String {
    Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string()
}

pub fn get_ts_utc() -> String {
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

pub fn get_ts_compact() -> String {
    Local::now().format("%Y%m%d_%H%M%S").to_string()
}

#[derive(Serialize, Deserialize)]
pub struct KovolState {
    pub saldo: Decimal,
    pub cuenta_iban: String,
    pub tarjeta_monedero: String,
}

pub struct KovolCore {
    pub saldo: Decimal,
    pub cuenta_iban: String,
    pub tarjeta_monedero: String,
    log_path: String,
    state_path: String,
}

impl KovolCore {
    pub fn new(log_path: &str, state_path: &str) -> Self {
        let mut saldo_inicial = Decimal::new(0, 2);
        let mut cuenta = String::new();
        let mut tarjeta = String::new();

        if let Ok(mut file) = File::open(state_path) {
            let mut contenido = String::new();
            if file.read_to_string(&mut contenido).is_ok() {
                if let Ok(estado_guardado) = serde_json::from_str::<KovolState>(&contenido) {
                    saldo_inicial = estado_guardado.saldo;
                    cuenta = estado_guardado.cuenta_iban;
                    tarjeta = estado_guardado.tarjeta_monedero;
                }
            }
        }
        if cuenta.is_empty() || tarjeta.is_empty() {
            let ts = get_ts_compact(); 
            cuenta = format!("ES21 4000 1234 5600 9876 {}", ts);
            tarjeta = format!("4532 7811 9024 {}", ts);
        }
        KovolCore { saldo: saldo_inicial, cuenta_iban: cuenta, tarjeta_monedero: tarjeta, log_path: log_path.to_string(), state_path: state_path.to_string() }
    }

    pub fn guardar_estado(&self) {
        let estado = KovolState { saldo: self.saldo, cuenta_iban: self.cuenta_iban.clone(), tarjeta_monedero: self.tarjeta_monedero.clone() };
        if let Ok(mut file) = File::create(&self.state_path) {
            if let Ok(json) = serde_json::to_string_pretty(&estado) {
                let _ = file.write_all(json.as_bytes());
            }
        }
    }

    pub fn write_log(&self, usuario: &str, estado: &str) {
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&self.log_path) {
            let ts = get_ts_utc();
            let _ = writeln!(file, "{:<24}{:<10}{:<8}", ts, usuario, estado);
        }
    }

    pub fn depositar(&mut self, monto: &str) {
        if let Ok(m) = Decimal::from_str(monto.trim()) {
            if m.is_sign_negative() || m.is_zero() {
                println!("[ERROR] El monto a depositar debe ser mayor a cero.");
                return;
            }
            self.saldo += m;
            println!(">>> [OK] Deposito de {:.2} procesado. Saldo: {:.2}", m, self.saldo);
            self.write_log("visumac", "DEPOSIT");
            self.guardar_estado();
        } else {
            println!("[CRASH MATH] Error de formato numerico.");
        }
    }

    pub fn retirar(&mut self, monto: &str) {
        if let Ok(m) = Decimal::from_str(monto.trim()) {
            if m.is_sign_negative() || m.is_zero() {
                println!("[ERROR] El monto a retirar debe ser mayor a cero.");
                return;
            }
            if self.saldo < m {
                println!("[DENIED 9001] Fondos insuficientes. Saldo actual: {:.2}", self.saldo);
            } else {
                self.saldo -= m;
                println!(">>> [OK] Retiro de {:.2} procesado. Saldo: {:.2}", m, self.saldo);
                self.write_log("visumac", "WITHDRAW");
                self.guardar_estado();
            }
        } else {
            println!("[CRASH MATH] Error de formato numerico.");
        }
    }

    pub fn mostrar_dashboard_jefe(&self) {
        let (mut dep, mut ret, mut conc, mut den) = (0, 0, 0, 0);
        if let Ok(file) = File::open(&self.log_path) {
            for linea in BufReader::new(file).lines().flatten() {
                if linea.contains("DEPOSIT") { dep += 1; }
                else if linea.contains("WITHDRAW") { ret += 1; }
                else if linea.contains("CONCEDID") { conc += 1; }
                else if linea.contains("DENIED") { den += 1; }
            }
        }
        let total = conc + den;
        let tasa = if total > 0 { (conc as f64 / total as f64) * 100.0 } else { 100.0 };

        println!("\n========================================================");
        println!("💼 CUADRO DE MANDO EJECUTIVO VIP - COVOL CORP");
        println!("========================================================");
        println!("💰 LIQUIDEZ TOTAL EN MAINFRAME : {:.2} EUR", self.saldo);
        println!("📊 ACTIVIDAD DE OPERACIONES    : {} Depósitos | {} Retiros", dep, ret);
        println!("🔒 ESTADO DE CIBERSEGURIDAD    : {:.1}% de Accesos Concedidos", tasa);
        println!("🛡️  AUDITORÍA DE RIESGOS        : {} Intentos de Intrusión Bloqueados", den);
        println!("========================================================");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_operaciones_matematicas() {
        let mut core = KovolCore::new("test_log.txt", "test_state.json");
        core.saldo = Decimal::new(100, 0); 

        core.retirar("40.50");
        assert_eq!(core.saldo.to_string(), "59.50");

        core.depositar("10.50");
        assert_eq!(core.saldo.to_string(), "70.00");

        let _ = std::fs::remove_file("test_log.txt");
        let _ = std::fs::remove_file("test_state.json");
    }
}
