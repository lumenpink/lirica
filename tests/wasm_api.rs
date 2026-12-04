use lirica::{
    carregar_exemplos, escandir, exportar_documento_typst, gerar_card_svg, mapear_id_glifo_metro,
    versao, AnaliseWeb, ExemploPoema,
};

#[test]
fn test_versao() {
    let v = versao();
    assert!(!v.is_empty());
    assert!(v.starts_with("1."));
}

#[test]
fn test_carregar_exemplos() {
    let json_str = carregar_exemplos();
    let exemplos: Vec<ExemploPoema> =
        serde_json::from_str(&json_str).expect("Exemplos devem ser JSON válido");
    assert_eq!(exemplos.len(), 10);
    assert_eq!(exemplos[0].id, "camoes");
    assert_eq!(exemplos[1].id, "vinicius");
    assert_eq!(exemplos[2].id, "espinela");
    assert_eq!(exemplos[3].id, "goncalves_dias");
    assert_eq!(exemplos[4].id, "cruz_e_sousa");
    assert_eq!(exemplos[5].id, "pessoa");
    assert_eq!(exemplos[6].id, "bilac");
    assert_eq!(exemplos[7].id, "pavao_misterioso");
    assert_eq!(exemplos[8].id, "pajada_gaucha");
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
    let saida = escandir(texto, "visual", false, false, true, true);
    let web: AnaliseWeb =
        serde_json::from_str(&saida).expect("Modo visual deve retornar JSON de AnaliseWeb");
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
        assert!(
            v.classificacao.contains("Decassílabo"),
            "Verso {} deve ser Decassílabo",
            i + 1
        );
        assert!(
            matches!(
                v.icone.as_str(),
                "#ico-metro-heroico" | "#ico-metro-martelo" | "#ico-metro-safico"
            ),
            "Verso {} deve usar ícone de decassílabo, obteve {}",
            i + 1,
            v.icone
        );
    }

    // Verify ABBA rhyme scheme
    assert_eq!(web.versos[0].rima.as_deref(), Some("A"));
    assert_eq!(web.versos[1].rima.as_deref(), Some("B"));
    assert_eq!(web.versos[2].rima.as_deref(), Some("B"));
    assert_eq!(web.versos[3].rima.as_deref(), Some("A"));
}

#[test]
fn test_escandir_painel() {
    let texto = "Amor é fogo que arde sem se ver,\nÉ ferida que dói e não se sente;";
    let saida = escandir(texto, "painel", false, false, true, true);
    assert!(saida.contains("10"));
    assert!(saida.contains("Decassílabo"));
}

#[test]
fn test_escandir_typst() {
    let texto = "Amor é fogo que arde sem se ver";
    let saida = escandir(texto, "typst", false, false, true, true);
    assert!(saida.contains("#grid") || saida.contains("#block"));
}

#[test]
fn test_escandir_visual() {
    let texto = "Minha terra tem palmeiras";
    let saida = escandir(texto, "visual", false, false, true, true);
    let web: AnaliseWeb =
        serde_json::from_str(&saida).expect("Modo visual deve retornar JSON de AnaliseWeb");
    assert_eq!(web.versos.len(), 1);
    assert_eq!(web.versos[0].total_metricas, 7);
    assert_eq!(web.versos[0].icone, "#ico-metro-redondilha-maior");
    assert!(
        web.versos[0].classificacao.contains("Heptassílabo")
            || web.versos[0].classificacao.contains("Redondilha")
    );
}

#[test]
fn test_forcar_hiato_na_interface() {
    // Normal: elide
    let saida1 = escandir("que arde", "visual", false, false, true, true);
    let web1: AnaliseWeb = serde_json::from_str(&saida1).unwrap();
    assert_eq!(web1.versos[0].total_metricas, 1);

    // Com barra: não elide
    let saida2 = escandir("que / arde", "visual", false, false, true, true);
    let web2: AnaliseWeb = serde_json::from_str(&saida2).unwrap();
    assert_eq!(web2.versos[0].total_metricas, 2);
}

#[test]
fn test_forma_poetica_e_estrofes_no_wasm() {
    let exemplos_json = carregar_exemplos();
    let exemplos: Vec<ExemploPoema> = serde_json::from_str(&exemplos_json).unwrap();
    let camoes = &exemplos[0];

    // Com elidir_pontuacao = true (padrão clássico contínuo)
    let saida = escandir(&camoes.texto, "visual", true, false, true, true);
    let web: AnaliseWeb = serde_json::from_str(&saida).expect("Deve desserializar AnaliseWeb");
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

    let forma = web.forma_poetica.expect("Deve detectar forma poética");
    assert_eq!(forma.nome, "Soneto Italiano (Petrarquiano)");
    assert_eq!(forma.confianca_percentual, 100);

    let rima = web.avaliacao_rima.expect("Deve avaliar rima");
    assert_eq!(rima.pureza_acustica, "Consoante (Perfeita)");
    assert_eq!(rima.percentual_rimado, 100);
}

