# Especificação — Ticket #54: Remover o motor do lírica e consumir o JSON do joaju-lirica

## 1. Contexto

Decisão arquitetural da Lumen (2026-12-12): o lírica é só interface.
Joga texto e configuração para o joaju-lirica e ele cospe o JSON com a
resposta (contrato schema 1.0, joaju-lirica#28). Antes, o lírica
carregava um segundo motor: `morphology_resolver.rs`, detecção de
cesuras, formas populares com confiança fixa de 95% e prosa didática
duplicada em três lugares já divergentes.

## 2. Árvore de decisão (para Natasha)

- **Fonte única de domínio:** escansão, cesuras, formas (incl. Galope à
  Beira-Mar, Pajada Gaúcha e folheto de cordel, com confiança derivada
  dos critérios verificados), morfologia/grau epistêmico das rimas e
  prosa das rimas vêm da resposta do contrato
  (`analisar_json`/`analisar_entrada`). Nada disso é recalculado aqui.
- **Classificação por código estável:** a UI casa `metro.codigo`,
  `forma.codigo` e `qualidade.codigo`/`grau`; rótulos (`rotulo`,
  `nome`) são só exibição. Código desconhecido é ignorado/cai no
  glifo de forma livre, como manda o contrato.
- **Glifo de metro:** derivado de `metro.codigo` numa função única no
  WASM (`glifo_metro`), usada pelo card SVG e pelo site. O emoji de
  `metro.icone` não é exibido (glifos editoriais, spec 43).
- **Prosa didática:** forma e rimas usam a prosa do contrato
  (`forma.descricao`, `explicacao_prosa`); metros usam um catálogo
  único em `site/app.js` (`DESCRICOES_METRO`), casado por código. O
  modal de metro não imprime id cru de glifo e só afirma a regra de
  Castilho quando a config efetiva do contrato a liga.
- **Avisos e grau epistêmico:** `avisos[]` do contrato (ex.:
  `numero_ignorado`) aparecem na tela; o grau
  (`confirmada`/`provavel`/`indeterminada`) acompanha cada veredito de
  rima no badge, no drawer, no modal e na legenda do card.
- **Proveniência:** `schema_version`, `engine_version` e config
  efetiva são guardados junto do rascunho e de cada versão do
  histórico (`site/drafts.js`, campo `proveniencia`; rascunhos antigos
  migram com `null`) e carimbados nas exportações (card SVG, documento
  Typst e backup JSON de rascunhos).
- **Compatibilidade de versão:** teste confere o schema de verdade
  (mesma versão maior, menor qualquer), não prefixo de string.
- **Fixtures douradas compartilhadas:** as três fixtures do contrato
  do joaju vivem também em `tests/fixtures/contract/` e são assertadas
  aqui com `engine_version` normalizada — teste de contrato dos dois
  lados. Divergência é para resolver no motor ou regenerar dos dois
  lados com revisão, nunca editar só um lado em silêncio.

## 3. Divergências de comportamento registradas

Onde a UI antiga mostrava algo que o contrato não cobre, não se
reinventou domínio no lírica:

- **Glifo "toante" no card:** o card trocava o ícone da rima por
  toante a partir de substring de `pureza_acustica` (rótulo agregado,
  sem código no contrato). Removido: o glifo segue
  `qualidade.codigo` do par.
- **Confiança das formas populares:** sai o 95% fixo; vale a confiança
  derivada do contrato (ex.: galope abaixo de 95 quando nem todo
  critério verifica, com observações do que foi conferido).
- **Modo JSON:** deixa de ser a AST interna do poema e passa a ser a
  resposta do contrato (com proveniência e avisos).
- **Exportação Typst:** usa a configuração canônica do contrato em
  vez das flags desligadas que o código antigo passava por engano, e
  carimba a proveniência no cabeçalho.
- **Flag do gabarito:** `elidir_pontuacao` das mutações caía, por ordem
  posicional, no parâmetro de diérese; agora vai para o campo certo
  do contrato.
- **Versão registrada no histórico:** passa a ser a do motor
  (`engine_version`), não a da interface; o rodapé segue mostrando a
  versão do lírica.
- **Texto só com cabeçalhos Markdown:** em vez de retorno vazio, o
  contrato devolve o erro estruturado `texto_vazio` (a tela já tratava
  ausência de versos; painel/typst de texto vazio seguem vazios).

## 4. Critérios de aceite

- [x] Testes de caracterização do comportamento atual antes de apagar
      qualquer lógica (suite verde na main; testes portados para o
      contrato preservando as asserções de comportamento).
- [x] `morphology_resolver`, cesuras e formas populares removidos
      daqui; classificação por código estável, não substring.
- [x] Prosa didática com fonte única; modal de metro sem id cru de
      glifo e sem afirmar Castilho com o toggle desligado.
- [x] Fixtures douradas de JSON como teste de contrato dos dois lados.
- [x] Teste de versão confere compatibilidade real (schema), não
      prefixo; bump do motor é só trocar a versão no registro local
      da Gambi.
