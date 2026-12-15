use lirica::{
    analisar_contrato, exportar_documento_typst, gerar_card_svg, glifo_metro, renderizar_saida,
    schema_compativel, versao, versao_motor, versao_schema,
};

// Fixture de exemplos clássicos (ticket #77): os poemas que os testes
// deste arquivo analisam moram em tests/fixtures/exemplos_classicos.json,
// gerada a partir da saída histórica do export `carregar_exemplos`.
// Desde o ticket #53 a galeria do site lista o corpus canônico de
// site/gabarito.json e nenhum chamador fora destes testes usava o
// export; ele foi removido e cada teste lê a fixture por
// `exemplos_classicos()`, preservando a intenção original: o que cada
// teste prova sobre a análise via API continua provado, só muda a
// origem dos textos.
#[derive(Debug, serde::Deserialize)]
struct ExemploPoemaFixture {
    id: String,
    #[allow(dead_code)]
    titulo: String,
    autor: String,
    descricao: String,
    texto: String,
}

fn exemplos_classicos() -> Vec<ExemploPoemaFixture> {
    let bruto = std::fs::read_to_string("tests/fixtures/exemplos_classicos.json")
        .expect("fixture de exemplos clássicos deve existir");
    serde_json::from_str(&bruto).expect("fixture de exemplos clássicos deve ser JSON válido")
}

// Espelho de teste do contrato JSON do joaju-lirica (schema 1.2): os
// testes de caracterização leem a resposta do contrato como a
// interface lê, casando por códigos estáveis.
#[derive(Debug, serde::Deserialize)]
#[allow(dead_code)]
struct AnaliseContrato {
    schema_version: String,
    engine_version: String,
    config: ConfigContrato,
    versos: Vec<VersoContrato>,
    estrofes: Vec<EstrofeContrato>,
    esquema_rima: Option<String>,
    esquema_rima_por_estrofe: Vec<String>,
    esquema_assonante_por_estrofe: Vec<String>,
    forma: Option<FormaContrato>,
    rimas: RimasContrato,
    avisos: Vec<AvisoContrato>,
}

