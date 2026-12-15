//! # lirica
//!
//! Camada de apresentação WebAssembly sobre o motor `joaju-lirica`.
//!
//! Decisão arquitetural (Lumen, 2026-12-12, ticket #54): o lírica é só
//! interface. Ele envia texto + configuração para o joaju-lirica e
//! renderiza a resposta do contrato JSON versionado
//! (`analisar_json`/`analisar_entrada`, schema 1.2); toda a
//! inteligência poética — escansão, cesuras, formas populares,
//! morfologia de rimas e prosa didática das rimas — mora no motor.
//! Classificações são casadas pelos códigos estáveis do contrato
//! (`metro.codigo`, `forma.codigo`, `qualidade.codigo`/`grau`), nunca
//! por substring de rótulo.

use joaju_lirica::contract::Analise;
use joaju_lirica::{
    analisar_entrada, analisar_json, escapar_typst, AnaliseConfig, AnaliseInput, SCHEMA_VERSION,
};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

/// Pre-loaded classical poem example.
#[derive(Serialize, Deserialize)]
pub struct ExemploPoema {
    /// Identifier slug.
    pub id: String,
    /// Human readable title.
    pub titulo: String,
    /// Poet / Author.
    pub autor: String,
    /// Poetic form / expected meter description.
    pub descricao: String,
    /// Raw text.
    pub texto: String,
}

/// Sanitiza o texto de entrada para escansão, expurgando cabeçalhos
/// Markdown (# Título e ## Autor) para que não sejam computados como
/// versos poéticos nem formem estrofes espúrias. É preocupação da
/// interface (o editor guarda título/autor em Markdown), não do motor:
/// título/autor extraídos vão nos campos próprios do contrato.
fn sanitizar_texto_escansao(texto: &str) -> String {
    let mut linhas: Vec<&str> = texto
        .lines()
        .filter(|linha| {
            let t = linha.trim_start();
            !(t.starts_with("# ") || t.starts_with("## ") || t == "#" || t == "##")
        })
        .collect();

    while let Some(primeira) = linhas.first() {
        if primeira.trim().is_empty() {
            linhas.remove(0);
        } else {
            break;
        }
    }

    while let Some(ultima) = linhas.last() {
        if ultima.trim().is_empty() {
            linhas.pop();
        } else {
            break;
        }
    }

    linhas.join("\n")
}

fn extrair_cabecalho_markdown(texto: &str) -> (Option<String>, Option<String>) {
    let mut titulo = None;
    let mut autor = None;
    for linha in texto.lines() {
        let t = linha.trim_start();
        if let Some(resto) = t.strip_prefix("## ") {
            if autor.is_none() && !resto.trim().is_empty() {
                autor = Some(resto.trim().to_string());
            }
        } else if let Some(resto) = t.strip_prefix("# ") {
            if titulo.is_none() && !resto.trim().is_empty() {
                titulo = Some(resto.trim().to_string());
            }
        }
    }
    (titulo, autor)
}

/// Prepara a entrada do contrato: aceita o objeto completo
/// (`AnaliseInput`) ou texto puro do poema, sanitiza cabeçalhos
/// Markdown do texto e completa título/autor a partir deles quando
/// os campos vêm vazios. Entrada inválida devolve o erro estruturado
/// do próprio contrato (`entrada_invalida`).
fn preparar_entrada(entrada: &str) -> Result<AnaliseInput, String> {
    let mut input = if entrada.trim_start().starts_with('{') {
        match serde_json::from_str::<AnaliseInput>(entrada) {
            Ok(input) => input,
            Err(_) => return Err(analisar_json(entrada)),
        }
    } else {
        AnaliseInput {
            texto: entrada.to_string(),
            titulo: None,
            autor: None,
            config: AnaliseConfig::default(),
            overrides: Vec::new(),
        }
    };
    let (titulo_md, autor_md) = extrair_cabecalho_markdown(&input.texto);
    if input.titulo.as_deref().unwrap_or("").trim().is_empty() {
        input.titulo = titulo_md;
    }
    if input.autor.as_deref().unwrap_or("").trim().is_empty() {
        input.autor = autor_md;
    }
    input.texto = sanitizar_texto_escansao(&input.texto);
    Ok(input)
}

/// Ponto único de análise da interface: JSON do contrato entra, JSON
/// do contrato sai (resposta com `schema_version`, `engine_version`,
/// config efetiva, versos, forma, rimas com grau epistêmico e
/// `avisos`; falhas como `{erro:{codigo,mensagem}}`).
#[wasm_bindgen]
pub fn analisar_contrato(entrada_json: &str) -> String {
    match preparar_entrada(entrada_json) {
        Ok(input) => match serde_json::to_string(&input) {
            Ok(json) => analisar_json(&json),
            Err(e) => format!(
                "{{\"erro\":{{\"codigo\":\"entrada_invalida\",\"mensagem\":\"{}\"}}}}",
                e
            ),
        },
        Err(erro_json) => erro_json,
    }
}

/// Compatibilidade real de schema: mesma versão maior do contrato
/// suportado, menor qualquer (campos/códigos novos são ignorados).
/// Não é teste de prefixo: "10.0" e "1" são incompatíveis.
///
/// Exportada ao WASM (ticket #65): a interface chama esta função sobre
/// TODA resposta do contrato antes de renderizar — um motor empacotado
/// com schema de versão maior incompatível vira diagnóstico visível
/// (canal de erro do #55), nunca resultado fingido.
#[wasm_bindgen]
pub fn schema_compativel(schema: &str) -> bool {
    let mut partes = schema.split('.');
    let (Some(maior), Some(menor), None) = (partes.next(), partes.next(), partes.next()) else {
        return false;
    };
    let maior_suportada = SCHEMA_VERSION.split('.').next().unwrap_or("");
    !maior.is_empty()
        && maior.chars().all(|c| c.is_ascii_digit())
        && !menor.is_empty()
        && menor.chars().all(|c| c.is_ascii_digit())
        && maior == maior_suportada
}

/// Glifo SVG editorial do metro, derivado do código estável
/// `metro.codigo` do contrato (fonte única: card e site usam esta
/// função). Código desconhecido cai no glifo de forma livre, como
/// manda o contrato para códigos novos.
fn glifo_metro_codigo(codigo: &str) -> &'static str {
    match codigo {
        "alexandrino_classico" => "#ico-metro-alexandrino",
        "decassilabo_heroico" => "#ico-metro-heroico",
        "decassilabo_safico" => "#ico-metro-safico",
        "decassilabo_martelo" => "#ico-metro-martelo",
        "decassilabo" => "#ico-metro-decassilabo",
        "redondilha_maior" | "heptassilabo" => "#ico-metro-redondilha-maior",
        "redondilha_menor" | "pentassilabo" => "#ico-metro-redondilha-menor",
        "dodecassilabo" => "#ico-metro-dodecassilabo",
        "octossilabo" => "#ico-metro-octossilabo",
        "eneassilabo" => "#ico-metro-eneassilabo",
        "hendecassilabo" => "#ico-metro-hendecassilabo",
        _ => "#ico-metro-livre",
    }
}

/// Glifo SVG do metro pelo código do contrato (ver
/// `glifo_metro_codigo`).
#[wasm_bindgen]
pub fn glifo_metro(codigo: &str) -> String {
    glifo_metro_codigo(codigo).to_string()
}

