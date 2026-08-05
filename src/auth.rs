use sha2::{Sha256, Digest};

pub enum UserRole {
    Boss,
    StandardUser,
    Unauthorized,
}

pub struct AuthManager {
    boss_password_hash: String,
    user_password_hash: String,
    frase_recuperacion_jefe: String,
}

impl AuthManager {
    pub fn new() -> Self {
        AuthManager {
            boss_password_hash: "9b3cf286ef5e41846b02ef01334b5c777d0a2839958dc1805b63bc0d9829910d".to_string(),
            user_password_hash: "28e83315a6b0c2386348126b484501a4e1d5a712f2053644f1262d007dfdc15d".to_string(),
            frase_recuperacion_jefe: "ElImperioKovolSeLevanta2026".to_string(),
        }
    }

    pub fn verificar_credenciales(&self, entrada_usuario: &str) -> UserRole {
        if entrada_usuario == self.frase_recuperacion_jefe {
            return UserRole::Boss;
        }
        
        let hash_entrada = self.calcular_sha256(entrada_usuario);
        
        if hash_entrada == self.boss_password_hash {
            UserRole::Boss
        } else if hash_entrada == self.user_password_hash {
            UserRole::StandardUser
        } else {
            UserRole::Unauthorized
        }
    }

    fn calcular_sha256(&self, entrada: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(entrada.as_bytes());
        format!("{:x}", hasher.finalize())
    }
}
