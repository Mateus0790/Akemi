//! Servo com limites seguros — a única ação física deste corpo.
//!
//! Ação física nunca é livre: só entra pela `action` nomeada `servo_mover`
//! (o núcleo já checou quem pediu e o "sim"), o ângulo é clampado na faixa
//! mecânica configurada, a velocidade tem teto, e `servo_parar` congela na
//! hora. Ângulo/velocidade absurdos vindos da rede viram o limite, não um
//! movimento brusco que quebra a engrenagem ou o corpo impresso.

/// Ações físicas que este corpo aceita. Qualquer outra `action` é negada.
pub const ACOES_FISICAS: [&str; 2] = ["servo_mover", "servo_parar"];

#[derive(Debug, Clone, Copy)]
pub struct ServoSeguro {
    min_graus: f32,
    max_graus: f32,
    velocidade_max_graus_s: f32,
    atual: f32,
    alvo: f32,
    velocidade: f32,
}

impl ServoSeguro {
    /// Faixa padrão conservadora para um pescoço de mesa: 30°–150° de um
    /// servo de 180°, no máximo 60°/s. Ajustar na montagem real.
    pub fn padrao() -> Self {
        Self::novo(30.0, 150.0, 60.0, 90.0)
    }

    pub fn novo(min_graus: f32, max_graus: f32, velocidade_max: f32, inicial: f32) -> Self {
        let (min_graus, max_graus) = if min_graus <= max_graus {
            (min_graus, max_graus)
        } else {
            (max_graus, min_graus)
        };
        let inicial = inicial.clamp(min_graus, max_graus);
        ServoSeguro {
            min_graus,
            max_graus,
            velocidade_max_graus_s: velocidade_max.abs().max(1.0),
            atual: inicial,
            alvo: inicial,
            velocidade: 0.0,
        }
    }

    pub fn atual(&self) -> f32 {
        self.atual
    }

    pub fn alvo(&self) -> f32 {
        self.alvo
    }

    /// Pede um movimento. Devolve o alvo já clampado (o que vai acontecer
    /// de verdade) para o `action_result` ser honesto.
    pub fn mover_para(&mut self, angulo_graus: f32, velocidade_graus_s: f32) -> f32 {
        // NaN/infinito da rede não vira movimento: fica onde está.
        if !angulo_graus.is_finite() {
            self.alvo = self.atual;
            return self.alvo;
        }
        self.alvo = angulo_graus.clamp(self.min_graus, self.max_graus);
        let velocidade = if velocidade_graus_s.is_finite() {
            velocidade_graus_s.abs()
        } else {
            self.velocidade_max_graus_s
        };
        self.velocidade = velocidade.clamp(1.0, self.velocidade_max_graus_s);
        self.alvo
    }

    /// Parada imediata: o alvo vira a posição atual.
    pub fn parar(&mut self) {
        self.alvo = self.atual;
        self.velocidade = 0.0;
    }

    /// Avança o movimento em `dt_s` segundos. Devolve a posição atual
    /// para o driver escrever o pulso PWM correspondente.
    pub fn avancar(&mut self, dt_s: f32) -> f32 {
        if dt_s <= 0.0 || self.velocidade <= 0.0 {
            return self.atual;
        }
        let passo = self.velocidade * dt_s;
        let distancia = self.alvo - self.atual;
        self.atual = if distancia.abs() <= passo {
            self.alvo
        } else {
            self.atual + passo * distancia.signum()
        };
        self.atual
    }

    pub fn em_movimento(&self) -> bool {
        (self.alvo - self.atual).abs() > f32::EPSILON
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn angulo_e_clampado_na_faixa_mecanica() {
        let mut servo = ServoSeguro::padrao();
        assert_eq!(servo.mover_para(999.0, 30.0), 150.0);
        assert_eq!(servo.mover_para(-999.0, 30.0), 30.0);
    }

    #[test]
    fn velocidade_tem_teto() {
        let mut servo = ServoSeguro::padrao();
        servo.mover_para(150.0, 10_000.0);
        // 1 s no teto de 60°/s a partir de 90°: chega a 150, não além.
        assert_eq!(servo.avancar(0.5), 120.0);
        assert_eq!(servo.avancar(0.5), 150.0);
        assert!(!servo.em_movimento());
    }

    #[test]
    fn parar_congela_na_hora() {
        let mut servo = ServoSeguro::padrao();
        servo.mover_para(150.0, 60.0);
        servo.avancar(0.25);
        servo.parar();
        let onde = servo.atual();
        assert_eq!(servo.avancar(1.0), onde);
        assert!(!servo.em_movimento());
    }

    #[test]
    fn nan_da_rede_nao_move() {
        let mut servo = ServoSeguro::padrao();
        assert_eq!(servo.mover_para(f32::NAN, 30.0), 90.0);
        assert_eq!(servo.mover_para(f32::INFINITY, 30.0), 90.0);
        assert!(!servo.em_movimento());
    }
}