/// Renderiza os modos textuais (painel, typst, texto puro, json) a
/// partir da resposta do contrato — apresentação pura, sem regra
/// poética nova. Texto sem versos devolve vazio, como antes.
#[wasm_bindgen]
pub fn renderizar_saida(entrada_json: &str, modo: &str) -> String {
    let input = match preparar_entrada(entrada_json) {
        Ok(input) => input,
        Err(erro_json) => return erro_json,
    };
    if input.texto.trim().is_empty() {
        return String::new();
    }
    match modo.to_lowercase().as_str() {
        "json" | "visual" => analisar_contrato(entrada_json),
        "texto" => match analisar_entrada(&input) {
            Ok(analise) => analise
                .versos
                .iter()
                .map(|v| v.original.as_str())
                .collect::<Vec<_>>()
                .join("\n"),
            Err(e) => e.to_string(),
        },
        "typst" => match analisar_entrada(&input) {
            Ok(analise) => render_typst_contrato(&analise),
            Err(e) => e.to_string(),
        },
        _ => match analisar_entrada(&input) {
            Ok(analise) => render_painel_contrato(&analise),
            Err(e) => e.to_string(),
        },
    }
}

fn render_painel_contrato(analise: &Analise) -> String {
    let mut out = String::new();
    for verso in &analise.versos {
        let partes: Vec<String> = verso
            .silabas
            .iter()
            .map(|s| {
                let txt = if s.tonica {
                    format!("[{}]", s.texto)
                } else {
                    s.texto.clone()
                };
                if let Some(num) = s.numero_metrico {
                    format!("{}:{}", num, txt)
                } else {
                    format!("·{}", txt)
                }
            })
            .collect();

        let class_str = verso
            .metro
            .as_ref()
            .map(|m| m.rotulo.as_str())
            .unwrap_or("Indeterminado");
        let rima_str = match &verso.rima {
            Some(r) => format!("[{}] ", r.letra),
            None => String::new(),
        };

        // Schema 1.2: verso ambíguo não é fato único; o painel marca
        // quantas leituras o motor expôs e como a escolhida foi
        // selecionada, sem recalcular alternativa nenhuma aqui.
        let ambiguo_str = if verso.ambiguo && verso.alternativas.len() > 1 {
            format!(
                " [ambíguo: {} leituras, seleção: {}]",
                verso.alternativas.len(),
                verso.selecao.motivo
            )
        } else {
            String::new()
        };
        out.push_str(&format!(
            "{:<40} │ {} │ {}{} [Tônicas: {:?}]{}\n",
            verso.original,
            partes.join("-"),
            rima_str,
            class_str,
            verso.tonicas,
            ambiguo_str
        ));
    }

    if let Some(esq) = &analise.esquema_rima {
        out.push_str(&format!("\nEsquema Rímico: {}\n", esq));
    }
    // Schema 1.1: esquema por estrofe (letras reiniciam em A) e o
    // assonante quando difere do consoante.
    if !analise.esquema_rima_por_estrofe.is_empty() {
        out.push_str(&format!(
            "Esquema por estrofe: {}\n",
            analise.esquema_rima_por_estrofe.join(" / ")
        ));
        if !analise.esquema_assonante_por_estrofe.is_empty()
            && analise.esquema_assonante_por_estrofe != analise.esquema_rima_por_estrofe
        {
            out.push_str(&format!(
                "Esquema assonante por estrofe: {}\n",
                analise.esquema_assonante_por_estrofe.join(" / ")
            ));
        }
    }

    out
}

fn render_typst_contrato(analise: &Analise) -> String {
    // Título, autor, verso, rima e rótulo são texto do usuário/poema:
    // escapados com a mesma função do motor (joaju#31), para `]`, `#`,
    // `$`, `{`, `}` não quebrarem o documento nem injetarem marcação
    // Typst na exportação da interface (ticket #55).
    let mut typst = String::new();
    if let Some(titulo) = &analise.titulo {
        typst.push_str(&format!("== {}\n", escapar_typst(titulo)));
    }
    if let Some(autor) = &analise.autor {
        typst.push_str(&format!("_por {}_\n\n", escapar_typst(autor)));
    }

    typst.push_str("#align(center)[\n#block(width: auto)[\n");
    for verso in &analise.versos {
        let class = verso
            .metro
            .as_ref()
            .map(|m| m.rotulo.as_str())
            .unwrap_or("");
        let rima = verso.rima.as_ref().map(|r| r.letra.as_str()).unwrap_or("");
        typst.push_str(&format!(
            "  #grid(columns: (1fr, auto), align: (left, right), [{}], text(size: 8pt, fill: luma(120))[{} {} ({}s)])\n",
            escapar_typst(&verso.original),
            escapar_typst(rima),
            escapar_typst(class),
            verso.total_metricas
        ));
    }
    typst.push_str("]\n]\n");
    typst
}

#[allow(clippy::too_many_arguments)]
fn entrada_de_flags(
    texto: &str,
    titulo: &str,
    autor: &str,
    pontuacao: bool,
    dierese: bool,
    castilho: bool,
    rima: bool,
    metro_alvo: Option<&str>,
) -> AnaliseInput {
    AnaliseInput {
        texto: sanitizar_texto_escansao(texto),
        titulo: if titulo.trim().is_empty() {
            None
        } else {
            Some(titulo.trim().to_string())
        },
        autor: if autor.trim().is_empty() {
            None
        } else {
            Some(autor.trim().to_string())
        },
        config: AnaliseConfig {
            elidir_pontuacao: pontuacao,
            dierese_crescente: dierese,
            contagem_castilho: castilho,
            analisar_rima: rima,
            metro_alvo: metro_alvo
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string),
        },
        overrides: Vec::new(),
    }
}

