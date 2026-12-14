//! Regressão do ticket #55 — exportações fiéis à tela, proveniência
//! real e erros visíveis.
//!
//! Antes da correção, reproduzido em 2026-12-14:
//! - o card não tinha parâmetro de metro-alvo: o rodapé lia um
//!   `metro_alvo` sempre vazio, mesmo com a tela analisando com alvo
//!   (seleção `metro_alvo` em todos os versos do contrato);
//! - o Typst do modal analisava com `AnaliseConfig::default()` do
//!   motor e carimbava essa proveniência como se fosse a da tela:
//!   com castilho desligado na tela (totais 10, 11, 11, 10), o
//!   documento exportava (10s) em todos os versos com
//!   `contagem_castilho=true` na proveniência;
//! - título, autor e versos crus quebravam/injetavam marcação Typst;
//! - análise falhada (ex.: texto só com cabeçalho Markdown) gerava
//!   documento Typst vazio e silencioso, e na tela caía no padrão
//!   "Forma Livre 100%".

use lirica::{
    analisar_contrato, exportar_documento_typst, gerar_card_svg, gerar_card_svg_contrato,
    renderizar_saida, versao,
};

const CAMOES: &str = "Amor é fogo que arde sem se ver,\nÉ ferida que dói, e não se sente;\nÉ um contentamento descontente,\nÉ dor que desatina sem doer.";

#[allow(clippy::too_many_arguments)]
fn entrada(
    texto: &str,
    titulo: &str,
    autor: &str,
    elidir: bool,
    dierese: bool,
    castilho: bool,
    rima: bool,
    metro_alvo: Option<&str>,
) -> String {
    serde_json::json!({
        "texto": texto,
        "titulo": titulo,
        "autor": autor,
        "config": {
            "elidir_pontuacao": elidir,
            "dierese_crescente": dierese,
            "contagem_castilho": castilho,
            "analisar_rima": rima,
            "metro_alvo": metro_alvo
        }
    })
    .to_string()
}

#[test]
fn card_recebe_metro_alvo_e_carimba_proveniencia_completa() {
    // A tela, com alvo: o contrato registra a seleção por metro-alvo.
    let contrato = analisar_contrato(&entrada(
        CAMOES,
        "Soneto",
        "Camões",
        false,
        false,
        true,
        true,
        Some("decassilabo"),
    ));
    let v: serde_json::Value = serde_json::from_str(&contrato).unwrap();
    assert_eq!(v["config"]["metro_alvo"], "decassilabo");
    assert!(
        v["versos"]
            .as_array()
            .unwrap()
            .iter()
            .all(|verso| verso["selecao"]["motivo"] == "metro_alvo"),
        "com alvo, a leitura escolhida vem do metro-alvo"
    );

    // O card, com a mesma entrada: rodapé carrega o alvo e a
    // proveniência completa (motor, schema e versão da interface).
    let card = gerar_card_svg_contrato(
        &entrada(
            CAMOES,
            "Soneto",
            "Camões",
            false,
            false,
            true,
            true,
            Some("decassilabo"),
        ),
        "manuscrito",
        -1,
        true,
    );
    assert!(
        card.contains("Metro-alvo: decassilabo"),
        "rodapé do card deve carimbar o metro-alvo da análise"
    );
    assert!(
        card.contains(&format!("lírica {}", versao())),
        "rodapé do card deve carimbar a versão da interface"
    );
    assert!(
        card.contains(&v["forma"]["nome"].as_str().unwrap().to_string()),
        "rodapé do card deve trazer a mesma forma da análise da tela"
    );

    // Sem alvo na entrada, nenhum alvo fingido no rodapé.
    let card_sem = gerar_card_svg_contrato(
        &entrada(CAMOES, "Soneto", "Camões", false, false, true, true, None),
        "manuscrito",
        -1,
        true,
    );
    assert!(
        !card_sem.contains("Metro-alvo:"),
        "sem alvo na análise, o card não inventa alvo"
    );
}

