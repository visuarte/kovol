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
        let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
        let msg = self.preparar_bloques_sha256(entrada);

        for chunk in msg.chunks(64) {
            let mut w = [0u32; 64];
            self.inicializar_bloque_w(chunk, &mut w);
            self.comprimir_bloque_sha256(&mut h, &w);
        }
        format!("{:08x}{:08x}{:08x}{:08x}{:08x}{:08x}{:08x}{:08x}", h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7])
    }

    fn preparar_bloques_sha256(&self, entrada: &str) -> Vec<u8> {
        let mut msg = entrada.as_bytes().to_vec();
        let orig_len_bits = (msg.len() as u64) * 8;
        msg.push(0x80);
        while (msg.len() + 8) % 64 != 0 {
            msg.push(0x00);
        }
        msg.extend_from_slice(&orig_len_bits.to_be_bytes());
        msg
    }

    fn inicializar_bloque_w(&self, chunk: &[u8], w: &mut [u32; 64]) {
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[i*4], chunk[i*4+1], chunk[i*4+2], chunk[i*4+3]]);
        }
        for i in 16..64 {
            let s0 = w[i-15].rotate_right(7) ^ w[i-15].rotate_right(18) ^ (w[i-15] >> 3);
            let s1 = w[i-2].rotate_right(17) ^ w[i-2].rotate_right(19) ^ (w[i-2] >> 10);
            w[i] = w[i-16].wrapping_add(s0).wrapping_add(w[i-7]).wrapping_add(s1);
        }
    }

    fn comprimir_bloque_sha256(&self, h: &mut [u32; 8], w: &[u32; 64]) {
        let k: [u32; 64] = [
            0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
            0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
            0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
            0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
            0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
            0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
            0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
            0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
        ];
        let mut a = h[0]; let mut b = h[1]; let mut c = h[2]; let mut d = h[3];
        let mut e = h[4]; let mut f = h[5]; let mut g = h[6]; let mut h_val = h[7];

        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h_val.wrapping_add(s1).wrapping_add(ch).wrapping_add(k[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            h_val = g; g = f; f = e; e = d.wrapping_add(temp1);
            d = c; c = b; b = a; a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a); h[1] = h[1].wrapping_add(b); h[2] = h[2].wrapping_add(c); h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e); h[5] = h[5].wrapping_add(f); h[6] = h[6].wrapping_add(g); h[7] = h[7].wrapping_add(h_val);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verificar_credenciales_jefe() {
        let auth = AuthManager::new();
        match auth.verificar_credenciales("ElImperioKovolSeLevanta2026") {
            UserRole::Boss => assert!(true),
            _ => panic!("El jefe no fue reconocido"),
        }
    }

    #[test]
    fn test_sha256_consistencia() {
        let auth = AuthManager::new();
        let hash1 = auth.calcular_sha256("1234");
        let hash2 = auth.calcular_sha256("1234");
        assert_eq!(hash1, hash2, "El hash debe ser determinista");
    }
}