/// Versão da interface (arquivo `VERSION`, a mesma fonte de
/// `versao()`), carimbada na proveniência das exportações.
fn versao_lirica() -> String {
    include_str!("../VERSION").trim().to_string()
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

struct CardTheme {
    bg: &'static str,
    border: &'static str,
    border_inner: &'static str,
    title_color: &'static str,
    author_color: &'static str,
    text_color: &'static str,
    tonic_color: &'static str,
    caesura_color: &'static str,
    badge_bg: &'static str,
    badge_text: &'static str,
    badge_border: &'static str,
    rhyme_bg: &'static str,
    rhyme_text: &'static str,
    footer_color: &'static str,
}

impl CardTheme {
    fn from_name(name: &str) -> Self {
        match name.to_lowercase().as_str() {
            "noturno" | "dark" => CardTheme {
                bg: "#0d1117",
                border: "#30363d",
                border_inner: "#21262d",
                title_color: "#f0f6fc",
                author_color: "#8b949e",
                text_color: "#c9d1d9",
                tonic_color: "#58a6ff",
                caesura_color: "#79c0ff",
                badge_bg: "#161b22",
                badge_text: "#58a6ff",
                badge_border: "#30363d",
                rhyme_bg: "#1f2937",
                rhyme_text: "#e3b341",
                footer_color: "#6e7681",
            },
            "minimalista" | "mono" | "print" => CardTheme {
                bg: "#ffffff",
                border: "#000000",
                border_inner: "#e5e5e5",
                title_color: "#000000",
                author_color: "#333333",
                text_color: "#111111",
                tonic_color: "#000000",
                caesura_color: "#666666",
                badge_bg: "#f5f5f5",
                badge_text: "#111111",
                badge_border: "#cccccc",
                rhyme_bg: "#f0f0f0",
                rhyme_text: "#000000",
                footer_color: "#666666",
            },
            _ => CardTheme {
                bg: "#fbf7ee",
                border: "#d9caa7",
                border_inner: "#ebdcc4",
                title_color: "#4a2c2a",
                author_color: "#7a5843",
                text_color: "#2b2523",
                tonic_color: "#9b2c2c",
                caesura_color: "#b48a3c",
                badge_bg: "#f2e8d5",
                badge_text: "#5c4033",
                badge_border: "#d8c4a0",
                rhyme_bg: "#eeddc2",
                rhyme_text: "#4a2c2a",
                footer_color: "#8c7b70",
            },
        }
    }
}

/// Gera um card poético vetorial em formato SVG autocontido para
/// compartilhamento e exportação, a partir da entrada completa do
/// contrato (texto, título, autor e config com metro-alvo): é o
/// caminho da tela, para o card nunca divergir da análise exibida
/// (ticket #55).
#[wasm_bindgen]
pub fn gerar_card_svg_contrato(
    entrada_json: &str,
    tema: &str,
    estrofe_idx: i32,
    incluir_metricas: bool,
) -> String {
    let entrada = match preparar_entrada(entrada_json) {
        Ok(entrada) => entrada,
        Err(_) => return svg_card_erro(tema),
    };
    // Se havia texto mas a sanitização o esvaziou (ex.: só cabeçalho
    // Markdown ou só diretivas), a análise do contrato falha com
    // `texto_vazio` — e a tela mostra esse erro. O card carimba a
    // mesma falha, em vez de um "Nenhum verso" que a esconderia.
    let texto_bruto = if entrada_json.trim_start().starts_with('{') {
        serde_json::from_str::<serde_json::Value>(entrada_json)
            .ok()
            .and_then(|v| v["texto"].as_str().map(str::to_string))
            .unwrap_or_default()
    } else {
        entrada_json.to_string()
    };
    if entrada.texto.trim().is_empty() && !texto_bruto.trim().is_empty() {
        return svg_card_erro(tema);
    }
    gerar_card_svg_impl(
        &entrada.texto.clone(),
        entrada.titulo.as_deref().unwrap_or(""),
        entrada.autor.as_deref().unwrap_or(""),
        tema,
        estrofe_idx,
        incluir_metricas,
        &entrada,
    )
}

/// SVG de falha de análise do card: a falha aparece no próprio
/// artefato exportado, nunca disfarçada de análise (ticket #55).
fn svg_card_erro(tema: &str) -> String {
    let theme = CardTheme::from_name(tema);
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 600 200\" width=\"600\" height=\"200\">\
        <rect width=\"100%\" height=\"100%\" fill=\"{}\" stroke=\"{}\" stroke-width=\"2\" rx=\"12\"/>\
        <text x=\"300\" y=\"105\" text-anchor=\"middle\" fill=\"{}\" font-family=\"Georgia, serif\" font-size=\"18\">Erro ao escandir poema</text>\
        </svg>",
        theme.bg, theme.border, theme.text_color
    )
}

/// Atalho por flags (sem metro-alvo) sobre a mesma implementação do
/// card; a tela usa `gerar_card_svg_contrato`.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn gerar_card_svg(
    texto: &str,
    titulo: &str,
    autor: &str,
    tema: &str,
    estrofe_idx: i32,
    incluir_metricas: bool,
    pontuacao: bool,
    dierese: bool,
    castilho: bool,
    rima: bool,
) -> String {
    let entrada = entrada_de_flags(
        texto, titulo, autor, pontuacao, dierese, castilho, rima, None,
    );
    gerar_card_svg_impl(
        texto,
        titulo,
        autor,
        tema,
        estrofe_idx,
        incluir_metricas,
        &entrada,
    )
}

