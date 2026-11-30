//! Contratos do caminho de vídeo.
//! A fase 0 só fixa a forma. Captura, encode e saída entram nas fases seguintes.
//! O quadro não carrega pixels: ele permanece na GPU.

/// Identidade de um quadro que ainda está na GPU.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuadroGpu {
    pub largura: u32,
    pub altura: u32,
}

/// Encoder disponível na máquina, do hardware ao fallback em software.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoEncoder {
    Nvenc,
    Amf,
    QuickSync,
    Software,
}

/// Pacote já codificado, pronto para arquivo ou RTMP.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PacoteCodificado {
    pub bytes: Vec<u8>,
    pub keyframe: bool,
}

pub trait Captura {
    type Erro;
    fn iniciar(&mut self) -> Result<(), Self::Erro>;
    fn proximo_quadro(&mut self) -> Result<QuadroGpu, Self::Erro>;
}

pub trait Encoder {
    type Erro;
    fn tipo(&self) -> TipoEncoder;
    fn enviar(&mut self, quadro: QuadroGpu) -> Result<Option<PacoteCodificado>, Self::Erro>;
}

pub trait Saida {
    type Erro;
    fn escrever(&mut self, pacote: PacoteCodificado) -> Result<(), Self::Erro>;
}

#[cfg(test)]
mod testes {
    use super::*;

    #[derive(Debug)]
    struct Falha;

    struct CapturaFixa;

    impl Captura for CapturaFixa {
        type Erro = Falha;

        fn iniciar(&mut self) -> Result<(), Self::Erro> {
            Ok(())
        }

        fn proximo_quadro(&mut self) -> Result<QuadroGpu, Self::Erro> {
            Ok(QuadroGpu {
                largura: 1280,
                altura: 720,
            })
        }
    }

    struct EncoderFixo;

    impl Encoder for EncoderFixo {
        type Erro = Falha;

        fn tipo(&self) -> TipoEncoder {
            TipoEncoder::Nvenc
        }

        fn enviar(&mut self, quadro: QuadroGpu) -> Result<Option<PacoteCodificado>, Self::Erro> {
            Ok(Some(PacoteCodificado {
                bytes: vec![quadro.largura as u8],
                keyframe: true,
            }))
        }
    }

    struct SaidaMemoria {
        pacotes: Vec<PacoteCodificado>,
    }

    impl Saida for SaidaMemoria {
        type Erro = Falha;

        fn escrever(&mut self, pacote: PacoteCodificado) -> Result<(), Self::Erro> {
            self.pacotes.push(pacote);
            Ok(())
        }
    }

    #[test]
    fn quadro_atravessa_captura_encoder_e_saida_sem_pixels() {
        let mut captura = CapturaFixa;
        captura.iniciar().unwrap();
        let quadro = captura.proximo_quadro().unwrap();
        assert_eq!(quadro.altura, 720);

        let mut encoder = EncoderFixo;
        assert_eq!(encoder.tipo(), TipoEncoder::Nvenc);
        let pacote = encoder.enviar(quadro).unwrap().unwrap();
        assert!(pacote.keyframe);

        let mut saida = SaidaMemoria { pacotes: Vec::new() };
        saida.escrever(pacote).unwrap();
        assert_eq!(saida.pacotes.len(), 1);
    }

    #[test]
    fn tipos_de_encoder_incluem_hardware_e_fallback() {
        let tipos = [
            TipoEncoder::Nvenc,
            TipoEncoder::Amf,
            TipoEncoder::QuickSync,
            TipoEncoder::Software,
        ];
        assert_eq!(tipos.len(), 4);
    }
}