#[test]
fn test_decima_espinela_no_wasm() {
    let exemplos_json = carregar_exemplos();
    let exemplos: Vec<ExemploPoema> = serde_json::from_str(&exemplos_json).unwrap();
    let espinela = exemplos
        .iter()
        .find(|e| e.id == "espinela")
        .expect("Deve encontrar espinela");

    let saida = escandir(&espinela.texto, "visual", false, false, true, true);
    let web: AnaliseWeb = serde_json::from_str(&saida).expect("Deve desserializar AnaliseWeb");
    assert_eq!(web.versos.len(), 10);

    let forma = web.forma_poetica.expect("Deve detectar Décima Espinela");
    assert_eq!(forma.nome, "Décima Espinela");
    assert!(forma.confianca_percentual >= 90);
}

#[test]
fn test_escandir_vazio() {
    let saida = escandir("", "painel", false, false, true, true);
    assert!(saida.is_empty());
}

#[test]
fn test_soneto_de_fidelidade_nos_exemplos() {
    let exemplos_json = carregar_exemplos();
    let exemplos: Vec<ExemploPoema> = serde_json::from_str(&exemplos_json).unwrap();
    let vinicius = exemplos
        .iter()
        .find(|e| e.id == "vinicius" || e.titulo.contains("Fidelidade"))
        .expect("Deve conter o Soneto de Fidelidade nos exemplos");

    assert_eq!(vinicius.autor, "Vinícius de Moraes");
    let saida = escandir(&vinicius.texto, "visual", true, false, true, true);
    let web: AnaliseWeb = serde_json::from_str(&saida).expect("Deve desserializar AnaliseWeb");
    assert_eq!(web.versos.len(), 14);
    assert_eq!(web.estrofes.len(), 4);

    for (i, v) in web.versos.iter().enumerate() {
        assert_eq!(
            v.total_metricas,
            10,
            "Verso {} de Vinícius ('{}') deve ter 10 sílabas, teve {}",
            i + 1,
            v.original,
            v.total_metricas
        );
        assert!(
            v.classificacao.contains("Decassílabo"),
            "Verso {} de Vinícius deve ser Decassílabo",
            i + 1
        );
    }

    let forma = web.forma_poetica.expect("Deve detectar Soneto");
    assert!(forma.nome.contains("Soneto"));
    assert!(forma.confianca_percentual >= 80);

    let rima = web
        .avaliacao_rima
        .expect("Deve avaliar rima do Soneto de Fidelidade");
    assert!(rima.percentual_rimado >= 85);
}

#[test]
fn test_escansao_sem_diretivas_respeita_flag_rima() {
    let texto = "Minha terra tem palmeiras,\nOnde canta o Sabiá;\nAs aves que aqui gorjeiam,\nNão gorjeiam como lá.";
    // Flag de rima = true
    let saida_com_rima = escandir(texto, "visual", false, false, true, true);
    let web_com: AnaliseWeb = serde_json::from_str(&saida_com_rima).unwrap();
    assert!(
        web_com.esquema_rima.is_some(),
        "Deve gerar esquema de rimas quando flag é true"
    );

    // Flag de rima = false
    let saida_sem_rima = escandir(texto, "visual", false, false, true, false);
    let web_sem: AnaliseWeb = serde_json::from_str(&saida_sem_rima).unwrap();
    assert!(
        web_sem.esquema_rima.is_none(),
        "Não deve gerar esquema de rimas quando flag é false"
    );
}

#[test]
fn test_soneto_shakespeariano_profana_100_por_cento_wasm() {
    let texto = "\
Cobiça a carne, que depois recusa,\n\
Exige o molde, pronta a condenar;\n\
Disfarça a culpa no pudor da musa\n\
Enquanto o vício prende o seu olhar.\n\
\n\
Despreza a mão que levantou seu muro,\n\
No lindo linho limpa o nojo e ri;\n\
Consome o braço no trabalho duro,\n\
Negando a quem mantém seu trono ali.\n\
\n\
Condena o gozo na oração que tece,\n\
Reduz a vida a tráfico venal;\n\
Compra o silêncio na vendida prece,\n\
E julga o mundo em cego tribunal.\n\
\n\
Se o teu altar é palco de pecado,\n\
Sangue, suor ou sêmen é sagrado?";

    let saida = escandir(texto, "visual", false, false, true, true);
    let web: AnaliseWeb = serde_json::from_str(&saida).expect("JSON visual");
    let forma = web.forma_poetica.expect("Deve detectar forma");

    assert_eq!(forma.nome, "Soneto Inglês (Shakespeariano)");
    assert_eq!(
        forma.confianca_percentual, 100,
        "Profana deve atingir 100% no WASM"
    );
    assert!(
        forma.observacoes.is_empty(),
        "Nenhum alerta deve ser gerado para Profana"
    );
}