#[allow(clippy::too_many_arguments)]
fn gerar_card_svg_impl(
    texto: &str,
    titulo: &str,
    autor: &str,
    tema: &str,
    estrofe_idx: i32,
    incluir_metricas: bool,
    entrada: &AnaliseInput,
) -> String {
    let theme = CardTheme::from_name(tema);

    if texto.trim().is_empty() {
        return format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 600 200\" width=\"600\" height=\"200\">\
            <rect width=\"100%\" height=\"100%\" fill=\"{}\" stroke=\"{}\" stroke-width=\"2\" rx=\"12\"/>\
            <text x=\"300\" y=\"105\" text-anchor=\"middle\" fill=\"{}\" font-family=\"Georgia, serif\" font-size=\"18\">Nenhum verso para exibir.</text>\
            </svg>",
            theme.bg, theme.border, theme.text_color
        );
    }

    // Análise pelo contrato JSON do joaju-lirica (ticket #54): o card
    // só renderiza a resposta, casando por códigos estáveis.
    let analise = match analisar_entrada(entrada) {
        Ok(a) => a,
        Err(_) => {
            return "<svg xmlns=\"http://www.w3.org/2000/svg\"><text>Erro ao escandir poema</text></svg>".to_string()
        }
    };

    let versos_selecionados: Vec<(usize, &joaju_lirica::contract::VersoAnalise)> =
        if estrofe_idx >= 0 && (estrofe_idx as usize) < analise.estrofes.len() {
            let est = &analise.estrofes[estrofe_idx as usize];
            est.versos
                .iter()
                .filter_map(|&i| analise.versos.get(i - 1).map(|v| (i, v)))
                .collect()
        } else {
            analise
                .versos
                .iter()
                .enumerate()
                .map(|(i, v)| (i + 1, v))
                .collect()
        };

    let eh_vazio = versos_selecionados.is_empty()
        || versos_selecionados
            .iter()
            .all(|(_, v)| v.original.trim().is_empty());

    if eh_vazio {
        return format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 600 200\" width=\"600\" height=\"200\">\
            <rect width=\"100%\" height=\"100%\" fill=\"{}\" stroke=\"{}\" stroke-width=\"2\" rx=\"12\"/>\
            <text x=\"300\" y=\"105\" text-anchor=\"middle\" fill=\"{}\" font-family=\"Georgia, serif\" font-size=\"18\">Nenhum verso para exibir.</text>\
            </svg>",
            theme.bg, theme.border, theme.text_color
        );
    }

    let card_width = 800;
    let has_header = !titulo.trim().is_empty() || !autor.trim().is_empty();
    let header_height = if has_header { 95 } else { 35 };
    let verse_line_height = 36;
    let stanza_gap = 18;

    let mut num_gaps = 0;
    for i in 1..versos_selecionados.len() {
        let (prev_num, _) = versos_selecionados[i - 1];
        let (curr_num, _) = versos_selecionados[i];
        if curr_num > prev_num + 1 {
            num_gaps += 1;
        } else {
            for est in &analise.estrofes {
                if est.versos.last() == Some(&prev_num) && est.versos.first() != Some(&curr_num) {
                    num_gaps += 1;
                    break;
                }
            }
        }
    }

    let verses_content_height =
        (versos_selecionados.len() * verse_line_height) + (num_gaps * stanza_gap);
    let extra_bottom_height = 80;
    let footer_height = 55;
    let padding_top = 35;
    let padding_bottom = 25;
    let total_height = padding_top
        + header_height
        + verses_content_height
        + extra_bottom_height
        + footer_height
        + padding_bottom;

    let mut svg = String::with_capacity(8192);
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" width=\"{}\" height=\"{}\">\n",
        card_width, total_height, card_width, total_height
    ));

    svg.push_str(&format!(
        "<defs><style>\n\
        .title {{ font-family: 'Playfair Display', Georgia, Cambria, serif; font-size: 24px; font-weight: bold; fill: {}; text-anchor: middle; }}\n\
        .author {{ font-family: 'Playfair Display', Georgia, Cambria, serif; font-size: 15px; font-style: italic; fill: {}; text-anchor: middle; }}\n\
        .verse-num {{ font-family: system-ui, sans-serif; font-size: 11px; fill: {}; text-anchor: end; opacity: 0.6; }}\n\
        .verse-text {{ font-family: 'Playfair Display', Georgia, Cambria, serif; font-size: 16px; fill: {}; }}\n\
        .syl-tonic {{ font-weight: bold; fill: {}; }}\n\
        .syl-norm {{ fill: {}; }}\n\
        .caesura {{ font-weight: bold; fill: {}; }}\n\
        .badge-txt {{ font-family: system-ui, sans-serif; font-size: 11px; text-anchor: middle; }}\n\
        .legend-txt {{ font-family: system-ui, sans-serif; font-size: 11px; fill: {}; opacity: 0.85; }}\n\
        .criteria-txt {{ font-family: system-ui, sans-serif; font-size: 11px; fill: {}; opacity: 0.75; font-style: italic; }}\n\
        .footer-txt {{ font-family: system-ui, sans-serif; font-size: 12px; fill: {}; }}\n\
        </style>\n\
        <g id=\"ico-rima-rica\">\n\
            <path d=\"M8,1.5 L10.1,5.8 L14.8,6.5 L11.4,9.8 L12.2,14.5 L8,12.3 L3.8,14.5 L4.6,9.8 L1.2,6.5 L5.9,5.8 Z\" />\n\
        </g>\n\
        <g id=\"ico-rima-pobre\">\n\
            <path d=\"M8,1.5 C8,5.2 10.8,8 14.5,8 C10.8,8 8,10.8 8,14.5 C8,10.8 5.2,8 1.5,8 C5.2,8 8,5.2 8,1.5 Z\" />\n\
        </g>\n\
        <g id=\"ico-rima-toante\">\n\
            <path d=\"M9.5,1.5 L3.5,8.5 L8,8.5 L6.5,14.5 L12.5,7.5 L8.5,7.5 Z\" />\n\
        </g>\n\
        <g id=\"ico-rima-preciosa\">\n\
            <path d=\"M4.5,2 L11.5,2 L15,6 L8,14.5 L1,6 Z M3.5,5.5 L5.8,5.5 L7.2,3 L4.8,3 Z M7.2,5.5 L8.8,5.5 L8,3 Z M10.2,5.5 L12.5,5.5 L11.2,3 L8.8,3 Z M3.2,6.8 L7.2,6.8 L8,12.2 Z M8.8,6.8 L12.8,6.8 L8,12.2 Z\" />\n\
        </g>\n\
        <g id=\"ico-rima-rara\">\n\
            <path fill-rule=\"evenodd\" d=\"M8,2 C4.69,2 2,4.69 2,8 C2,11.31 4.69,14 8,14 C11.31,14 14,11.31 14,8 C14,4.69 11.31,2 8,2 Z M8,4.5 C6.07,4.5 4.5,6.07 4.5,8 C4.5,9.93 6.07,11.5 8,11.5 C9.93,11.5 11.5,9.93 11.5,8 C11.5,6.07 9.93,4.5 8,4.5 Z M8,6 C6.9,6 6,6.9 6,8 C6,9.1 6.9,10 8,10 C9.1,10 10,9.1 10,8 C10,6.9 9.1,6 8,6 Z\" />\n\
        </g>\n\
        <g id=\"ico-rima-indeterminada\">\n\
            <path fill-rule=\"evenodd\" d=\"M8,1.5 L14.5,8 L8,14.5 L1.5,8 Z M8,4.5 L11.5,8 L8,11.5 L4.5,8 Z M8,6.5 C7.17,6.5 6.5,7.17 6.5,8 C6.5,8.83 7.17,9.5 8,9.5 C8.83,9.5 9.5,8.83 9.5,8 C9.5,7.17 8.83,6.5 8,6.5 Z\" />\n\
        </g>\n\
        <g id=\"ico-cliche\">\n\
            <path d=\"M8,1.5 C7.2,4.2 4.5,6 4.5,9.5 C4.5,12.2 6.2,14.5 8.5,14.5 C10.8,14.5 12.5,12.2 12.5,9.5 C12.5,7.2 10.8,5.2 10,3.8 C10,5.8 8.6,6.6 8,7.2 C7.5,5.8 8,3.5 8,1.5 Z\" />\n\
        </g>\n\
        <g id=\"ico-metro-alexandrino\">\n\
            <path d=\"M2,2 L14,2 L14,4 L11,4 L11,14 L9,14 L9,4 L7,4 L7,14 L5,14 L5,4 L2,4 Z\" />\n\
        </g>\n\
        <g id=\"ico-metro-heroico\">\n\
            <path d=\"M7.5,1.5 L8.5,1.5 L9.5,8 L12.5,8 L12.5,9.5 L9,9.5 L9,13 L10,13 L10,14.5 L6,14.5 L6,13 L7,13 L7,9.5 L3.5,9.5 L3.5,8 L6.5,8 Z\" />\n\
        </g>\n\
        <g id=\"ico-metro-safico\">\n\
            <path fill-rule=\"evenodd\" d=\"M3,2 L5,2 C5.5,5 5.5,9 7,11 L7,3 L9,3 L9,11 C10.5,9 10.5,5 11,2 L13,2 C12,6 12,11 9,13 L9,14.5 L7,14.5 L7,13 C4,11 4,6 3,2 Z M7.5,3.5 L8.5,3.5 L8.5,10.5 L7.5,10.5 Z\" />\n\
        </g>\n\
        <g id=\"ico-metro-martelo\">\n\
            <path d=\"M2.5,3 L13.5,3 L13.5,6.5 L9,6.5 L9,14.5 L7,14.5 L7,6.5 L2.5,6.5 Z\" />\n\
        </g>\n\
        <g id=\"ico-metro-decassilabo\">\n\
            <polygon points=\"8,1.5 14.5,8 8,14.5 1.5,8\" />\n\
        </g>\n\
        <g id=\"ico-metro-redondilha-maior\">\n\
            <circle cx=\"8\" cy=\"8\" r=\"6\" />\n\
        </g>\n\
        <g id=\"ico-metro-redondilha-menor\">\n\
            <polygon points=\"8,2 14,13.5 2,13.5\" />\n\
        </g>\n\
        <g id=\"ico-metro-dodecassilabo\">\n\
            <polygon points=\"8,1.5 13.5,4.7 13.5,11.3 8,14.5 2.5,11.3 2.5,4.7\" />\n\
        </g>\n\
        <g id=\"ico-metro-octossilabo\">\n\
            <rect x=\"2.5\" y=\"2.5\" width=\"11\" height=\"11\" rx=\"1.5\" />\n\
        </g>\n\
        <g id=\"ico-metro-eneassilabo\">\n\
            <polygon points=\"2,2.5 14,2.5 8,14\" />\n\
        </g>\n\
        <g id=\"ico-metro-hendecassilabo\">\n\
            <polygon points=\"8,1.5 14,7 8,14.5 2,7\" />\n\
        </g>\n\
        <g id=\"ico-metro-livre\">\n\
            <path fill-rule=\"evenodd\" d=\"M8,2 C4.69,2 2,4.69 2,8 C2,11.31 4.69,14 8,14 C11.31,14 14,11.31 14,8 C14,4.69 11.31,2 8,2 Z M8,4.5 C6.07,4.5 4.5,6.07 4.5,8 C4.5,9.93 6.07,11.5 8,11.5 C9.93,11.5 11.5,9.93 11.5,8 C11.5,6.07 9.93,4.5 8,4.5 Z\" />\n\
        </g>\n\
        </defs>\n",
        theme.title_color, theme.author_color, theme.footer_color, theme.text_color,
        theme.tonic_color, theme.text_color, theme.caesura_color, theme.footer_color,
        theme.footer_color, theme.footer_color
    ));

    svg.push_str(&format!(
        "<rect width=\"{}\" height=\"{}\" rx=\"16\" fill=\"{}\" stroke=\"{}\" stroke-width=\"2\" />\n",
        card_width, total_height, theme.bg, theme.border
    ));
    svg.push_str(&format!(
        "<rect x=\"10\" y=\"10\" width=\"{}\" height=\"{}\" rx=\"10\" fill=\"none\" stroke=\"{}\" stroke-width=\"1\" opacity=\"0.7\" />\n",
        card_width - 20, total_height - 20, theme.border_inner
    ));

    let mut current_y = padding_top;

    if has_header {
        if !titulo.trim().is_empty() {
            current_y += 24;
            svg.push_str(&format!(
                "<text x=\"400\" y=\"{}\" class=\"title\">{}</text>\n",
                current_y,
                escape_xml(titulo.trim())
            ));
        }
        if !autor.trim().is_empty() {
            current_y += 22;
            svg.push_str(&format!(
                "<text x=\"400\" y=\"{}\" class=\"author\">{}</text>\n",
                current_y,
                escape_xml(autor.trim())
            ));
        }
        current_y += 18;
        svg.push_str(&format!(
            "<line x1=\"340\" y1=\"{}\" x2=\"460\" y2=\"{}\" stroke=\"{}\" stroke-width=\"1\" opacity=\"0.6\" />\n",
            current_y, current_y, theme.border_inner
        ));
        current_y += 26;
    } else {
        current_y += 15;
    }

    // Qualidade da rima do verso pelo código estável do contrato,
    // com o grau epistêmico no rótulo da legenda. Sem código de
    // pureza acústica no contrato, o card não troca o glifo por
    // "toante" a partir de substring do rótulo agregado.
    let obter_info_rima_verso = |verso_num: usize| -> Option<(&'static str, &'static str, bool)> {
        for par in &analise.rimas.pares {
            if par.versos.0 == verso_num || par.versos.1 == verso_num {
                let (ico, tag) = match par.qualidade.codigo.as_str() {
                    "rica" => ("#ico-rima-rica", "Rima Rica"),
                    "pobre" => ("#ico-rima-pobre", "Rima Pobre"),
                    "preciosa" => ("#ico-rima-preciosa", "Rima Preciosa"),
                    "rara" => ("#ico-rima-rara", "Rima Rara"),
                    "provavel_rica" => ("#ico-rima-indeterminada", "Rima Rica (grau provável)"),
                    "provavel_pobre" => ("#ico-rima-indeterminada", "Rima Pobre (grau provável)"),
                    "indeterminada" => (
                        "#ico-rima-indeterminada",
                        "Rima Indeterminada (pelo motor automático)",
                    ),
                    _ => ("", ""),
                };
                return Some((ico, tag, par.eh_cliche));
            }
        }
        None
    };

    for (idx, (v_num, v)) in versos_selecionados.iter().enumerate() {
        if idx > 0 {
            let (prev_num, _) = versos_selecionados[idx - 1];
            let is_stanza_break = *v_num > prev_num + 1
                || analise
                    .estrofes
                    .iter()
                    .any(|e| e.versos.last() == Some(&prev_num) && e.versos.first() != Some(v_num));
            if is_stanza_break {
                current_y += stanza_gap;
            }
        }

        let y_verse = current_y;

        svg.push_str(&format!(
            "<text x=\"54\" y=\"{}\" class=\"verse-num\">{}</text>\n",
            y_verse, v_num
        ));

        let x_verse = 70;
        if incluir_metricas {
            svg.push_str(&format!(
                "<text x=\"{}\" y=\"{}\" class=\"verse-text\">",
                x_verse, y_verse
            ));
            for (s_idx, s) in v.silabas.iter().enumerate() {
                let class_syl = if s.tonica { "syl-tonic" } else { "syl-norm" };
                svg.push_str(&format!(
                    "<tspan class=\"{}\">{}</tspan>",
                    class_syl,
                    escape_xml(&s.texto)
                ));

                if let Some(num) = s.numero_metrico {
                    if v.cesuras.contains(&num) {
                        svg.push_str("<tspan class=\"caesura\"> ‖ </tspan>");
                    }
                }

                if s_idx + 1 < v.silabas.len() {
                    let prox = &v.silabas[s_idx + 1];
                    if !s.texto.ends_with(' ') && !prox.texto.starts_with(' ') {
                        svg.push_str("<tspan opacity=\"0.4\">·</tspan>");
                    }
                }
            }
            svg.push_str("</text>\n");
        } else {
            svg.push_str(&format!(
                "<text x=\"{}\" y=\"{}\" class=\"verse-text\">{}</text>\n",
                x_verse,
                y_verse,
                escape_xml(&v.original)
            ));
        }

        let mut badge_right_x = card_width - 50;

        if let Some(rima_val) = &v.rima.as_ref().map(|r| &r.letra) {
            let rima_info = obter_info_rima_verso(*v_num);
            let tem_ico = rima_info
                .as_ref()
                .map(|(ico, _, _)| !ico.is_empty())
                .unwrap_or(false);
            let eh_cliche = rima_info.as_ref().map(|(_, _, cl)| *cl).unwrap_or(false);
            let num_icones = (if tem_ico { 1 } else { 0 }) + (if eh_cliche { 1 } else { 0 });

            let rima_width = 24 + (num_icones * 15);
            let rx = badge_right_x - rima_width;
            let ry = y_verse - 15;
            svg.push_str(&format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"20\" rx=\"4\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\" />\n",
                rx, ry, rima_width, theme.rhyme_bg, theme.badge_border
            ));
            svg.push_str(&format!(
                "<text x=\"{}\" y=\"{}\" class=\"badge-txt\" font-weight=\"bold\" fill=\"{}\" text-anchor=\"start\">{}</text>\n",
                rx + 7,
                y_verse,
                theme.rhyme_text,
                escape_xml(rima_val)
            ));

            let mut icon_x = rx + 18;
            if tem_ico {
                let ico_id = rima_info.as_ref().unwrap().0;
                svg.push_str(&format!(
                    "<use href=\"{}\" x=\"{}\" y=\"{}\" width=\"13\" height=\"13\" fill=\"{}\" />\n",
                    ico_id,
                    icon_x,
                    ry + 3,
                    theme.rhyme_text
                ));
                icon_x += 15;
            }
            if eh_cliche {
                svg.push_str(&format!(
                    "<use href=\"#ico-cliche\" x=\"{}\" y=\"{}\" width=\"13\" height=\"13\" fill=\"{}\" />\n",
                    icon_x,
                    ry + 3,
                    theme.rhyme_text
                ));
            }
            badge_right_x -= rima_width + 6;
        }

        let meter_width = 54;
        let mx = badge_right_x - meter_width;
        let my = y_verse - 15;
        svg.push_str(&format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"20\" rx=\"4\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\" />\n",
            mx, my, meter_width, theme.badge_bg, theme.badge_border
        ));
        let num_txt = format!("{}", v.total_metricas);
        let metro_ico_id =
            glifo_metro_codigo(v.metro.as_ref().map(|m| m.codigo.as_str()).unwrap_or(""));
        svg.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" class=\"badge-txt\" font-weight=\"600\" fill=\"{}\" text-anchor=\"start\">{}</text>\n",
            mx + 10,
            y_verse,
            theme.badge_text,
            escape_xml(&num_txt)
        ));
        svg.push_str(&format!(
            "<use href=\"{}\" x=\"{}\" y=\"{}\" width=\"13\" height=\"13\" fill=\"{}\" />\n",
            metro_ico_id,
            mx + 30,
            my + 3,
            theme.badge_text
        ));

        current_y += verse_line_height;
    }

    // 1. Mini-legenda contextual dos ícones métricos utilizados
    let mut icones_unicos: Vec<(String, String)> = Vec::new();
    for (_, v) in &versos_selecionados {
        let rotulo = v
            .metro
            .as_ref()
            .map(|m| m.rotulo.clone())
            .unwrap_or_else(|| "Forma Livre".to_string());
        if !icones_unicos.iter().any(|(_, nome)| nome == &rotulo) {
            let ico_id =
                glifo_metro_codigo(v.metro.as_ref().map(|m| m.codigo.as_str()).unwrap_or(""))
                    .to_string();
            icones_unicos.push((ico_id, rotulo));
        }
    }

    // 2. Tipos de rima presentes nos versos selecionados, pelo
    // código/grau do contrato (rótulo já traz o grau quando provável).
    let mut itens_legenda_rima: Vec<(&'static str, &'static str)> = Vec::new();
    let mut tem_cliche_no_card = false;
    for (v_num, v) in &versos_selecionados {
        if v.rima.is_some() {
            if let Some((ico, tag, cliche)) = obter_info_rima_verso(*v_num) {
                if !ico.is_empty() && !itens_legenda_rima.iter().any(|(_, t)| t == &tag) {
                    itens_legenda_rima.push((ico, tag));
                }
                if cliche {
                    tem_cliche_no_card = true;
                }
            }
        }
    }

    if tem_cliche_no_card {
        itens_legenda_rima.push(("#ico-cliche", "Clichê Histórico"));
    }

    let tem_itens = !icones_unicos.is_empty() || !itens_legenda_rima.is_empty();
    if tem_itens {
        current_y += 16;
        let mut cur_x: f32 = 54.0;
        svg.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" class=\"legend-txt\" font-weight=\"600\">Legenda:</text>\n",
            cur_x, current_y
        ));
        cur_x += 54.0;

        let mut primeiro_item = true;

        for (ico_id, nome) in &icones_unicos {
            if !primeiro_item {
                svg.push_str(&format!(
                    "<text x=\"{:.1}\" y=\"{}\" class=\"legend-txt\" opacity=\"0.5\">  •  </text>\n",
                    cur_x, current_y
                ));
                cur_x += 20.0;
            }
            primeiro_item = false;
            svg.push_str(&format!(
                "<use href=\"{}\" x=\"{:.1}\" y=\"{}\" width=\"13\" height=\"13\" fill=\"{}\" />\n",
                ico_id,
                cur_x,
                current_y - 11,
                theme.footer_color
            ));
            cur_x += 16.0;
            let w = (nome.chars().count() as f32) * 6.5;
            svg.push_str(&format!(
                "<text x=\"{:.1}\" y=\"{}\" class=\"legend-txt\">{}</text>\n",
                cur_x,
                current_y,
                escape_xml(nome)
            ));
            cur_x += w;
        }

        for (ico_id, rotulo) in &itens_legenda_rima {
            if !primeiro_item {
                svg.push_str(&format!(
                    "<text x=\"{:.1}\" y=\"{}\" class=\"legend-txt\" opacity=\"0.5\">  •  </text>\n",
                    cur_x, current_y
                ));
                cur_x += 20.0;
            }
            primeiro_item = false;
            svg.push_str(&format!(
                "<use href=\"{}\" x=\"{:.1}\" y=\"{}\" width=\"13\" height=\"13\" fill=\"{}\" />\n",
                ico_id,
                cur_x,
                current_y - 11,
                theme.footer_color
            ));
            cur_x += 16.0;
            let w = (rotulo.chars().count() as f32) * 6.5;
            svg.push_str(&format!(
                "<text x=\"{:.1}\" y=\"{}\" class=\"legend-txt\">{}</text>\n",
                cur_x,
                current_y,
                escape_xml(rotulo)
            ));
            cur_x += w;
        }
        svg.push('\n');
    }

    // Linha divisória antes do rodapé
    current_y += 12;
    svg.push_str(&format!(
        "<line x1=\"50\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"{}\" stroke-width=\"1\" opacity=\"0.4\" />\n",
        current_y,
        card_width - 50,
        current_y,
        theme.border_inner
    ));

    // 3. Critérios métricos aplicados
    current_y += 18;
    // Critérios e proveniência vêm da config efetiva e das versões
    // da resposta do contrato, não dos toggles crus da tela.
    let cfg = &analise.config;
    let mut criterios = Vec::new();
    if cfg.contagem_castilho {
        criterios.push("Regra de Castilho (átonas finais descartadas)");
    } else {
        criterios.push("Contagem Integral");
    }
    if cfg.elidir_pontuacao {
        criterios.push("Cesura na Pontuação");
    }
    if cfg.dierese_crescente {
        criterios.push("Diérese Crescente");
    }
    let metro_alvo_txt;
    if let Some(alvo) = &cfg.metro_alvo {
        metro_alvo_txt = format!("Metro-alvo: {}", alvo);
        criterios.push(&metro_alvo_txt);
    }
    let criterios_txt = format!(
        "Critérios: {}  •  joaju-lirica {}  •  schema {}  •  lírica {}",
        criterios.join("  •  "),
        analise.engine_version,
        analise.schema_version,
        versao_lirica()
    );
    svg.push_str(&format!(
        "<text x=\"54\" y=\"{}\" class=\"criteria-txt\">{}</text>\n",
        current_y,
        escape_xml(&criterios_txt)
    ));

    // 4. Rodapé final
    current_y += 20;
    let diag_label = if let Some(f) = &analise.forma {
        format!("{} ({}%)", f.nome, f.confianca_percentual)
    } else if let Some((_, primeiro)) = versos_selecionados.first() {
        primeiro
            .metro
            .as_ref()
            .map(|m| m.rotulo.clone())
            .unwrap_or_else(|| "Forma Livre".to_string())
    } else {
        "Forma Livre".to_string()
    };

    svg.push_str(&format!(
        "<text x=\"54\" y=\"{}\" class=\"footer-txt\" font-weight=\"600\">{}</text>\n",
        current_y,
        escape_xml(&diag_label)
    ));

    svg.push_str(&format!(
        "<text x=\"{}\" y=\"{}\" class=\"footer-txt\" text-anchor=\"end\" font-weight=\"600\">Lírica • lirica.2lp.in</text>\n",
        card_width - 54, current_y
    ));

    svg.push_str("</svg>");
    svg
}