#[test]
fn card_e_typst_modal_reproduzem_os_totais_da_tela() {
    // Tela com castilho desligado: totais 10, 11, 11, 10 (provado na
    // reprodução; com o default do motor, castilho ligado, sairia 10
    // em todos — era o que o Typst do modal exportava).
    let contrato = analisar_contrato(&entrada(
        CAMOES, "Soneto", "Camões", false, false, false, true, None,
    ));
    let v: serde_json::Value = serde_json::from_str(&contrato).unwrap();
    let totais: Vec<i64> = v["versos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["total_metricas"].as_i64().unwrap())
        .collect();
    assert_eq!(totais, vec![10, 11, 11, 10]);

    // Card com a mesma entrada estampa os mesmos totais nos badges.
    let card = gerar_card_svg_contrato(
        &entrada(CAMOES, "Soneto", "Camões", false, false, false, true, None),
        "manuscrito",
        -1,
        true,
    );
    assert!(
        card.contains(">11</text>"),
        "card deve estampar badge de 11 sílabas como a tela"
    );
    assert!(
        card.contains("Contagem Integral"),
        "card deve registrar o critério sem Castilho da análise"
    );

    // Typst do modal com a mesma entrada: mesmos totais no corpo e a
    // proveniência da config efetiva da tela, não a padrão do motor.
    let typst = exportar_documento_typst(&entrada(
        CAMOES, "Soneto", "Camões", false, false, false, true, None,
    ));
    assert_eq!(
        typst.matches("(11s)").count(),
        2,
        "Typst deve trazer (11s) nos dois versos que a tela conta 11"
    );
    assert!(
        typst.contains("contagem_castilho=false"),
        "proveniência do Typst deve ser a config efetiva da tela"
    );
    assert!(
        typst.contains("elidir_pontuacao=false"),
        "proveniência do Typst deve ser a config efetiva da tela"
    );
    assert!(
        typst.contains(&format!("lírica {}", versao())),
        "proveniência do Typst deve registrar a versão da interface"
    );

    // Com metro-alvo na tela, a proveniência do documento registra o
    // alvo (e a seleção do motor muda para atingi-lo, como na tela).
    let typst_alvo = exportar_documento_typst(&entrada(
        CAMOES,
        "Soneto",
        "Camões",
        false,
        false,
        false,
        true,
        Some("decassilabo"),
    ));
    assert!(
        typst_alvo.contains("metro_alvo=decassilabo"),
        "proveniência do Typst deve registrar o metro-alvo da tela"
    );
}

#[test]
fn typst_escapa_titulo_autor_e_versos() {
    let doc = exportar_documento_typst(&entrada(
        "Verso com ] e #tag e $x$ e {chaves}",
        "Título [quebra] #injeta",
        "Autor $ecreto",
        true,
        false,
        true,
        true,
        None,
    ));
    // Formas escapadas presentes…
    assert!(doc.contains("\\#injeta"), "título deve escapar #");
    assert!(doc.contains("\\[quebra\\]"), "título deve escapar [ ]");
    assert!(doc.contains("\\$ecreto"), "autor deve escapar $");
    assert!(doc.contains("\\] e \\#tag"), "verso deve escapar ] e #");
    assert!(doc.contains("\\{chaves\\}"), "verso deve escapar {{ }}");
    // …e as formas cruas, que injetariam marcação, ausentes.
    assert!(
        !doc.contains("Título [quebra] #injeta"),
        "título cru injetaria marcação Typst"
    );
    assert!(
        !doc.contains("Verso com ] e #tag"),
        "verso cru injetaria marcação Typst"
    );

    // O caminho da barra de exportação (renderizar_saida "typst")
    // usa o mesmo renderizador escapado.
    let barra = renderizar_saida(
        &entrada(
            "Verso com ] e #tag",
            "Título [quebra]",
            "Autor",
            true,
            false,
            true,
            true,
            None,
        ),
        "typst",
    );
    assert!(barra.contains("\\] e \\#tag"));
    assert!(barra.contains("\\[quebra\\]"));
}

#[test]
fn erro_de_analise_eh_estruturado_e_nunca_documento_vazio() {
    // Texto que some na sanitização (só cabeçalho Markdown): o
    // contrato devolve erro `texto_vazio`.
    let so_cabecalho = "# Título\n## Autor";

    let typst = exportar_documento_typst(&entrada(
        so_cabecalho,
        "T",
        "A",
        true,
        false,
        true,
        true,
        None,
    ));
    let v: serde_json::Value = serde_json::from_str(&typst)
        .expect("erro deve voltar como JSON do contrato, não documento");
    assert_eq!(v["erro"]["codigo"], "texto_vazio");

    // O card carimba a falha no próprio SVG, em vez de fingir análise.
    let card = gerar_card_svg_contrato(
        &entrada(so_cabecalho, "T", "A", true, false, true, true, None),
        "manuscrito",
        -1,
        true,
    );
    assert!(
        card.contains("Erro ao escandir poema"),
        "card de análise falhada deve dizer que falhou"
    );

    // E pelo atalho de flags, idem.
    let card_flags = gerar_card_svg(
        "%% rima=true",
        "T",
        "A",
        "manuscrito",
        -1,
        true,
        false,
        false,
        false,
        true,
    );
    assert!(card_flags.contains("Erro ao escandir poema"));
}

#[test]
fn integracao_js_exportacoes_fieis() {
    // Padrão da casa (ver test_exportacao_card_svg_e_typst_spec): a
    // fiação da interface é conferida na fonte do app.js/index.html.
    let js = std::fs::read_to_string("site/app.js").expect("site/app.js deve existir");
    assert!(
        js.contains("gerar_card_svg_contrato"),
        "app.js deve gerar o card pela entrada do contrato"
    );
    assert!(
        !js.contains("exportar_documento_typst(poemText"),
        "app.js não pode mais chamar o Typst com texto cru e config padrão"
    );
    assert!(
        js.contains("definirErroAnalise") && js.contains("exportacaoBloqueadaPorErro"),
        "app.js deve registrar o erro do contrato e bloquear exportações"
    );

    let html = std::fs::read_to_string("site/index.html").expect("site/index.html deve existir");
    assert!(
        html.contains("id=\"erro-analise\""),
        "index.html deve ter o banner de erro da análise"
    );
    assert!(
        html.contains("id=\"erro-exportacao\""),
        "index.html deve ter o erro visível dentro do modal de exportação"
    );
}
