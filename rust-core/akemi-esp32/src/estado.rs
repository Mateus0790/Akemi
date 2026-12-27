//! Máquina de estados dos olhos/expressão do display redondo.
//!
//! Regra da visão da Akemi: microfone ligado exige indicador visual sempre
//! visível. Por isso `indicador_microfone()` é derivado do estado — não
//! existe caminho em que o corpo ouça sem mostrar que está ouvindo.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estado {
    /// Acordada, sem fazer nada: olhos abertos, piscando de vez em quando.
    Idle,
    /// Ouvindo o dono (microfone aberto — indicador obrigatório).
    Ouvindo,
    /// Falando um `say` do núcleo.
    Falando,
    /// Esperando o núcleo pensar/responder.
    Pensando,
    /// Pausada pelo dono ou sem núcleo: olhos fechados, presença mínima.
    Dormindo,
    /// Algo quebrou (Wi-Fi caiu, token recusado): olhos de erro, sem travar.
    Erro,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Evento {
    Conectou,
    Desconectou,
    DonoComecouAFalar,
    DonoParouDeFalar,
    ComecouAFalar,
    TerminouDeFalar,
    EsperandoResposta,
    Pausou,
    Retomou,
    Falhou,
}

#[derive(Debug, Clone, Copy)]
pub struct Olhos {
    estado: Estado,
    pausado: bool,
}

impl Default for Olhos {
    fn default() -> Self {
        Self::novo()
    }
}

impl Olhos {
    pub fn novo() -> Self {
        // Nasce dormindo: só acorda quando o núcleo aceita o hello.
        Olhos { estado: Estado::Dormindo, pausado: false }
    }

    pub fn estado(&self) -> Estado {
        self.estado
    }

    /// Indicador visual do microfone: aceso sempre que estiver ouvindo.
    pub fn indicador_microfone(&self) -> bool {
        self.estado == Estado::Ouvindo
    }

    pub fn aplicar(&mut self, evento: Evento) {
        use Estado::*;
        use Evento::*;
        match evento {
            Pausou => {
                self.pausado = true;
                self.estado = Dormindo;
            }
            Retomou => {
                self.pausado = false;
                if self.estado == Dormindo {
                    self.estado = Idle;
                }
            }
            Falhou => self.estado = Erro,
            Desconectou => {
                if self.estado != Erro {
                    self.estado = Dormindo;
                }
            }
            Conectou => {
                self.estado = if self.pausado { Dormindo } else { Idle };
            }
            // Pausado não ouve, não fala, não pensa: presença mínima.
            _ if self.pausado => {}
            DonoComecouAFalar => self.estado = Ouvindo,
            DonoParouDeFalar => {
                if self.estado == Ouvindo {
                    self.estado = Pensando;
                }
            }
            EsperandoResposta => self.estado = Pensando,
            ComecouAFalar => self.estado = Falando,
            TerminouDeFalar => {
                if self.estado == Falando {
                    self.estado = Idle;
                }
            }
        }
    }

    /// Piscada determinística a partir do relógio (ms desde o boot):
    /// fecha por 120 ms a cada ~4 s nos estados acordados. Função pura
    /// para o driver do display só desenhar o que ela mandar.
    pub fn piscando(&self, agora_ms: u64) -> bool {
        match self.estado {
            Estado::Dormindo | Estado::Erro => false,
            _ => agora_ms % 4000 < 120,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nasce_dormindo_e_acorda_no_welcome() {
        let mut olhos = Olhos::novo();
        assert_eq!(olhos.estado(), Estado::Dormindo);
        olhos.aplicar(Evento::Conectou);
        assert_eq!(olhos.estado(), Estado::Idle);
    }

    #[test]
    fn ouvir_mostra_indicador_e_depois_pensa() {
        let mut olhos = Olhos::novo();
        olhos.aplicar(Evento::Conectou);
        olhos.aplicar(Evento::DonoComecouAFalar);
        assert_eq!(olhos.estado(), Estado::Ouvindo);
        assert!(olhos.indicador_microfone());
        olhos.aplicar(Evento::DonoParouDeFalar);
        assert_eq!(olhos.estado(), Estado::Pensando);
        assert!(!olhos.indicador_microfone());
    }

    #[test]
    fn falar_e_voltar_pro_idle() {
        let mut olhos = Olhos::novo();
        olhos.aplicar(Evento::Conectou);
        olhos.aplicar(Evento::ComecouAFalar);
        assert_eq!(olhos.estado(), Estado::Falando);
        olhos.aplicar(Evento::TerminouDeFalar);
        assert_eq!(olhos.estado(), Estado::Idle);
    }

    #[test]
    fn pausado_nao_ouve_nem_fala() {
        let mut olhos = Olhos::novo();
        olhos.aplicar(Evento::Conectou);
        olhos.aplicar(Evento::Pausou);
        olhos.aplicar(Evento::DonoComecouAFalar);
        olhos.aplicar(Evento::ComecouAFalar);
        assert_eq!(olhos.estado(), Estado::Dormindo);
        assert!(!olhos.indicador_microfone());
        olhos.aplicar(Evento::Retomou);
        assert_eq!(olhos.estado(), Estado::Idle);
    }

    #[test]
    fn erro_nao_e_apagado_por_desconexao() {
        let mut olhos = Olhos::novo();
        olhos.aplicar(Evento::Conectou);
        olhos.aplicar(Evento::Falhou);
        olhos.aplicar(Evento::Desconectou);
        assert_eq!(olhos.estado(), Estado::Erro);
        olhos.aplicar(Evento::Conectou);
        assert_eq!(olhos.estado(), Estado::Idle);
    }

    #[test]
    fn piscada_so_acordada() {
        let mut olhos = Olhos::novo();
        assert!(!olhos.piscando(0));
        olhos.aplicar(Evento::Conectou);
        assert!(olhos.piscando(0));
        assert!(!olhos.piscando(500));
        assert!(olhos.piscando(4000));
    }
}