/// Gera um documento Typst editorial completo e pronto para compilação.
///
/// Recebe a **mesma entrada do contrato que a tela usa** (texto,
/// título, autor e config completa, com toggles e metro-alvo), para o
/// documento nunca divergir da análise exibida: até o ticket #55 esta
/// exportação analisava com `AnaliseConfig::default()` e carimbava a
/// proveniência dessa config padrão, não a da tela. O cabeçalho
/// registra a proveniência real (motor, schema, versão da interface e
/// config efetiva da análise). Título e autor entram escapados
/// (`escapar_typst` do motor).
///
/// Se a análise falha, devolve o JSON de erro estruturado do contrato
/// (`{"erro":{codigo,mensagem}}`) em vez de um documento vazio
/// silencioso: quem chama detecta o erro e bloqueia a exportação com
/// o motivo visível (ticket #55).
#[wasm_bindgen]
pub fn exportar_documento_typst(entrada_json: &str) -> String {
    let mut entrada = match preparar_entrada(entrada_json) {
        Ok(entrada) => entrada,
        Err(erro_json) => return erro_json,
    };
    if entrada.titulo.as_deref().unwrap_or("").trim().is_empty() {
        entrada.titulo = Some("Sem Título".to_string());
    }
    if entrada.autor.as_deref().unwrap_or("").trim().is_empty() {
        entrada.autor = Some("Anônimo".to_string());
    }
    let tit = entrada.titulo.clone().unwrap_or_default();
    let aut = entrada.autor.clone().unwrap_or_default();

    let analise = match analisar_entrada(&entrada) {
        Ok(analise) => analise,
        Err(_) => {
            // Erro na voz do contrato, idêntico ao de analisar_contrato.
            return match serde_json::to_string(&entrada) {
                Ok(json) => analisar_json(&json),
                Err(e) => format!(
                    "{{\"erro\":{{\"codigo\":\"entrada_invalida\",\"mensagem\":\"{}\"}}}}",
                    e
                ),
            };
        }
    };

    let cfg = &analise.config;
    let proveniencia = format!(
        "// Motor: joaju-lirica {} • schema {} • lírica {} • config: elidir_pontuacao={}, dierese_crescente={}, contagem_castilho={}, analisar_rima={}, metro_alvo={}",
        analise.engine_version,
        analise.schema_version,
        versao_lirica(),
        cfg.elidir_pontuacao,
        cfg.dierese_crescente,
        cfg.contagem_castilho,
        cfg.analisar_rima,
        cfg.metro_alvo.as_deref().unwrap_or("nenhum")
    );
    let typst_body = render_typst_contrato(&analise);
    let tit = escapar_typst(&tit);
    let aut = escapar_typst(&aut);

    format!(
        r#"// Documento gerado pelo Lírica (https://lirica.2lp.in)
// Laboratório de Escansão e Métrica Poética
{proveniencia}

#set page(
  paper: "a4",
  margin: (x: 2.5cm, y: 3cm),
  header: align(right)[#text(8pt, fill: luma(120))[Lírica • Laboratório de Métrica Poética]],
  footer: align(center)[#text(8pt, fill: luma(120))[#counter(page).display()]],
)
#set text(
  font: "Linux Libertine",
  size: 11pt,
  lang: "pt",
)

#align(center)[
  #v(1cm)
  #text(18pt, weight: "bold")[{tit}]
  #v(0.2cm)
  #text(12pt, style: "italic", fill: luma(80))[{aut}]
  #v(1.2cm)
]

#align(center)[
{typst_body}
]
"#
    )
}

