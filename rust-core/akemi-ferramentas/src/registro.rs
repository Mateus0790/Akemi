//! Registro tipado de ferramentas. Nomes duplicados ou inválidos são recusados.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::erro::ErroFerramentas;
use crate::tipos::{validar_nome, DefinicaoFerramenta};

/// Mapa ordenado de ferramentas. A ordem de `listar` é estável pelo nome.
#[derive(Debug, Default, Clone)]
pub struct RegistroFerramentas {
    ferramentas: BTreeMap<String, DefinicaoFerramenta>,
}

impl RegistroFerramentas {
    pub fn novo() -> Self {
        Self::default()
    }

    /// Insere a definição. Recusa nome inválido ou já usado.
    pub fn registrar(&mut self, definicao: DefinicaoFerramenta) -> Result<(), ErroFerramentas> {
        let definicao = definicao.validar()?;
        if self.ferramentas.contains_key(&definicao.nome) {
            return Err(ErroFerramentas::FerramentaDuplicada(definicao.nome));
        }
        self.ferramentas.insert(definicao.nome.clone(), definicao);
        Ok(())
    }

    pub fn obter(&self, nome: &str) -> Option<&DefinicaoFerramenta> {
        self.ferramentas.get(nome)
    }

    /// Todas as ferramentas, em ordem de nome.
    pub fn listar(&self) -> Vec<&DefinicaoFerramenta> {
        self.ferramentas.values().collect()
    }

    /// Ferramentas cujo `corpos_permitidos` está vazio ou contém `corpo`.
    pub fn listar_para_corpo(&self, corpo: &str) -> Vec<&DefinicaoFerramenta> {
        self.ferramentas
            .values()
            .filter(|f| f.corpo_autorizado(corpo))
            .collect()
    }

    /// Confere existência, JSON objeto e presença dos parâmetros obrigatórios.
    pub fn validar_chamada(&self, nome: &str, argumentos_json: &str) -> Result<(), ErroFerramentas> {
        validar_nome(nome)?;
        let ferramenta = self
            .obter(nome)
            .ok_or_else(|| ErroFerramentas::FerramentaNaoEncontrada(nome.to_string()))?;
        let valor: Value = serde_json::from_str(argumentos_json)?;
        let objeto = valor.as_object().ok_or(ErroFerramentas::ArgumentosNaoSaoObjeto)?;
        for parametro in &ferramenta.parametros_obrigatorios {
            match objeto.get(parametro) {
                Some(v) if !v.is_null() => {}
                _ => return Err(ErroFerramentas::ParametroObrigatorioAusente(parametro.clone())),
            }
        }
        Ok(())
    }

    pub fn quantidade(&self) -> usize {
        self.ferramentas.len()
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::tipos::NivelRisco;
    use serde_json::json;

    fn ferramenta(nome: &str, corpos: &[&str], obrigatorios: &[&str]) -> DefinicaoFerramenta {
        DefinicaoFerramenta {
            nome: nome.into(),
            descricao: format!("faz {nome}"),
            risco: NivelRisco::Leitura,
            parametros_obrigatorios: obrigatorios.iter().map(|s| (*s).to_string()).collect(),
            schema_json: json!({"type": "object"}),
            requer_confirmacao: false,
            corpos_permitidos: corpos.iter().map(|s| (*s).to_string()).collect(),
        }
    }

    #[test]
    fn registra_obtem_e_lista_em_ordem() {
        let mut registro = RegistroFerramentas::novo();
        registro.registrar(ferramenta("zeta", &[], &[])).unwrap();
        registro.registrar(ferramenta("alfa", &[], &[])).unwrap();
        let nomes: Vec<_> = registro.listar().iter().map(|f| f.nome.as_str()).collect();
        assert_eq!(nomes, vec!["alfa", "zeta"]);
        assert_eq!(registro.obter("alfa").unwrap().descricao, "faz alfa");
        assert!(registro.obter("sumida").is_none());
    }

    #[test]
    fn recusa_duplicata_e_nome_invalido() {
        let mut registro = RegistroFerramentas::novo();
        registro.registrar(ferramenta("hora", &[], &[])).unwrap();
        let dup = registro.registrar(ferramenta("hora", &[], &[])).unwrap_err();
        assert!(matches!(dup, ErroFerramentas::FerramentaDuplicada(_)));
        let ruim = registro.registrar(ferramenta("Hora", &[], &[])).unwrap_err();
        assert!(matches!(ruim, ErroFerramentas::NomeInvalido(_)));
        assert_eq!(registro.quantidade(), 1);
    }

    #[test]
    fn lista_filtra_por_corpo() {
        let mut registro = RegistroFerramentas::novo();
        registro.registrar(ferramenta("hora", &[], &[])).unwrap();
        registro.registrar(ferramenta("abrir_pc", &["pc"], &[])).unwrap();
        registro.registrar(ferramenta("servo", &["esp32"], &[])).unwrap();

        let pc: Vec<_> = registro
            .listar_para_corpo("pc")
            .iter()
            .map(|f| f.nome.as_str())
            .collect();
        assert_eq!(pc, vec!["abrir_pc", "hora"]);

        let esp: Vec<_> = registro
            .listar_para_corpo("esp32")
            .iter()
            .map(|f| f.nome.as_str())
            .collect();
        assert_eq!(esp, vec!["hora", "servo"]);
    }

    #[test]
    fn validar_chamada_exige_objeto_e_obrigatorios() {
        let mut registro = RegistroFerramentas::novo();
        registro
            .registrar(ferramenta("enviar_msg", &[], &["texto", "para"]))
            .unwrap();

        registro
            .validar_chamada("enviar_msg", r#"{"texto":"oi","para":"ana"}"#)
            .unwrap();

        let faltando = registro.validar_chamada("enviar_msg", r#"{"texto":"oi"}"#).unwrap_err();
        assert!(matches!(faltando, ErroFerramentas::ParametroObrigatorioAusente(p) if p == "para"));

        let nulo = registro
            .validar_chamada("enviar_msg", r#"{"texto":"oi","para":null}"#)
            .unwrap_err();
        assert!(matches!(nulo, ErroFerramentas::ParametroObrigatorioAusente(_)));

        let lista = registro.validar_chamada("enviar_msg", r#"["texto"]"#).unwrap_err();
        assert!(matches!(lista, ErroFerramentas::ArgumentosNaoSaoObjeto));

        let json_ruim = registro.validar_chamada("enviar_msg", "{").unwrap_err();
        assert!(matches!(json_ruim, ErroFerramentas::Json(_)));

        let sumida = registro.validar_chamada("nao_existe", "{}").unwrap_err();
        assert!(matches!(sumida, ErroFerramentas::FerramentaNaoEncontrada(_)));
    }
}
