# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed
- `schema_compativel` no caminho real (closes #65): a função existia correta e testada no Rust, mas não era exportada ao WASM nem chamada pelo JS — um motor empacotado com schema de versão maior incompatível seria renderizado sem aviso. Agora ela é exportada e TODA resposta do contrato passa pelo portão antes de renderizar (análise visual, contagem de estrofes do modal de exportação e modos textuais): major incompatível ou `schema_version` ausente/malformado vira o diagnóstico visível do canal de erro do #55 (`schema_incompativel`/`schema_ausente`) e bloqueia exportações, sem resultado fingido; erro do próprio contrato segue o canal dele. Decisão pura em `site/contrato.js`, regressão em `tests/schema_contrato.test.mjs` (rodando no CI) e `tests/wasm_api.rs`.
- Exportações fiéis à tela, proveniência real e erros visíveis (closes #55): o card SVG/PNG passa a ser gerado pela mesma entrada do contrato da tela (`gerar_card_svg_contrato`), com toggles e metro-alvo — antes não recebia o alvo e o rodapé lia um `metro_alvo` sempre vazio; o documento Typst do modal recebe a mesma entrada completa em `exportar_documento_typst` — antes analisava com `AnaliseConfig::default()` do motor e carimbava a proveniência dessa config padrão (com a tela em contagem integral, exportava os totais da regra de Castilho). A proveniência de card e Typst carimba motor, schema, config efetiva e a versão da interface (o arquivo `VERSION`, fonte de `versao()` e agora também da proveniência, estava defasado em dev.16 contra dev.21 do `Cargo.toml`). Typst da interface escapa título, autor e versos com `escapar_typst` do motor (joaju#31), como o motor já fazia. Erro do contrato vira diagnóstico visível na tela (banner `role="alert"` e cartão de forma em estado de erro, nunca "Forma Livre 100%") e bloqueia todas as exportações com o motivo visível; `exportar_documento_typst` devolve o JSON de erro do contrato em vez de documento vazio silencioso. Regressão em `tests/exportacoes55.rs`.
- XSS em `innerHTML` no laboratório (closes #63): probe com o motor real confirmou que um token terminal com marcação no meio da palavra (`a<svg/onload=alert(1)>b` no fecho de dois versos) atravessava o contrato intacto e era interpolado cru nos painéis de auditoria de rima, materializando elemento executável no navegador. Correção: helper único `escapeHTML` em `site/escape.js`; auditoria de rimas movida para o módulo puro `site/rima-audit.js` com escape de tokens, prosa, detalhe, classes e motivo de clichê; selo do par, títulos dos modais, selos de rima/metro, observações da forma e filtro de exemplos migrados para `textContent`/nós de texto; `site/docs/gabarito.html` com o mesmo escape e sem `onclick` inline com id interpolado. Regressão em `tests/xss_escape.test.mjs`, agora também rodando no CI.

### Added
- Consumo do schema 1.2 do joaju-lirica 1.0.1-dev.17 (registro local da Gambi): esquema de rimas por estrofe e assonante quando difere, códigos `identica`/`mesma_raiz`/`toante`/`sem_rima`, marcador expansível de verso ambíguo com alternativas, custos e operações, e campo de metro-alvo que passa `config.metro_alvo` e mostra alvo atingido e avisos — tudo vindo do JSON do contrato, sem domínio recalculado na interface. Fixtures douradas re-sincronizadas (schema 1.2); gabarito conferido idêntico ao corpus da main do joaju (67 poemas, 681 versos, 125 mutações, corpus inalterado no #29/#30).

### Changed
- Bump de conferência de versão pelo ciclo do cccp (closes #70): `VERSION` estava em dev.16 e o `Cargo.toml` em dev.21, defasados entre si e ambos fora da contagem derivada de commits desde a última tag (`v1.0.0`). Carimbo regenerado só pelo cccp (`gen-version -w` sincroniza `VERSION`, `Cargo.toml` e, via cargo, o `Cargo.lock`), sem edição manual de versão: os três arquivos passam a carimbar o mesmo número, igual à contagem real de commits desde a tag no HEAD de origem do carimbo.
- Lírica vira só interface: removido o motor local (`morphology_resolver`, detecção de cesuras e formas populares com confiança fixa) e a análise passa a consumir o contrato JSON versionado do joaju-lirica 1.0.1-dev.15 (schema 1.0), casando classificações por códigos estáveis (`metro.codigo`, `forma.codigo`, `qualidade.codigo`/`grau`), exibindo avisos e grau epistêmico das rimas e guardando a proveniência (schema/engine/config) em rascunhos e exportações (closes #54).
- Motor joaju-lirica atualizado para 1.0.1-dev.13 (tônica em clíticos e classificador de metro por padrão) e gabarito re-sincronizado com o corpus saneado: 62 poemas, 628 versos e 125 mutações, só domínio público. Exemplos do catálogo sem Vinicius, Pavão Misterioso e Jayme Caetano Braun, substituídos por Florbela Espanca e Leandro Gomes de Barros.

## [1.0.0] - 2026-11-16

### Changed
- Substituição de campos técnicos e jargões no box de rimas das estrofes por confronto morfológico em português e explicação didática em prosa acessível (closes #30).

### Fixed
- Correção de ancoragem de rolagem (.export-preview-wrapper com align-items: flex-start), viabilizando navegação vertical completa no preview do modal de exportação (closes #39).
- Correção de callback do modal de legenda em site/app.js e modularização dos ouvintes de eventos, eliminando ReferenceError e restaurando o modo texto livre e o workspace alinhado (closes #29).
- Estabilização da esteira de CI no Forgejo (.forgejo/workflows/ci.yaml), desativando actions/cache inexistente e desabilitando RUSTC_WRAPPER para compilar diretamente sem falhas de sccache em container efêmero (closes #28).
- Isolamento dos versos poéticos na escansão para descartar cabeçalhos Markdown (# Título e ## Autor), eliminando estrofe espúria e restaurando a avaliação de rimas no topo das estrofes (closes #25).
- Condicionamento de persistência no localStorage a edições reais via dirty state, evitando bloqueio do sorteio aleatório ao inspecionar exemplos (closes #23).
- Correção de precedência de rascunho recuperado no bootstrap para evitar sobrescrita pela biblioteca de exemplos e sorteio aleatório de poema inicial na ausência de rascunho (closes #21).
- Configuração de wasm-opt = false para compatibilidade com bulk memory em builds WebAssembly (closes #15).
- Compilação WebAssembly via wasm-pack no CI e empacotamento completo de site/pkg para deploy no Cloudflare Pages (closes #14).
- Configuração de `[profile.release]` com LTO fat e strip, e linking estático `+crt-static` para musl libc (closes #10).

### Added
- Sincronização do motor joaju-lirica para 0.6.0-dev.74 e expansão do Gabarito Canônico no site para 61 peças auditadas, 573 versos e 106 mutações declarativas, incorporando matriz regional brasileira e sentinelas fonotáticos (closes #45).
- Atualização do motor métrico joaju-lirica para 0.6.0-dev.68 com suporte a sinalefa terciária por crase homófona através de clítico intermediário (closes #44).
- Extirpação completa de emojis e padronização editorial com 12 glifos vetoriais SVG de metro de alto contraste no motor, card, interface web e documentação (closes #43).
- Substituição de emojis por glifos vetoriais SVG embutidos no card poético e na interface web, unificação de rimas prováveis/indeterminadas sob a legenda 'Rima Indeterminada (pelo motor automático)' e purificação editorial dos elementos visuais (closes #42).
- Simplificação do quadro de rimas do verso com ícones compactos (✨, ✦, ⚡, 💎, ❓, 🔥), descarte de laudos acústicos redundantes e legenda contextual unificada no rodapé (closes #41).
- Tipagem individual de rimas no badge lateral de cada verso no card poético vetorial e eliminação de redundâncias no rodapé com legenda estritamente contextual (closes #40).
- Gerenciador local de múltiplos rascunhos poéticos no localStorage, com alternância de obras, clonagem, renomeação, exclusão com auto-cura e backup em JSON com validação de schema (closes #34).
- Temporizador de tolerância (debounce de 150ms) na edição de versos em tempo real no aligned workspace, eliminando engasgos e reescansões síncronas pesadas em poemas extensos (closes #38).
- Enriquecimento do card poético com transparência metodológica (critérios métricos aplicados), mini-legenda contextual dos ícones métricos utilizados e incorporação do laudo e análise de rimas (closes #39).
- Gerador de card poético vetorial em SVG nativo e exportação em PNG de alta resolução e documento Typst editorial (.typ), com 3 temas visuais (Manuscrito, Noturno e Minimalista) e modal de compartilhamento (closes #35).
- Incorporação de formas populares brasileiras (Pavão Misterioso em sextilhas de Redondilha Maior, Pajada Gaúcha em décimas espinelianas, Galope à Beira-Mar com refrão canônico e reconhecimento de folhetos de cordel com marco de 32 estrofes in-octavo) (closes #36).
- Identificação determinística de cesuras clássicas em versos longos (decassílabos e alexandrinos) com proteção contra corte intraverbal e destaque com glifo canônico ‖ (closes #37).
- Resolução conservadora de lookback sintático ampliado (janela de 3 tokens) e convergência nominal para zonas cinzentas de substantivos e adjetivos sem falsos positivos (closes #33).
- Guia canônico de avaliação de rimas (`site/docs/rimas.html`) com fundamentação na tradição lusófona (Castilho, Said Ali, Bilac, Spina), árvore de decisão didática, graus epistêmicos e detector de clichês (closes #32).
- Modal contextual dedicado para metro e ritmo ao clicar no badge do verso (sem duplicar escansão) e unificação do badge de rima com o diagnóstico da estrofe (closes #31).
- Legenda estática do rodapé (site/index.html) expandida com todos os 12 ícones de ritmos e metros clássicos e os 5 ícones de auditoria de rimas, com botão de atalho para o guia interativo completo (closes #27).
- Modal interativo de legenda métrica e rímica (#modal-legenda), permitindo consulta acessível por clique/toque em badges (.meter-badge e .rhyme-badge) com suporte a teclado Escape (closes #26).
- Campos de título e autor no topo do laboratório sincronizados com cabeçalhos Markdown (# e ##) no modo livre e persistência unificada (closes #24).
- Corpus completo dos poemas de exemplo em WebAssembly (Gonçalves Dias, Cruz e Sousa, Fernando Pessoa e Olavo Bilac) (closes #22).
- Persistência automática do poema em edição no localStorage com debounce de 400ms, restauração transparente no bootstrap e limpeza no reset (closes #20).
- Laboratório interativo de escansão poética e análise métrica em WebAssembly.
- Interface visual dividida (split-screen) com atualização em tempo real.
- Suporte a múltiplos modos de saída: Painel visual, Typst, JSON estruturado e Texto puro.
- Painel de controle métrico: contagem de Castilho, cesura na pontuação e diérese crescente.
- Catálogo de sonetos e estrofes clássicas da língua portuguesa pré-carregados.