/// Returns a JSON list of pre-configured classical poetic examples without `%%` directives.
///
/// Since ticket #53, the examples gallery in the site no longer reads
/// this list: it lists the whole canonical corpus from
/// `site/gabarito.json` (single source, synced with joaju-lirica).
/// This export remains as a small stable fixture for the WASM API
/// test suite; do not treat it as the gallery's catalogue.
#[wasm_bindgen]
pub fn carregar_exemplos() -> String {
    let exemplos = vec![
        ExemploPoema {
            id: "camoes".to_string(),
            titulo: "Amor é fogo que arde sem se ver (Soneto Italiano)".to_string(),
            autor: "Luís de Camões".to_string(),
            descricao: "Soneto Petrarquiano (14 versos decassílabos em 4+4+3+3, rimas ABBA ABBA CDC DCD)".to_string(),
            texto: "Amor é fogo que arde sem se ver,\nÉ ferida que dói e não se sente;\nÉ um contentamento descontente,\nÉ dor que desatina sem doer.\n\nÉ um não querer mais que bem querer;\nÉ um andar solitário entre a gente;\nÉ nunca contentar-se de contente;\nÉ um cuidar que ganha em se perder.\n\nÉ querer estar preso por vontade;\nÉ servir a quem vence, o vencedor;\nÉ ter com quem nos mata, lealdade.\n\nMas como causar pode seu favor\nNos corações humanos amizade,\nSe tão contrário a si é o mesmo Amor?".to_string(),
        },
        ExemploPoema {
            id: "florbela".to_string(),
            titulo: "Eu... (Soneto Italiano)".to_string(),
            autor: "Florbela Espanca".to_string(),
            descricao: "Soneto Petrarquiano (14 versos decassílabos em 4+4+3+3)".to_string(),
            texto: "Eu sou a que no mundo anda perdida,\nEu sou a que na vida não tem norte,\nSou a irmã do Sonho, e desta sorte\nSou a crucificada... a dolorida...\n\nSombra de névoa ténue e esvaecida,\nE que o destino amargo, triste e forte,\nImpele brutalmente para a morte!\nAlma de luto sempre incompreendida!...\n\nSou aquela que passa e ninguém vê...\nSou a que chamam triste sem o ser...\nSou a que chora sem saber porquê...\n\nSou talvez a visão que Alguém sonhou,\nAlguém que veio ao mundo p'ra me ver,\nE que nunca na vida me encontrou!".to_string(),
        },
        ExemploPoema {
            id: "espinela".to_string(),
            titulo: "Ninguém viva descurado (Décima Espinela)".to_string(),
            autor: "Vicente Espinel / Tradição Clássica".to_string(),
            descricao: "Décima Espinela (10 versos em Redondilha Maior com rimas estritas ABBAACCDDC)".to_string(),
            texto: "Ninguém viva descurado,\nQue a fortuna é mui mudável;\nNão há glória tão louvável\nQue não pare em triste estado.\nO bem é pouco durado,\nO mal dura e cresce tanto,\nQue torna o prazer em pranto;\nE quem vive mais contente\nAcha no fim mui patente\nCausa de perpétuo espanto.".to_string(),
        },
        ExemploPoema {
            id: "goncalves_dias".to_string(),
            titulo: "Canção do Exílio".to_string(),
            autor: "Gonçalves Dias".to_string(),
            descricao: "Redondilha Maior / Heptassílabo (7 sílabas métricas, rimas ABCB em 5 estrofes)".to_string(),
            texto: "Minha terra tem palmeiras,\nOnde canta o Sabiá;\nAs aves que aqui gorjeiam,\nNão gorjeiam como lá.\n\nNosso céu tem mais estrelas,\nNossas várzeas têm mais flores,\nNossos bosques têm mais vida,\nNossa vida mais amores.\n\nEm cismar, à noite, sozinho,\nMais prazer encontro eu lá;\nMinha terra tem palmeiras,\nOnde canta o Sabiá.\n\nMinha terra tem primores,\nQue tais não encontro eu cá;\nEm cismar – sozinho, à noite –\nMais prazer encontro eu lá;\nMinha terra tem palmeiras,\nOnde canta o Sabiá.\n\nNão permita Deus que eu morra,\nSem que eu volte para lá;\nSem que desfrute os primores\nQue não encontro por cá;\nSem qu’inda aviste as palmeiras,\nOnde canta o Sabiá.".to_string(),
        },
        ExemploPoema {
            id: "cruz_e_sousa".to_string(),
            titulo: "Sinfonias do Ocaso".to_string(),
            autor: "Cruz e Sousa".to_string(),
            descricao: "Soneto Simbolista em decassílabos de Broquéis (rimas ABBA ABBA CCD EED)".to_string(),
            texto: "Musselinosas como brumas diurnas\nDescem do ocaso as sombras harmoniosas,\nSombras veladas e musselinosas\nPara as profundas solidões noturnas.\n\nSacrários virgens, sacrossantas urnas,\nOs céus resplendem de sidéreas rosas,\nDa Lua e das Estrelas majestosas\nIluminando a escuridão das furnas.\n\nAh! por estes sinfônicos ocasos\nA terra exala aromas de áureos vasos,\nIncensos de turíbulos divinos.\n\nOs plenilúnios mórbidos vaporam...\nE como que no Azul plangem e choram\nCítaras, harpas, bandolins, violinos...".to_string(),
        },
        ExemploPoema {
            id: "pessoa".to_string(),
            titulo: "Autopsicografia".to_string(),
            autor: "Fernando Pessoa".to_string(),
            descricao: "Redondilha Maior com alternância rítmica lírica em 3 estrofes (ABAB)".to_string(),
            texto: "O poeta é um fingidor.\nFinge tão completamente\nQue chega a fingir que é dor\nA dor que deveras sente.\n\nE os que leem o que escreve,\nNa dor lida sentem bem,\nNão as duas que ele teve,\nMas só a que eles não têm.\n\nE assim nas calhas de roda\nGira, a entreter a razão,\nEsse comboio de corda\nQue se chama coração.".to_string(),
        },
        ExemploPoema {
            id: "bilac".to_string(),
            titulo: "Ouvir Estrelas".to_string(),
            autor: "Olavo Bilac".to_string(),
            descricao: "Soneto Decassílabo Parnasiano da Via Láctea XIII (rimas ABBA ABBA CDC EDE)".to_string(),
            texto: "\"Ora (direis) ouvir estrelas! Certo\nPerdeste o senso!\" E eu vos direi, no entanto,\nQue, para ouvi-las, muita vez desperto\nE abro as janelas, pálido de espanto...\n\nE conversamos toda a noite, enquanto\nA Via-Láctea, como um pálio aberto,\nCintila. E, ao vir do sol, saudoso e em pranto,\nInda as procuro pelo céu deserto.\n\nDireis agora: \"Tresloucado amigo!\nQue conversas com elas? Que sentido\nTem o que dizem, quando estão contigo?\"\n\nE eu vos direi: \"Amai para entendê-las!\nPois só quem ama pode ter ouvido\nCapaz de ouvir e de entender estrelas.\"".to_string(),
        },
        ExemploPoema {
            id: "leandro_sextilha".to_string(),
            titulo: "O cavalo que defecava dinheiro (Sextilha de Cordel)".to_string(),
            autor: "Leandro Gomes de Barros".to_string(),
            descricao: "Sextilha de Cordel em Redondilha Maior (7 sílabas métricas)".to_string(),
            texto: "Na cidade de Macaé\nAntigamente existia\nUm duque velho invejoso\nQue nada o satisfazia\nDesejava possuir\nTodo objeto que via.".to_string(),
        },
        ExemploPoema {
            id: "leandro_decima".to_string(),
            titulo: "A Batalha de Oliveiros com Ferrabrás (Décima)".to_string(),
            autor: "Leandro Gomes de Barros".to_string(),
            descricao: "Décima Espinela de cordel (10 versos em Redondilha Maior, rimas ABBAACCDDC)".to_string(),
            texto: "Eram doze cavalheiros,\nHomens muito valorosos,\nDestemidos e animosos\nEntre todos os guerreiros,\nComo bem fosse Oliveiros,\nUm dos Pares de fiança,\nQue sua perseverança\nVenceu todos os infiéis —\nEram uns leões cruéis\nOs doze Pares de França.".to_string(),
        },
        ExemploPoema {
            id: "galope_beira_mar".to_string(),
            titulo: "Galope à Beira-Mar".to_string(),
            autor: "Cantoria Popular / Tradição Nordestina".to_string(),
            descricao: "Galope à Beira-Mar em Décima com ritmo galopante (10 versos hendecassílabos/decassílabos, rimas ABBAACCDDC e refrão fixo)".to_string(),
            texto: "Canto as glórias do mar e da terra,\nCanto as forças do céu e do vento,\nNeste verso de puro talento\nQue a rudeza da serra desterra.\nMinha lira na praia se aferra\nAo clamor do bravio luar,\nFaço as pedras do abismo escutar\nO repique da viola que chora,\nNa grandeza do mundo e da aurora,\nNos galopes da beira do mar.".to_string(),
        },
    ];

    serde_json::to_string(&exemplos).unwrap_or_else(|_| "[]".to_string())
}

/// Returns the lirica (interface) version.
#[wasm_bindgen]
pub fn versao() -> String {
    versao_lirica()
}

/// Returns the joaju-lirica engine version (`engine_version` do
/// contrato), para proveniência em rascunhos e exportações.
#[wasm_bindgen]
pub fn versao_motor() -> String {
    joaju_lirica::VERSION.to_string()
}

/// Returns the supported JSON contract schema version.
#[wasm_bindgen]
pub fn versao_schema() -> String {
    SCHEMA_VERSION.to_string()
}
