//! Fila de `say`: o núcleo manda falar, o corpo fala um de cada vez.
//!
//! `stop` descarta a fila inteira e interrompe o atual — os ids descartados
//! voltam para quem chamou avisar o núcleo com `spoken`/`interrompido`,
//! para o núcleo não ficar esperando uma fala que nunca vem.

use std::collections::VecDeque;

/// Teto da fila: placa não é depósito de fala. Acima disso, o `say` novo
/// é recusado (quem chamou avisa `spoken` com status de erro).
pub const MAX_FILA: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fala {
    pub id: i64,
    pub texto: String,
}

#[derive(Debug, Default)]
pub struct FilaDeFala {
    fila: VecDeque<Fala>,
    atual: Option<Fala>,
}

impl FilaDeFala {
    pub fn nova() -> Self {
        Self::default()
    }

    /// Enfileira. `Err(id)` se a fila estiver cheia.
    pub fn enfileirar(&mut self, fala: Fala) -> Result<(), i64> {
        if self.fila.len() >= MAX_FILA {
            return Err(fala.id);
        }
        self.fila.push_back(fala);
        Ok(())
    }

    /// Começa a próxima fala se não houver uma em andamento.
    pub fn comecar_proxima(&mut self) -> Option<&Fala> {
        if self.atual.is_none() {
            self.atual = self.fila.pop_front();
        }
        self.atual.as_ref()
    }

    /// A fala atual terminou: devolve o id para avisar `spoken`.
    pub fn terminou_atual(&mut self) -> Option<i64> {
        self.atual.take().map(|f| f.id)
    }

    pub fn falando(&self) -> bool {
        self.atual.is_some()
    }

    /// `stop` do núcleo: descarta atual + fila, devolve todos os ids.
    pub fn parar_tudo(&mut self) -> Vec<i64> {
        let mut ids = Vec::new();
        if let Some(atual) = self.atual.take() {
            ids.push(atual.id);
        }
        ids.extend(self.fila.drain(..).map(|f| f.id));
        ids
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn fala(id: i64) -> Fala {
        Fala { id, texto: format!("fala {id}") }
    }

    #[test]
    fn fala_um_de_cada_vez_na_ordem() {
        let mut fila = FilaDeFala::nova();
        fila.enfileirar(fala(1)).unwrap();
        fila.enfileirar(fala(2)).unwrap();
        assert_eq!(fila.comecar_proxima().unwrap().id, 1);
        assert_eq!(fila.comecar_proxima().unwrap().id, 1); // não pula pro 2
        assert_eq!(fila.terminou_atual(), Some(1));
        assert_eq!(fila.comecar_proxima().unwrap().id, 2);
        assert!(fila.falando());
    }

    #[test]
    fn stop_descarta_tudo_e_devolve_ids() {
        let mut fila = FilaDeFala::nova();
        fila.enfileirar(fala(1)).unwrap();
        fila.enfileirar(fala(2)).unwrap();
        fila.enfileirar(fala(3)).unwrap();
        fila.comecar_proxima();
        assert_eq!(fila.parar_tudo(), vec![1, 2, 3]);
        assert!(!fila.falando());
        assert!(fila.comecar_proxima().is_none());
    }

    #[test]
    fn fila_cheia_recusa_sem_perder_as_outras() {
        let mut fila = FilaDeFala::nova();
        for id in 0..MAX_FILA as i64 {
            fila.enfileirar(fala(id)).unwrap();
        }
        assert_eq!(fila.enfileirar(fala(99)), Err(99));
        assert_eq!(fila.comecar_proxima().unwrap().id, 0);
    }
}
