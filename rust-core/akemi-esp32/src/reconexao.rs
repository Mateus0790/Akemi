//! Backoff de reconexão: Wi-Fi/núcleo caiu, tenta de novo sem martelar.
//!
//! Começa em 1 s, dobra até o teto de 60 s, e zera quando conecta. Sem
//! aleatoriedade de propósito: comportamento previsível numa placa só.

#[derive(Debug, Clone, Copy)]
pub struct Backoff {
    atual_ms: u64,
}

pub const INICIAL_MS: u64 = 1_000;
pub const TETO_MS: u64 = 60_000;

impl Default for Backoff {
    fn default() -> Self {
        Self::novo()
    }
}

impl Backoff {
    pub fn novo() -> Self {
        Backoff { atual_ms: INICIAL_MS }
    }

    /// Espera da próxima tentativa; já prepara a seguinte (dobrando).
    pub fn proxima_espera_ms(&mut self) -> u64 {
        let espera = self.atual_ms;
        self.atual_ms = (self.atual_ms * 2).min(TETO_MS);
        espera
    }

    pub fn conectou(&mut self) {
        self.atual_ms = INICIAL_MS;
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn dobra_ate_o_teto_e_zera_ao_conectar() {
        let mut backoff = Backoff::novo();
        assert_eq!(backoff.proxima_espera_ms(), 1_000);
        assert_eq!(backoff.proxima_espera_ms(), 2_000);
        assert_eq!(backoff.proxima_espera_ms(), 4_000);
        for _ in 0..10 {
            backoff.proxima_espera_ms();
        }
        assert_eq!(backoff.proxima_espera_ms(), TETO_MS);
        backoff.conectou();
        assert_eq!(backoff.proxima_espera_ms(), INICIAL_MS);
    }
}
