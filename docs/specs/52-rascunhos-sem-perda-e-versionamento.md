# Especificação — Ticket #52: Rascunhos sem perda e versionamento

## 1. Contexto

Avaliação de 2026-12-12 confirmou perda silenciosa de texto: carregar um
exemplo ou clicar em Limpar só removia a chave legada `lirica_draft_poem`,
sem tocar a coleção `lirica_drafts_v1`. Recarregar ressuscitava o rascunho
antigo e editar o exemplo sobrescrevia o rascunho ativo. A lógica de
rascunhos em JS não tinha teste executável e `tests/verse_sync.test.mjs`
não rodava no CI.

## 2. Árvore de decisão (para Natasha)

Decisões da Lumen em 2026-12-12:

- **Exemplo padrão provisório:** soneto inteiro em domínio público
  ("Amor é fogo que arde sem se ver", Camões, o mesmo do gabarito
  canônico), isolado em `site/exemplo-padrao.js` num único objeto fácil
  de trocar. O poema *Profana*, dela, fica fora por ora (tema adulto na
  vitrine e licença CC irrevogável sobre cópias distribuídas); depois ela
  escreve um poema específico para o Lírica. Vinicius também fica fora
  do exemplo. Nota: o classificador do motor hoje rotula um verso deste
  soneto como decassílabo martelo; a correção é do motor
  (joaju-lirica#27) e não deve ser mascarada na interface.
- **Bootstrap:**
  - armazenamento vazio (sem coleção, sem legado, sem marcador):
    apresenta o exemplo, criado como rascunho de origem `exemplo`;
  - com rascunhos: carrega o mais recente por `atualizadoEm`;
  - coleção vazia gravada ou marcador `lirica_ja_esteve_aqui_v1`:
    editor em branco, o exemplo não volta (apagar tudo é decisão);
  - blob corrompido/ilegível: modo protegido, aviso visível, exemplo
    só na tela, nenhuma gravação por cima do blob; recuperação só por
    baixar os dados brutos ou descartar explicitamente;
  - rascunho legado de chave única: migração transparente.
- **Trocar de poema nunca perde texto:** exemplo, novo rascunho, abrir
  outro, limpar e poema vindo de outra página gravam o estado atual
  antes, com snapshot. Texto vazio não cria rascunho lixo; conteúdo
  idêntico deduplica por hash; cópia intacta de exemplo é reativada em
  vez de duplicada. Limpar arquiva e oferece desfazer; excluir confirma
  e também oferece desfazer.
- **Indicador visível** de salvo/editando/não salvo. Armazenamento
  cheio para o snapshot automático, avisa para exportar backup e nunca
  poda versão manual em silêncio. Importação só anuncia sucesso se
  persistiu de verdade.

## 3. Versionamento

Cada rascunho guarda `versoes[]` com texto, título, autor, configuração
(modo e toggles), versão registrada do motor, origem
(`autosave`, `manual`, `exemplo`, `restauracao`), nota opcional, horário
e hash de conteúdo.

- Snapshot automático em pausa longa de edição (45 s), antes de ação
  destrutiva/troca de poema e ao sair da aba. Nunca a cada tecla.
- "Guardar versão" manual com nota opcional.
- Restaurar guarda o estado atual antes, aplica a versão (inclusive a
  configuração) e registra versão nova de origem `restauracao`.
- Retenção: 50 versões automáticas por rascunho, deduplicadas por hash;
  manuais, de exemplo e de restauração sem limite de contagem e nunca
  podadas. Se encher, o snapshot automático é desfeito e suspenso, com
  aviso; versão manual que não coube fica em memória com erro visível.
- Histórico por rascunho com diff verso a verso (LCS) contra o texto
  atual. Backup JSON (`lirica-drafts-v1`, payload 0.2.0) inclui o
  histórico; backups antigos sem versões ganham versão inicial de
  migração na importação.

Limitação conhecida: `versao()` do WASM hoje devolve a versão do
Lírica, não a do joaju-lirica. O histórico registra o que a API entrega;
a proveniência correta do motor é trabalho do contrato JSON do motor.

## 4. Arquitetura

- `site/drafts.js`: loja pura e testável (`LojaRascunhos`), sem DOM,
  com armazenamento, relógio e ids injetados.
- `site/exemplo-padrao.js`: único lugar com o texto do exemplo.
- `site/app.js`: apresentação apenas (indicador, aviso, toast de
  desfazer, modal de histórico), delegando toda a regra para a loja.
- `tests/drafts.test.mjs`: testes executáveis da lógica; o CI roda
  `node --test tests/drafts.test.mjs tests/verse_sync.test.mjs`.
