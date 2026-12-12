# Especificação — Consumir o schema 1.2 do joaju-lirica (dev.17)

## 1. Contexto

Sequência aprovada pela Lumen em 2026-12-12, fechando o consumo do
motor novo pós-joaju#29/#30: o lírica continua só interface (ticket
#54) e passa a consumir o `joaju-lirica` 1.0.1-dev.17 do registro
local da Gambi (nunca crates.io oficial), contrato schema 1.2.
Versão do lírica: 1.1.0-dev.16, na convenção dev.N do repositório.

- **#29 (schema 1.1):** terminação de rima fonética,
  `esquema_rima_por_estrofe`/`esquema_assonante_por_estrofe` (letras
  reiniciam em A por estrofe, `-` para verso sem terminação),
  `letra_estrofe`/`letra_assonante` por verso e códigos explícitos
  `identica`/`mesma_raiz`/`toante`/`sem_rima`.
- **#30 (schema 1.2):** por verso, `alternativas` (contagem,
  tônicas, metro, sílabas, custo, operações, `escolhida`,
  `atinge_metro_alvo`, `sugerida_por_dominante`), `ambiguo`,
  `selecao` (motivo, alvo, `alvo_atingido`,
  `metro_dominante_estrofe`) e o aviso `metro_alvo_desconhecido`.
  Sem `metro_alvo`, a leitura escolhida é idêntica à anterior.

## 2. Árvore de decisão (para Natasha)

- **Fixtures douradas re-sincronizadas** da main do joaju
  (`tests/fixtures/contract/`, schema 1.2) e assertadas aqui com
  `engine_version` normalizada, como no #54.
- **Gabarito conferido, não recopiado:** `site/gabarito.json` é byte
  a byte idêntico ao `tests/corpus/gabarito_canonico.json` da main
  do joaju — o corpus não mudou no #29/#30 (67 poemas, 681 versos,
  125 mutações). Só as referências de versão foram atualizadas.
- **Compatibilidade declarada mantida:** `schema_compativel` segue
  aceitando mesma versão maior e menor qualquer; agora aceita 1.2
  (e continua recusando `2.0`, `10.0`, `1`, `""`).
- **Esquema por estrofe na tela:** cabeçalho de cada estrofe mostra
  `Rimas: ABBA`; o assonante só aparece quando difere do consoante
  (`· assonante: …`), para não repetir o mesmo esquema duas vezes.
  O badge da barra mostra o esquema por estrofe quando há mais de
  uma, e o card de rimas mantém o esquema contínuo do poema e soma
  `Por estrofe: …` (e o assonante, quando difere). O título do badge
  de rima do verso cita `letra_estrofe`/`letra_assonante` quando
  diferem da letra contínua.
- **Códigos novos de qualidade** ganham rótulo e glifo próprios
  (`toante` usa o glifo toante que já existia; `identica`,
  `mesma_raiz` e `sem_rima` usam o glifo indeterminado) e entram na
  contagem-resumo do card — par que não é rima consoante não é mais
  contado como provável por aproximação.
- **Verso ambíguo:** marcador expansível (`<details>`, fechado por
  padrão) só quando `ambiguo` é verdadeiro, listando cada
  alternativa como veio do JSON: contagem, metro, custo, sílabas,
  operações com descrição e custo, `escolhida` marcada, sugerida
  pelo dominante sinalizada e `atinge_metro_alvo` quando há alvo.
  A linha de seleção traduz `selecao.motivo` e cita o metro
  dominante da estrofe. Nada é recalculado na interface.
- **Metro-alvo:** campo de texto com sugestões (`<datalist>` de
  códigos) na barra de ferramentas, com `<label for>`,
  `aria-describedby` (ajuda + status) e foco visível — acessibilidade
  básica do controle novo, sem reabrir o ticket #56 inteiro. O valor
  vai em `config.metro_alvo` (vazio = `null`, leitura padrão) e
  persiste na configuração do rascunho. O status ao lado do campo
  resume `selecao.alvo_atingido` (atingido em X de Y versos) e o
  aviso `metro_alvo_desconhecido` também aparece na caixa de avisos
  do contrato, como os demais.
- **Proveniência:** rascunhos, histórico e exportações continuam
  carimbando `schema_version`/`engine_version`/config efetiva —
  agora schema 1.2, motor dev.17 e config incluindo `metro_alvo`
  (o cabeçalho Typst passou a citar `metro_alvo` explicitamente).
- **Painel textual** marca verso ambíguo (nº de leituras e motivo da
  seleção) e imprime esquema por estrofe e assonante quando difere.

## 3. Divergências visíveis registradas

- **Muitos versos ambíguos:** no soneto de Camões, 9 de 14 versos
  vêm com `ambiguo: true`. É o contrato sendo honesto (outra leitura
  dentro de uma licença comum), não ruído da interface; por isso o
  marcador nasce fechado e a leitura escolhida continua sendo a
  padrão de custo 0 sem metro-alvo.
- **Card SVG e Typst não recebem o metro-alvo da tela:** o card usa
  os toggles e o Typst a configuração canônica, como já era no #54;
  a proveniência carimbada é a config efetiva dessas exportações
  (`metro_alvo=nenhum` no Typst), sem fingir que o alvo da tela foi
  aplicado. Passar o alvo às exportações fica para decisão futura.
- **Terminações mudaram de grafia** com a normalização fonética do
  #29 (ex.: `-oso` → `-ozo`, `Macaé` → `-é`): é o valor que o campo
  sempre prometeu, exibido como veio.

## 4. Critérios de aceite

- [x] `joaju-lirica` 1.0.1-dev.17 do registro local; lírica
      1.1.0-dev.16.
- [x] Fixtures douradas schema 1.2 sincronizadas e assertadas;
      gabarito conferido idêntico (67/681/125).
- [x] Esquema por estrofe (+ assonante quando difere), alternativas
      de verso ambíguo com custos e controle de metro-alvo com
      status de alvo atingido e avisos, tudo vindo do JSON.
- [x] Proveniência carimbando schema 1.2 / motor dev.17 / config
      com `metro_alvo`.
- [x] `cargo test`, `node --test`, `cargo fmt --check` e
      `cargo clippy --all-targets -- -D warnings` verdes.