#[test]
fn test_soneto_shakespeariano_contraprova_diagnostico_wasm() {
    let texto = "\
Cobiça a carne, que depois recusa,\n\
Exige o molde, pronta a condenar;\n\
Disfarça a culpa no pudor da musa\n\
Enquanto o vício prende o seu olhar.\n\
\n\
Despreza a mão que levantou seu muro,\n\
No lindo linho limpa o nojo e ri;\n\
Consome o braço no trabalho duro,\n\
Negando a quem mantém seu trono ali.\n\
\n\
Condena o gozo na oração que tece,\n\
Reduz a vida a tráfico venal;\n\
Compra o silêncio na vendida prece,\n\
E julga o mundo em cego tribunal.\n\
\n\
Se o teu altar é palco de pecado,\n\
Todo este pranto agora é vão lamento.";

    let saida = escandir(texto, "visual", false, false, true, true);
    let web: AnaliseWeb = serde_json::from_str(&saida).expect("JSON visual");
    let forma = web.forma_poetica.expect("Deve detectar forma");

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

    let saida = escandir(texto, "visual", false, false, true, true);
    let web: AnaliseWeb = serde_json::from_str(&saida).expect("JSON visual");
    let forma = web.forma_poetica.expect("Deve detectar Sonetilha");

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

    let saida = escandir(texto, "visual", false, false, true, true);
    let web: AnaliseWeb = serde_json::from_str(&saida).expect("JSON visual");
    let forma = web.forma_poetica.expect("Deve detectar Septilha");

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
        61,
        "Gabarito canônico deve ter exatamente 61 poemas puros"
    );

    let total_mutacoes: usize = poemas.iter().map(|p| p.mutacoes.len()).sum();
    assert_eq!(
        total_mutacoes, 106,
        "Total de mutações declaradas deve ser 106"
    );

    for poema in &poemas {
        for mutacao in &poema.mutacoes {
            let texto = aplicar_mutacoes_texto(&poema.texto, &mutacao.operacoes);
            let castilho = mutacao.flags.contagem_castilho.unwrap_or(true);
            let elidir_pont = mutacao.flags.elidir_pontuacao.unwrap_or(false);

            let saida = escandir(&texto, "visual", false, elidir_pont, castilho, true);
            let web: AnaliseWeb = serde_json::from_str(&saida).expect("JSON visual");

            let res = &mutacao.expectativa;
            if res.nota_max == Some(0) {
                if let Some(ref f) = web.forma_poetica {
                    assert_eq!(
                        f.confianca_percentual, 0,
                        "Mutação {} em {}: nota esperada 0%, obteve {}% para '{}'",
                        mutacao.id, poema.id, f.confianca_percentual, f.nome
                    );
                }
            } else {
                let diag = web.forma_poetica.as_ref().unwrap_or_else(|| {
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
fn test_analise_web_rimas_morfologicas_e_cliches() {
    let texto = "O meu primeiro e desolado amor,\nNa solidão profunda desta dor,\nLateja aflito o pobre coração,\nAlimentando a doce ilusão.";
    let saida = escandir(texto, "visual", false, false, true, true);
    let web: AnaliseWeb =
        serde_json::from_str(&saida).expect("Modo visual deve retornar JSON de AnaliseWeb");

    let rimas_morf = web
        .rimas_morfologicas
        .expect("AnaliseWeb deve conter rimas_morfologicas");
    assert!(!rimas_morf.is_empty(), "Deve conter ao menos uma estrofe");

    let pares = &rimas_morf[0].pares;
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
    let js = std::fs::read_to_string("site/app.js").expect("site/app.js deve existir");

    // 1. Chave canônica de persistência do rascunho
    assert!(
        js.contains("lirica_draft_poem"),
        "app.js deve declarar e utilizar a chave canônica 'lirica_draft_poem'"
    );

    // 2. Debounce para salvamento contínuo durante a digitação
    assert!(
        js.contains("agendarSalvamentoRascunho") || (js.contains("debounce") && js.contains("400")),
        "app.js deve implementar rotina de debounce (400ms) para salvamento do rascunho"
    );

    // 3. Tratamento defensivo try/catch para navegação anônima e quota
    assert!(
        js.contains("localStorage.setItem") && js.contains("catch"),
        "Chamadas a localStorage devem conter tratamento defensivo try/catch"
    );

    // 4. Restauração do rascunho salvo na inicialização
    assert!(
        js.contains("localStorage.getItem")
            && (js.contains("recuperarRascunho") || js.contains("lirica_draft_poem")),
        "app.js deve recuperar o rascunho salvo do localStorage na inicialização"
    );

    // 5. Limpeza do rascunho ao resetar laboratório
    assert!(
        js.contains("localStorage.removeItem") || js.contains("limparRascunho"),
        "app.js deve remover o rascunho persistido ao acionar limparLaboratorio"
    );

    // 6. Prevenção de perda de dados nos eventos de saída/troca de aba
    assert!(
        js.contains("beforeunload") && js.contains("visibilitychange"),
        "app.js deve monitorar beforeunload e visibilitychange para flush imediato do rascunho pendente"
    );

    // 7. Fortificação anti-mutante: debounce com cancelamento e constante de 400ms
    assert!(
        js.contains("STORAGE_DEBOUNCE_MS = 400") || js.contains("400"),
        "Constante de debounce deve ser configurada para 400ms"
    );
    assert!(
        js.contains("clearTimeout"),
        "Rotina de debounce e limpeza deve invocar clearTimeout para anular timers órfãos"
    );

    // 8. Fortificação anti-mutante: proteção contra rascunho em background no mobile
    assert!(
        js.contains("visibilityState === 'hidden'") || js.contains("hidden"),
        "Listener de visibilitychange deve detectar estado hidden para salvar dados no mobile"
    );

    // 9. Precedência estrita: exemplos não devem sobrescrever rascunho recuperado
    assert!(
        js.contains("rascunhoSalvo === null"),
        "Carga de exemplos no bootstrap deve ser condicionada a rascunhoSalvo === null"
    );

    // 10. Sorteio aleatório de exemplos no bootstrap sem rascunho
    assert!(
        js.contains("Math.random()") && js.contains("exemplos.length"),
        "Bootstrap sem rascunho salvo deve sortear aleatoriamente um poema da biblioteca de exemplos"
    );

    // 11. Fortificação anti-mutante: função desacoplada de sorteio com guarda de array
    assert!(
        js.contains("function sortearExemploAleatorio"),
        "app.js deve declarar a função canônica sortearExemploAleatorio"
    );
    assert!(
        !js.contains("verses = defaultEx.texto.split"),
        "Sobrescrita incondicional de Camões deve ser eliminada de app.js"
    );

    // 12. Dirty state: carregarPoema não deve salvar rascunho de forma passiva
    let fn_carregar_poema = js
        .split("function carregarPoema")
        .nth(1)
        .and_then(|s| s.split('}').next())
        .unwrap_or("");
    assert!(
        !fn_carregar_poema.contains("salvarRascunho"),
        "carregarPoema não deve salvar no localStorage para não poluir o rascunho passivamente"
    );

    // 13. Fortificação anti-mutante: controle explícito por flag isDirty
    assert!(
        js.contains("let isDirty = false") || js.contains("isDirty = true"),
        "app.js deve gerenciar a flag de estado dirty (isDirty) para persistência seletiva"
    );
    assert!(
        js.contains("isDirty = false") && fn_carregar_poema.contains("isDirty = false"),
        "carregarPoema deve marcar isDirty = false ao visualizar exemplos em memória"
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
    let json_str = escandir(poema_com_metadados, "visual", true, false, true, true);
    let web: AnaliseWeb = serde_json::from_str(&json_str)
        .expect("Escansão de poema com título e autor Markdown deve gerar JSON válido");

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

    // Texto com apenas títulos não deve criar versos artificiais nem entrar em pânico
    let apenas_titulos = escandir(
        "# Apenas Titulo\n## Apenas Autor\n\n",
        "visual",
        true,
        false,
        true,
        true,
    );
    assert!(
        apenas_titulos.is_empty(),
        "Texto composto somente de metadados Markdown deve resultar em retorno vazio"
    );

    // Validação de correspondência exata para estrofe única de Ninguém viva descurado
    let espinela_com_header = "# Ninguém viva descurado\n## Gregório de Matos\n\nNinguém viva descurado,\nDo que lhe pode acontecer,\nQue o que hoje vemos viver,\nDepois de morto é pesado:\nDe um dia para outro o fado\nMudou tanto de feição,\nQue a flor de maior botão\nEm terra se viu murchada,\nPor mais que estivesse guardada\nNo centro do coração.";
    let json_esp = escandir(espinela_com_header, "visual", false, false, true, true);
    let web_esp: AnaliseWeb =
        serde_json::from_str(&json_esp).expect("Deve desserializar espinela com headers Markdown");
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
    let morf = web_esp
        .rimas_morfologicas
        .expect("Deve conter rimas morfológicas");
    assert_eq!(morf.len(), 1);
    assert_eq!(
        morf[0].estrofe_indice, 0,
        "A estrofe lírica deve estar no índice 0 para bater com o topo da estrofe visual"
    );
    assert!(
        !morf[0].pares.is_empty(),
        "Estrofe 0 deve conter pares de rima avaliados"
    );

    // Validação de contrato no frontend: app.js não deve alimentar escansão com getFullText()
    let js = std::fs::read_to_string("site/app.js").expect("site/app.js deve existir");
    assert!(
        !js.contains("escandir(fullText"),
        "app.js jamais deve passar fullText (com headers Markdown) para a escansao do motor"
    );
    assert!(
        js.contains("poemText = verses.join('\\n')") && js.contains("escandir(poemText,"),
        "app.js deve passar poemText (derivado de verses.join('\\n')) para escandir"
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

    // 2. O backend WASM deve enriquecer ParRimaWeb com classes_morfologicas e explicacao_prosa
    let poema = "Amor é um fogo que arde sem se ver,\nÉ ferida que dói, e não se sente;\nÉ um contentamento descontente,\nÉ dor que desatina sem doer.";
    let json_str = escandir(poema, "visual", true, false, true, true);
    let web: AnaliseWeb = serde_json::from_str(&json_str).expect("JSON visual deve ser válido");
    let rimas = web
        .rimas_morfologicas
        .expect("Poema rimado deve conter rimas_morfologicas");
    assert!(!rimas.is_empty(), "Deve conter ao menos 1 estrofe de rimas");
    let par = &rimas[0].pares[0];

    assert!(
        !par.explicacao_prosa.is_empty(),
        "ParRimaWeb deve conter 'explicacao_prosa' preenchida com explicação pedagógica"
    );
    assert!(
        !par.classes_morfologicas.0.is_empty() && !par.classes_morfologicas.1.is_empty(),
        "ParRimaWeb deve conter 'classes_morfologicas' para ambos os termos"
    );

    // 3. Fortificação anti-mutante: função modular e estilos dedicados
    assert!(
        js.contains("function gerarConteudoAuditoriaRima"),
        "app.js deve modularizar o template na função gerarConteudoAuditoriaRima"
    );
    let css = std::fs::read_to_string("site/style.css").expect("site/style.css deve existir");
    assert!(
        css.contains(".confrontation-row") && css.contains(".audit-prose-text"),
        "style.css deve definir regras para o confronto de classes e prosa explicativa"
    );

    // 4. Verificação de conteúdo em prosa gerado pelo motor
    assert!(
        rimas[0].pares.iter().any(|p| p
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
    let json_canto = escandir(poema_determinado, "visual", true, false, true, true);
    let web_canto: AnaliseWeb =
        serde_json::from_str(&json_canto).expect("JSON visual deve ser válido");
    let rimas_canto = web_canto.rimas_morfologicas.expect("Deve haver rimas");
    let par_canto = &rimas_canto[0].pares[0];
    assert!(
        par_canto.qualidade == "Pobre" || par_canto.qualidade == "ProvavelPobre",
        "Pares com determinantes mediatos (canto x pranto) devem resolver para Pobre/ProvavelPobre, obtido: {}",
        par_canto.qualidade
    );
    assert_ne!(par_canto.qualidade, "Indeterminada");

    // 2. Lookback de preposição com clítico intercalado ("sem se ver" x "sem doer")
    let poema_camones = "Amor é fogo que arde sem se ver,\nÉ ferida que dói e não se sente;\nÉ um contentamento descontente,\nÉ dor que desatina sem doer.";
    let json_camones = escandir(poema_camones, "visual", true, false, true, true);
    let web_camones: AnaliseWeb =
        serde_json::from_str(&json_camones).expect("JSON visual deve ser válido");
    let rimas_camones = web_camones.rimas_morfologicas.expect("Deve haver rimas");
    let par_ver = rimas_camones[0]
        .pares
        .iter()
        .find(|p| p.versos == (1, 4))
        .expect("Deve achar par ver x doer");
    assert!(
        par_ver.qualidade == "Pobre" || par_ver.qualidade == "ProvavelPobre",
        "'sem se ver' x 'sem doer' deve resolver verbos em Pobre/ProvavelPobre, obtido: {}",
        par_ver.qualidade
    );
    assert_ne!(par_ver.qualidade, "Indeterminada");

    // 3. Convergência nominal para pares na zona cinzenta substantivo/adjetivo
    let poema_nominal = "O homem jazia morto\nPor um atalho torto";
    let json_nom = escandir(poema_nominal, "visual", true, false, true, true);
    let web_nom: AnaliseWeb = serde_json::from_str(&json_nom).expect("JSON visual deve ser válido");
    let rimas_nom = web_nom.rimas_morfologicas.expect("Deve haver rimas");
    let par_nom = &rimas_nom[0].pares[0];
    assert!(
        par_nom.qualidade == "ProvavelPobre" || par_nom.qualidade == "Pobre",
        "Zona cinzenta substantivo/adjetivo (morto x torto) deve convergir para ProvavelPobre/Pobre, obtido: {}",
        par_nom.qualidade
    );
    assert_ne!(par_nom.qualidade, "Indeterminada");
    assert!(
        par_nom.explicacao_prosa.contains("convergência")
            || par_nom.explicacao_prosa.contains("esfera")
            || par_nom.explicacao_prosa.contains("substantiv"),
        "Prosa explicativa deve justificar convergência nominal"
    );

    // 4. Modificação adjetival por intensificador (R-ADV-MOD)
    let poema_adv = "Sentia o peito tão frio\nOlhava o vaso tão vazio";
    let json_adv = escandir(poema_adv, "visual", true, false, true, true);
    let web_adv: AnaliseWeb = serde_json::from_str(&json_adv).expect("JSON visual deve ser válido");
    let rimas_adv = web_adv.rimas_morfologicas.expect("Deve haver rimas");
    let par_adv = &rimas_adv[0].pares[0];
    assert!(
        par_adv.qualidade == "Pobre" || par_adv.qualidade == "ProvavelPobre",
        "Pares modificados por tão (frio x vazio) devem resolver para adjetivos (Pobre/ProvavelPobre), obtido: {}",
        par_adv.qualidade
    );

    // 5. Salvaguarda Epistêmica: Vocábulo não catalogado ou sem âncora sintática permanece Indeterminada
    let poema_desconhecido = "Ele viu um xiloforbo\nCom olhar de zilorbo";
    let json_desc = escandir(poema_desconhecido, "visual", true, false, true, true);
    let web_desc: AnaliseWeb =
        serde_json::from_str(&json_desc).expect("JSON visual deve ser válido");
    let rimas_desc = web_desc.rimas_morfologicas.expect("Deve haver rimas");
    let par_desc = &rimas_desc[0].pares[0];
    assert_eq!(
        par_desc.qualidade, "Indeterminada",
        "Vocábulo desconhecido sem derivação deve reter Indeterminada por postura conservadora"
    );
}

#[test]
fn test_deteccao_cesuras_decassilabos_e_alexandrinos_spec() {
    // 1. Verso de Camões: decassílabo com cesura lírica em 'fogo' (índice 5), sem cortar 'arde'
    let poema = "Amor é fogo que arde sem se ver";
    let json = escandir(poema, "visual", true, false, true, true);
    let web: AnaliseWeb = serde_json::from_str(&json).expect("JSON visual deve ser válido");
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
    let json_h = escandir(poema_heroico, "visual", true, false, true, true);
    let web_h: AnaliseWeb = serde_json::from_str(&json_h).expect("JSON visual deve ser válido");
    let verso_h = &web_h.versos[0];
    assert!(
        verso_h.cesuras.contains(&6),
        "Decassílabo heroico com fim de palavra na 6ª deve conter cesura no índice 6, obtido: {:?}",
        verso_h.cesuras
    );

    // 3. Versos curtos (redondilhas) não possuem cesura
    let poema_redondilha = "Minha terra tem palmeiras";
    let json_r = escandir(poema_redondilha, "visual", true, false, true, true);
    let web_r: AnaliseWeb = serde_json::from_str(&json_r).expect("JSON visual deve ser válido");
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
fn test_formas_populares_brasileiras_e_catalogo_spec() {
    // 1. Catálogo deve conter as novas formas populares (Pavão Misterioso, Pajada Gaúcha e Galope à Beira-Mar)
    let json_str = carregar_exemplos();
    let exemplos: Vec<ExemploPoema> =
        serde_json::from_str(&json_str).expect("Exemplos devem ser JSON válido");

    let pavao = exemplos
        .iter()
        .find(|e| e.id == "pavao_misterioso")
        .expect("Catálogo deve conter 'pavao_misterioso'");
    assert!(
        pavao.texto.contains("pavão misterioso") || pavao.texto.contains("Pavão Misterioso"),
        "O Romance do Pavão Misterioso deve conter a abertura tradicional"
    );

    let pajada = exemplos
        .iter()
        .find(|e| e.id == "pajada_gaucha")
        .expect("Catálogo deve conter 'pajada_gaucha'");
    assert!(
        pajada.descricao.contains("Pajada") || pajada.descricao.contains("Gaúcha"),
        "Pajada Gaúcha deve conter descrição alusiva à tradição do Sul"
    );

    let galope = exemplos
        .iter()
        .find(|e| e.id == "galope_beira_mar")
        .expect("Catálogo deve conter 'galope_beira_mar'");
    assert!(
        galope.texto.to_lowercase().contains("beira do mar")
            || galope.texto.to_lowercase().contains("beira-mar"),
        "Galope à Beira-Mar deve conter o refrão/deixa clássico"
    );

    // 2. Reconhecimento formal de Galope à Beira-Mar
    let json_galope = escandir(&galope.texto, "visual", true, false, true, true);
    let web_galope: AnaliseWeb =
        serde_json::from_str(&json_galope).expect("JSON visual deve ser válido");
    let forma_galope = web_galope
        .forma_poetica
        .expect("Galope à Beira-Mar deve ser reconhecido");
    assert!(
        forma_galope.nome.contains("Galope"),
        "Diagnóstico de forma deve identificar 'Galope à Beira-Mar', obtido: {}",
        forma_galope.nome
    );

    // 3. Reconhecimento formal da Pajada Gaúcha
    let json_pajada = escandir(&pajada.texto, "visual", true, false, true, true);
    let web_pajada: AnaliseWeb =
        serde_json::from_str(&json_pajada).expect("JSON visual deve ser válido");
    let forma_pajada = web_pajada
        .forma_poetica
        .expect("Pajada Gaúcha deve ser reconhecida");
    assert!(
        forma_pajada.nome.contains("Pajada") || forma_pajada.nome.contains("Décima"),
        "Diagnóstico deve identificar Pajada Gaúcha ou Décima, obtido: {}",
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
    let json_2 = escandir(&texto_2_estrofes, "visual", true, false, true, true);
    let web_2: AnaliseWeb = serde_json::from_str(&json_2).expect("JSON visual deve ser válido");
    let forma_2 = web_2
        .forma_poetica
        .expect("Cordel encadeado deve ser detectado");
    assert_eq!(forma_2.nome, "Folheto de Cordel (Sextilhas Encadeadas)");

    // 32 estrofes -> Folheto canônico in-octavo
    let estrofes_32: Vec<String> = (0..32).map(|_| sextilha_padrao.to_string()).collect();
    let texto_32 = estrofes_32.join("\n");
    let json_32 = escandir(&texto_32, "visual", true, false, true, true);
    let web_32: AnaliseWeb = serde_json::from_str(&json_32).expect("JSON visual deve ser válido");
    let forma_32 = web_32
        .forma_poetica
        .expect("Folheto canônico de 32 estrofes deve ser detectado");
    assert_eq!(forma_32.nome, "Folheto de Cordel (32 Estrofes Canônicas)");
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

    // 4. Exportação de documento Typst
    let typst_doc = exportar_documento_typst(poema, "Soneto de Amor", "Luís de Camões");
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

    let typst_anonimo = exportar_documento_typst(poema, "", "");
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
    let css = std::fs::read_to_string("site/style.css").expect("site/style.css deve existir");

    // 1. Elementos essenciais de UI no index.html
    assert!(
        html.contains("id=\"btn-abrir-rascunhos\""),
        "index.html deve conter botão #btn-abrir-rascunhos no cabeçalho"
    );
    assert!(
        html.contains("id=\"drafts-count-badge\""),
        "index.html deve conter badge #drafts-count-badge com contador de rascunhos"
    );
    assert!(
        html.contains("id=\"modal-rascunhos\"") && html.contains("role=\"dialog\""),
        "index.html deve declarar o modal #modal-rascunhos com acessibilidade semântica"
    );
    assert!(
        html.contains("id=\"btn-novo-rascunho\"")
            && html.contains("id=\"btn-exportar-rascunhos-json\"")
            && html.contains("id=\"btn-importar-rascunhos-json\"")
            && html.contains("id=\"lista-rascunhos\""),
        "Modal de rascunhos deve prover controles para novo rascunho, exportar/importar JSON e container de lista"
    );

    // 2. Chaves canônicas e lógica de migração no app.js
    assert!(
        js.contains("lirica_drafts_v1") && js.contains("lirica_active_draft_id"),
        "app.js deve gerenciar a coleção 'lirica_drafts_v1' e ponteiro de rascunho ativo 'lirica_active_draft_id'"
    );
    assert!(
        js.contains("lirica_draft_poem"),
        "app.js deve preservar suporte e migração transparente a partir de lirica_draft_poem"
    );

    // 3. Operações CRUD de rascunhos no app.js
    assert!(
        js.contains("criarNovoRascunho")
            && js.contains("carregarRascunhoPorId")
            && js.contains("duplicarRascunho")
            && js.contains("excluirRascunho"),
        "app.js deve implementar operações de criar, carregar, duplicar e excluir rascunhos"
    );

    // 4. Importação e Exportação JSON com validação de schema
    assert!(
        js.contains("lirica-drafts-v1")
            && js.contains("exportarRascunhosJSON")
            && js.contains("importarRascunhosJSON"),
        "app.js deve validar e suportar o schema 'lirica-drafts-v1' em exportarRascunhosJSON e importarRascunhosJSON"
    );

    // 5. Estilização no CSS
    assert!(
        css.contains(".modal-drafts-container")
            && css.contains(".draft-item")
            && css.contains(".drafts-badge")
            && css.contains(".btn-draft-action"),
        "style.css deve prover estilização para o modal, itens de rascunho, badge e botões de ação"
    );

    // 6. Anti-mutante: auto-cura de exclusão total (cria novo rascunho ao esvaziar)
    assert!(
        js.contains("drafts.length === 0") && js.contains("titulo: 'Novo Poema'"),
        "excluirRascunho deve inicializar automaticamente um novo rascunho ao excluir o último"
    );

    // 7. Anti-mutante: mitigação de colisão de ID na importação
    assert!(
        js.contains("colidiu") && js.contains("draft_imp_"),
        "importarRascunhosJSON deve detectar colisões de ID e gerar novos identificadores únicos"
    );

    // 8. Anti-mutante: fechamento semântico no Escape
    assert!(
        js.contains("modalRascunhos && !modalRascunhos.hidden")
            && js.contains("fecharModalRascunhos()"),
        "Listener global de Escape deve fechar o modal de rascunhos quando ativo"
    );

    // 9. Anti-mutante: sincronização do badge numérico no bootstrap
    assert!(
        js.contains("atualizarBadgeContadorRascunhos()"),
        "app.js deve atualizar o badge contador de rascunhos no bootstrap e nas mutações"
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
        !svg_indet.contains("Rima Provável")
            && !svg_indet.contains("ProvavelRica")
            && !svg_indet.contains("ProvavelPobre"),
        "Card nao deve conter o rotulo antigo Rima Provavel"
    );
    if svg_indet.contains("Indeterminada") {
        assert!(
            svg_indet.contains("Rima Indeterminada (pelo motor automático)"),
            "Legenda de rima indeterminada deve estampar a explicacao do motor automatico"
        );
        assert!(
            svg_indet.contains("href=\"#ico-rima-indeterminada\""),
            "Badge ou legenda indeterminada deve usar o glifo #ico-rima-indeterminada"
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

    // 11. Cobertura exaustiva do mapeador de glifos métricos
    let classes_e_glifos = [
        ("Alexandrino Clássico", "#ico-metro-alexandrino"),
        ("Decassílabo Heroico", "#ico-metro-heroico"),
        ("Decassílabo Sáfico", "#ico-metro-safico"),
        ("Decassílabo Martelo", "#ico-metro-martelo"),
        ("Decassílabo Geral", "#ico-metro-decassilabo"),
        ("Redondilha Maior", "#ico-metro-redondilha-maior"),
        ("Redondilha Menor", "#ico-metro-redondilha-menor"),
        ("Dodecassílabo", "#ico-metro-dodecassilabo"),
        ("Octossílabo", "#ico-metro-octossilabo"),
        ("Eneassílabo", "#ico-metro-eneassilabo"),
        ("Hendecassílabo", "#ico-metro-hendecassilabo"),
        ("Forma Livre", "#ico-metro-livre"),
    ];
    for (class_nome, id_esperado) in &classes_e_glifos {
        assert_eq!(
            mapear_id_glifo_metro(class_nome),
            *id_esperado,
            "Classificação '{}' deve mapear para o glifo '{}'",
            class_nome,
            id_esperado
        );
    }
}

#[test]
fn test_escansao_sinalefa_terciaria_com_clitico_ponte() {
    let json_str = lirica::escandir(
        "O horizonte da serra a alvorecer",
        "visual",
        false,
        false,
        false,
        false,
    );
    let analise: AnaliseWeb = serde_json::from_str(&json_str).expect("JSON deve ser válido");
    assert_eq!(analise.versos.len(), 1);
    let v = &analise.versos[0];
    assert_eq!(
        v.total_metricas, 10,
        "Verso 'O horizonte da serra a alvorecer' deve ter 10 sílabas, teve {}",
        v.total_metricas
    );
    assert_eq!(v.classificacao, "Decassílabo Martelo");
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
    let typst_doc =
        exportar_documento_typst("O horizonte da serra a alvorecer", "Aurora", "Anônimo");
    assert!(
        typst_doc.contains("Decassílabo"),
        "Documento Typst deve registrar classificação de Decassílabo"
    );
}
