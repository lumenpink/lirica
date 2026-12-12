use std::fs;

#[test]
fn test_site_gabarito_sync_count_and_pieces() {
    let json_content =
        fs::read_to_string("site/gabarito.json").expect("site/gabarito.json deve existir");
    let gabarito: serde_json::Value =
        serde_json::from_str(&json_content).expect("site/gabarito.json deve ser um JSON válido");

    let array = gabarito
        .as_array()
        .expect("gabarito deve ser um array JSON");
    assert_eq!(
        array.len(),
        67,
        "site/gabarito.json deve conter exatamente 67 poemas (corpus joaju-lirica 1.0.1-dev.17, inalterado no schema 1.2)"
    );

    let total_versos: usize = array
        .iter()
        .map(|p| {
            p.get("versos_esperados")
                .and_then(|v| v.as_array())
                .map(|v| v.len())
                .unwrap_or(0)
        })
        .sum();
    assert_eq!(
        total_versos, 681,
        "site/gabarito.json deve somar 681 versos esperados"
    );

    let ids: Vec<&str> = array
        .iter()
        .filter_map(|p| p.get("id").and_then(|id| id.as_str()))
        .collect();

    assert!(
        ids.contains(&"leandro_cavalo_defecava_dinheiro"),
        "Falta a sextilha de Leandro Gomes de Barros no site/gabarito.json"
    );
    assert!(
        ids.contains(&"leandro_doze_pares_decima"),
        "Falta a décima de Leandro Gomes de Barros no site/gabarito.json"
    );
    assert!(
        ids.contains(&"galope_beira_mar_calunga"),
        "Falta Galope à Beira-Mar no site/gabarito.json"
    );
    assert!(
        ids.contains(&"augusto_anjos_vencido"),
        "Falta Augusto dos Anjos no site/gabarito.json"
    );
    assert!(
        ids.contains(&"cruz_sousa_sideracoes"),
        "Falta Cruz e Sousa no site/gabarito.json"
    );
    assert!(
        ids.contains(&"sentinelas_fonotaticos_fronteira"),
        "Falta matriz de sentinelas fonotáticos no site/gabarito.json"
    );

    for removido in [
        "vinicius_fidelidade",
        "vinicius_separacao",
        "profana_shakespeariano",
        "cordel_pavao_misterioso",
        "campos_tabacaria_abertura",
        "ze_limeira_martelo",
    ] {
        assert!(
            !ids.contains(&removido),
            "{removido} não deve estar no corpus publicado (licenciamento/saneamento 2026-12-12)"
        );
    }

    let mut total_mutacoes = 0;
    for p in array {
        if let Some(mutacoes) = p.get("mutacoes").and_then(|m| m.as_array()) {
            total_mutacoes += mutacoes.len();
        }
    }
    assert!(
        total_mutacoes == 125,
        "site/gabarito.json deve conter exatamente 125 mutações declarativas, encontrou {}",
        total_mutacoes
    );
}

#[test]
fn test_joaju_lirica_dependency_version() {
    let cargo_toml = fs::read_to_string("Cargo.toml").expect("Cargo.toml deve existir");
    let line = cargo_toml
        .lines()
        .find(|l| l.trim_start().starts_with("joaju-lirica ="))
        .expect("Cargo.toml deve declarar joaju-lirica");
    assert!(
        (line.contains("version = \"1.0.") || line.contains("version = \"=1.0."))
            && line.contains("registry = \"gambi\""),
        "Cargo.toml deve requerer joaju-lirica 1.0.x na registry gambi (encontrado: {line})"
    );
}

#[test]
fn test_site_gabarito_html_documentation() {
    let html = fs::read_to_string("site/docs/gabarito.html")
        .expect("site/docs/gabarito.html deve existir");
    assert!(
        html.contains("67 obras canônicas"),
        "site/docs/gabarito.html deve citar 67 obras canônicas"
    );
    assert!(
        html.contains("125 mutações declarativas"),
        "site/docs/gabarito.html deve citar 125 mutações declarativas"
    );
    assert!(
        !html.contains("61 poemas"),
        "site/docs/gabarito.html não deve conter resquícios de 61 poemas"
    );
}

#[test]
fn test_exemplo_camoes_classifica_heroico_com_motor_novo() {
    use lirica::analisar_contrato;

    let json_content =
        fs::read_to_string("site/gabarito.json").expect("site/gabarito.json deve existir");
    let gabarito: Vec<serde_json::Value> =
        serde_json::from_str(&json_content).expect("site/gabarito.json deve ser um JSON válido");

    let camoes = gabarito
        .iter()
        .find(|p| p["id"] == "camoes_amor_e_fogo")
        .expect("Soneto de Camões deve estar no gabarito");
    let texto = camoes["texto"].as_str().expect("texto do soneto");
    let entrada = serde_json::json!({
        "texto": texto,
        "config": {
            "elidir_pontuacao": true,
            "dierese_crescente": false,
            "contagem_castilho": true,
            "analisar_rima": true
        }
    })
    .to_string();
    let saida = analisar_contrato(&entrada);
    let web: serde_json::Value = serde_json::from_str(&saida).unwrap();
    let versos = web["versos"].as_array().expect("versos na análise");
    assert_eq!(versos.len(), 14, "soneto deve ter 14 versos");
    assert_eq!(
        versos[0]["metro"]["codigo"], "decassilabo_heroico",
        "primeiro verso do Camões deve ser Heroico, não Martelo"
    );
    let heroicos = versos
        .iter()
        .filter(|v| v["metro"]["codigo"] == "decassilabo_heroico")
        .count();
    assert!(
        heroicos >= 11,
        "soneto do Camões deve ser predominantemente Heroico (obtido {heroicos}/14)"
    );
    let martelos = versos
        .iter()
        .filter(|v| v["metro"]["codigo"] == "decassilabo_martelo")
        .count();
    assert_eq!(
        martelos, 0,
        "nenhum verso do soneto heroico do Camões deve sair Martelo (veto de tônica na 5ª)"
    );
    assert_eq!(
        web["forma"]["codigo"], "soneto_italiano",
        "forma do exemplo deve ser o soneto italiano"
    );
}