#[derive(Debug, serde::Deserialize)]
#[allow(dead_code)]
struct ConfigContrato {
    elidir_pontuacao: bool,
    dierese_crescente: bool,
    contagem_castilho: bool,
    analisar_rima: bool,
    metro_alvo: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
#[allow(dead_code)]
struct VersoContrato {
    original: String,
    silabas: Vec<SilabaContrato>,
    total_metricas: usize,
    tonicas: Vec<usize>,
    metro: Option<MetroContrato>,
    cesuras: Vec<usize>,
    rima: Option<RimaContrato>,
    override_aplicado: bool,
    alternativas: Vec<AlternativaContrato>,
    ambiguo: bool,
    selecao: SelecaoContrato,
}

#[derive(Debug, serde::Deserialize)]
#[allow(dead_code)]
struct AlternativaContrato {
    total_metricas: usize,
    tonicas: Vec<usize>,
    metro: Option<MetroContrato>,
    silabas: Vec<String>,
    custo: u32,
    operacoes: Vec<OperacaoContrato>,
    escolhida: bool,
    atinge_metro_alvo: Option<bool>,
    sugerida_por_dominante: bool,
}

#[derive(Debug, serde::Deserialize)]
#[allow(dead_code)]
struct OperacaoContrato {
    codigo: String,
    custo: u32,
    descricao: String,
}

#[derive(Debug, serde::Deserialize)]
#[allow(dead_code)]
struct SelecaoContrato {
    motivo: String,
    metro_alvo: Option<String>,
    total_alvo: Option<usize>,
    alvo_atingido: Option<bool>,
    metro_dominante_estrofe: Option<usize>,
}

#[derive(Debug, serde::Deserialize)]
#[allow(dead_code)]
struct SilabaContrato {
    texto: String,
    tonica: bool,
    numero_metrico: Option<usize>,
    fusao: bool,
}

#[derive(Debug, serde::Deserialize)]
#[allow(dead_code)]
struct MetroContrato {
    codigo: String,
    rotulo: String,
    icone: String,
}

#[derive(Debug, serde::Deserialize)]
#[allow(dead_code)]
struct RimaContrato {
    letra: String,
    terminacao: String,
    letra_estrofe: String,
    letra_assonante: String,
}

#[derive(Debug, serde::Deserialize)]
#[allow(dead_code)]
struct EstrofeContrato {
    indice: usize,
    versos: Vec<usize>,
    esquema_rima: Option<String>,
    esquema_assonante: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
#[allow(dead_code)]
struct FormaContrato {
    codigo: String,
    nome: String,
    confianca_percentual: u8,
    descricao: String,
    padrao_esperado: String,
    estrutura_detectada: String,
    observacoes: Vec<String>,
}

#[derive(Debug, serde::Deserialize)]
#[allow(dead_code)]
struct RimasContrato {
    avaliacao: Option<AvaliacaoContrato>,
    pares: Vec<ParContrato>,
}

#[derive(Debug, serde::Deserialize)]
#[allow(dead_code)]
struct AvaliacaoContrato {
    esquema: String,
    tipo_disposicao: String,
    pureza_acustica: String,
    percentual_rimado: u8,
}

#[derive(Debug, serde::Deserialize)]
#[allow(dead_code)]
struct ParContrato {
    estrofe: usize,
    versos: (usize, usize),
    tokens: (String, String),
    qualidade: QualidadeContrato,
    eh_cliche: bool,
    motivo_cliche: Option<String>,
    classes_morfologicas: (Vec<String>, Vec<String>),
    explicacao_prosa: String,
}

#[derive(Debug, serde::Deserialize)]
#[allow(dead_code)]
struct QualidadeContrato {
    codigo: String,
    grau: String,
    detalhe: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
#[allow(dead_code)]
struct AvisoContrato {
    codigo: String,
    mensagem: String,
    verso: Option<usize>,
}

fn entrada_json(texto: &str, elidir: bool, dierese: bool, castilho: bool, rima: bool) -> String {
    serde_json::json!({
        "texto": texto,
        "config": {
            "elidir_pontuacao": elidir,
            "dierese_crescente": dierese,
            "contagem_castilho": castilho,
            "analisar_rima": rima,
        }
    })
    .to_string()
}

fn analisar_texto(
    texto: &str,
    elidir: bool,
    dierese: bool,
    castilho: bool,
    rima: bool,
) -> AnaliseContrato {
    let saida = analisar_contrato(&entrada_json(texto, elidir, dierese, castilho, rima));
    serde_json::from_str(&saida).expect("resposta do contrato deve desserializar")
}

fn renderizar_texto(
    texto: &str,
    modo: &str,
    elidir: bool,
    dierese: bool,
    castilho: bool,
    rima: bool,
) -> String {
    renderizar_saida(&entrada_json(texto, elidir, dierese, castilho, rima), modo)
}

#[test]
fn test_versao() {
    // Compatibilidade real, não prefixo (#54): schema maior igual ao
    // suportado, menor qualquer; "10.0"/"1"/"2.0" são incompatíveis
    // mesmo compartilhando prefixo com "1.0".
    assert!(schema_compativel("1.0"));
    assert!(schema_compativel("1.2"));
    assert!(schema_compativel("1.9"));
    assert!(!schema_compativel("2.0"));
    assert!(!schema_compativel("10.0"));
    assert!(!schema_compativel("1"));
    assert!(!schema_compativel(""));
    assert!(schema_compativel(&versao_schema()));

    // A resposta do contrato carrega schema compatível e a versão do
    // motor que versao_motor() anuncia (proveniência).
    let web = analisar_texto("Minha terra tem palmeiras", true, false, true, true);
    assert_eq!(web.schema_version, versao_schema());
    assert!(schema_compativel(&web.schema_version));
    assert_eq!(web.engine_version, versao_motor());
    assert!(web.config.contagem_castilho && web.config.elidir_pontuacao);

    let v = versao();
    assert!(!v.is_empty());
}

#[test]
fn test_schema_da_resposta_bruta_no_caminho_real() {
    // Ticket #65: a interface chama `schema_compativel` (exportada ao
    // WASM) sobre a string JSON crua de `analisar_contrato` antes de
    // renderizar. A resposta real passa; a MESMA resposta com o major
    // adulterado — o cenário do motor empacotado com schema
    // incompatível — é rejeitada pela função exportada.
    let saida = analisar_contrato(&entrada_json(
        "Minha terra tem palmeiras",
        true,
        false,
        true,
        true,
    ));
    let resposta: serde_json::Value =
        serde_json::from_str(&saida).expect("resposta do contrato deve ser JSON");
    let schema = resposta["schema_version"]
        .as_str()
        .expect("resposta de sucesso carrega schema_version");
    assert_eq!(schema, versao_schema());
    assert!(schema_compativel(schema));

    let mut adulterada = resposta;
    adulterada["schema_version"] = serde_json::json!("2.0");
    assert!(!schema_compativel(
        adulterada["schema_version"].as_str().unwrap()
    ));
}

#[test]
fn test_fixture_exemplos_classicos() {
    // Antes testava o JSON do export `carregar_exemplos`; com o export
    // removido (ticket #77), a integralidade do acervo é conferida sobre
    // a fixture, que é a fonte dos demais testes deste arquivo.
    let exemplos = exemplos_classicos();
    assert_eq!(exemplos.len(), 10);
    assert_eq!(exemplos[0].id, "camoes");
    assert_eq!(exemplos[1].id, "florbela");
    assert_eq!(exemplos[2].id, "espinela");
    assert_eq!(exemplos[3].id, "goncalves_dias");
    assert_eq!(exemplos[4].id, "cruz_e_sousa");
    assert_eq!(exemplos[5].id, "pessoa");
    assert_eq!(exemplos[6].id, "bilac");
    assert_eq!(exemplos[7].id, "leandro_sextilha");
    assert_eq!(exemplos[8].id, "leandro_decima");
    assert_eq!(exemplos[9].id, "galope_beira_mar");

    // Ensure none of the examples contain %% directives
    for ex in &exemplos {
        assert!(
            !ex.texto.contains("%%"),
            "Exemplo '{}' não deve conter diretivas %%, mas continha",
            ex.id
        );
    }

    // Contrato de integralidade dos poemas de exemplo
    let versos_nao_vazios =
        |texto: &str| -> usize { texto.lines().filter(|l| !l.trim().is_empty()).count() };

    assert!(
        versos_nao_vazios(&exemplos[3].texto) >= 20,
        "Canção do Exílio deve conter o poema completo (24 versos em 5 estrofes), mas continha {}",
        versos_nao_vazios(&exemplos[3].texto)
    );
    assert_eq!(
        versos_nao_vazios(&exemplos[4].texto),
        14,
        "Sinfonias do Ocaso deve ser o soneto completo de Cruz e Sousa (14 versos)"
    );
    assert_eq!(
        versos_nao_vazios(&exemplos[5].texto),
        12,
        "Autopsicografia deve conter as 3 estrofes completas (12 versos)"
    );
    assert_eq!(
        versos_nao_vazios(&exemplos[6].texto),
        14,
        "Ouvir Estrelas deve ser o soneto decassílabo completo de Olavo Bilac (14 versos)"
    );

    // Fortificação anti-mutante: contagem estrófica exata
    let estrofes_count =
        |texto: &str| -> usize { texto.split("\n\n").filter(|s| !s.trim().is_empty()).count() };
    assert_eq!(
        estrofes_count(&exemplos[3].texto),
        5,
        "Canção do Exílio deve ter 5 estrofes"
    );
    assert_eq!(
        estrofes_count(&exemplos[4].texto),
        4,
        "Sinfonias do Ocaso deve ter 4 estrofes"
    );
    assert_eq!(
        estrofes_count(&exemplos[5].texto),
        3,
        "Autopsicografia deve ter 3 estrofes"
    );
    assert_eq!(
        estrofes_count(&exemplos[6].texto),
        4,
        "Ouvir Estrelas deve ter 4 estrofes"
    );
}

#[test]
fn test_camoes_quatro_versos_decassilabos_e_rimas() {
    let texto = "Amor é fogo que arde sem se ver,\nÉ ferida que dói e não se sente;\nÉ um contentamento descontente,\nÉ dor que desatina sem doer.";
    let web = analisar_texto(texto, false, false, true, true);
    assert_eq!(web.versos.len(), 4);
    assert_eq!(web.esquema_rima.as_deref(), Some("ABBA"));

    for (i, v) in web.versos.iter().enumerate() {
        assert_eq!(
            v.total_metricas,
            10,
            "Verso {} ('{}') deve ter 10 sílabas métricas, teve {}",
            i + 1,
            v.original,
            v.total_metricas
        );
        let metro = v.metro.as_ref().expect("metro do contrato");
        assert!(
            metro.codigo.starts_with("decassilabo"),
            "Verso {} deve ser Decassílabo (código {})",
            i + 1,
            metro.codigo
        );
        assert!(
            matches!(
                glifo_metro(&metro.codigo).as_str(),
                "#ico-metro-heroico" | "#ico-metro-martelo" | "#ico-metro-safico"
            ),
            "Verso {} deve usar glifo de decassílabo, obteve {}",
            i + 1,
            glifo_metro(&metro.codigo)
        );
    }

    // Verify ABBA rhyme scheme
    assert_eq!(
        web.versos[0].rima.as_ref().map(|r| r.letra.as_str()),
        Some("A")
    );
    assert_eq!(
        web.versos[1].rima.as_ref().map(|r| r.letra.as_str()),
        Some("B")
    );
    assert_eq!(
        web.versos[2].rima.as_ref().map(|r| r.letra.as_str()),
        Some("B")
    );
    assert_eq!(
        web.versos[3].rima.as_ref().map(|r| r.letra.as_str()),
        Some("A")
    );
}

#[test]
fn test_escandir_painel() {
    let texto = "Amor é fogo que arde sem se ver,\nÉ ferida que dói e não se sente;";
    let saida = renderizar_texto(texto, "painel", false, false, true, true);
    assert!(saida.contains("10"));
    assert!(saida.contains("Decassílabo"));
}

#[test]
fn test_escandir_typst() {
    let texto = "Amor é fogo que arde sem se ver";
    let saida = renderizar_texto(texto, "typst", false, false, true, true);
    assert!(saida.contains("#grid") || saida.contains("#block"));
}

#[test]
fn test_escandir_visual() {
    let texto = "Minha terra tem palmeiras";
    let web = analisar_texto(texto, false, false, true, true);
    assert_eq!(web.versos.len(), 1);
    assert_eq!(web.versos[0].total_metricas, 7);
    let metro = web.versos[0].metro.as_ref().expect("metro do contrato");
    assert_eq!(glifo_metro(&metro.codigo), "#ico-metro-redondilha-maior");
    assert!(
        metro.codigo == "heptassilabo" || metro.codigo == "redondilha_maior",
        "código de metro inesperado: {}",
        metro.codigo
    );
}

#[test]
fn test_forcar_hiato_na_interface() {
    // Normal: elide
    let web1 = analisar_texto("que arde", false, false, true, true);
    assert_eq!(web1.versos[0].total_metricas, 1);

    // Com barra: não elide
    let web2 = analisar_texto("que / arde", false, false, true, true);
    assert_eq!(web2.versos[0].total_metricas, 2);
}

#[test]
fn test_forma_poetica_e_estrofes_no_wasm() {
    let exemplos = exemplos_classicos();
    let camoes = &exemplos[0];

    // Com elidir_pontuacao = true (padrão clássico contínuo)
    let web = analisar_texto(&camoes.texto, true, false, true, true);
    assert_eq!(web.versos.len(), 14);
    assert_eq!(web.estrofes.len(), 4);

    // Todos os 14 versos de Camões devem ser decassílabos perfeitos
    for (i, v) in web.versos.iter().enumerate() {
        assert_eq!(
            v.total_metricas,
            10,
            "Verso {} de Camões ('{}') deve ter exatamente 10 sílabas, teve {}",
            i + 1,
            v.original,
            v.total_metricas
        );
    }

    let forma = web.forma.expect("Deve detectar forma poética");
    assert_eq!(forma.nome, "Soneto Italiano (Petrarquiano)");
    assert_eq!(forma.confianca_percentual, 100);

    let rima = web.rimas.avaliacao.expect("Deve avaliar rima");
    assert_eq!(rima.pureza_acustica, "Consoante (Perfeita)");
    assert_eq!(rima.percentual_rimado, 100);
}

#[test]
fn test_decima_espinela_no_wasm() {
    let exemplos = exemplos_classicos();
    let espinela = exemplos
        .iter()
        .find(|e| e.id == "espinela")
        .expect("Deve encontrar espinela");

    let web = analisar_texto(&espinela.texto, false, false, true, true);
    assert_eq!(web.versos.len(), 10);

    let forma = web.forma.expect("Deve detectar Décima Espinela");
    assert_eq!(forma.nome, "Décima Espinela");
    assert!(forma.confianca_percentual >= 90);
}

#[test]
fn test_escandir_vazio() {
    let saida = renderizar_texto("", "painel", false, false, true, true);
    assert!(saida.is_empty());
}

#[test]
fn test_soneto_da_florbela_na_fixture() {
    let exemplos = exemplos_classicos();
    let florbela = exemplos
        .iter()
        .find(|e| e.id == "florbela")
        .expect("Deve conter o soneto Eu... na fixture");

    assert_eq!(florbela.autor, "Florbela Espanca");
    let web = analisar_texto(&florbela.texto, false, false, true, true);
    assert_eq!(web.versos.len(), 14);
    assert_eq!(web.estrofes.len(), 4);

    // Desvios conhecidos do motor neste soneto ficam na allowlist do
    // joaju-lirica; aqui exigimos o metro predominante, não 14/14.
    let decassilabos = web
        .versos
        .iter()
        .filter(|v| {
            v.total_metricas == 10
                && v.metro
                    .as_ref()
                    .is_some_and(|m| m.codigo.starts_with("decassilabo"))
        })
        .count();
    assert!(
        decassilabos >= 11,
        "Soneto da Florbela deve ser predominantemente decassilábico (obtido {decassilabos}/14)"
    );

    let forma = web.forma.expect("Deve detectar Soneto");
    assert!(forma.nome.contains("Soneto"));
    assert!(forma.confianca_percentual >= 80);

    let rima = web
        .rimas
        .avaliacao
        .expect("Deve avaliar rima do soneto da Florbela");
    assert!(rima.percentual_rimado >= 70);
}

#[test]
fn test_escansao_sem_diretivas_respeita_flag_rima() {
    let texto = "Minha terra tem palmeiras,\nOnde canta o Sabiá;\nAs aves que aqui gorjeiam,\nNão gorjeiam como lá.";
    // Flag de rima = true
    let web_com = analisar_texto(texto, false, false, true, true);
    assert!(
        web_com.esquema_rima.is_some(),
        "Deve gerar esquema de rimas quando flag é true"
    );

    // Flag de rima = false
    let web_sem = analisar_texto(texto, false, false, true, false);
    assert!(
        web_sem.esquema_rima.is_none(),
        "Não deve gerar esquema de rimas quando flag é false"
    );
}

#[test]
fn test_soneto_shakespeariano_sintetico_100_por_cento_wasm() {
    // Fixture sintética escrita para este teste (ABAB CDCD EFEF GG),
    // sem texto de terceiros.
    let texto = "\
Eu canto a dor que mora no meu peito,\n\
E guardo no silêncio o meu amor,\n\
Sem nunca achar no mundo um outro jeito\n\
Que cure de uma vez a minha dor.\n\
\n\
Eu busco em vão a tua liberdade\n\
E sinto o peso antigo do tormento,\n\
Mas sigo firme, cheio de verdade,\n\
Guardando no meu peito o sentimento.\n\
\n\
E quando a noite cobre a poesia,\n\
Eu sigo em busca sempre dessa luz\n\
Que nasce e morre sempre a cada dia\n\
E guarda o meu destino numa cruz.\n\
\n\
Assim eu sigo preso ao coração,\n\
Cantando a minha dor nesta canção.";

    let web = analisar_texto(texto, false, false, true, true);
    let forma = web.forma.expect("Deve detectar forma");

    assert_eq!(forma.nome, "Soneto Inglês (Shakespeariano)");
    assert_eq!(
        forma.confianca_percentual, 100,
        "Soneto shakespeariano sintético deve atingir 100% no WASM"
    );
    assert!(
        forma.observacoes.is_empty(),
        "Nenhum alerta deve ser gerado para o soneto sintético"
    );
}

#[test]
fn test_soneto_shakespeariano_contraprova_diagnostico_wasm() {
    let texto = "\
Eu canto a dor que mora no meu peito,\n\
E guardo no silêncio o meu amor,\n\
Sem nunca achar no mundo um outro jeito\n\
Que cure de uma vez a minha dor.\n\
\n\
Eu busco em vão a tua liberdade\n\
E sinto o peso antigo do tormento,\n\
Mas sigo firme, cheio de verdade,\n\
Guardando no meu peito o sentimento.\n\
\n\
E quando a noite cobre a poesia,\n\
Eu sigo em busca sempre dessa luz\n\
Que nasce e morre sempre a cada dia\n\
E guarda o meu destino numa cruz.\n\
\n\
Assim eu sigo preso ao coração,\n\
Cantando a minha dor em vão lamento.";

    let web = analisar_texto(texto, false, false, true, true);
    let forma = web.forma.expect("Deve detectar forma");

    assert_eq!(forma.nome, "Soneto Inglês (Shakespeariano)");
    assert!(
        forma.confianca_percentual < 100,
        "Dístico desemparelhado deve pontuar abaixo de 100%"
    );
    assert!(
        forma
            .observacoes
            .iter()
            .any(|o| o.contains("dístico final")),
        "Deve conter observação diagnóstica sobre o desvio de rima no dístico"
    );
}

#[test]
fn test_sonetilha_wasm() {
    let texto = "\
Na margem do rio manso,\n\
Vejo a tarde desmaiar;\n\
Em vão busco o meu descanso,\n\
Cansado de navegar.\n\
\n\
O vento frio me avisa\n\
Que a noite vem ao redor;\n\
Num leve sopro de brisa,\n\
Cresce no peito esta dor.\n\
\n\
As sombras cobrem a terra,\n\
O céu perde a claridade;\n\
A escuridão tudo encerra.\n\
\n\
Fica no peito a saudade,\n\
Toda a dor que a alma aferra,\n\
Chora na calma cidade.";

    let web = analisar_texto(texto, false, false, true, true);
    let forma = web.forma.expect("Deve detectar Sonetilha");

    assert_eq!(forma.nome, "Sonetilha (Sonetino)");
    assert_eq!(forma.confianca_percentual, 100);
}

#[test]
fn test_septilha_cordel_wasm() {
    let texto = "\
O verso de sete linhas\n\
É bonito e compassado;\n\
Quem lê com muita atenção\n\
Fica o leitor encantado;\n\
Tem beleza e perfeição,\n\
Tem nobreza no sertão,\n\
E o verso é bem respeitado.";

    let web = analisar_texto(texto, false, false, true, true);
    let forma = web.forma.expect("Deve detectar Septilha");

    assert_eq!(forma.nome, "Septilha de Cordel");
    assert_eq!(forma.confianca_percentual, 100);
}

#[allow(dead_code)]
#[derive(Debug, serde::Deserialize)]
struct GabaritoPoema {
    id: String,
    autor: String,
    titulo: String,
    forma_esperada: Option<String>,
    texto: String,
    #[serde(default)]
    mutacoes: Vec<GabaritoMutacao>,
}

#[allow(dead_code)]
#[derive(Debug, serde::Deserialize)]
struct GabaritoMutacao {
    id: String,
    tipo: String,
    descricao: String,
    #[serde(default)]
    operacoes: Vec<OperacaoLinha>,
    #[serde(default)]
    flags: FlagsMutacao,
    expectativa: ExpectativaMutacao,
}

#[derive(Debug, serde::Deserialize, Clone)]
struct OperacaoLinha {
    op: String,
    linha: Option<usize>,
    texto: Option<String>,
}

#[allow(dead_code)]
#[derive(Debug, serde::Deserialize, Default, Clone)]
struct FlagsMutacao {
    contagem_castilho: Option<bool>,
    elidir_pontuacao: Option<bool>,
    forcar_rima_estrita: Option<bool>,
}

#[derive(Debug, serde::Deserialize)]
struct ExpectativaMutacao {
    forma_esperada: Option<String>,
    nota_min: Option<u8>,
    nota_max: Option<u8>,
    observacoes_obrigatorias: Option<Vec<String>>,
}

fn aplicar_mutacoes_texto(texto_original: &str, operacoes: &[OperacaoLinha]) -> String {
    let mut linhas: Vec<String> = texto_original.lines().map(|s| s.to_string()).collect();

    for op in operacoes {
        match op.op.as_str() {
            "remover_espacos_estroficos" => {
                linhas.retain(|l| !l.trim().is_empty());
            }
            "substituir" => {
                if let Some(num_linha) = op.linha {
                    let mut contador = 0;
                    for l in linhas.iter_mut() {
                        if !l.trim().is_empty() {
                            contador += 1;
                            if contador == num_linha {
                                if let Some(novo_texto) = &op.texto {
                                    *l = novo_texto.clone();
                                }
                                break;
                            }
                        }
                    }
                }
            }
            "remover" => {
                if let Some(num_linha) = op.linha {
                    let mut contador = 0;
                    let mut indice_remover = None;
                    for (idx, l) in linhas.iter().enumerate() {
                        if !l.trim().is_empty() {
                            contador += 1;
                            if contador == num_linha {
                                indice_remover = Some(idx);
                                break;
                            }
                        }
                    }
                    if let Some(idx) = indice_remover {
                        linhas.remove(idx);
                    }
                }
            }
            "inserir" => {
                if let Some(num_linha) = op.linha {
                    let mut contador = 0;
                    let mut indice_inserir = linhas.len();
                    for (idx, l) in linhas.iter().enumerate() {
                        if !l.trim().is_empty() {
                            contador += 1;
                            if contador == num_linha {
                                indice_inserir = idx;
                                break;
                            }
                        }
                    }
                    if let Some(novo_texto) = &op.texto {
                        linhas.insert(indice_inserir, novo_texto.clone());
                    }
                }
            }
            outro => panic!("Operação de mutação desconhecida: {}", outro),
        }
    }

    linhas.join("\n")
}

#[test]
fn test_site_gabarito_e_mutacoes_wasm() {
    let raw = std::fs::read_to_string("site/gabarito.json")
        .expect("site/gabarito.json deve existir no repositório");
    let poemas: Vec<GabaritoPoema> =
        serde_json::from_str(&raw).expect("site/gabarito.json deve ser JSON válido");

    assert_eq!(
        poemas.len(),
        67,
        "Gabarito canônico deve ter exatamente 67 poemas puros"
    );

    let total_mutacoes: usize = poemas.iter().map(|p| p.mutacoes.len()).sum();
    assert_eq!(
        total_mutacoes, 125,
        "Total de mutações declaradas deve ser 125"
    );

    for poema in &poemas {
        for mutacao in &poema.mutacoes {
            let texto = aplicar_mutacoes_texto(&poema.texto, &mutacao.operacoes);
            let castilho = mutacao.flags.contagem_castilho.unwrap_or(true);
            let elidir_pont = mutacao.flags.elidir_pontuacao.unwrap_or(false);

            // Flag do gabarito é elidir_pontuacao (antes caía, por engano
            // de ordem posicional, no parâmetro de diérese do escandir).
            let web = analisar_texto(&texto, elidir_pont, false, castilho, true);

            let res = &mutacao.expectativa;
            if res.nota_max == Some(0) {
                if let Some(ref f) = web.forma {
                    assert_eq!(
                        f.confianca_percentual, 0,
                        "Mutação {} em {}: nota esperada 0%, obteve {}% para '{}'",
                        mutacao.id, poema.id, f.confianca_percentual, f.nome
                    );
                }
            } else {
                let diag = web.forma.as_ref().unwrap_or_else(|| {
                    panic!(
                        "Mutação {} em {}: esperava diagnóstico de '{:?}', mas retornou None",
                        mutacao.id, poema.id, res.forma_esperada
                    )
                });

                if let Some(ref forma_esp) = res.forma_esperada {
                    assert!(
                        diag.nome.contains(forma_esp),
                        "Mutação {} em {}: esperava '{}', detectou '{}'",
                        mutacao.id,
                        poema.id,
                        forma_esp,
                        diag.nome
                    );
                }

                if let Some(nota_min) = res.nota_min {
                    assert!(
                        diag.confianca_percentual >= nota_min,
                        "Mutação {} em {}: nota {}% abaixo da nota mínima esperada {}%",
                        mutacao.id,
                        poema.id,
                        diag.confianca_percentual,
                        nota_min
                    );
                }

                if let Some(nota_max) = res.nota_max {
                    assert!(
                        diag.confianca_percentual <= nota_max,
                        "Mutação {} em {}: nota {}% acima da nota máxima esperada {}%",
                        mutacao.id,
                        poema.id,
                        diag.confianca_percentual,
                        nota_max
                    );
                }

                if let Some(ref observacoes) = res.observacoes_obrigatorias {
                    for obs_esp in observacoes {
                        let achou = diag
                            .observacoes
                            .iter()
                            .any(|obs| obs.to_lowercase().contains(&obs_esp.to_lowercase()));
                        assert!(
                            achou,
                            "Mutação {} em {}: observação obrigatória '{}' não encontrada em {:?}",
                            mutacao.id, poema.id, obs_esp, diag.observacoes
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn test_contrato_rimas_morfologicas_e_cliches() {
    let texto = "O meu primeiro e desolado amor,\nNa solidão profunda desta dor,\nLateja aflito o pobre coração,\nAlimentando a doce ilusão.";
    let web = analisar_texto(texto, false, false, true, true);

    let pares = &web.rimas.pares;
    assert!(!pares.is_empty(), "Contrato deve conter pares de rima");
    assert_eq!(pares.len(), 2, "Quarteto AABB deve conter 2 pares de rima");

    // Par 1: amor x dor
    let p1 = &pares[0];
    assert_eq!(p1.tokens.0.to_lowercase(), "amor");
    assert_eq!(p1.tokens.1.to_lowercase(), "dor");
    assert!(p1.eh_cliche, "amor x dor deve ser marcado como clichê");
    assert!(p1.motivo_cliche.is_some());
}

#[test]
fn test_mobile_touch_css_spec() {
    let css = std::fs::read_to_string("site/style.css").expect("site/style.css deve existir");

    // 1. Breakpoint responsivo mobile
    assert!(
        css.contains("@media (max-width: 768px)") || css.contains("@media (max-width: 640px)"),
        "CSS deve conter media query específica para mobile (<= 768px ou <= 640px)"
    );

    // 2. Dashboard em coluna única no mobile
    assert!(
        css.contains(".poetic-analysis-dashboard") && css.contains("grid-template-columns: 1fr"),
        "Dashboard poético deve colapsar para 1 coluna no mobile"
    );

    // 3. Touch targets confortáveis para exclusão de verso
    assert!(
        css.contains(".btn-del-verse")
            && (css.contains("min-width: 44px")
                || css.contains("min-height: 44px")
                || css.contains("width: 44px")
                || css.contains("width: 2.75rem")),
        "Botão de exclusão de verso deve ter alvo de toque acessível (>= 44px)"
    );

    // 4. Input sem auto-zoom no iOS (font-size >= 16px no mobile)
    assert!(
        css.contains(".verse-input")
            && (css.contains("font-size: 1rem") || css.contains("font-size: 16px")),
        "Input de verso no mobile deve ter font-size >= 16px para anular auto-zoom do Safari iOS"
    );
}

#[test]
fn test_localstorage_draft_persistence_spec() {
    // Ticket #52: a lógica de rascunhos mora em site/drafts.js (pura e
    // testada em Node); app.js é apresentação sobre a loja.
    let js = std::fs::read_to_string("site/app.js").expect("site/app.js deve existir");
    let drafts = std::fs::read_to_string("site/drafts.js").expect("site/drafts.js deve existir");
    let exemplo = std::fs::read_to_string("site/exemplo-padrao.js")
        .expect("site/exemplo-padrao.js deve existir");
    let html = std::fs::read_to_string("site/index.html").expect("site/index.html deve existir");

    // 1. Chaves canônicas na loja, incluindo marcador de "já esteve aqui"
    assert!(
        drafts.contains("lirica_draft_poem")
            && drafts.contains("lirica_drafts_v1")
            && drafts.contains("lirica_ja_esteve_aqui_v1"),
        "drafts.js deve declarar as chaves canônicas e o marcador pós-exclusão"
    );

    // 2. Debounce de salvamento e snapshot em pausa longa
    assert!(
        js.contains("STORAGE_DEBOUNCE_MS = 400") && js.contains("clearTimeout"),
        "app.js deve implementar debounce de 400ms com cancelamento de timers"
    );
    assert!(
        js.contains("SNAPSHOT_PAUSA_MS") && js.contains("agendarSnapshotPausaLonga"),
        "app.js deve registrar snapshot automático em pausa longa de edição"
    );

    // 3. Tratamento defensivo: blob corrompido não é sobrescrito
    assert!(
        drafts.contains("corrompido")
            && drafts.contains("protegido")
            && js.contains("aviso-armazenamento"),
        "Blob corrompido deve entrar em modo protegido com aviso visível, sem sobrescrita"
    );

    // 4. Bootstrap: exemplo só com armazenamento vazio, sem sorteio
    assert!(
        js.contains("boot.acao === 'exemplo'") && js.contains("EXEMPLO_PADRAO"),
        "Bootstrap deve apresentar o exemplo padrão só com armazenamento vazio"
    );
    assert!(
        !js.contains("sortearExemploAleatorio") && !js.contains("Math.random() * exemplos.length"),
        "Sorteio aleatório de exemplo no bootstrap deve ter sido removido (Ticket #52)"
    );
    assert!(
        exemplo.contains("Luís de Camões") && exemplo.contains("Domínio público"),
        "Exemplo padrão provisório deve ser soneto em domínio público, isolado num único lugar"
    );

    // 5. Limpar arquiva e oferece desfazer; indicador de salvamento visível
    assert!(
        js.contains("loja.limpar") && js.contains("mostrarToastDesfazer"),
        "limparLaboratorio deve arquivar o poema atual e oferecer desfazer"
    );
    assert!(
        html.contains("id=\"indicador-salvamento\"") && html.contains("id=\"toast-desfazer\""),
        "index.html deve prover indicador de salvo/não salvo e toast de desfazer"
    );

    // 6. Flush em saída/troca de aba
    assert!(
        js.contains("beforeunload")
            && js.contains("visibilitychange")
            && js.contains("visibilityState === 'hidden'"),
        "app.js deve monitorar beforeunload e visibilitychange para flush do rascunho"
    );

    // 7. Cancelamento no Enter para evitar concorrência com re-render síncrono
    assert!(
        js.contains("if (debounceUpdateRowTimer) {") && js.contains("e.key === 'Enter'"),
        "Pressionar Enter deve limpar timer pendente de debounce antes da quebra de linha"
    );
}

#[test]
fn test_markdown_title_author_spec() {
    let html = std::fs::read_to_string("site/index.html").expect("site/index.html deve existir");
    let js = std::fs::read_to_string("site/app.js").expect("site/app.js deve existir");

    // 1. Inputs visuais de título e autor
    assert!(
        html.contains("id=\"input-titulo\"") && html.contains("id=\"input-autor\""),
        "index.html deve conter os inputs #input-titulo e #input-autor"
    );

    // 2. Manipulação de título e autor em app.js
    assert!(
        js.contains("inputTitulo") && js.contains("inputAutor"),
        "app.js deve declarar referências aos elementos inputTitulo e inputAutor"
    );

    // 3. Suporte a cabeçalhos Markdown (# e ##) no modo texto livre
    assert!(
        js.contains("startsWith('# ')") || js.contains("startsWith('#')"),
        "app.js deve extrair título a partir de cabeçalho Markdown (# )"
    );
    assert!(
        js.contains("startsWith('## ')") || js.contains("startsWith('##')"),
        "app.js deve extrair autor a partir de cabeçalho Markdown (## )"
    );

    // 4. Fortificação anti-mutante: extração modularizada e limpeza no reset
    assert!(
        js.contains("function extrairMetadadosMarkdown"),
        "app.js deve modularizar a extração em extrairMetadadosMarkdown"
    );
    assert!(
        js.contains("inputTitulo.value = ''") && js.contains("inputAutor.value = ''"),
        "limparLaboratorio deve resetar os campos de título e autor"
    );
    assert!(
        js.contains("parts.push(`# ${tit}`)") || (js.contains("# ") && js.contains("getFullText")),
        "getFullText deve exportar título e autor formatados em Markdown"
    );
}

#[test]
fn test_escansao_ignora_cabecalhos_markdown() {
    let poema_com_metadados = "# Amor é Fogo\n## Luís de Camões\n\nAmor é um fogo que arde sem se ver,\nÉ ferida que dói, e não se sente;";
    let web = analisar_texto(poema_com_metadados, true, false, true, true);

    // Não deve conter versos para o título nem para o autor
    assert_eq!(
        web.versos.len(),
        2,
        "Deve conter exatamente 2 versos poéticos, ignorando os cabeçalhos Markdown"
    );
    assert_eq!(
        web.versos[0].original, "Amor é um fogo que arde sem se ver,",
        "Primeiro verso deve ser o verso lírico real, não o título"
    );
    assert_eq!(
        web.estrofes.len(),
        1,
        "Deve computar exatamente 1 estrofe real, sem estrofe espúria no índice 0"
    );

    // Texto com apenas títulos: erro estruturado do contrato, sem
    // versos artificiais nem pânico.
    let apenas_titulos: serde_json::Value =
        serde_json::from_str(&analisar_contrato(&entrada_json(
            "# Apenas Titulo\n## Apenas Autor\n\n",
            true,
            false,
            true,
            true,
        )))
        .expect("erro do contrato deve ser JSON válido");
    assert_eq!(
        apenas_titulos["erro"]["codigo"], "texto_vazio",
        "Texto composto somente de metadados Markdown deve resultar em texto_vazio"
    );

    // Validação de correspondência exata para estrofe única de Ninguém viva descurado
    let espinela_com_header = "# Ninguém viva descurado\n## Gregório de Matos\n\nNinguém viva descurado,\nDo que lhe pode acontecer,\nQue o que hoje vemos viver,\nDepois de morto é pesado:\nDe um dia para outro o fado\nMudou tanto de feição,\nQue a flor de maior botão\nEm terra se viu murchada,\nPor mais que estivesse guardada\nNo centro do coração.";
    let web_esp = analisar_texto(espinela_com_header, false, false, true, true);
    assert_eq!(
        web_esp.versos.len(),
        10,
        "Décima espinela deve ter 10 versos líricos"
    );
    assert_eq!(
        web_esp.estrofes.len(),
        1,
        "Décima espinela deve ter 1 estrofe"
    );
    assert!(
        !web_esp.rimas.pares.is_empty() && web_esp.rimas.pares.iter().all(|p| p.estrofe == 0),
        "Pares de rima devem estar na estrofe 0 para bater com o topo da estrofe visual"
    );

    // Validação de contrato no frontend: app.js não deve alimentar escansão com getFullText()
    let js = std::fs::read_to_string("site/app.js").expect("site/app.js deve existir");
    assert!(
        !js.contains("analisar_contrato(getFullText") && !js.contains("escandir("),
        "app.js jamais deve passar fullText (com headers Markdown) para o contrato"
    );
    assert!(
        js.contains("poemText = verses.join('\\n')") && js.contains("analisar_contrato("),
        "app.js deve passar poemText (derivado de verses.join('\\n')) para analisar_contrato"
    );
}

#[test]
fn test_modal_interativo_legenda_spec() {
    let html = std::fs::read_to_string("site/index.html").expect("site/index.html deve existir");
    let js = std::fs::read_to_string("site/app.js").expect("site/app.js deve existir");
    let css = std::fs::read_to_string("site/style.css").expect("site/style.css deve existir");

    // 1. Estrutura semântica do modal de legenda
    assert!(
        html.contains("id=\"modal-legenda\""),
        "index.html deve conter o container #modal-legenda"
    );
    assert!(
        html.contains("id=\"btn-fechar-modal-legenda\""),
        "index.html deve conter o botão de fechar #btn-fechar-modal-legenda"
    );
    assert!(
        html.contains("role=\"dialog\"") && html.contains("aria-modal=\"true\""),
        "Modal de legenda deve respeitar os atributos ARIA de acessibilidade"
    );

    // 2. Cobertura de todos os ícones fundamentais no conteúdo do modal
    let metros_obrigatorios = [
        "#ico-metro-heroico",
        "#ico-metro-safico",
        "#ico-metro-martelo",
        "#ico-metro-decassilabo",
        "#ico-metro-redondilha-maior",
        "#ico-metro-redondilha-menor",
        "#ico-metro-alexandrino",
        "#ico-metro-dodecassilabo",
        "#ico-metro-octossilabo",
        "#ico-metro-eneassilabo",
        "#ico-metro-hendecassilabo",
        "#ico-metro-livre",
    ];
    for icone in &metros_obrigatorios {
        assert!(
            html.contains(icone),
            "Modal de legenda em index.html deve conter o glifo SVG '{}'",
            icone
        );
    }
    let rimas_obrigatorias = [
        "#ico-cliche",
        "#ico-rima-rica",
        "#ico-rima-preciosa",
        "#ico-rima-pobre",
        "#ico-rima-toante",
        "#ico-rima-indeterminada",
    ];
    for ico_id in &rimas_obrigatorias {
        assert!(
            html.contains(ico_id),
            "Modal de legenda em index.html deve conter o glifo SVG '{}'",
            ico_id
        );
    }

    // 3. Integração de clique e listeners em app.js
    assert!(
        js.contains("abrirModalLegenda") || js.contains("modalLegenda.hidden = false"),
        "app.js deve conter a rotina para abrir o modal de legenda"
    );
    assert!(
        js.contains("btn-fechar-modal-legenda") && js.contains("btn-fechar-modal-legenda-bottom"),
        "app.js deve vincular os botões de fechar do modal de legenda no topo e na base"
    );
    assert!(
        js.contains("fecharModalLegenda") && js.contains("Escape"),
        "app.js deve fechar o modal de legenda via tecla Escape"
    );

    // 4. Badges interativos e acessibilidade ARIA no CSS e JS
    assert!(
        css.contains(".meter-badge") && css.contains("cursor: pointer"),
        "CSS deve definir cursor: pointer para badges interativos"
    );
    assert!(
        js.contains("setAttribute('role', 'button')")
            && js.contains("setAttribute('tabindex', '0')"),
        "Badges de metro e rima devem receber atributos ARIA role='button' e tabindex='0'"
    );
}

#[test]
fn test_legenda_estatica_rodape_spec() {
    let html = std::fs::read_to_string("site/index.html").expect("site/index.html deve existir");

    // Localiza a seção estática do rodapé
    let inicio_legenda = html
        .find("class=\"notation-guide\"")
        .expect("Deve conter .notation-guide");
    let fim_legenda = html[inicio_legenda..]
        .find("</section>")
        .expect("Deve fechar a section da legenda");
    let bloco_legenda = &html[inicio_legenda..inicio_legenda + fim_legenda];

    // 1. Metros na legenda estática com glifos SVG
    let metros_obrigatorios = [
        ("#ico-metro-decassilabo", "Decassílabo"),
        ("#ico-metro-octossilabo", "Octossílabo"),
        ("#ico-metro-eneassilabo", "Eneassílabo"),
        ("#ico-metro-hendecassilabo", "Hendecassílabo"),
        ("#ico-metro-dodecassilabo", "Dodecassílabo"),
    ];
    for (ico, nome) in &metros_obrigatorios {
        assert!(
            bloco_legenda.contains(ico),
            "Legenda estática do rodapé deve conter o glifo SVG '{}' ({})",
            ico,
            nome
        );
    }

    // 2. Linha de avaliação de rimas com todos os glifos vetoriais SVG
    let rimas_obrigatorias = [
        ("#ico-cliche", "Clichê"),
        ("#ico-rima-rica", "Rica"),
        ("#ico-rima-preciosa", "Preciosa"),
        ("#ico-rima-pobre", "Consoante"),
        ("#ico-rima-toante", "Toante"),
        ("#ico-rima-indeterminada", "Indeterminada"),
    ];
    for (ico, desc) in &rimas_obrigatorias {
        assert!(
            bloco_legenda.contains(ico),
            "Legenda estática do rodapé deve conter o glifo SVG de rima '{}' ({})",
            ico,
            desc
        );
    }

    // 3. Fortificação anti-mutante: botão de atalho e vinculação com modal
    let js = std::fs::read_to_string("site/app.js").expect("site/app.js deve existir");
    assert!(
        html.contains("id=\"btn-abrir-guia-completo\""),
        "index.html deve conter o botão atalho #btn-abrir-guia-completo na legenda"
    );
    assert!(
        js.contains("btn-abrir-guia-completo"),
        "app.js deve vincular o botão de atalho para abrir o modal de legenda"
    );
}

#[test]
fn test_ci_workflow_spec() {
    let ci_yaml = std::fs::read_to_string(".forgejo/workflows/ci.yaml")
        .expect(".forgejo/workflows/ci.yaml deve existir");

    // 1. Não deve invocar actions/cache@v4 (retorna 502 no Forgejo)
    assert!(
        !ci_yaml.contains("actions/cache"),
        "Workflow de CI não deve usar actions/cache (serviço não suportado no runner local)"
    );

    // 2. Deve desativar o wrapper sccache herdado da imagem container
    assert!(
        ci_yaml.contains("RUSTC_WRAPPER:") && (ci_yaml.contains("RUSTC_WRAPPER: \"\"") || ci_yaml.contains("RUSTC_WRAPPER: ''")),
        "Workflow de CI deve desativar RUSTC_WRAPPER para compilar diretamente sem falha de sccache"
    );

    // 3. Fortificação de passos de compilação e deploy
    assert!(
        ci_yaml.contains("cargo test --all-targets"),
        "Workflow de CI deve testar todos os targets (--all-targets)"
    );
    assert!(
        ci_yaml.contains("wasm-pack build --target web --out-dir site/pkg --release"),
        "Workflow de CI deve gerar o bundle de release WebAssembly"
    );
    assert!(
        ci_yaml.contains("cccp package upload site"),
        "Workflow de CI deve empacotar e publicar o site via cccp para entrega contínua pelo Kombinat"
    );
    assert!(
        !ci_yaml.contains("wrangler pages deploy"),
        "Workflow de CI não deve conter deploy legado via wrangler pages"
    );
}

#[test]
fn test_callback_modal_legenda_e_integridade_eventos() {
    let js = std::fs::read_to_string("site/app.js").expect("site/app.js deve existir");

    // 1. O botão de fechar no rodapé do modal de legenda não deve invocar função inexistente
    assert!(
        !js.contains("fecharModalLegendaBottom"),
        "app.js não deve referenciar 'fecharModalLegendaBottom' pois esta função não existe"
    );

    // 2. O botão de rodapé do modal de legenda deve invocar a função canônica fecharModalLegenda
    assert!(
        js.contains("btnFecharModalLegendaBottom.addEventListener('click', fecharModalLegenda)"),
        "btnFecharModalLegendaBottom deve registrar fecharModalLegenda como ouvinte de clique"
    );

    // 3. Integridade de callbacks: toda função passada diretamente a addEventListener deve existir
    let lines: Vec<&str> = js.lines().collect();
    for line in lines {
        if let Some(pos) = line.find(".addEventListener(") {
            let call_args = &line[pos + ".addEventListener(".len()..];
            if let Some(comma_pos) = call_args.find(',') {
                let rest = call_args[comma_pos + 1..].trim();
                let callback_ident = rest.trim_end_matches(';').trim_end_matches(')').trim();
                // Validar apenas referências diretas de identificadores alfanuméricos simples
                if !callback_ident.is_empty()
                    && !callback_ident.starts_with('(')
                    && !callback_ident.starts_with('{')
                    && callback_ident
                        .chars()
                        .all(|c| c.is_alphanumeric() || c == '_')
                {
                    let fn_decl = format!("function {callback_ident}");
                    let is_declared = js.contains(&fn_decl)
                        || (js.contains("import") && js.contains(callback_ident));
                    assert!(
                        is_declared,
                        "Callback '{}' registrado em addEventListener deve estar declarado ou importado em app.js",
                        callback_ident
                    );
                }
            }
        }
    }

    // 4. Fortificação anti-mutante: modularização e alcance do fluxo de inicialização
    assert!(
        js.contains("function configurarEventosModais()"),
        "app.js deve modularizar configuração de modais na função configurarEventosModais"
    );
    assert!(
        js.contains("configurarEventosModais();"),
        "app.js deve invocar configurarEventosModais durante main()"
    );
    assert!(
        js.contains("btnToggleRaw.addEventListener('click', toggleRawEditor);"),
        "app.js deve vincular ouvinte de clique ao botão do modo texto livre"
    );
    assert!(
        js.contains("renderWorkspace();"),
        "app.js deve chamar renderWorkspace() na inicialização para renderizar versos"
    );
}

#[test]
fn test_prosa_didatica_e_remocao_auditoria_tecnica_box_rimas() {
    // 1. O código JS não deve exibir jargão interno de auditoria fonotática nem classificador cru
    let js = std::fs::read_to_string("site/app.js").expect("site/app.js deve existir");
    assert!(
        !js.contains("Auditoria Fonotática:"),
        "app.js não deve exibir o campo 'Auditoria Fonotática:' no box de rimas"
    );
    assert!(
        !js.contains("<strong>Classificação:</strong>"),
        "app.js não deve repetir o rótulo redundante 'Classificação:' no drawer de rimas"
    );
    assert!(
        js.contains("audit-prose-text"),
        "app.js deve conter a classe '.audit-prose-text' para prosa explicativa no drawer"
    );

    // 2. O contrato deve trazer classes_morfologicas e explicacao_prosa
    // (fonte única da prosa didática de rimas: o motor).
    let poema = "Amor é um fogo que arde sem se ver,\nÉ ferida que dói, e não se sente;\nÉ um contentamento descontente,\nÉ dor que desatina sem doer.";
    let web = analisar_texto(poema, true, false, true, true);
    let rimas = &web.rimas.pares;
    assert!(!rimas.is_empty(), "Deve conter ao menos 1 par de rimas");
    let par = &rimas[0];

    assert!(
        !par.explicacao_prosa.is_empty(),
        "Contrato deve conter 'explicacao_prosa' preenchida com explicação pedagógica"
    );
    assert!(
        !par.classes_morfologicas.0.is_empty() && !par.classes_morfologicas.1.is_empty(),
        "Contrato deve conter 'classes_morfologicas' para ambos os termos"
    );

    // 3. Fortificação anti-mutante: função modular e estilos dedicados.
    // Desde o #63 o template mora no módulo puro site/rima-audit.js
    // (com escape dos dados do poema); o app.js importa e chama.
    let rima_audit =
        std::fs::read_to_string("site/rima-audit.js").expect("site/rima-audit.js deve existir");
    assert!(
        rima_audit.contains("function gerarConteudoAuditoriaRima"),
        "rima-audit.js deve modularizar o template na função gerarConteudoAuditoriaRima"
    );
    assert!(
        js.contains("gerarConteudoAuditoriaRima"),
        "app.js deve importar e usar gerarConteudoAuditoriaRima de rima-audit.js"
    );
    let css = std::fs::read_to_string("site/style.css").expect("site/style.css deve existir");
    assert!(
        css.contains(".confrontation-row") && css.contains(".audit-prose-text"),
        "style.css deve definir regras para o confronto de classes e prosa explicativa"
    );

    // 4. Verificação de conteúdo em prosa gerado pelo motor
    assert!(
        rimas.iter().any(|p| p
            .explicacao_prosa
            .contains("classes gramaticais diferentes")
            || p.explicacao_prosa.contains("mesma classe gramatical")),
        "Motor deve produzir explicações em prosa canônicas sobre classes gramaticais"
    );
}

#[test]
fn test_modal_contextual_metro_e_unificacao_rima_spec() {
    let js = std::fs::read_to_string("site/app.js").expect("site/app.js deve existir");

    // 1. Deve declarar manipuladores contextuais de modal para metro e rima
    assert!(
        js.contains("function abrirModalMetroContextual"),
        "app.js deve declarar abrirModalMetroContextual para foco exclusivo no metro do verso"
    );
    assert!(
        js.contains("function abrirModalRimaContextual"),
        "app.js deve declarar abrirModalRimaContextual para foco exclusivo na rima do verso"
    );

    // 2. Deve conter catálogo explicativo dos metros líricos em prosa
    assert!(
        js.contains("function obterExplicacaoMetroPoetico"),
        "app.js deve modularizar as explicações de metros em obterExplicacaoMetroPoetico"
    );

    // 3. Badges individuais do verso devem apontar para os modais contextuais e não para a legenda genérica
    assert!(
        js.contains("abrirModalMetroContextual(vData"),
        "meterBadge deve acionar abrirModalMetroContextual passando os dados do verso"
    );
    assert!(
        js.contains("abrirModalRimaContextual("),
        "rhymeBadge deve acionar abrirModalRimaContextual"
    );

    // 4. Fortificação anti-mutante: vinculadores dedicados e ausência de escansão duplicada
    assert!(
        js.contains("function vincularBadgeMetro") && js.contains("function vincularBadgeRima"),
        "app.js deve modularizar a vinculação dos badges em vincularBadgeMetro e vincularBadgeRima"
    );
    assert!(
        !js.contains("contextual-meter-card\").innerHTML = strip")
            && !js.contains("contextual-meter-card .syllables-strip"),
        "O modal contextual não deve duplicar a tira gráfica de sílabas da escansão"
    );
    let css = std::fs::read_to_string("site/style.css").expect("site/style.css deve existir");
    assert!(
        css.contains(".contextual-meter-card") && css.contains(".meter-hero"),
        "style.css deve conter estilos visuais para os cards contextuais"
    );
}

#[test]
fn test_guia_canonico_avaliacao_rimas_spec() {
    // 1. O arquivo docs/rimas.html deve existir e ser extenso
    let rimas_html = std::fs::read_to_string("site/docs/rimas.html")
        .expect("site/docs/rimas.html deve existir como guia canônico de rimas");
    assert!(
        rimas_html.len() > 2000,
        "site/docs/rimas.html deve ser um documento aprofundado para humanos (>2000 bytes)"
    );

    // 2. Deve abordar todas as categorias canônicas e fundamentos teóricos
    let termos_obrigatorios = [
        "Rima Pobre",
        "Rima Rica",
        "Rima Preciosa",
        "Rima Rara",
        "Graus Epistêmicos",
        "Árvore de Decisão",
        "Clichê",
    ];
    for termo in &termos_obrigatorios {
        assert!(
            rimas_html.contains(termo),
            "site/docs/rimas.html deve conter a seção ou conceito '{}'",
            termo
        );
    }

    // 3. Deve citar ao menos uma autoridade clássica da teoria poética lusófona
    assert!(
        rimas_html.contains("Said Ali")
            || rimas_html.contains("Bilac")
            || rimas_html.contains("Castilho")
            || rimas_html.contains("Spina"),
        "site/docs/rimas.html deve citar autoridades da tradição lusófona"
    );

    // 4. Integração no portal site/docs/index.html e páginas irmãs
    let doc_pages = [
        "site/docs/index.html",
        "site/docs/formas.html",
        "site/docs/versos.html",
        "site/docs/regras.html",
        "site/docs/gabarito.html",
        "site/docs/licencas.html",
    ];
    for page in &doc_pages {
        let content = std::fs::read_to_string(page).expect("página de docs deve existir");
        assert!(
            content.contains("rimas.html"),
            "{} deve conter link para rimas.html na navegação",
            page
        );
    }

    // 5. Verificação da regra conservadora epistêmica explícita
    assert!(
        rimas_html.contains("conservador") || rimas_html.contains("Conservador"),
        "site/docs/rimas.html deve explicitar o princípio conservador de classificação"
    );
    assert!(
        rimas_html.contains("Indeterminada") || rimas_html.contains("indeterminada"),
        "site/docs/rimas.html deve explicitar a categoria Indeterminada como salvaguarda"
    );
}

#[test]
fn test_resolucao_conservadora_lookback_e_convergencia_nominal() {
    // 1. Lookback estendido com determinantes mediatos (T-2 / T-3)
    let poema_determinado = "O meu doce canto\nUm tão suave pranto";
    let web_canto = analisar_texto(poema_determinado, true, false, true, true);
    let rimas_canto = &web_canto.rimas.pares;
    let par_canto = &rimas_canto[0];
    assert!(
        par_canto.qualidade.codigo == "pobre" || par_canto.qualidade.codigo == "provavel_pobre",
        "Pares com determinantes mediatos (canto x pranto) devem resolver para Pobre/ProvavelPobre, obtido: {}",
        par_canto.qualidade.codigo
    );
    assert_ne!(par_canto.qualidade.codigo, "indeterminada");

    // 2. Lookback de preposição com clítico intercalado ("sem se ver" x "sem doer")
    let poema_camones = "Amor é fogo que arde sem se ver,\nÉ ferida que dói e não se sente;\nÉ um contentamento descontente,\nÉ dor que desatina sem doer.";
    let web_camones = analisar_texto(poema_camones, true, false, true, true);
    let rimas_camones = &web_camones.rimas.pares;
    let par_ver = rimas_camones
        .iter()
        .find(|p| p.versos == (1, 4))
        .expect("Deve achar par ver x doer");
    assert!(
        par_ver.qualidade.codigo == "pobre" || par_ver.qualidade.codigo == "provavel_pobre",
        "'sem se ver' x 'sem doer' deve resolver verbos em Pobre/ProvavelPobre, obtido: {}",
        par_ver.qualidade.codigo
    );
    assert_ne!(par_ver.qualidade.codigo, "indeterminada");

    // 3. Convergência nominal para pares na zona cinzenta substantivo/adjetivo
    let poema_nominal = "O homem jazia morto\nPor um atalho torto";
    let web_nom = analisar_texto(poema_nominal, true, false, true, true);
    let rimas_nom = &web_nom.rimas.pares;
    let par_nom = &rimas_nom[0];
    assert!(
        par_nom.qualidade.codigo == "provavel_pobre" || par_nom.qualidade.codigo == "pobre",
        "Zona cinzenta substantivo/adjetivo (morto x torto) deve convergir para ProvavelPobre/Pobre, obtido: {}",
        par_nom.qualidade.codigo
    );
    assert_ne!(par_nom.qualidade.codigo, "indeterminada");
    assert!(
        par_nom.explicacao_prosa.contains("convergência")
            || par_nom.explicacao_prosa.contains("esfera")
            || par_nom.explicacao_prosa.contains("substantiv"),
        "Prosa explicativa deve justificar convergência nominal"
    );

    // 4. Modificação adjetival por intensificador (R-ADV-MOD)
    let poema_adv = "Sentia o peito tão frio\nOlhava o vaso tão vazio";
    let web_adv = analisar_texto(poema_adv, true, false, true, true);
    let rimas_adv = &web_adv.rimas.pares;
    let par_adv = &rimas_adv[0];
    assert!(
        par_adv.qualidade.codigo == "pobre" || par_adv.qualidade.codigo == "provavel_pobre",
        "Pares modificados por tão (frio x vazio) devem resolver para adjetivos (Pobre/ProvavelPobre), obtido: {}",
        par_adv.qualidade.codigo
    );

    // 5. Salvaguarda Epistêmica: Vocábulo não catalogado ou sem âncora sintática permanece Indeterminada
    let poema_desconhecido = "Ele viu um xiloforbo\nCom olhar de zilorbo";
    let web_desc = analisar_texto(poema_desconhecido, true, false, true, true);
    let rimas_desc = &web_desc.rimas.pares;
    let par_desc = &rimas_desc[0];
    assert_eq!(
        par_desc.qualidade.codigo, "indeterminada",
        "Vocábulo desconhecido sem derivação deve reter Indeterminada por postura conservadora"
    );
}

#[test]
fn test_deteccao_cesuras_decassilabos_e_alexandrinos_spec() {
    // 1. Verso de Camões: decassílabo com cesura lírica em 'fogo' (índice 5), sem cortar 'arde'
    let poema = "Amor é fogo que arde sem se ver";
    let web = analisar_texto(poema, true, false, true, true);
    let verso = &web.versos[0];
    assert!(
        verso.cesuras.contains(&5),
        "Decassílabo de Camões deve detectar cesura após 'fogo' (índice métrico 5), obtido: {:?}",
        verso.cesuras
    );
    assert!(
        !verso.cesuras.contains(&6),
        "Cesura não deve ser cravada na 6ª sílaba métrica para não cortar 'arde' ao meio"
    );

    // 2. Verso com cesura heroica clara na 6ª sílaba
    let poema_heroico = "Depois de tanta dor, o vencedor";
    let web_h = analisar_texto(poema_heroico, true, false, true, true);
    let verso_h = &web_h.versos[0];
    assert!(
        verso_h.cesuras.contains(&6),
        "Decassílabo heroico com fim de palavra na 6ª deve conter cesura no índice 6, obtido: {:?}",
        verso_h.cesuras
    );

    // 3. Versos curtos (redondilhas) não possuem cesura
    let poema_redondilha = "Minha terra tem palmeiras";
    let web_r = analisar_texto(poema_redondilha, true, false, true, true);
    let verso_r = &web_r.versos[0];
    assert!(
        verso_r.cesuras.is_empty(),
        "Redondilha maior (7 sílabas) não deve conter cesuras, obtido: {:?}",
        verso_r.cesuras
    );

    // 4. Integridade da UI (CSS e JS devem suportar a exibição da cesura com o glifo clássico ‖)
    let css = std::fs::read_to_string("site/style.css").expect("site/style.css deve existir");
    assert!(
        css.contains(".com-cesura") && css.contains(".caesura-divider"),
        "style.css deve conter regras para exibição visual da cesura com .com-cesura e .caesura-divider"
    );
    let js = std::fs::read_to_string("site/app.js").expect("site/app.js deve existir");
    assert!(
        js.contains("'‖'"),
        "app.js deve utilizar o glifo tipográfico canônico ‖ (U+2016) para a cesura"
    );
    assert!(
        js.contains("Cesura Clássica (‖)"),
        "app.js deve conter diagnóstico pedagógico da cesura no modal contextual de metro"
    );
}

#[test]
fn test_formas_populares_brasileiras_e_fixture_spec() {
    // 1. A fixture deve conter formas populares em domínio público (sextilha e décima de Leandro Gomes de Barros, Galope à Beira-Mar)
    let exemplos = exemplos_classicos();

    let sextilha = exemplos
        .iter()
        .find(|e| e.id == "leandro_sextilha")
        .expect("Fixture deve conter 'leandro_sextilha'");
    assert!(
        sextilha.texto.contains("Macaé"),
        "Sextilha de Leandro Gomes de Barros deve conter a abertura do folheto"
    );

    let decima = exemplos
        .iter()
        .find(|e| e.id == "leandro_decima")
        .expect("Fixture deve conter 'leandro_decima'");
    assert!(
        decima.descricao.contains("Décima"),
        "Décima de Leandro Gomes de Barros deve conter descrição da forma"
    );

    let galope = exemplos
        .iter()
        .find(|e| e.id == "galope_beira_mar")
        .expect("Fixture deve conter 'galope_beira_mar'");
    assert!(
        galope.texto.to_lowercase().contains("beira do mar")
            || galope.texto.to_lowercase().contains("beira-mar"),
        "Galope à Beira-Mar deve conter o refrão/deixa clássico"
    );

    // 2. Reconhecimento formal de Galope à Beira-Mar
    let web_galope = analisar_texto(&galope.texto, true, false, true, true);
    let forma_galope = web_galope
        .forma
        .expect("Galope à Beira-Mar deve ser reconhecido");
    assert_eq!(
        forma_galope.codigo, "galope_beira_mar",
        "Diagnóstico de forma deve identificar 'Galope à Beira-Mar' pelo código, obtido: {} ({})",
        forma_galope.codigo, forma_galope.nome
    );
    assert!(
        forma_galope.confianca_percentual < 95,
        "Confiança do galope deve ser derivada dos critérios verificados, não o 95 fixo antigo (obtido {})",
        forma_galope.confianca_percentual
    );

    // 3. Reconhecimento formal da décima de cordel
    let web_decima = analisar_texto(&decima.texto, true, false, true, true);
    let forma_pajada = web_decima
        .forma
        .expect("Décima de cordel deve ser reconhecida");
    assert!(
        forma_pajada.codigo == "decima_espinela" || forma_pajada.codigo == "pajada_gaucha",
        "Diagnóstico deve identificar Pajada Gaúcha ou Décima pelo código, obtido: {} ({})",
        forma_pajada.codigo,
        forma_pajada.nome
    );

    // 4. Documentação atualizada em formas.html e gabarito.html
    let formas_html =
        std::fs::read_to_string("site/docs/formas.html").expect("formas.html deve existir");
    assert!(
        formas_html.contains("Galope") && formas_html.contains("Pajada"),
        "site/docs/formas.html deve documentar Galope à Beira-Mar e Pajada Gaúcha"
    );
    let gabarito_html =
        std::fs::read_to_string("site/docs/gabarito.html").expect("gabarito.html deve existir");
    assert!(
        gabarito_html.contains("Galope")
            || gabarito_html.contains("Pajada")
            || gabarito_html.contains("Cordel"),
        "site/docs/gabarito.html deve conter referências às formas populares"
    );

    // 5. Teste de folheto de cordel: 2 estrofes vs 32 estrofes
    let sextilha_padrao = "\
Eu vou contar uma história\n\
De um pavão misterioso\n\
Que levantou grande glória\n\
Com seu canto harmonioso\n\
E na Grécia foi falado\n\
Como pássaro famoso\n";

    // 2 estrofes -> Sextilhas Encadeadas
    let texto_2_estrofes = format!("{}\n{}", sextilha_padrao, sextilha_padrao);
    let web_2 = analisar_texto(&texto_2_estrofes, true, false, true, true);
    let forma_2 = web_2.forma.expect("Cordel encadeado deve ser detectado");
    assert_eq!(forma_2.codigo, "folheto_cordel");

    // 32 estrofes -> Folheto canônico in-octavo
    let estrofes_32: Vec<String> = (0..32).map(|_| sextilha_padrao.to_string()).collect();
    let texto_32 = estrofes_32.join("\n");
    let web_32 = analisar_texto(&texto_32, true, false, true, true);
    let forma_32 = web_32
        .forma
        .expect("Folheto canônico de 32 estrofes deve ser detectado");
    assert_eq!(forma_32.codigo, "folheto_cordel_32");
    assert!(forma_32
        .observacoes
        .iter()
        .any(|obs| obs.contains("32 estrofes in-octavo")));
}

#[test]
fn test_exportacao_card_svg_e_typst_spec() {
    let poema = "\
Amor é fogo que arde sem se ver,
É ferida que dói, e não se sente;
É um contentamento descontente,
É dor que desatina sem doer.";

    // 1. Geração de SVG no tema manuscrito
    let svg_manuscrito = gerar_card_svg(
        poema,
        "Soneto de Amor",
        "Luís de Camões",
        "manuscrito",
        -1,
        true,
        false,
        false,
        false,
        true,
    );
    assert!(
        svg_manuscrito.contains("<svg") && svg_manuscrito.contains("</svg>"),
        "SVG deve conter tags válidas"
    );
    assert!(
        svg_manuscrito.contains("Soneto de Amor"),
        "SVG deve conter o título"
    );
    assert!(
        svg_manuscrito.contains("Luís de Camões"),
        "SVG deve conter o autor"
    );
    assert!(
        svg_manuscrito.contains("Lírica • lirica.2lp.in"),
        "SVG deve conter a marca d'água/crédito sutil"
    );
    assert!(
        svg_manuscrito.contains("‖"),
        "SVG com métricas ativadas deve exibir a cesura clássica"
    );

    // 2. Temas noturno e minimalista
    let svg_noturno = gerar_card_svg(
        poema, "Soneto", "Camões", "noturno", -1, true, false, false, false, true,
    );
    assert!(
        svg_noturno.contains("#0d1117")
            || svg_noturno.contains("#161b22")
            || svg_noturno.contains("#0b0f19"),
        "Tema noturno deve conter fundo escuro"
    );

    let svg_minimalista = gerar_card_svg(
        poema,
        "Soneto",
        "Camões",
        "minimalista",
        -1,
        false,
        false,
        false,
        false,
        true,
    );
    assert!(
        svg_minimalista.contains("#ffffff") || svg_minimalista.contains("#000000"),
        "Tema minimalista deve conter contraste preto/branco"
    );

    // 3. Exportação de estrofe isolada (estrofe_idx: 0)
    let svg_estrofe = gerar_card_svg(
        poema,
        "Quarteto",
        "Camões",
        "manuscrito",
        0,
        false,
        false,
        false,
        false,
        true,
    );
    assert!(
        svg_estrofe.contains("Amor é fogo"),
        "SVG da estrofe deve conter o verso"
    );
    let svg_estrofe_metrica = gerar_card_svg(
        poema,
        "Quarteto",
        "Camões",
        "manuscrito",
        0,
        true,
        false,
        false,
        false,
        true,
    );
    assert!(
        svg_estrofe_metrica.contains("mor")
            && svg_estrofe_metrica.contains("fo")
            && svg_estrofe_metrica.contains("go"),
        "SVG da estrofe escandida deve conter as sílabas poéticas"
    );

    // 4. Exportação de documento Typst (entrada do contrato, #55)
    let typst_doc = exportar_documento_typst(
        &serde_json::json!({
            "texto": poema,
            "titulo": "Soneto de Amor",
            "autor": "Luís de Camões",
            "config": {
                "elidir_pontuacao": true,
                "dierese_crescente": false,
                "contagem_castilho": true,
                "analisar_rima": true,
                "metro_alvo": null
            }
        })
        .to_string(),
    );
    assert!(
        typst_doc.contains("#set page") && typst_doc.contains("#set text"),
        "Documento Typst deve conter preâmbulo editorial válido"
    );
    assert!(
        typst_doc.contains("Soneto de Amor"),
        "Documento Typst deve conter o título"
    );

    // 5. Verificação da interface web (index.html e app.js)
    let html = std::fs::read_to_string("site/index.html").expect("site/index.html deve existir");
    assert!(
        html.contains("modal-exportar") || html.contains("btn-exportar-card"),
        "index.html deve conter elementos do modal de exportação"
    );

    let js = std::fs::read_to_string("site/app.js").expect("site/app.js deve existir");
    assert!(
        js.contains("gerar_card_svg") || js.contains("exportarCard"),
        "app.js deve integrar a geração e exportação de cards"
    );

    // 6. Testes de mutação e borda (texto vazio, estrofe inexistente, tema desconhecido)
    let svg_vazio = gerar_card_svg(
        "",
        "",
        "",
        "manuscrito",
        -1,
        false,
        false,
        false,
        false,
        true,
    );
    assert!(
        svg_vazio.contains("Nenhum verso para exibir"),
        "Texto vazio deve gerar SVG com aviso informativo"
    );

    let svg_out_of_bounds = gerar_card_svg(
        poema,
        "Soneto",
        "Camões",
        "manuscrito",
        999,
        false,
        false,
        false,
        false,
        true,
    );
    assert!(
        svg_out_of_bounds.contains("Amor é fogo"),
        "Índice de estrofe fora dos limites deve reverter para todos os versos"
    );

    let svg_tema_desconhecido = gerar_card_svg(
        poema,
        "Soneto",
        "Camões",
        "inexistente",
        -1,
        false,
        false,
        false,
        false,
        true,
    );
    assert!(
        svg_tema_desconhecido.contains("#fbf7ee"),
        "Tema desconhecido deve adotar fallback seguro para manuscrito"
    );

    let typst_anonimo = exportar_documento_typst(
        &serde_json::json!({
            "texto": poema,
            "titulo": "",
            "autor": "",
            "config": {
                "elidir_pontuacao": true,
                "dierese_crescente": false,
                "contagem_castilho": true,
                "analisar_rima": true,
                "metro_alvo": null
            }
        })
        .to_string(),
    );
    assert!(
        typst_anonimo.contains("Sem Título") && typst_anonimo.contains("Anônimo"),
        "Typst sem título ou autor deve aplicar fallbacks amigáveis"
    );
}

#[test]
fn test_card_enriquecido_criterios_legenda_e_rimas_spec() {
    let poema = "\
Amor é fogo que arde sem se ver,
É ferida que dói, e não se sente;
É um contentamento descontente,
É dor que desatina sem doer.";

    // 1. Geração de SVG enriquecido com critérios ativos (Castilho, Pontuação, Diérese e Rima)
    let svg = gerar_card_svg(
        poema,
        "Soneto de Amor",
        "Luís de Camões",
        "manuscrito",
        -1,
        true,
        true, // pontuacao
        true, // dierese
        true, // castilho
        true, // rima
    );

    // 2. Transparência metodológica: critérios métricos no rodapé
    assert!(
        svg.contains("Castilho") || svg.contains("castilho"),
        "Card deve registrar o critério de Castilho no rodapé metodológico"
    );
    assert!(
        svg.contains("Pontuação") || svg.contains("pontuação") || svg.contains("Cesura"),
        "Card deve indicar cesura na pontuação nos critérios metodológicos"
    );

    // 3. Mini-legenda contextual dos ícones métricos utilizados
    assert!(
        svg.contains("Legenda:") || svg.contains("Ícones:") || svg.contains("Metros:"),
        "Card deve conter linha de legenda contextual dos ícones"
    );
    assert!(
        (svg.contains("#ico-metro-heroico") || svg.contains("Decassílabo"))
            && (svg.contains("Decassílabo") || svg.contains("Heroico") || svg.contains("Heróico")),
        "Mini-legenda deve decodificar o glifo vetorial do verso presente no poema"
    );

    // 4. Análise e laudo de rimas no card
    assert!(
        svg.contains("ABBA") || svg.contains("Rima") || svg.contains("Rimas:"),
        "Card deve incorporar a análise do esquema de rimas"
    );

    // 5. Verificação da correção de CSS para o scroll anchoring do preview
    let css = std::fs::read_to_string("site/style.css").expect("style.css deve existir");
    assert!(
        css.contains("export-preview-wrapper") && css.contains("align-items: flex-start"),
        "style.css deve configurar align-items: flex-start no .export-preview-wrapper para permitir rolagem"
    );

    // 6. Verificação do frontend passando os checkboxes para o gerador
    let js = std::fs::read_to_string("site/app.js").expect("app.js deve existir");
    assert!(
        js.contains("chkCastilho") && js.contains("chkPontuacao") && js.contains("chkDierese"),
        "app.js deve repassar as opções de métrica da interface para o gerador de card"
    );

    // 7. Testes de mutação: rima desativada e contagem integral sem Castilho
    let svg_sem_rima = gerar_card_svg(
        poema,
        "Soneto",
        "Camões",
        "manuscrito",
        -1,
        false,
        false,
        false,
        false, // castilho desativado
        false, // rima desativada
    );
    assert!(
        svg_sem_rima.contains("Contagem Integral"),
        "Quando Castilho estiver desativado, deve indicar Contagem Integral"
    );
    assert!(
        !svg_sem_rima.contains("Rimas:"),
        "Quando rima estiver desativada, não deve exibir laudo de rimas"
    );
}

#[test]
fn test_debounce_tolerancia_digitacao_versos_spec() {
    let js = std::fs::read_to_string("site/app.js").expect("site/app.js deve existir");

    // 1. Função agendarUpdateSingleRowLive e timer devem existir
    assert!(
        js.contains("agendarUpdateSingleRowLive") && js.contains("debounceUpdateRowTimer"),
        "site/app.js deve declarar agendarUpdateSingleRowLive e debounceUpdateRowTimer"
    );

    // 2. Intervalo de tolerância de 150ms
    assert!(
        js.contains("150") && js.contains("setTimeout"),
        "site/app.js deve agendar a atualização com tolerância de 150ms"
    );

    // 3. O ouvinte de input de cada linha deve chamar o agendador com debounce
    assert!(
        js.contains("agendarUpdateSingleRowLive()")
            && js.contains("input.addEventListener('input'"),
        "Ouvinte de input de versos deve invocar agendarUpdateSingleRowLive()"
    );

    // 4. Cancelamento de temporizador pendente via clearTimeout
    assert!(
        js.contains("clearTimeout(debounceUpdateRowTimer)"),
        "agendarUpdateSingleRowLive deve limpar temporizador pendente via clearTimeout"
    );

    // 5. Reset de timer para null após execução do debounce
    assert!(
        js.contains("debounceUpdateRowTimer = null"),
        "agendarUpdateSingleRowLive deve resetar debounceUpdateRowTimer para null após execução"
    );

    // 6. Cancelamento no Enter para evitar concorrência com re-render síncrono
    assert!(
        js.contains("if (debounceUpdateRowTimer) {") && js.contains("e.key === 'Enter'"),
        "Pressionar Enter deve limpar timer pendente de debounce antes da quebra de linha"
    );
}

#[test]
fn test_multiplos_rascunhos_locais_spec() {
    let html = std::fs::read_to_string("site/index.html").expect("site/index.html deve existir");
    let js = std::fs::read_to_string("site/app.js").expect("site/app.js deve existir");
    let drafts = std::fs::read_to_string("site/drafts.js").expect("site/drafts.js deve existir");
    let css = std::fs::read_to_string("site/style.css").expect("site/style.css deve existir");
    let ci = std::fs::read_to_string(".forgejo/workflows/ci.yaml").expect("CI deve existir");

    // 1. Elementos essenciais de UI no index.html
    assert!(
        html.contains("id=\"btn-abrir-rascunhos\"")
            && html.contains("id=\"drafts-count-badge\"")
            && html.contains("id=\"modal-rascunhos\"")
            && html.contains("id=\"btn-novo-rascunho\"")
            && html.contains("id=\"btn-exportar-rascunhos-json\"")
            && html.contains("id=\"btn-importar-rascunhos-json\"")
            && html.contains("id=\"lista-rascunhos\""),
        "Modal de rascunhos deve prover controles completos e container de lista"
    );
    assert!(
        html.contains("id=\"modal-historico\"")
            && html.contains("id=\"lista-historico\"")
            && html.contains("id=\"btn-guardar-versao\""),
        "Histórico de versões com diff e botão de guardar versão devem existir (Ticket #52)"
    );

    // 2. Chaves, migração e versionamento na loja pura
    assert!(
        drafts.contains("lirica_drafts_v1")
            && drafts.contains("lirica_active_draft_id")
            && drafts.contains("lirica_draft_poem")
            && drafts.contains("LIMITE_VERSOES_AUTOMATICAS = 50")
            && drafts.contains("restaurarVersao")
            && drafts.contains("diffVersos"),
        "drafts.js deve gerenciar coleção, migração legada, retenção de 50 automáticas e restauração"
    );

    // 3. Operações na camada de apresentação
    assert!(
        js.contains("criarNovoRascunho")
            && js.contains("carregarRascunhoPorId")
            && js.contains("duplicarRascunho")
            && js.contains("excluirRascunho")
            && js.contains("guardarVersaoManual")
            && js.contains("abrirHistorico"),
        "app.js deve implementar CRUD de rascunhos, versão manual e histórico"
    );

    // 4. Backup JSON com histórico e schema validado
    assert!(
        drafts.contains("lirica-drafts-v1")
            && js.contains("exportarRascunhosJSON")
            && js.contains("importarRascunhosJSON"),
        "Backup JSON deve validar schema lirica-drafts-v1 e incluir o histórico"
    );

    // 5. Estilização
    assert!(
        css.contains(".modal-drafts-container")
            && css.contains(".draft-item")
            && css.contains(".drafts-badge")
            && css.contains(".historico-diff")
            && css.contains(".toast-desfazer"),
        "style.css deve prover modal, itens, badge, diff de histórico e toast"
    );

    // 6. Excluir o último rascunho não ressuscita exemplo nem cria branco
    // automático: coleção vazia + marcador (decisão do Ticket #52).
    assert!(
        drafts.contains("jaEsteveAqui") && !js.contains("auto-cura"),
        "Exclusão total deve deixar marcador, sem exemplo de volta"
    );

    // 7. Colisão de ID na importação gera identificador novo
    assert!(
        drafts.contains("draft_imp"),
        "importarBackup deve detectar colisões de ID e gerar novos identificadores"
    );

    // 8. Escape fecha modais; badge sincroniza
    assert!(
        js.contains("modalRascunhos && !modalRascunhos.hidden")
            && js.contains("atualizarBadgeContadorRascunhos()"),
        "Escape deve fechar o modal e o badge deve sincronizar nas mutações"
    );

    // 9. Testes JS executáveis rodando no CI (Ticket #52)
    assert!(
        ci.contains("node --test") && ci.contains("tests/drafts.test.mjs"),
        "CI deve rodar os testes JS de rascunhos e verse-sync"
    );
}

#[test]
fn test_card_rima_individual_e_legenda_dinamica_spec() {
    let camoes = "\
Amor é fogo que arde sem se ver,
É ferida que dói, e não se sente;
É um contentamento descontente,
É dor que desatina sem doer.";

    let svg_camoes = gerar_card_svg(
        camoes,
        "Soneto de Amor",
        "Luís de Camões",
        "manuscrito",
        -1,
        true,
        true,
        true,
        true,
        true,
    );

    // 1. Cada verso deve estampar sua letra acompanhada do glifo SVG correspondente (sem emojis de sistema)
    assert!(
        svg_camoes.contains("href=\"#ico-rima-pobre\""),
        "Versos 1 e 4 (ver x doer) devem portar o glifo SVG de rima pobre (#ico-rima-pobre)"
    );
    assert!(
        svg_camoes.contains("href=\"#ico-rima-rica\""),
        "Versos 2 e 3 (sente x descontente) devem portar o glifo SVG de rima rica (#ico-rima-rica)"
    );
    assert!(
        svg_camoes.contains("id=\"ico-rima-pobre\"") && svg_camoes.contains("id=\"ico-rima-rica\""),
        "SVG deve conter defs dos icones de rima"
    );
    assert!(
        !svg_camoes.contains("✨") && !svg_camoes.contains("🔥") && !svg_camoes.contains("💎"),
        "SVG nao deve conter emojis de sistema de rima"
    );
    assert!(
        !svg_camoes.contains("A · Pobre") && !svg_camoes.contains("B · Rica"),
        "Badges de rima não devem conter rótulos textuais longos"
    );

    // 2. Não deve haver repetição do esquema nem qualquer laudo/prosa de rima no rodapé
    assert!(
        !svg_camoes.contains("Rimas: abba")
            && !svg_camoes.contains("Rimas: ABBA")
            && !svg_camoes.contains("Pobres &amp; Ricas")
            && !svg_camoes.contains("Pobres & Ricas")
            && !svg_camoes.contains("Consoante (Perfeita)")
            && !svg_camoes.contains("Mista")
            && !svg_camoes.contains("Livre"),
        "Card não deve conter laudos textuais descritivos nem menções a disposição mista/livre"
    );

    // 3. Mini-legenda dinâmica unificada deve decodificar apenas os ícones presentes
    assert!(
        svg_camoes.contains("Rima Rica") && svg_camoes.contains("Rima Pobre"),
        "Legenda deve decodificar os tipos de Rima Rica e Rima Pobre presentes no quarteto"
    );

    // 4. Detecção de clichê com glifo #ico-cliche no badge do par desgastado
    let poema_cliche = "\
O meu primeiro e desolado amor,
Na solidão profunda desta dor,
Lateja aflito o pobre coração,
Alimentando a doce ilusão.";

    let svg_cliche = gerar_card_svg(
        poema_cliche,
        "Dor e Amor",
        "Poeta Romântico",
        "manuscrito",
        -1,
        true,
        true,
        true,
        true,
        true,
    );

    assert!(
        svg_cliche.contains("href=\"#ico-cliche\""),
        "Badge do par clichê (amor x dor) deve estampar o marcador vetorial #ico-cliche"
    );
    assert!(
        !svg_cliche.contains("🔥"),
        "Card com clichê não deve conter emoji 🔥"
    );

    // 5. Anti-mutante: poema sem clichê não deve exibir glifo #ico-cliche
    assert!(
        !svg_camoes.contains("href=\"#ico-cliche\""),
        "Poema clássico sem clichê saturado não deve conter marcador #ico-cliche"
    );

    // 6. Teste de unificação: rima indeterminada/provável deve renderizar texto unificado
    let poema_indeterminado = "\
Caminho só pela estrada escura,
Buscando a paz e a ternura.";
    let svg_indet = gerar_card_svg(
        poema_indeterminado,
        "Indeterminada",
        "Poeta",
        "manuscrito",
        -1,
        true,
        true,
        true,
        true,
        true,
    );
    assert!(
        !svg_indet.contains("ProvavelRica") && !svg_indet.contains("ProvavelPobre"),
        "Card nao deve conter códigos crus do contrato"
    );
    // Grau epistêmico exibido na legenda (#54): provável/indeterminada
    // não são mais unificados sob um rótulo só.
    if svg_indet.contains("Rima Indeterminada") {
        assert!(
            svg_indet.contains("Rima Indeterminada (pelo motor automático)"),
            "Legenda de rima indeterminada deve estampar a explicacao do motor automatico"
        );
        assert!(
            svg_indet.contains("href=\"#ico-rima-indeterminada\""),
            "Badge ou legenda indeterminada deve usar o glifo #ico-rima-indeterminada"
        );
    }
    if svg_indet.contains("grau provável") {
        assert!(
            svg_indet.contains("href=\"#ico-rima-indeterminada\""),
            "Badge ou legenda provável deve usar o glifo #ico-rima-indeterminada"
        );
    }

    // 6. Anti-mutante: desativação do flag rima não deve gerar badges nem legenda rímica
    let svg_sem_rima = gerar_card_svg(
        camoes,
        "Soneto",
        "Camões",
        "manuscrito",
        -1,
        true,
        true,
        true,
        true,
        false, // rima desativada
    );
    assert!(
        !svg_sem_rima.contains("A · Pobre")
            && !svg_sem_rima.contains("B · Rica")
            && !svg_sem_rima.contains("Rima Rica")
            && !svg_sem_rima.contains("Rima Pobre")
            && !svg_sem_rima.contains("href=\"#ico-rima-")
            && !svg_sem_rima.contains("href=\"#ico-cliche\""),
        "Com rima desativada, nenhum badge ou legenda de rima deve ser emitido"
    );

    // 7. Anti-mutante: presunção de consonância (poema consoante não exibe ⚡)
    assert!(
        !svg_camoes.contains("⚡") && !svg_camoes.contains("Toante"),
        "Poema clássico com rimas consoantes perfeitas não deve exibir ícone de toante (⚡)"
    );

    // 8. Anti-mutante: garantia de ausência de qualquer laudo acústico descritivo no rodapé
    assert!(
        !svg_cliche.contains("Consoante (Perfeita)")
            && !svg_cliche.contains("Mista")
            && !svg_cliche.contains("Livre"),
        "Mesmo em poema com rimas emparelhadas, nenhum laudo acústico descritivo deve ser renderizado no rodapé"
    );

    // 9. Mutação de temas: manuscrito, noturno e minimalista
    for tema in &["manuscrito", "noturno", "minimalista"] {
        let svg_tema = gerar_card_svg(
            camoes,
            "Soneto de Amor",
            "Camões",
            tema,
            -1,
            true,
            true,
            true,
            true,
            true,
        );
        assert!(
            svg_tema.contains("id=\"ico-rima-pobre\"")
                && svg_tema.contains("href=\"#ico-rima-pobre\""),
            "Tema '{}' deve conter defs e use dos icones vetoriais",
            tema
        );
        assert!(
            !svg_tema.contains("✨")
                && !svg_tema.contains("⚡")
                && !svg_tema.contains("🔥")
                && !svg_tema.contains("💎"),
            "Tema '{}' nao deve estampar emojis de rima",
            tema
        );
    }

    // 10. Erradicação total de emojis métricos e adoção de glifos SVG (#ico-metro-...)
    assert!(
        svg_camoes.contains("href=\"#ico-metro-"),
        "Badge métrico deve conter use de glifo vetorial #ico-metro-..."
    );
    assert!(
        svg_camoes.contains("id=\"ico-metro-heroico\""),
        "SVG deve conter defs dos glifos métricos utilizados"
    );
    let emojis_metricos = [
        "⚔️", "🏛️", "🔨", "📜", "🌿", "🍃", "👑", "⚜️", "🎵", "🌊", "🕊️", "🪶",
    ];
    for emo in &emojis_metricos {
        assert!(
            !svg_camoes.contains(emo),
            "Card poético não deve conter o emoji métrico '{}'",
            emo
        );
    }

    // 11. Cobertura exaustiva do glifo por metro.codigo do contrato
    let codigos_e_glifos = [
        ("alexandrino_classico", "#ico-metro-alexandrino"),
        ("decassilabo_heroico", "#ico-metro-heroico"),
        ("decassilabo_safico", "#ico-metro-safico"),
        ("decassilabo_martelo", "#ico-metro-martelo"),
        ("decassilabo", "#ico-metro-decassilabo"),
        ("redondilha_maior", "#ico-metro-redondilha-maior"),
        ("heptassilabo", "#ico-metro-redondilha-maior"),
        ("redondilha_menor", "#ico-metro-redondilha-menor"),
        ("pentassilabo", "#ico-metro-redondilha-menor"),
        ("dodecassilabo", "#ico-metro-dodecassilabo"),
        ("octossilabo", "#ico-metro-octossilabo"),
        ("eneassilabo", "#ico-metro-eneassilabo"),
        ("hendecassilabo", "#ico-metro-hendecassilabo"),
        ("forma_livre", "#ico-metro-livre"),
        ("codigo_futuro_desconhecido", "#ico-metro-livre"),
    ];
    for (codigo, id_esperado) in &codigos_e_glifos {
        assert_eq!(
            glifo_metro(codigo),
            *id_esperado,
            "Código '{}' deve mapear para o glifo '{}'",
            codigo,
            id_esperado
        );
    }
}

#[test]
fn test_escansao_sinalefa_terciaria_com_clitico_ponte() {
    let analise = analisar_texto(
        "O horizonte da serra a alvorecer",
        false,
        false,
        false,
        false,
    );
    assert_eq!(analise.versos.len(), 1);
    let v = &analise.versos[0];
    assert_eq!(
        v.total_metricas, 10,
        "Verso 'O horizonte da serra a alvorecer' deve ter 10 sílabas, teve {}",
        v.total_metricas
    );
    assert_eq!(v.metro.as_ref().unwrap().codigo, "decassilabo_martelo");
    assert_eq!(v.tonicas, vec![3, 6, 10]);
    assert!(
        v.silabas.iter().any(|s| s.texto == "ra_a_al"),
        "Deve conter a sílaba fundida 'ra_a_al', sílabas foram: {:?}",
        v.silabas.iter().map(|s| &s.texto).collect::<Vec<_>>()
    );

    // 2. Mutação e integração: Card SVG deve estampar badge 10 e glifo #ico-metro-martelo
    let card_svg = gerar_card_svg(
        "O horizonte da serra a alvorecer",
        "Aurora",
        "Anônimo",
        "manuscrito",
        -1,
        true,
        false,
        false,
        false,
        true,
    );
    assert!(
        card_svg.contains("#ico-metro-martelo"),
        "Card SVG deve conter glifo vetorial de Decassílabo Martelo"
    );
    assert!(
        card_svg.contains(">10</text>"),
        "Card SVG deve estampar badge com 10 sílabas"
    );

    // 3. Mutação e exportação Typst
    let typst_doc = exportar_documento_typst(
        &serde_json::json!({
            "texto": "O horizonte da serra a alvorecer",
            "titulo": "Aurora",
            "autor": "Anônimo",
            "config": {
                "elidir_pontuacao": true,
                "dierese_crescente": false,
                "contagem_castilho": true,
                "analisar_rima": true,
                "metro_alvo": null
            }
        })
        .to_string(),
    );
    assert!(
        typst_doc.contains("Decassílabo"),
        "Documento Typst deve registrar classificação de Decassílabo"
    );
}

#[test]
fn test_contrato_golden_fixtures_compartilhadas() {
    // Fixtures douradas copiadas do joaju-lirica
    // (tests/fixtures/contract/): teste de contrato dos dois lados.
    // engine_version é normalizada, como lá.
    let camoes = "Amor é fogo que arde sem se ver,\n\
É ferida que dói e não se sente;\n\
É um contentamento descontente,\n\
É dor que desatina sem doer.\n\
\n\
É um não querer mais que bem querer;\n\
É um andar solitário entre a gente;\n\
É nunca contentar-se de contente;\n\
É um cuidar que ganha em se perder.\n\
\n\
É querer estar preso por vontade;\n\
É servir a quem vence, o vencedor;\n\
É ter com quem nos mata, lealdade.\n\
\n\
Mas como causar pode seu favor\n\
Nos corações humanos amizade,\n\
Se tão contrário a si é o mesmo Amor?";
    let leandro = "Na cidade de Macaé\n\
Antigamente existia\n\
Um duque velho invejoso\n\
Que nada o satisfazia\n\
Desejava possuir\n\
Todo objeto que via.";

    let casos: Vec<(&str, String)> = vec![
        (
            "camoes_amor_e_fogo",
            serde_json::json!({ "texto": camoes }).to_string(),
        ),
        (
            "leandro_cavalo_sextilha",
            serde_json::json!({ "texto": leandro }).to_string(),
        ),
        (
            "override_manual",
            serde_json::json!({
                "texto": "Amor é fogo que arde sem se ver,",
                "titulo": "Amor é fogo que arde sem se ver",
                "autor": "Luís de Camões",
                "overrides": [{ "verso": 1, "tonicas": [3, 6, 10] }]
            })
            .to_string(),
        ),
    ];

    for (nome, entrada) in casos {
        let saida = analisar_contrato(&entrada);
        let mut valor: serde_json::Value =
            serde_json::from_str(&saida).expect("resposta do contrato deve ser JSON");
        assert!(
            schema_compativel(valor["schema_version"].as_str().unwrap_or("")),
            "schema incompatível na fixture {nome}"
        );
        valor["engine_version"] = serde_json::Value::String("<engine_version>".to_string());
        let obtido = serde_json::to_string_pretty(&valor).unwrap() + "\n";
        let esperado = std::fs::read_to_string(format!("tests/fixtures/contract/{nome}.json"))
            .unwrap_or_else(|_| panic!("golden fixture {nome} ausente no lírica"));
        assert_eq!(
            obtido, esperado,
            "resposta do contrato divergiu da golden fixture compartilhada {nome}"
        );
    }
}

#[test]
fn test_contrato_avisos_erros_e_grau_epistemico() {
    // Aviso numero_ignorado chega à interface, sem descarte silencioso.
    let web = analisar_texto("Em 1500 o mar se abriu", true, false, true, true);
    assert_eq!(web.avisos.len(), 1);
    assert_eq!(web.avisos[0].codigo, "numero_ignorado");
    assert_eq!(web.avisos[0].verso, Some(1));
    assert!(!web.avisos[0].mensagem.is_empty());

    // Erros estruturados com código estável.
    let vazio: serde_json::Value = serde_json::from_str(&analisar_contrato("  \n\n")).unwrap();
    assert_eq!(vazio["erro"]["codigo"], "texto_vazio");
    let invalido: serde_json::Value = serde_json::from_str(&analisar_contrato("{oops")).unwrap();
    assert_eq!(invalido["erro"]["codigo"], "entrada_invalida");
    let fora: serde_json::Value = serde_json::from_str(&analisar_contrato(
        &serde_json::json!({
            "texto": "Amor é fogo que arde sem se ver,",
            "overrides": [{ "verso": 9, "tonicas": [6, 10] }]
        })
        .to_string(),
    ))
    .unwrap();
    assert_eq!(fora["erro"]["codigo"], "override_fora_do_intervalo");

    // Grau epistêmico acompanha cada veredito de rima.
    let web = analisar_texto(
        "Amor é fogo que arde sem se ver,\nÉ ferida que dói e não se sente;\nÉ um contentamento descontente,\nÉ dor que desatina sem doer.",
        true,
        false,
        true,
        true,
    );
    assert!(!web.rimas.pares.is_empty());
    for par in &web.rimas.pares {
        assert!(
            ["confirmada", "provavel", "indeterminada"].contains(&par.qualidade.grau.as_str()),
            "grau epistêmico inesperado: {}",
            par.qualidade.grau
        );
    }
}

#[test]
fn test_interface_sem_motor_local_spec() {
    // Ticket #54: nada de motor no lírica; UI casa por código estável.
    let lib = std::fs::read_to_string("src/lib.rs").expect("src/lib.rs deve existir");
    for proibido in [
        "morphology_resolver",
        "detectar_cesuras",
        "avaliar_forma_poetica_expandida",
        "mapear_id_glifo_metro",
        "render_visual_json",
    ] {
        assert!(
            !lib.contains(proibido),
            "src/lib.rs não deve conter {proibido} (motor mora no joaju-lirica)"
        );
    }
    assert!(
        !std::path::Path::new("src/morphology_resolver.rs").exists(),
        "src/morphology_resolver.rs deve ter sido removido"
    );
    assert!(
        lib.contains("analisar_json") && lib.contains("analisar_entrada"),
        "lib.rs deve consumir o contrato do joaju-lirica"
    );

    let js = std::fs::read_to_string("site/app.js").expect("site/app.js deve existir");
    for proibido in [
        "classificacao.includes",
        "c.includes('Heroico')",
        "c.includes('Sáfico')",
        "c.includes('Martelo')",
        "startsWith('Provavel')",
        "rimas_morfologicas",
        "forma_poetica",
    ] {
        assert!(
            !js.contains(proibido),
            "app.js não deve classificar por substring/rótulo antigo: {proibido}"
        );
    }
    for esperado in [
        "analisar_contrato(",
        "metro.codigo",
        "qualidade.codigo",
        "qualidade.grau",
        "webData.avisos",
        "DESCRICOES_METRO",
        "contagem_castilho",
        "proveniencia",
    ] {
        assert!(
            js.contains(esperado),
            "app.js deve consumir o contrato: {esperado}"
        );
    }
    // Modal de metro sem id cru de glifo como texto.
    assert!(
        !js.contains("<span class=\"meter-hero-icon\">${info.icone}</span>"),
        "modal de metro não deve imprimir o id cru do glifo"
    );

    let drafts = std::fs::read_to_string("site/drafts.js").expect("site/drafts.js deve existir");
    assert!(
        drafts.contains("proveniencia") && drafts.contains("schema_version"),
        "drafts.js deve guardar a proveniência do contrato junto do rascunho"
    );
}

#[test]
fn test_consumo_schema_1_2_esquema_alternativas_e_metro_alvo() {
    // Bump para joaju-lirica 1.0.1-dev.22 (schema 1.2; joaju #47 higiene:
    // mutações métricas do corpus agora conferem a contagem do verso
    // mutado, sem mudança de código do motor):
    // schema_compativel aceita 1.2 mantendo a compatibilidade
    // declarada (mesma maior, menor qualquer).
    assert_eq!(versao_schema(), "1.2");
    assert!(schema_compativel("1.2"));
    assert!(
        versao_motor().starts_with("1.0.1-dev.22"),
        "motor esperado dev.22, veio {}",
        versao_motor()
    );

    let quarteto = "Amor é fogo que arde sem se ver,\n\
É ferida que dói e não se sente;\n\
É um contentamento descontente,\n\
É dor que desatina sem doer.\n\
\n\
É um não querer mais que bem querer;\n\
É um andar solitário entre a gente;\n\
É nunca contentar-se de contente;\n\
É um cuidar que ganha em se perder.";
    let web = analisar_texto(quarteto, true, false, true, true);
    assert_eq!(web.schema_version, "1.2");
    assert_eq!(web.config.metro_alvo, None);

    // #29: esquema por estrofe reinicia em A; o contínuo segue existindo.
    assert_eq!(web.esquema_rima.as_deref(), Some("ABBAABBA"));
    assert_eq!(web.esquema_rima_por_estrofe, vec!["ABBA", "ABBA"]);
    assert_eq!(web.esquema_assonante_por_estrofe, vec!["ABBA", "ABBA"]);
    assert_eq!(web.estrofes[1].esquema_rima.as_deref(), Some("ABBA"));
    let rima_v5 = web.versos[4].rima.as_ref().expect("verso 5 tem rima");
    assert_eq!(rima_v5.letra_estrofe, "A");
    assert!(!rima_v5.letra_assonante.is_empty());

    // #30 sem metro_alvo: leitura escolhida é a padrão (custo 0),
    // verso ambíguo expõe alternativas com custo/operações.
    let v1 = &web.versos[0];
    assert!(v1.ambiguo, "verso 1 do Camões é ambíguo no schema 1.2");
    assert!(v1.alternativas.len() > 1);
    let escolhida = v1
        .alternativas
        .iter()
        .find(|a| a.escolhida)
        .expect("uma alternativa escolhida");
    assert_eq!(escolhida.custo, 0);
    assert_eq!(escolhida.total_metricas, v1.total_metricas);
    assert_eq!(escolhida.atinge_metro_alvo, None);
    assert_eq!(v1.selecao.motivo, "padrao");
    assert_eq!(v1.selecao.alvo_atingido, None);
    assert_eq!(v1.selecao.metro_dominante_estrofe, Some(10));
    let outra = v1
        .alternativas
        .iter()
        .find(|a| !a.escolhida)
        .expect("alternativa não escolhida");
    assert!(outra.custo >= 1 && !outra.operacoes.is_empty());
    assert!(!outra.operacoes[0].descricao.is_empty());

    // Com metro_alvo atingível, a escolhida muda para a leitura de
    // menor custo que atinge o alvo e a seleção registra isso.
    let com_alvo: AnaliseContrato = serde_json::from_str(&analisar_contrato(
        &serde_json::json!({
            "texto": "Amor é fogo que arde sem se ver,",
            "config": { "metro_alvo": "11" }
        })
        .to_string(),
    ))
    .expect("resposta com metro_alvo desserializa");
    assert_eq!(com_alvo.config.metro_alvo.as_deref(), Some("11"));
    assert_eq!(com_alvo.versos[0].total_metricas, 11);
    assert_eq!(com_alvo.versos[0].selecao.motivo, "metro_alvo");
    assert_eq!(com_alvo.versos[0].selecao.alvo_atingido, Some(true));
    assert!(com_alvo.versos[0]
        .alternativas
        .iter()
        .any(|a| a.escolhida && a.atinge_metro_alvo == Some(true)));

    // Alvo inatingível: leitura padrão mantida, sem forçar a mais
    // próxima, e alvo_atingido=false.
    let inatingivel: AnaliseContrato = serde_json::from_str(&analisar_contrato(
        &serde_json::json!({
            "texto": "Amor é fogo que arde sem se ver,",
            "config": { "metro_alvo": "5" }
        })
        .to_string(),
    ))
    .expect("resposta com alvo inatingível desserializa");
    assert_eq!(inatingivel.versos[0].total_metricas, 10);
    assert_eq!(
        inatingivel.versos[0].selecao.motivo,
        "metro_alvo_nao_atingido"
    );
    assert_eq!(inatingivel.versos[0].selecao.alvo_atingido, Some(false));

    // Alvo desconhecido: aviso estruturado e leitura padrão.
    let desconhecido: AnaliseContrato = serde_json::from_str(&analisar_contrato(
        &serde_json::json!({
            "texto": "Amor é fogo que arde sem se ver,",
            "config": { "metro_alvo": "banana" }
        })
        .to_string(),
    ))
    .expect("resposta com alvo desconhecido desserializa");
    assert_eq!(desconhecido.versos[0].total_metricas, 10);
    assert!(desconhecido
        .avisos
        .iter()
        .any(|a| a.codigo == "metro_alvo_desconhecido"));

    // Painel textual mostra esquema por estrofe e marca o ambíguo.
    let painel = renderizar_texto(quarteto, "painel", true, false, true, true);
    assert!(
        painel.contains("Esquema por estrofe: ABBA / ABBA"),
        "{painel}"
    );
    assert!(painel.contains("ambíguo"), "{painel}");

    // UI mínima e honesta: controle de metro-alvo com label, esquema
    // por estrofe/assonante, alternativas e seleção vindos do JSON.
    let html = std::fs::read_to_string("site/index.html").expect("site/index.html deve existir");
    for esperado in [
        "for=\"input-metro-alvo\"",
        "id=\"input-metro-alvo\"",
        "aria-describedby=\"metro-alvo-ajuda metro-alvo-status\"",
        "id=\"metro-alvo-status\"",
    ] {
        assert!(html.contains(esperado), "index.html sem {esperado}");
    }
    let js = std::fs::read_to_string("site/app.js").expect("site/app.js deve existir");
    for esperado in [
        "metro_alvo:",
        "obterMetroAlvo",
        "esquema_rima_por_estrofe",
        "esquema_assonante_por_estrofe",
        "letra_estrofe",
        "vData.ambiguo",
        "sugerida_por_dominante",
        "atinge_metro_alvo",
        "selecao.alvo_atingido",
        "metro_alvo_desconhecido",
        "'toante'",
        "'identica'",
        "'mesma_raiz'",
        "'sem_rima'",
    ] {
        assert!(js.contains(esperado), "app.js sem consumo de {esperado}");
    }
}
