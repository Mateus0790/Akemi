//! Traits de hardware: display, voz e servo atrás de uma fronteira.
//!
//! A placa alvo de referência é um ESP32-S3 com display touch redondo de
//! 1,75" (estilo Waveshare, como no desk bot do Grok), microfone e
//! alto-falante onboard, mais servos externos. Como a placa exata ainda
//! não está na mão, os drivers reais ainda não existem: a implementação
//! [`SomenteLog`] registra o que faria. Trocar por driver de verdade é
//! implementar estas traits — a lógica (estado, fila, protocolo, servo
//! seguro) não muda.
//!
//! Pinos: TODO configurável quando a placa for escolhida. Não chute pino
//! de display/áudio sem o esquemático da placa na frente.

use crate::estado::Estado;

/// Display redondo: desenha os olhos do estado + indicador de microfone.
pub trait Display {
    fn desenhar(&mut self, estado: Estado, piscando: bool, indicador_microfone: bool);
}

/// Saída de voz. Hoje o núcleo manda texto (`say`); o streaming de áudio
/// (TTS no núcleo → PCM na placa) é trabalho futuro — ver README.
pub trait Voz {
    /// Começa a falar o texto; devolve quando terminar ou for interrompida.
    fn falar(&mut self, texto: &str);
    fn parar(&mut self);
}

/// Servo físico: recebe a posição já limitada por [`crate::servo`].
pub trait ServoFisico {
    fn escrever_angulo(&mut self, graus: f32);
}

/// Implementação stub: só loga. É o que roda até a placa chegar.
#[derive(Debug, Default)]
pub struct SomenteLog;

impl Display for SomenteLog {
    fn desenhar(&mut self, estado: Estado, piscando: bool, indicador_microfone: bool) {
        eprintln!(
            "display: estado={estado:?} piscando={piscando} mic={indicador_microfone}"
        );
    }
}

impl Voz for SomenteLog {
    fn falar(&mut self, texto: &str) {
        eprintln!("voz (stub, sem áudio ainda): {texto}");
    }

    fn parar(&mut self) {
        eprintln!("voz: parar");
    }
}

impl ServoFisico for SomenteLog {
    fn escrever_angulo(&mut self, graus: f32) {
        eprintln!("servo (stub): {graus:.1}°");
    }
}
