import init, {
  analisar_contrato,
  renderizar_saida,
  glifo_metro,
  versao,
  versao_motor,
  versao_schema,
  schema_compativel,
  gerar_card_svg_contrato,
  exportar_documento_typst,
} from './pkg/lirica.js?v=0.1.8';
import { mapVersesToParsed } from './verse-sync.js?v=0.1.8';
import { erroDeCompatibilidadeSchema } from './contrato.js?v=0.1.8';
import { escapeHTML } from './escape.js?v=0.1.8';
import {
  gerarConteudoAuditoriaRima,
  obterIcoHrefRima,
  rotuloQualidade,
  textoBadgePar,
} from './rima-audit.js?v=0.1.8';
import { LojaRascunhos, diffVersos } from './drafts.js?v=0.1.8';
import { EXEMPLO_PADRAO } from './exemplo-padrao.js?v=0.1.8';
import { mapearCorpusParaExemplos } from './exemplos-corpus.js?v=0.1.8';

// Persistência, rascunhos e versionamento (Ticket #52).
// Toda a lógica mora em drafts.js (pura e testada); aqui é apresentação.
const loja = new LojaRascunhos(localStorage);
const STORAGE_DEBOUNCE_MS = 400;
const SNAPSHOT_PAUSA_MS = 45000;
let saveTimer = null;
let snapshotTimer = null;
let isDirty = false;
let versaoMotorAtual = 'desconhecida';
// Última resposta do contrato JSON do joaju-lirica (ticket #54) e sua
// proveniência (schema/engine/config efetiva) para rascunhos/exportações.
let ultimaAnalise = null;
let provenienciaAtual = null;
let historicoRascunhoId = null;
let toastTimer = null;

function capturarConfiguracao() {
  const el = (id) => document.getElementById(id);
  return {
    modo: el('select-modo') ? el('select-modo').value : 'visual',
    castilho: el('chk-castilho') ? el('chk-castilho').checked : true,
    pontuacao: el('chk-pontuacao') ? el('chk-pontuacao').checked : true,
    dierese: el('chk-dierese') ? el('chk-dierese').checked : false,
    rima: el('chk-rima') ? el('chk-rima').checked : true,
    metroAlvo: el('input-metro-alvo') ? el('input-metro-alvo').value.trim() : '',
  };
}

function aplicarConfiguracao(config) {
  if (!config) return;
  const el = (id) => document.getElementById(id);
  if (config.modo && el('select-modo')) el('select-modo').value = config.modo;
  if (typeof config.castilho === 'boolean' && el('chk-castilho')) el('chk-castilho').checked = config.castilho;
  if (typeof config.pontuacao === 'boolean' && el('chk-pontuacao')) el('chk-pontuacao').checked = config.pontuacao;
  if (typeof config.dierese === 'boolean' && el('chk-dierese')) el('chk-dierese').checked = config.dierese;
  if (typeof config.rima === 'boolean' && el('chk-rima')) el('chk-rima').checked = config.rima;
  if (typeof config.metroAlvo === 'string' && el('input-metro-alvo')) el('input-metro-alvo').value = config.metroAlvo;
}

function estadoAtualDaTela() {
  return {
    titulo: inputTitulo ? inputTitulo.value.trim() : '',
    autor: inputAutor ? inputAutor.value.trim() : '',
    texto: getFullText(),
    configuracao: capturarConfiguracao(),
    versaoMotor: versaoMotorAtual,
    proveniencia: provenienciaAtual,
  };
}

// Monta a entrada do contrato JSON do joaju-lirica: texto + título/autor
// + configuração dos toggles. A resposta é renderizada como veio, com
// classificação casada por códigos estáveis (metro.codigo,
// forma.codigo, qualidade.codigo/grau), nunca por substring de rótulo.
function obterMetroAlvo() {
  const el = document.getElementById('input-metro-alvo');
  const valor = el ? el.value.trim() : '';
  return valor ? valor : null;
}

function montarEntradaContrato(poemText, { pontuacao, dierese, castilho, rima, metroAlvo }) {
  return JSON.stringify({
    texto: poemText,
    titulo: inputTitulo && inputTitulo.value.trim() ? inputTitulo.value.trim() : null,
    autor: inputAutor && inputAutor.value.trim() ? inputAutor.value.trim() : null,
    config: {
      elidir_pontuacao: pontuacao,
      dierese_crescente: dierese,
      contagem_castilho: castilho,
      analisar_rima: rima,
      // Schema 1.2: sem metro-alvo (null) a leitura escolhida é a
      // padrão de sempre; com alvo, o motor escolhe a alternativa de
      // menor custo que o atinge e registra em versos[].selecao.
      metro_alvo: metroAlvo ? String(metroAlvo).trim() || null : null,
    },
  });
}

function registrarProveniencia(webData) {
  if (webData && webData.schema_version && webData.engine_version) {
    ultimaAnalise = webData;
    provenienciaAtual = {
      schema_version: webData.schema_version,
      engine_version: webData.engine_version,
      config: webData.config || null,
    };
    versaoMotorAtual = webData.engine_version;
  }
}

// Verificação de schema de TODA resposta do contrato (ticket #65):
// a regra mora no Rust (`schema_compativel`, exportada via WASM) e a
// decisão sobre a resposta mora em contrato.js; aqui só injetamos os
// exports reais. Devolve null quando a resposta pode ser renderizada
// (compatível, ou erro do próprio contrato, que tem canal próprio) e o
// erro estruturado quando o schema é ausente ou incompatível — nesse
// caso a resposta NÃO é renderizada nem registra proveniência.
function verificarSchemaResposta(data) {
  return erroDeCompatibilidadeSchema(data, schema_compativel, versao_schema());
}

// Erro da análise atual (ticket #55): quando o contrato devolve erro,
// a falha aparece como diagnóstico visível — nunca disfarçada de
// resultado ("Forma Livre 100%") — e nenhuma exportação sai a partir
// dela. `definirErroAnalise` é o ponto único que registra e exibe.
let erroAnaliseAtual = null;

function definirErroAnalise(erro) {
  erroAnaliseAtual = erro && erro.codigo ? erro : null;
  const mensagem = erroAnaliseAtual
    ? `A análise falhou (${erroAnaliseAtual.codigo}): ${erroAnaliseAtual.mensagem || 'erro desconhecido'}`
    : '';
  ['erro-analise', 'erro-exportacao'].forEach((id) => {
    const elm = document.getElementById(id);
    if (elm) {
      elm.hidden = !erroAnaliseAtual;
      elm.textContent = mensagem;
    }
  });
}

// Guarda das exportações: com erro de análise ativo, exportar está
// bloqueado e o motivo fica visível (banner da tela e/ou do modal).
function exportacaoBloqueadaPorErro() {
  if (!erroAnaliseAtual) return false;
  definirErroAnalise(erroAnaliseAtual);
  return true;
}

function atualizarIndicadorSalvamento(estado) {
  const indicador = document.getElementById('indicador-salvamento');
  if (!indicador) return;
  const textos = {
    salvo: 'Salvo neste navegador',
    editando: 'Editando…',
    erro: 'Não salvo: armazenamento cheio. Exporte um backup.',
    protegido: 'Não salvo: dados locais corrompidos, nada foi sobrescrito.',
  };
  indicador.textContent = textos[estado] || textos.salvo;
  indicador.dataset.estado = estado;
}

function indicadorConformeLoja() {
  if (loja.protegido) atualizarIndicadorSalvamento('protegido');
  else if (loja.erro === 'quota') atualizarIndicadorSalvamento('erro');
  else atualizarIndicadorSalvamento(isDirty ? 'editando' : 'salvo');
}

function mostrarAvisoArmazenamento() {
  const aviso = document.getElementById('aviso-armazenamento');
  if (!aviso) return;
  const texto = document.getElementById('aviso-armazenamento-texto');
  const btnBruto = document.getElementById('btn-aviso-baixar-bruto');
  const btnDescartar = document.getElementById('btn-aviso-descartar');
  const btnBackup = document.getElementById('btn-aviso-exportar-backup');
  const emQuarentena = !loja.erro && loja.quarentena.length > 0;
  if (!loja.erro && !emQuarentena) {
    aviso.hidden = true;
    return;
  }
  aviso.hidden = false;
  btnBruto.textContent = 'Baixar dados brutos';
  btnDescartar.textContent = 'Descartar e recomeçar';
  if (loja.erro === 'quota') {
    texto.textContent =
      'O armazenamento local encheu e o salvamento automático de versões parou. ' +
      'Nenhuma versão manual foi apagada. Exporte um backup JSON para liberar espaço com segurança.';
    btnBruto.hidden = true;
    btnDescartar.hidden = true;
    btnBackup.hidden = false;
  } else if (emQuarentena) {
    // Corrupção parcial (ticket #64): os rascunhos legíveis seguem
    // funcionando; os itens ilegíveis estão preservados na quarentena.
    const n = loja.quarentena.length;
    texto.textContent =
      `${n} ${n === 1 ? 'item salvo' : 'itens salvos'} ${n === 1 ? 'estava ilegível' : 'estavam ilegíveis'} ` +
      'e foi preservado em quarentena, sem apagar nada: baixe os itens para tentar recuperar, ' +
      'ou descarte-os se não forem importantes. Os demais rascunhos seguem normais.';
    btnBruto.textContent = 'Baixar itens preservados';
    btnDescartar.textContent = 'Descartar itens preservados';
    btnBruto.hidden = false;
    btnDescartar.hidden = false;
    btnBackup.hidden = true;
  } else {
    texto.textContent =
      'Os rascunhos salvos neste navegador estão corrompidos ou ilegíveis. ' +
      'Nada foi sobrescrito: baixe os dados brutos para tentar recuperar, ou descarte para recomeçar. ' +
      'Enquanto isso, o que você escrever fica só nesta tela.';
    btnBruto.hidden = false;
    btnDescartar.hidden = false;
    btnBackup.hidden = true;
  }
  indicadorConformeLoja();
}

function mostrarToastDesfazer(mensagem, acaoDesfazer) {
  const toast = document.getElementById('toast-desfazer');
  if (!toast) return;
  const texto = document.getElementById('toast-desfazer-texto');
  const btn = document.getElementById('btn-toast-desfazer');
  texto.textContent = mensagem;
  toast.hidden = false;
  if (toastTimer) clearTimeout(toastTimer);
  toastTimer = setTimeout(() => {
    toast.hidden = true;
  }, 12000);
  btn.onclick = () => {
    toast.hidden = true;
    if (toastTimer) clearTimeout(toastTimer);
    acaoDesfazer();
  };
}

function obterRascunhos() {
  return loja.rascunhos;
}

function obterRascunhoAtivoId() {
  return loja.ativoId;
}

function atualizarBadgeContadorRascunhos() {
  const badge = document.getElementById('drafts-count-badge');
  if (!badge) return;
  const count = loja.rascunhos.length;
  badge.textContent = `${count}`;
  badge.style.display = count > 0 ? 'inline-flex' : 'none';
}

function agendarSnapshotPausaLonga() {
  if (snapshotTimer) clearTimeout(snapshotTimer);
  snapshotTimer = setTimeout(() => {
    snapshotTimer = null;
    if (!loja.ativo()) return;
    loja.guardarVersao(loja.ativoId, { ...estadoAtualDaTela(), origem: 'autosave' });
    mostrarAvisoArmazenamento();
    indicadorConformeLoja();
  }, SNAPSHOT_PAUSA_MS);
}

function salvarRascunhoImediato(texto = null) {
  if (saveTimer) {
    clearTimeout(saveTimer);
    saveTimer = null;
  }
  let estado = estadoAtualDaTela();
  if (typeof texto === 'string') {
    const meta = extrairMetadadosMarkdown(texto.split('\n'));
    estado = { ...estado, titulo: meta.titulo || estado.titulo, autor: meta.autor || estado.autor, texto };
  }
  const { persistido } = loja.salvarAtual(estado);
  isDirty = !persistido;
  atualizarBadgeContadorRascunhos();
  mostrarAvisoArmazenamento();
  indicadorConformeLoja();
  agendarSnapshotPausaLonga();
}

function agendarSalvamentoRascunho(texto = null) {
  isDirty = true;
  atualizarIndicadorSalvamento(loja.protegido ? 'protegido' : 'editando');
  if (saveTimer) clearTimeout(saveTimer);
  saveTimer = setTimeout(() => salvarRascunhoImediato(texto), STORAGE_DEBOUNCE_MS);
  agendarSnapshotPausaLonga();
}

function flushRascunhoPendente() {
  if (saveTimer) {
    clearTimeout(saveTimer);
    saveTimer = null;
    salvarRascunhoImediato();
  }
  // Snapshot ao sair/trocar de aba, deduplicado por hash na loja.
  if (loja.ativo()) {
    loja.guardarVersao(loja.ativoId, { ...estadoAtualDaTela(), origem: 'autosave' });
  }
}

function aplicarRascunhoNaTela(rascunho, renderizar = true) {
  if (!rascunho) {
    if (inputTitulo) inputTitulo.value = '';
    if (inputAutor) inputAutor.value = '';
    verses = [''];
    if (rawTextarea) rawTextarea.value = '';
  } else {
    const meta = extrairMetadadosMarkdown((rascunho.texto || '').split('\n'));
    if (inputTitulo) inputTitulo.value = meta.titulo || rascunho.titulo || '';
    if (inputAutor) inputAutor.value = meta.autor || rascunho.autor || '';
    verses = meta.verses && meta.verses.length > 0 ? meta.verses : [''];
    if (rawTextarea) rawTextarea.value = getFullText();
    aplicarConfiguracao(rascunho.configuracao);
  }
  isDirty = false;
  atualizarBadgeContadorRascunhos();
  mostrarAvisoArmazenamento();
  indicadorConformeLoja();
  if (renderizar) {
    renderWorkspace();
    focusVerse(0);
  }
}

function criarNovoRascunho() {
  const novo = loja.criarRascunho({
    titulo: 'Novo Poema',
    autor: '',
    texto: '',
    configuracao: capturarConfiguracao(),
    atual: estadoAtualDaTela(),
  });
  aplicarRascunhoNaTela(novo);
  renderizarListaRascunhos();
}

function carregarRascunhoPorId(id) {
  const destino = loja.abrir(id, estadoAtualDaTela());
  if (!destino) return;
  aplicarRascunhoNaTela(destino);
  renderizarListaRascunhos();
}

function duplicarRascunho(id) {
  const copia = loja.duplicar(id, estadoAtualDaTela());
  if (copia) mostrarToastDesfazer(`Rascunho duplicado: "${copia.titulo}".`, () => {
    loja.excluir(copia.id);
    renderizarListaRascunhos();
    atualizarBadgeContadorRascunhos();
  });
  renderizarListaRascunhos();
  atualizarBadgeContadorRascunhos();
}

function renomearRascunho(id, novoTitulo) {
  const rascunho = loja.renomear(id, novoTitulo);
  if (rascunho && id === loja.ativoId && inputTitulo) {
    inputTitulo.value = rascunho.titulo;
    salvarRascunhoImediato();
  }
  renderizarListaRascunhos();
}

function excluirRascunho(id) {
  const draft = loja.rascunhos.find((d) => d.id === id);
  const confirmMsg = draft
    ? `Deseja realmente excluir o rascunho "${draft.titulo}" e todo o histórico dele?`
    : 'Deseja realmente excluir este rascunho?';
  if (!confirm(confirmMsg)) return;
  // Garante que o texto da tela está salvo antes de qualquer exclusão.
  if (id !== loja.ativoId) salvarRascunhoImediato();
  const eraAtivo = id === loja.ativoId;
  const { removido, proximo } = loja.excluir(id);
  if (eraAtivo) aplicarRascunhoNaTela(proximo);
  renderizarListaRascunhos();
  atualizarBadgeContadorRascunhos();
  if (removido) {
    mostrarToastDesfazer(`Rascunho "${removido.titulo}" excluído.`, () => {
      const restaurado = loja.desfazerExcluir(removido);
      if (restaurado) aplicarRascunhoNaTela(restaurado);
      renderizarListaRascunhos();
    });
  }
}

function exportarRascunhosJSON() {
  flushRascunhoPendente();
  const payload = loja.exportarBackup();
  const blob = new Blob([JSON.stringify(payload, null, 2)], { type: 'application/json' });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = `lirica-rascunhos-backup-${new Date().toISOString().slice(0, 10)}.json`;
  a.click();
  URL.revokeObjectURL(url);
}

function importarRascunhosJSON(arquivoOuTexto) {
  const processarTexto = (conteudoTexto) => {
    let data = null;
    try {
      data = JSON.parse(conteudoTexto);
    } catch (err) {
      alert('Erro ao processar o arquivo de rascunhos. Verifique se é um JSON válido.');
      return;
    }
    salvarRascunhoImediato();
    const resultado = loja.importarBackup(data);
    if (resultado.motivo === 'schema-invalido') {
      alert('Arquivo de backup inválido! O esquema esperado é "lirica-drafts-v1".');
      return;
    }
    renderizarListaRascunhos();
    atualizarBadgeContadorRascunhos();
    mostrarAvisoArmazenamento();
    const avisoRejeitados =
      resultado.rejeitados > 0
        ? ` ${resultado.rejeitados} item(ns) ilegível(is) não entrou(aram) como rascunho, ` +
          'mas foi(ram) preservado(s) em quarentena: veja o aviso no topo da página.'
        : '';
    if (resultado.persistido) {
      alert(`Importação concluída com sucesso! ${resultado.adicionados} rascunho(s) adicionado(s), com histórico.${avisoRejeitados}`);
    } else {
      alert(
        `${resultado.adicionados} rascunho(s) lido(s), mas o armazenamento local não conseguiu gravar ` +
          `(cheio ou corrompido). Nada foi anunciado como salvo: exporte um backup e libere espaço.${avisoRejeitados}`,
      );
    }
  };

  if (typeof arquivoOuTexto === 'string') {
    processarTexto(arquivoOuTexto);
  } else if (arquivoOuTexto instanceof File) {
    const reader = new FileReader();
    reader.onload = (e) => processarTexto(e.target.result);
    reader.readAsText(arquivoOuTexto);
  }
}

function guardarVersaoManual() {
  if (!loja.ativo()) {
    salvarRascunhoImediato();
    if (!loja.ativo()) {
      alert('Escreva algo antes de guardar uma versão.');
      return;
    }
  }
  const nota = prompt('Nota para esta versão (opcional):', '');
  if (nota === null) return;
  salvarRascunhoImediato();
  const resultado = loja.guardarVersao(loja.ativoId, {
    ...estadoAtualDaTela(),
    origem: 'manual',
    nota: nota.trim(),
  });
  mostrarAvisoArmazenamento();
  indicadorConformeLoja();
  if (resultado.adicionada && resultado.persistido) {
    mostrarToastDesfazer('Versão guardada no histórico deste rascunho.', () => abrirHistorico(loja.ativoId));
  } else if (resultado.adicionada) {
    alert('A versão ficou só nesta tela: o armazenamento local não conseguiu gravar. Exporte um backup.');
  }
}

const ROTULOS_ORIGEM_VERSAO = {
  autosave: 'Automática',
  manual: 'Manual',
  exemplo: 'Exemplo',
  restauracao: 'Restauração',
};

// Preferência de movimento reduzido (ticket #56): a rolagem suave do
// JS respeita o mesmo sinal que o CSS usa em prefers-reduced-motion.
const MOVIMENTO_REDUZIDO = window.matchMedia('(prefers-reduced-motion: reduce)');
function comportamentoRolagem() {
  return MOVIMENTO_REDUZIDO.matches ? 'auto' : 'smooth';
}

// ==========================================================================
// Acessibilidade dos modais (ticket #56): armadilha de foco e devolução
// ==========================================================================
// Toda abertura/fechamento de modal passa por mostrarModal/
// ocultarModal: o Tab circula dentro do modal aberto e, ao fechar, o
// foco volta para o elemento que o abriu. Sem isso, o teclado perdia
// o usuário atrás do overlay ou de volta ao topo da página.
const _modaisAbertos = new Map();
const SELETOR_FOCAVEIS_MODAL =
  'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

function focaveisDoModal(modal) {
  return [...modal.querySelectorAll(SELETOR_FOCAVEIS_MODAL)].filter(
    (el) => el.offsetParent !== null || el === document.activeElement,
  );
}

function mostrarModal(elemento) {
  if (!elemento || !elemento.hidden) return;
  const anterior = document.activeElement;
  elemento.hidden = false;
  const handler = (e) => {
    if (e.key !== 'Tab') return;
    const focaveis = focaveisDoModal(elemento);
    if (focaveis.length === 0) {
      e.preventDefault();
      return;
    }
    const primeiro = focaveis[0];
    const ultimo = focaveis[focaveis.length - 1];
    if (e.shiftKey && document.activeElement === primeiro) {
      e.preventDefault();
      ultimo.focus();
    } else if (!e.shiftKey && document.activeElement === ultimo) {
      e.preventDefault();
      primeiro.focus();
    }
  };
  elemento.addEventListener('keydown', handler);
  _modaisAbertos.set(elemento, { anterior, handler });
  if (!elemento.contains(document.activeElement)) {
    const focaveis = focaveisDoModal(elemento);
    if (focaveis.length > 0) focaveis[0].focus();
  }
}

function ocultarModal(elemento) {
  if (!elemento) return;
  elemento.hidden = true;
  const registro = _modaisAbertos.get(elemento);
  if (registro) {
    elemento.removeEventListener('keydown', registro.handler);
    _modaisAbertos.delete(elemento);
    if (registro.anterior && document.contains(registro.anterior)) {
      registro.anterior.focus();
    }
  }
}

function abrirHistorico(rascunhoId) {
  historicoRascunhoId = rascunhoId || loja.ativoId;
  renderizarHistorico();
  mostrarModal(document.getElementById('modal-historico'));
}

function fecharHistorico() {
  ocultarModal(document.getElementById('modal-historico'));
}

function renderizarHistorico() {
  const lista = document.getElementById('lista-historico');
  const titulo = document.getElementById('modal-historico-titulo');
  if (!lista) return;
  lista.innerHTML = '';
  const rascunho = loja.rascunhos.find((r) => r.id === historicoRascunhoId);
  if (!rascunho) {
    lista.textContent = 'Rascunho não encontrado.';
    return;
  }
  if (titulo) titulo.textContent = `Histórico de versões: ${rascunho.titulo || 'Sem título'}`;
  const versoes = [...rascunho.versoes].reverse();
  if (versoes.length === 0) {
    lista.textContent = 'Nenhuma versão guardada ainda. Use "Guardar versão" ou edite e faça uma pausa.';
    return;
  }
  for (const versao of versoes) {
    const item = document.createElement('div');
    item.className = 'historico-item';

    const cabecalho = document.createElement('div');
    cabecalho.className = 'historico-cabecalho';
    const quando = new Date(versao.criadoEm);
    const rotulo = document.createElement('strong');
    rotulo.textContent =
      `${ROTULOS_ORIGEM_VERSAO[versao.origem] || versao.origem} · ` +
      `${quando.toLocaleDateString('pt-BR')} ${quando.toLocaleTimeString('pt-BR', { hour: '2-digit', minute: '2-digit' })}` +
      (versao.nota ? ` · ${versao.nota}` : '');
    cabecalho.appendChild(rotulo);

    const btnRestaurar = document.createElement('button');
    btnRestaurar.className = 'btn-draft-action';
    btnRestaurar.textContent = 'Restaurar';
    btnRestaurar.title = 'Restaurar esta versão (cria uma versão nova, sem apagar o passado)';
    btnRestaurar.addEventListener('click', () => {
      if (!confirm('Restaurar esta versão? O estado atual é guardado antes e nada do histórico é apagado.')) return;
      // Arquiva a tela atual antes, mesmo restaurando outro rascunho.
      salvarRascunhoImediato();
      if (loja.ativo()) {
        loja.guardarVersao(loja.ativoId, { ...estadoAtualDaTela(), origem: 'autosave' });
      }
      const resultado = loja.restaurarVersao(rascunho.id, versao.id, { versaoMotor: versaoMotorAtual });
      if (resultado) {
        aplicarRascunhoNaTela(resultado.rascunho);
        renderizarHistorico();
        renderizarListaRascunhos();
        mostrarToastDesfazer('Versão restaurada. O estado anterior continua no histórico.', () => {});
      }
    });
    cabecalho.appendChild(btnRestaurar);
    item.appendChild(cabecalho);

    const meta = document.createElement('div');
    meta.className = 'draft-meta';
    const config = versao.configuracao
      ? `Castilho ${versao.configuracao.castilho ? 'sim' : 'não'}, pontuação ${versao.configuracao.pontuacao ? 'sim' : 'não'}, ` +
        `diérese ${versao.configuracao.dierese ? 'sim' : 'não'}, rimas ${versao.configuracao.rima ? 'sim' : 'não'}` +
        (versao.configuracao.metroAlvo ? `, metro-alvo ${versao.configuracao.metroAlvo}` : '')
      : 'configuração não registrada';
    const prov = versao.proveniencia
      ? ` · joaju-lirica ${versao.proveniencia.engine_version} · schema ${versao.proveniencia.schema_version}` +
        (versao.proveniencia.config
          ? ` · config do contrato: Castilho ${versao.proveniencia.config.contagem_castilho ? 'sim' : 'não'}, ` +
            `pontuação ${versao.proveniencia.config.elidir_pontuacao ? 'sim' : 'não'}, ` +
            `diérese ${versao.proveniencia.config.dierese_crescente ? 'sim' : 'não'}, ` +
            `rimas ${versao.proveniencia.config.analisar_rima ? 'sim' : 'não'}` +
            (versao.proveniencia.config.metro_alvo
              ? `, metro-alvo ${versao.proveniencia.config.metro_alvo}`
              : '')
          : '')
      : '';
    meta.textContent = `Motor/versão registrada: ${versao.versaoMotor} · ${config}${prov}`;
    item.appendChild(meta);

    const diffEl = document.createElement('div');
    diffEl.className = 'historico-diff';
    const diff = diffVersos(versao.texto, rascunho.texto);
    if (diff.every((d) => d.tipo === 'igual')) {
      diffEl.textContent = 'Idêntica ao texto atual do rascunho.';
    } else {
      for (const linha of diff) {
        if (linha.tipo === 'igual' && linha.texto.trim() === '') continue;
        const el = document.createElement('div');
        el.className = `diff-linha diff-${linha.tipo}`;
        const sinal = linha.tipo === 'removido' ? '− ' : linha.tipo === 'adicionado' ? '+ ' : '  ';
        el.textContent = sinal + (linha.texto || '∅');
        diffEl.appendChild(el);
      }
      const legenda = document.createElement('div');
      legenda.className = 'historico-diff-legenda';
      legenda.textContent = '− só nesta versão · + só no texto atual';
      diffEl.appendChild(legenda);
    }
    item.appendChild(diffEl);
    lista.appendChild(item);
  }
}


let exemplos = [];
let verses = EXEMPLO_PADRAO.texto.split('\n');

// Elements
const btnAbrirExemplos = document.getElementById('btn-abrir-exemplos');
const btnHeaderLimpar = document.getElementById('btn-header-limpar');
const modalExemplos = document.getElementById('modal-exemplos');
const btnFecharModal = document.getElementById('btn-fechar-modal');
const btnFecharModalBottom = document.getElementById('btn-fechar-modal-bottom');
const inputBuscaExemplos = document.getElementById('input-busca-exemplos');
const gridExemplos = document.getElementById('grid-exemplos');

const modalLegenda = document.getElementById('modal-legenda');
const btnFecharModalLegenda = document.getElementById('btn-fechar-modal-legenda');
const btnFecharModalLegendaBottom = document.getElementById('btn-fechar-modal-legenda-bottom');

// Modal de Exportação de Card
const btnExportarCard = document.getElementById('btn-exportar-card');
const modalExportar = document.getElementById('modal-exportar');
const btnFecharModalExportar = document.getElementById('btn-fechar-modal-exportar');
const btnFecharModalExportarBottom = document.getElementById('btn-fechar-modal-exportar-bottom');
const selectCardTema = document.getElementById('select-card-tema');
const selectCardEscopo = document.getElementById('select-card-escopo');
const chkCardMetricas = document.getElementById('chk-card-metricas');
const cardPreviewContainer = document.getElementById('card-preview-container');
const btnExportPng = document.getElementById('btn-export-png');
const btnExportSvg = document.getElementById('btn-export-svg');
const btnCopyCard = document.getElementById('btn-copy-card');
const btnExportTypst = document.getElementById('btn-export-typst');

// Modal de Múltiplos Rascunhos (Ticket #34)
const btnAbrirRascunhos = document.getElementById('btn-abrir-rascunhos');
const modalRascunhos = document.getElementById('modal-rascunhos');
const btnFecharModalRascunhos = document.getElementById('btn-fechar-modal-rascunhos');
const btnFecharModalRascunhosBottom = document.getElementById('btn-fechar-modal-rascunhos-bottom');
const btnNovoRascunho = document.getElementById('btn-novo-rascunho');
const btnExportarRascunhosJson = document.getElementById('btn-exportar-rascunhos-json');
const inputImportarRascunhosJson = document.getElementById('input-importar-rascunhos-json');
const listaRascunhos = document.getElementById('lista-rascunhos');

const selectModo = document.getElementById('select-modo');
const chkCastilho = document.getElementById('chk-castilho');
const chkPontuacao = document.getElementById('chk-pontuacao');
const chkDierese = document.getElementById('chk-dierese');
const chkRima = document.getElementById('chk-rima');
const inputMetroAlvo = document.getElementById('input-metro-alvo');

const counterVersos = document.getElementById('counter-versos');
const counterEstrofes = document.getElementById('counter-estrofes');
const schemeBadge = document.getElementById('scheme-badge');

const btnToggleRaw = document.getElementById('btn-toggle-raw');
const btnAddVerso = document.getElementById('btn-add-verso');
const btnAddEstrofe = document.getElementById('btn-add-estrofe');
const btnLimpar = document.getElementById('btn-limpar');
const btnCopiar = document.getElementById('btn-copiar');
const lblVersao = document.getElementById('lbl-versao');

// Top Dashboard Elements
const formIcon = document.getElementById('form-icon');
// Resumo da escansão para leitor de tela (ticket #56): a região
// aria-live #resumo-escansao anuncia forma e contagem a cada análise,
// sem despejar a tabela inteira de versos.
const resumoEscansaoEl = document.getElementById('resumo-escansao');
function anunciarResumoEscansao(texto) {
  if (resumoEscansaoEl) resumoEscansaoEl.textContent = texto;
}

const formName = document.getElementById('form-name');
const formScoreBadge = document.getElementById('form-score-badge');
const formDesc = document.getElementById('form-desc');
const formStructureTag = document.getElementById('form-structure-tag');
const formPatternTag = document.getElementById('form-pattern-tag');
const formAlerts = document.getElementById('form-alerts');

const rhymeSchemeTitle = document.getElementById('rhyme-scheme-title');
const rhymePurityBadge = document.getElementById('rhyme-purity-badge');
const rhymeDispositionDesc = document.getElementById('rhyme-disposition-desc');
const rhymePercentTag = document.getElementById('rhyme-percent-tag');

const rawEditorBox = document.getElementById('raw-editor-box');
const rawTextarea = document.getElementById('raw-textarea');
const btnApplyRaw = document.getElementById('btn-apply-raw');

// Metadados Poéticos (Ticket #24)
const inputTitulo = document.getElementById('input-titulo');
const inputAutor = document.getElementById('input-autor');

const alignedWorkspace = document.getElementById('aligned-workspace');
const versesContainer = document.getElementById('verses-container');

const codeWorkspace = document.getElementById('code-workspace');
const codeContent = document.getElementById('code-content');

// Modal de Exemplos
function abrirModal() {
  if (!modalExemplos) return;
  mostrarModal(modalExemplos);
  if (inputBuscaExemplos) {
    inputBuscaExemplos.value = '';
    renderExemplosGrid('');
    inputBuscaExemplos.focus();
  }
}

function fecharModal() {
  ocultarModal(modalExemplos);
}

let templateGeralLegendaHTML = null;

function abrirModalLegenda() {
  if (!modalLegenda) return;
  const body = modalLegenda.querySelector('.modal-legenda-body');
  if (body && templateGeralLegendaHTML !== null) {
    body.innerHTML = templateGeralLegendaHTML;
    const modalTitulo = document.getElementById('modal-legenda-titulo');
    const modalSub = modalLegenda.querySelector('.modal-subtitle');
    if (modalTitulo) modalTitulo.textContent = 'Guia Completo de Notação & Legenda Lírica';
    if (modalSub) modalSub.textContent = 'Conceitos fundamentais de escansão clássica, metros lusófonos e auditoria de rimas:';
  } else if (body && templateGeralLegendaHTML === null) {
    templateGeralLegendaHTML = body.innerHTML;
  }
  mostrarModal(modalLegenda);
  if (btnFecharModalLegenda) {
    btnFecharModalLegenda.focus();
  }
}

function fecharModalLegenda() {
  ocultarModal(modalLegenda);
}

// ==========================================================================
// Modal de Exportação de Card e Imagem Poética (Ticket #35)
// ==========================================================================

function abrirModalExportar() {
  if (!modalExportar) return;
  mostrarModal(modalExportar);
  popularEscoposEstrofes();
  atualizarCardPreview();
  if (btnFecharModalExportar) btnFecharModalExportar.focus();
}

function fecharModalExportar() {
  ocultarModal(modalExportar);
}

function popularEscoposEstrofes() {
  if (!selectCardEscopo) return;
  const poemText = verses.join('\n');
  let numEstrofes = 0;
  if (poemText.trim().length > 0) {
    try {
      const jsonStr = analisar_contrato(
        montarEntradaContrato(poemText, { pontuacao: false, dierese: false, castilho: false, rima: true, metroAlvo: null }),
      );
      const data = JSON.parse(jsonStr);
      // Mesmo portão de schema da análise da tela (ticket #65):
      // resposta incompatível não alimenta nem a contagem de estrofes
      // do modal de exportação.
      if (data && Array.isArray(data.estrofes) && !verificarSchemaResposta(data)) {
        numEstrofes = data.estrofes.length;
      }
    } catch (_) {}
  }

  selectCardEscopo.innerHTML = '<option value="-1" selected>Poema Completo</option>';
  for (let i = 0; i < numEstrofes; i++) {
    const opt = document.createElement('option');
    opt.value = i;
    opt.textContent = `Estrofe ${i + 1}`;
    selectCardEscopo.appendChild(opt);
  }
}

function renderizarCardSVGAtual() {
  const poemText = verses.join('\n');
  const tema = selectCardTema ? selectCardTema.value : 'manuscrito';
  const estrofeIdx = selectCardEscopo ? parseInt(selectCardEscopo.value, 10) : -1;
  const incluirMetricas = chkCardMetricas ? chkCardMetricas.checked : true;
  const pontuacao = chkPontuacao ? chkPontuacao.checked : false;
  const dierese = chkDierese ? chkDierese.checked : false;
  const castilho = chkCastilho ? chkCastilho.checked : false;
  const rima = chkRima ? chkRima.checked : true;

  // O card recebe a MESMA entrada do contrato da tela — toggles e
  // metro-alvo incluídos (ticket #55): antes ele era gerado por flags
  // sem o alvo e o rodapé lia um metro_alvo sempre vazio.
  if (typeof gerar_card_svg_contrato === 'function') {
    return gerar_card_svg_contrato(
      montarEntradaContrato(poemText, { pontuacao, dierese, castilho, rima, metroAlvo: obterMetroAlvo() }),
      tema,
      estrofeIdx,
      incluirMetricas
    );
  }
  return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 600 200"><text x="300" y="100" text-anchor="middle">Carregando motor WASM...</text></svg>';
}

function atualizarCardPreview() {
  if (!cardPreviewContainer) return;
  const svgMarkup = renderizarCardSVGAtual();
  cardPreviewContainer.innerHTML = svgMarkup;
}

function baixarCardSVG() {
  if (exportacaoBloqueadaPorErro()) return;
  const svgMarkup = renderizarCardSVGAtual();
  const blob = new Blob([svgMarkup], { type: 'image/svg+xml;charset=utf-8' });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = 'card-poetico-lirica.svg';
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  URL.revokeObjectURL(url);
}

function converterSVGParaCanvas(svgMarkup, scale = 2) {
  return new Promise((resolve, reject) => {
    const blob = new Blob([svgMarkup], { type: 'image/svg+xml;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const img = new Image();
    img.onload = () => {
      const canvas = document.createElement('canvas');
      canvas.width = (img.naturalWidth || 800) * scale;
      canvas.height = (img.naturalHeight || 600) * scale;
      const ctx = canvas.getContext('2d');
      ctx.scale(scale, scale);
      ctx.drawImage(img, 0, 0);
      URL.revokeObjectURL(url);
      resolve(canvas);
    };
    img.onerror = (err) => {
      URL.revokeObjectURL(url);
      reject(err);
    };
    img.src = url;
  });
}

async function baixarCardPNG() {
  if (exportacaoBloqueadaPorErro()) return;
  try {
    const svgMarkup = renderizarCardSVGAtual();
    const canvas = await converterSVGParaCanvas(svgMarkup, 2);
    canvas.toBlob((blob) => {
      if (!blob) return;
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = 'card-poetico-lirica.png';
      document.body.appendChild(a);
      a.click();
      document.body.removeChild(a);
      URL.revokeObjectURL(url);
    }, 'image/png');
  } catch (err) {
    console.error('Falha ao gerar PNG:', err);
  }
}

async function copiarCardImagem() {
  if (exportacaoBloqueadaPorErro()) return;
  try {
    const svgMarkup = renderizarCardSVGAtual();
    const canvas = await converterSVGParaCanvas(svgMarkup, 2);
    canvas.toBlob(async (blob) => {
      if (!blob) return;
      try {
        await navigator.clipboard.write([
          new ClipboardItem({ 'image/png': blob })
        ]);
        if (btnCopyCard) {
          const originalText = btnCopyCard.textContent;
          btnCopyCard.textContent = '✓ Imagem Copiada!';
          setTimeout(() => { btnCopyCard.textContent = originalText; }, 2000);
        }
      } catch (clipErr) {
        console.warn('Clipboard write falhou, usando download PNG como fallback:', clipErr);
        baixarCardPNG();
      }
    }, 'image/png');
  } catch (err) {
    console.error('Falha ao copiar imagem:', err);
  }
}

function baixarDocumentoTypst() {
  if (exportacaoBloqueadaPorErro()) return;
  const poemText = verses.join('\n');
  const pontuacao = chkPontuacao ? chkPontuacao.checked : false;
  const dierese = chkDierese ? chkDierese.checked : false;
  const castilho = chkCastilho ? chkCastilho.checked : false;
  const rima = chkRima ? chkRima.checked : true;

  // O documento Typst nasce da MESMA entrada do contrato da tela —
  // toggles e metro-alvo incluídos (ticket #55): antes esta função
  // analisava com a config padrão do motor e carimbava essa
  // proveniência como se fosse a da análise exibida.
  const typstDoc = typeof exportar_documento_typst === 'function'
    ? exportar_documento_typst(
        montarEntradaContrato(poemText, { pontuacao, dierese, castilho, rima, metroAlvo: obterMetroAlvo() }),
      )
    : poemText;

  // Falha de análise volta como JSON de erro do contrato, não como
  // documento: nada é baixado e o motivo fica visível (ticket #55).
  if (typstDoc.trimStart().startsWith('{')) {
    try {
      const parsed = JSON.parse(typstDoc);
      if (parsed && parsed.erro) {
        definirErroAnalise(parsed.erro);
        return;
      }
    } catch (_) {}
  }

  const blob = new Blob([typstDoc], { type: 'text/plain;charset=utf-8' });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = 'poema-lirica.typ';
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  URL.revokeObjectURL(url);
}

// ==========================================================================
// Modal de Gerenciamento de Rascunhos Poéticos (Ticket #34)
// ==========================================================================

function abrirModalRascunhos() {
  if (!modalRascunhos) return;
  mostrarModal(modalRascunhos);
  renderizarListaRascunhos();
  if (btnFecharModalRascunhos) btnFecharModalRascunhos.focus();
}

function fecharModalRascunhos() {
  ocultarModal(modalRascunhos);
}

function renderizarListaRascunhos() {
  if (!listaRascunhos) return;
  listaRascunhos.innerHTML = '';
  const drafts = obterRascunhos();
  const activeId = obterRascunhoAtivoId();

  if (drafts.length === 0) {
    const emptyNotice = document.createElement('div');
    emptyNotice.className = 'drafts-empty-notice';
    emptyNotice.textContent = 'Nenhum rascunho salvo ainda. Clique em "Novo Rascunho" para começar!';
    listaRascunhos.appendChild(emptyNotice);
    return;
  }

  drafts.forEach((draft) => {
    const item = document.createElement('div');
    const isActive = draft.id === activeId;
    item.className = 'draft-item' + (isActive ? ' active' : '');
    item.dataset.id = draft.id;

    const infoCol = document.createElement('div');
    infoCol.className = 'draft-info';

    const titleRow = document.createElement('div');
    titleRow.className = 'draft-title-row';

    const titleEl = document.createElement('span');
    titleEl.className = 'draft-title';
    titleEl.textContent = draft.titulo || 'Sem título';
    titleRow.appendChild(titleEl);

    if (isActive) {
      const activePill = document.createElement('span');
      activePill.className = 'draft-active-pill';
      activePill.textContent = 'Ativo';
      titleRow.appendChild(activePill);
    }
    infoCol.appendChild(titleRow);

    const metaRow = document.createElement('div');
    metaRow.className = 'draft-meta';

    if (draft.autor) {
      const authorSpan = document.createElement('span');
      authorSpan.textContent = `Por: ${draft.autor}`;
      metaRow.appendChild(authorSpan);
    }

    const versosCount = (draft.texto || '')
      .split('\n')
      .filter((v) => v.trim() && !v.trim().startsWith('#') && !v.trim().startsWith('%%')).length;
    const versosSpan = document.createElement('span');
    versosSpan.textContent = `${versosCount} verso(s)`;
    metaRow.appendChild(versosSpan);

    const versoesSpan = document.createElement('span');
    const totalVersoes = Array.isArray(draft.versoes) ? draft.versoes.length : 0;
    versoesSpan.textContent = `${totalVersoes} versão(ões)`;
    metaRow.appendChild(versoesSpan);

    if (draft.atualizadoEm) {
      const dateSpan = document.createElement('span');
      try {
        const d = new Date(draft.atualizadoEm);
        dateSpan.textContent = `${d.toLocaleDateString('pt-BR')} ${d.toLocaleTimeString('pt-BR', { hour: '2-digit', minute: '2-digit' })}`;
      } catch {
        dateSpan.textContent = 'data desconhecida';
      }
      metaRow.appendChild(dateSpan);
    }
    infoCol.appendChild(metaRow);

    const actionsCol = document.createElement('div');
    actionsCol.className = 'draft-actions';

    if (!isActive) {
      const btnAbrir = document.createElement('button');
      btnAbrir.className = 'btn-draft-action';
      btnAbrir.title = 'Carregar este rascunho no laboratório';
      btnAbrir.textContent = 'Abrir';
      btnAbrir.addEventListener('click', () => {
        carregarRascunhoPorId(draft.id);
        fecharModalRascunhos();
      });
      actionsCol.appendChild(btnAbrir);
    }

    const btnHistorico = document.createElement('button');
    btnHistorico.className = 'btn-draft-action';
    btnHistorico.title = 'Ver histórico de versões com diff verso a verso';
    btnHistorico.textContent = 'Histórico';
    btnHistorico.addEventListener('click', () => abrirHistorico(draft.id));
    actionsCol.appendChild(btnHistorico);

    const btnDuplicar = document.createElement('button');
    btnDuplicar.className = 'btn-draft-action';
    btnDuplicar.title = 'Criar uma cópia deste rascunho';
    btnDuplicar.textContent = 'Duplicar';
    btnDuplicar.addEventListener('click', () => duplicarRascunho(draft.id));
    actionsCol.appendChild(btnDuplicar);

    const btnRenomear = document.createElement('button');
    btnRenomear.className = 'btn-draft-action';
    btnRenomear.title = 'Renomear este rascunho';
    btnRenomear.textContent = 'Renomear';
    btnRenomear.addEventListener('click', () => {
      const novoNome = prompt('Novo título para o rascunho:', draft.titulo || '');
      if (novoNome !== null && novoNome.trim() !== '') {
        renomearRascunho(draft.id, novoNome.trim());
      }
    });
    actionsCol.appendChild(btnRenomear);

    const btnExcluir = document.createElement('button');
    btnExcluir.className = 'btn-draft-action btn-draft-delete';
    btnExcluir.title = 'Excluir permanentemente este rascunho';
    btnExcluir.textContent = 'Excluir';
    btnExcluir.addEventListener('click', () => excluirRascunho(draft.id));
    actionsCol.appendChild(btnExcluir);

    item.appendChild(infoCol);
    item.appendChild(actionsCol);
    listaRascunhos.appendChild(item);
  });
}

// Prosa didática dos metros com fonte única, casada pelo código
// estável metro.codigo do contrato (nunca por substring do rótulo).
// A prosa de forma e de rimas vem do próprio contrato
// (forma.descricao e rimas.pares[].explicacao_prosa).
const DESCRICOES_METRO = {
  monossilabo: 'Verso monossílabo: constituído de uma única sílaba poética, com forte impacto conciso e expressivo.',
  dissilabo: 'Verso dissílabo: duas sílabas poéticas, de andamento acelerado, ágil e ritmado.',
  trissilabo: 'Verso trissílabo: três sílabas métricas, conferindo movimento ligeiro e cantabile.',
  tetrassilabo: 'Verso tetrassílabo: quatro sílabas, recorrente em trovas breves, cantigas e parlendas infantis.',
  pentassilabo: 'Pentassílabo: metro de cinco sílabas poéticas, tradicional nas cantigas medievais e na poesia popular ibérica.',
  redondilha_menor: 'Redondilha Menor (pentassílabo): metro clássico de cinco sílabas poéticas, tradicional nas cantigas medievais e na poesia popular ibérica.',
  hexassilabo: 'Hexassílabo (ou Heróico Quebrado): metro de seis sílabas métricas, empregado como meia-estrofe ou quebra lírica.',
  heptassilabo: 'Heptassílabo: verso de sete sílabas poéticas, de ritmo natural de fala e declamação.',
  redondilha_maior: 'Redondilha Maior (heptassílabo): o metro mais consagrado e espontâneo da poesia em língua portuguesa, com ritmo natural de fala e declamação.',
  octossilabo: 'Octossílabo: verso de oito sílabas poéticas, de cadência firme e narrativa, comum em romances e baladas tradicionais.',
  eneassilabo: 'Eneassílabo: verso de nove sílabas poéticas, célebre pela cadência ondulante e ritmo ternário marcante, cultuado no romantismo e simbolismo.',
  decassilabo: 'Decassílabo: metro clássico de dez sílabas poéticas com acentuação tônica terminando na 10ª sílaba.',
  decassilabo_heroico: 'Decassílabo Heróico: o metro nobre por excelência da lírica e da epopeia lusófona (Os Lusíadas), com ritmo marcado na 6ª e na 10ª sílabas métricas.',
  decassilabo_safico: 'Decassílabo Sáfico: variação clássica com ênfase nas sílabas 4, 8 e 10, conferindo tom solene, suave, melódico e grave.',
  decassilabo_martelo: 'Decassílabo Martelo: ritmo percussivo e vigoroso com acentos na 3ª, 6ª e 10ª sílabas, consagrado na poesia do repente e no cordel.',
  hendecassilabo: 'Hendecassílabo: verso solene de onze sílabas poéticas, intermediário entre o decassílabo e o alexandrino.',
  dodecassilabo: 'Dodecassílabo Geral: verso de doze sílabas poéticas com respiração ampla e cadência contínua.',
  alexandrino_classico: 'Alexandrino Clássico: dodecassílabo dividido rigorosamente em dois hemistíquios de seis sílabas (6 + 6) pela cesura medial.',
  forma_livre: 'Forma Livre ou Verso Bárbaro: metro de extensão irregular ou superior a doze sílabas, característico do versolibrismo moderno.',
};

function obterExplicacaoMetroPoetico(vData) {
  const codigo = vData.metro ? vData.metro.codigo : 'forma_livre';
  const tonicas = Array.isArray(vData.tonicas) ? vData.tonicas : [];
  const elisoes = Array.isArray(vData.silabas)
    ? vData.silabas.filter(s => s.fusao).length
    : 0;

  return {
    nome: vData.metro ? vData.metro.rotulo : `${vData.total_metricas} sílabas poéticas`,
    codigo,
    // Glifo SVG derivado do código (fonte única no WASM); o emoji de
    // metro.icone do contrato não é exibido (glifos editoriais, #43).
    icone: glifo_metro(codigo),
    totalMetricas: vData.total_metricas,
    descricao: DESCRICOES_METRO[codigo] || DESCRICOES_METRO.forma_livre,
    tonicas,
    elisoes
  };
}

function abrirModalMetroContextual(vData, verseIndex) {
  if (!modalLegenda) return;
  const body = modalLegenda.querySelector('.modal-legenda-body');
  if (!body) return;

  if (templateGeralLegendaHTML === null) {
    templateGeralLegendaHTML = body.innerHTML;
  }

  const info = obterExplicacaoMetroPoetico(vData);
  const modalTitulo = document.getElementById('modal-legenda-titulo');
  const modalSub = modalLegenda.querySelector('.modal-subtitle');

  if (modalTitulo) {
    // Ícone é marcação nossa; o nome do metro (rótulo vindo do
    // contrato) entra como nó de texto, nunca como HTML (ticket #63).
    modalTitulo.innerHTML = `<svg class="ico-svg"><use href="${info.icone}"></use></svg>`;
    modalTitulo.append(document.createTextNode(` ${info.nome}`));
  }
  if (modalSub) {
    modalSub.textContent = `Diagnóstico métrico do verso ${verseIndex + 1} (${info.totalMetricas} sílabas poéticas):`;
  }

  const tonicasTexto = info.tonicas.length > 0
    ? `Sílabas com acento métrico de intensidade: <strong>${info.tonicas.join('ª, ')}ª</strong>.`
    : 'Acentuação tônica métrica contínua.';

  const elisaoTexto = info.elisoes > 0
    ? `<li><strong>Sinalefas:</strong> ${info.elisoes} ${info.elisoes === 1 ? 'fusão vocálica (sinalefa)' : 'fusões vocálicas (sinalefas)'} unindo sílabas contíguas.</li>`
    : '';

  const cesuraTexto = vData.cesuras && vData.cesuras.length > 0
    ? `<li><strong>Cesura Clássica (‖):</strong> Respiração medial na ${vData.cesuras.map(c => c + 'ª').join(' e ')} sílaba métrica, dividindo o verso em hemistíquios harmônicos sem corte intraverbal.</li>`
    : '';

  // Castilho só é afirmado quando a config efetiva do contrato o liga.
  const castilhoLigado = ultimaAnalise && ultimaAnalise.config
    ? ultimaAnalise.config.contagem_castilho
    : chkCastilho && chkCastilho.checked;
  const contagemTexto = castilhoLigado
    ? `<li><strong>Regra de Castilho:</strong> A contagem poética trunca na última sílaba tônica (posição ${info.totalMetricas}). As sílabas átonas finais após a tônica não entram no cômputo métrico.</li>`
    : `<li><strong>Contagem integral:</strong> A regra de Castilho está desligada nesta análise; todas as sílabas fonéticas entram no cômputo métrico (${info.totalMetricas}).</li>`;

  const overrideTexto = vData.override_aplicado
    ? '<li><strong>Tônicas manuais:</strong> o esquema tônico deste verso foi definido manualmente (override do contrato).</li>'
    : '';

  body.innerHTML = `
    <div class="contextual-meter-card">
      <div class="meter-hero">
        <span class="meter-hero-icon"><svg class="ico-svg-lg"><use href="${info.icone}"></use></svg></span>
        <div class="meter-hero-text">
          <h3>${escapeHTML(info.nome)}</h3>
          <span class="meter-hero-count">${info.totalMetricas} sílabas poéticas</span>
        </div>
      </div>
      <div class="meter-prose-section">
        <h4>Tradição & Forma Lírica</h4>
        <p class="audit-prose-text">${info.descricao}</p>
      </div>
      <div class="meter-context-section">
        <h4>Contexto da Avaliação deste Verso</h4>
        <ul class="meter-context-list">
          <li><strong>Cadência e Acentos:</strong> ${tonicasTexto}</li>
          ${contagemTexto}
          ${elisaoTexto}
          ${cesuraTexto}
          ${overrideTexto}
        </ul>
      </div>
      <div class="modal-contextual-footer">
        <button type="button" class="btn-guia-atalho" id="btn-ver-legenda-completa">Ver tabela completa de metros e rimas no rodapé</button>
      </div>
    </div>
  `;

  const btnAtalho = body.querySelector('#btn-ver-legenda-completa');
  if (btnAtalho) {
    btnAtalho.addEventListener('click', () => {
      fecharModalLegenda();
      const guide = document.querySelector('.notation-guide');
      if (guide) guide.scrollIntoView({ behavior: comportamentoRolagem() });
    });
  }

  mostrarModal(modalLegenda);
  if (btnFecharModalLegenda) btnFecharModalLegenda.focus();
}

// Rótulos, glifos e o HTML da auditoria de rimas moram em
// rima-audit.js (módulo puro e testado): ROTULOS_QUALIDADE,
// ROTULOS_GRAU, rotuloQualidade, obterIcoHrefRima,
// gerarConteudoAuditoriaRima e textoBadgePar — com escape sistemático
// dos dados do poema que entram no HTML (ticket #63).

function abrirModalRimaContextual(par, qualLabel, verseIndex) {
  if (!modalLegenda) return;
  const body = modalLegenda.querySelector('.modal-legenda-body');
  if (!body) return;

  if (templateGeralLegendaHTML === null) {
    templateGeralLegendaHTML = body.innerHTML;
  }

  const modalTitulo = document.getElementById('modal-legenda-titulo');
  const modalSub = modalLegenda.querySelector('.modal-subtitle');

  if (modalTitulo) {
    const icoHref = obterIcoHrefRima(par.qualidade.codigo);
    // Ícone é marcação nossa; o rótulo (que pode cair no código cru do
    // contrato) entra como nó de texto, nunca como HTML (ticket #63).
    modalTitulo.innerHTML = `<svg class="ico-svg"><use href="${icoHref}"></use></svg>`;
    modalTitulo.append(document.createTextNode(` Rima ${qualLabel || rotuloQualidade(par)} • Verso ${verseIndex + 1}`));
  }
  if (modalSub) {
    modalSub.textContent = `Avaliação morfológica e acústica do par rimante:`;
  }

  body.innerHTML = `
    <div class="contextual-rhyme-card">
      ${gerarConteudoAuditoriaRima(par, qualLabel)}
      <div class="modal-contextual-footer" style="margin-top: 1rem;">
        <button type="button" class="btn-guia-atalho" id="btn-ver-legenda-completa-rima">Ver tabela completa de metros e rimas no rodapé</button>
      </div>
    </div>
  `;

  const btnCloseDrawer = body.querySelector('.btn-close-audit');
  if (btnCloseDrawer) btnCloseDrawer.remove();

  const btnAtalho = body.querySelector('#btn-ver-legenda-completa-rima');
  if (btnAtalho) {
    btnAtalho.addEventListener('click', () => {
      fecharModalLegenda();
      const guide = document.querySelector('.notation-guide');
      if (guide) guide.scrollIntoView({ behavior: comportamentoRolagem() });
    });
  }

  mostrarModal(modalLegenda);
  if (btnFecharModalLegenda) btnFecharModalLegenda.focus();
}

function vincularBadgeMetro(meterBadge, vData, lineNum) {
  // Badge é <button> nativo (#56): Enter/Espaço disparam o click.
  meterBadge.addEventListener('click', () => abrirModalMetroContextual(vData, lineNum - 1));
}

function vincularBadgeRima(rhymeBadge, vData, lineNum, webData) {
  let matchingPair = null;
  if (webData && webData.rimas && Array.isArray(webData.rimas.pares)) {
    matchingPair = webData.rimas.pares.find(
      p => p.versos[0] === lineNum || p.versos[1] === lineNum,
    ) || null;
  }

  const handler = () => {
    if (matchingPair) {
      activeRhymePair = { versos: matchingPair.versos };
      highlightActiveRhymeVerses();
      abrirModalRimaContextual(matchingPair, rotuloQualidade(matchingPair), lineNum - 1);
    } else {
      abrirModalLegenda();
    }
  };

  // Badge é <button> nativo (#56): Enter/Espaço disparam o click.
  rhymeBadge.addEventListener('click', handler);
}

function configurarEventosModais() {
  // Event Listeners para Modal de Exemplos
  if (btnAbrirExemplos) btnAbrirExemplos.addEventListener('click', abrirModal);
  if (btnFecharModal) btnFecharModal.addEventListener('click', fecharModal);
  if (btnFecharModalBottom) btnFecharModalBottom.addEventListener('click', fecharModal);
  if (modalExemplos) {
    modalExemplos.addEventListener('click', (e) => {
      if (e.target === modalExemplos) fecharModal();
    });
  }

  // Event Listeners para Modal de Legenda
  if (btnFecharModalLegenda) btnFecharModalLegenda.addEventListener('click', fecharModalLegenda);
  if (btnFecharModalLegendaBottom) btnFecharModalLegendaBottom.addEventListener('click', fecharModalLegenda);
  if (modalLegenda) {
    modalLegenda.addEventListener('click', (e) => {
      if (e.target === modalLegenda) fecharModalLegenda();
    });
  }

  // Event Listeners para Modal de Exportação de Card (Ticket #35)
  if (btnExportarCard) btnExportarCard.addEventListener('click', abrirModalExportar);
  if (btnFecharModalExportar) btnFecharModalExportar.addEventListener('click', fecharModalExportar);
  if (btnFecharModalExportarBottom) btnFecharModalExportarBottom.addEventListener('click', fecharModalExportar);
  if (modalExportar) {
    modalExportar.addEventListener('click', (e) => {
      if (e.target === modalExportar) fecharModalExportar();
    });
  }
  if (selectCardTema) selectCardTema.addEventListener('change', atualizarCardPreview);
  if (selectCardEscopo) selectCardEscopo.addEventListener('change', atualizarCardPreview);
  if (chkCardMetricas) chkCardMetricas.addEventListener('change', atualizarCardPreview);
  if (btnExportPng) btnExportPng.addEventListener('click', baixarCardPNG);
  if (btnExportSvg) btnExportSvg.addEventListener('click', baixarCardSVG);
  if (btnCopyCard) btnCopyCard.addEventListener('click', copiarCardImagem);
  if (btnExportTypst) btnExportTypst.addEventListener('click', baixarDocumentoTypst);

  // Event Listeners para Modal de Gerenciamento de Rascunhos (Ticket #34)
  if (btnAbrirRascunhos) btnAbrirRascunhos.addEventListener('click', abrirModalRascunhos);
  if (btnFecharModalRascunhos) btnFecharModalRascunhos.addEventListener('click', fecharModalRascunhos);
  if (btnFecharModalRascunhosBottom) btnFecharModalRascunhosBottom.addEventListener('click', fecharModalRascunhos);
  if (modalRascunhos) {
    modalRascunhos.addEventListener('click', (e) => {
      if (e.target === modalRascunhos) fecharModalRascunhos();
    });
  }
  if (btnNovoRascunho) {
    btnNovoRascunho.addEventListener('click', () => {
      criarNovoRascunho();
      fecharModalRascunhos();
    });
  }
  if (btnExportarRascunhosJson) {
    btnExportarRascunhosJson.addEventListener('click', exportarRascunhosJSON);
  }
  if (inputImportarRascunhosJson) {
    inputImportarRascunhosJson.addEventListener('change', (e) => {
      const file = e.target.files && e.target.files[0];
      if (file) {
        importarRascunhosJSON(file);
        e.target.value = '';
      }
    });
  }

  // Modal de histórico de versões e aviso de armazenamento (Ticket #52)
  const modalHistorico = document.getElementById('modal-historico');
  const btnFecharHistorico = document.getElementById('btn-fechar-modal-historico');
  const btnFecharHistoricoBottom = document.getElementById('btn-fechar-modal-historico-bottom');
  const btnGuardarVersaoHistorico = document.getElementById('btn-guardar-versao-historico');
  if (btnFecharHistorico) btnFecharHistorico.addEventListener('click', fecharHistorico);
  if (btnFecharHistoricoBottom) btnFecharHistoricoBottom.addEventListener('click', fecharHistorico);
  if (modalHistorico) {
    modalHistorico.addEventListener('click', (e) => {
      if (e.target === modalHistorico) fecharHistorico();
    });
  }
  if (btnGuardarVersaoHistorico) {
    btnGuardarVersaoHistorico.addEventListener('click', () => {
      guardarVersaoManual();
      renderizarHistorico();
    });
  }
  const btnAvisoBruto = document.getElementById('btn-aviso-baixar-bruto');
  if (btnAvisoBruto) {
    btnAvisoBruto.addEventListener('click', () => {
      // Quarentena (ticket #64): baixa os itens preservados em JSON.
      // Modo protegido: baixa o blob corrompido bruto, como antes.
      const emQuarentena = !loja.protegido && loja.quarentena.length > 0;
      const conteudo = emQuarentena
        ? JSON.stringify(loja.quarentena, null, 2)
        : loja.blobCorrompido || '';
      const blob = new Blob([conteudo], { type: 'text/plain;charset=utf-8' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = emQuarentena ? 'lirica-itens-quarentena.json' : 'lirica-dados-corrompidos-brutos.txt';
      a.click();
      URL.revokeObjectURL(url);
    });
  }
  const btnAvisoDescartar = document.getElementById('btn-aviso-descartar');
  if (btnAvisoDescartar) {
    btnAvisoDescartar.addEventListener('click', () => {
      if (!loja.protegido && loja.quarentena.length > 0) {
        // Descarte só da quarentena (ticket #64): os rascunhos bons ficam.
        if (!confirm('Descartar os itens preservados em quarentena? Eles não poderão ser recuperados. Baixe-os antes se quiser guardar.')) return;
        loja.descartarQuarentena();
        mostrarAvisoArmazenamento();
        return;
      }
      if (!confirm('Descartar os dados corrompidos e recomeçar? Baixe os dados brutos antes se quiser tentar recuperar.')) return;
      const estadoTela = estadoAtualDaTela();
      const textoExemploTela = `# ${EXEMPLO_PADRAO.titulo}\n## ${EXEMPLO_PADRAO.autor}\n\n${EXEMPLO_PADRAO.texto}`;
      loja.descartarCorrompido();
      const { rascunho } = loja.carregarExemplo(
        EXEMPLO_PADRAO,
        estadoTela.texto === textoExemploTela ? null : estadoTela,
        {
          configuracao: capturarConfiguracao(),
          versaoMotor: versaoMotorAtual,
        },
      );
      aplicarRascunhoNaTela(rascunho);
      renderizarListaRascunhos();
    });
  }
  const btnAvisoBackup = document.getElementById('btn-aviso-exportar-backup');
  if (btnAvisoBackup) btnAvisoBackup.addEventListener('click', exportarRascunhosJSON);

  // Atalhos de abertura rápida no rodapé
  const btnAbrirGuiaCompleto = document.getElementById('btn-abrir-guia-completo');
  if (btnAbrirGuiaCompleto) {
    btnAbrirGuiaCompleto.addEventListener('click', abrirModalLegenda);
  }
  document.querySelectorAll('.guide-icons-row .icon-tag, .guide-legend .guide-item').forEach(el => {
    el.style.cursor = 'pointer';
    el.addEventListener('click', abrirModalLegenda);
    // Legenda operável por teclado (ticket #56): os itens clicáveis
    // do guia também respondem a Enter/Espaço com foco visível.
    el.setAttribute('tabindex', '0');
    el.setAttribute('role', 'button');
    el.setAttribute('aria-label', 'Abrir guia completo de notação');
    el.addEventListener('keydown', (e) => {
      if (e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        abrirModalLegenda();
      }
    });
  });
}

function renderExemplosGrid(filtro = '') {
  if (!gridExemplos) return;
  gridExemplos.innerHTML = '';

  const filtrados = exemplos.filter(ex => {
    if (!filtro) return true;
    return ex.titulo.toLowerCase().includes(filtro) ||
           ex.autor.toLowerCase().includes(filtro) ||
           (ex.genero && ex.genero.toLowerCase().includes(filtro)) ||
           (ex.texto && ex.texto.toLowerCase().includes(filtro));
  });

  if (filtrados.length === 0) {
    // O filtro é texto digitado pela usuária: entra via textContent,
    // nunca interpolado em innerHTML (ticket #63).
    const vazioEl = document.createElement('div');
    vazioEl.style.cssText = 'grid-column: 1 / -1; text-align: center; color: var(--text-muted); padding: 2.5rem 1rem;';
    vazioEl.append('Nenhum exemplo poético encontrado para "');
    const filtroEl = document.createElement('strong');
    filtroEl.textContent = filtro;
    vazioEl.append(filtroEl, '".');
    gridExemplos.appendChild(vazioEl);
    return;
  }

  filtrados.forEach(ex => {
    const card = document.createElement('button');
    card.type = 'button';
    card.className = 'exemplo-card';
    card.setAttribute('aria-label', `Carregar ${ex.titulo} de ${ex.autor}`);

    const header = document.createElement('div');
    header.className = 'exemplo-card-header';

    const title = document.createElement('div');
    title.className = 'exemplo-card-title';
    title.textContent = ex.titulo;
    header.appendChild(title);

    if (ex.genero) {
      const badge = document.createElement('span');
      badge.className = 'exemplo-card-badge';
      badge.textContent = ex.genero;
      header.appendChild(badge);
    }

    const autor = document.createElement('div');
    autor.className = 'exemplo-card-autor';
    autor.textContent = ex.autor;

    const preview = document.createElement('div');
    preview.className = 'exemplo-card-preview';
    const lines = ex.texto.split('\n').filter(l => l.trim().length > 0).slice(0, 3);
    preview.textContent = lines.join('\n');

    card.appendChild(header);
    card.appendChild(autor);
    card.appendChild(preview);

    card.addEventListener('click', () => {
      carregarPoema(ex.texto, ex.titulo, ex.autor);
      fecharModal();
    });

    gridExemplos.appendChild(card);
  });
}

function carregarPoema(texto, titulo = '', autor = '') {
  // Grava o texto atual antes e carrega o exemplo como cópia em
  // rascunho novo: editar o exemplo nunca sobrescreve o poema anterior.
  const { rascunho } = loja.carregarExemplo(
    { titulo, autor, texto },
    estadoAtualDaTela(),
    { configuracao: capturarConfiguracao(), versaoMotor: versaoMotorAtual },
  );
  aplicarRascunhoNaTela(rascunho);
  renderizarListaRascunhos();
}

function extrairMetadadosMarkdown(allLines) {
  let titulo = '';
  let autor = '';
  const poemLines = [];

  for (const l of allLines) {
    const trimmed = l.trim();
    if (trimmed.startsWith('%%')) continue;
    if (trimmed.startsWith('# ')) {
      titulo = trimmed.slice(2).trim();
    } else if (trimmed.startsWith('## ')) {
      autor = trimmed.slice(3).trim();
    } else if (trimmed.startsWith('#') && !trimmed.startsWith('##')) {
      titulo = trimmed.replace(/^#+/, '').trim();
    } else if (trimmed.startsWith('##')) {
      autor = trimmed.replace(/^#+/, '').trim();
    } else {
      poemLines.push(l);
    }
  }

  while (poemLines.length > 0 && poemLines[0].trim() === '') {
    poemLines.shift();
  }

  return { titulo, autor, verses: poemLines.length > 0 ? poemLines : [''] };
}

function limparLaboratorio() {
  // Limpar arquiva o poema atual nos rascunhos e começa em branco,
  // com desfazer. Nada some em silêncio.
  const { arquivado, branco } = loja.limpar(estadoAtualDaTela(), {
    configuracao: capturarConfiguracao(),
  });
  aplicarRascunhoNaTela(branco);
  renderizarListaRascunhos();
  if (arquivado) {
    mostrarToastDesfazer(`Laboratório limpo. "${arquivado.titulo}" ficou guardado nos rascunhos.`, () => {
      const restaurado = loja.desfazerLimpar({ arquivado, branco });
      if (restaurado) aplicarRascunhoNaTela(restaurado);
      renderizarListaRascunhos();
    });
  }
}

async function main() {
  // Bootstrap de rascunhos (Ticket #52): exemplo só com armazenamento
  // vazio; com rascunhos, o mais recente; marcador pós-exclusão impede
  // o exemplo de voltar; blob corrompido não é sobrescrito.
  const boot = loja.carregar();
  let exemploPendenteVersaoMotor = false;
  if (boot.acao === 'rascunho') {
    aplicarRascunhoNaTela(boot.rascunho, false);
  } else if (boot.acao === 'exemplo') {
    const { rascunho } = loja.carregarExemplo(EXEMPLO_PADRAO, null, {
      configuracao: capturarConfiguracao(),
      versaoMotor: versaoMotorAtual,
    });
    aplicarRascunhoNaTela(rascunho, false);
    exemploPendenteVersaoMotor = true;
  } else if (boot.acao === 'corrompido') {
    // Mostra o exemplo só nesta tela, sem gravar por cima do blob.
    if (inputTitulo) inputTitulo.value = EXEMPLO_PADRAO.titulo;
    if (inputAutor) inputAutor.value = EXEMPLO_PADRAO.autor;
    verses = EXEMPLO_PADRAO.texto.split('\n');
    isDirty = false;
  } else {
    aplicarRascunhoNaTela(null, false);
  }
  mostrarAvisoArmazenamento();
  indicadorConformeLoja();

  try {
    await init('./pkg/lirica_bg.wasm?v=0.1.8');
  } catch (err) {
    console.error('Falha ao inicializar WebAssembly do Lírica:', err);
    if (formDesc) {
      formDesc.textContent = 'Erro ao carregar o motor WebAssembly. Verifique a conexão e recarregue a página.';
      formDesc.style.color = 'var(--accent-red)';
    }
    return;
  }

  // Rodapé mostra a versão do Lírica (interface); o histórico registra
  // a versão do motor joaju-lirica (engine_version do contrato).
  try {
    const v = versao();
    versaoMotorAtual = versao_motor();
    if (lblVersao) {
      lblVersao.textContent = v.startsWith('v') ? v : `v${v}`;
    }
    if (exemploPendenteVersaoMotor && loja.ativo()) {
      for (const versaoHistorico of loja.ativo().versoes) {
        if (versaoHistorico.versaoMotor === 'desconhecida') versaoHistorico.versaoMotor = versaoMotorAtual;
      }
      loja.persistir();
    }
  } catch (e) {
    console.error('Erro de versão:', e);
  }

  // Biblioteca de exemplos do modal (o exemplo padrão do bootstrap é
  // EXEMPLO_PADRAO, isolado em exemplo-padrao.js).
  //
  // Restante do ticket #53: a galeria lista o corpus canônico inteiro
  // (67 poemas) a partir de gabarito.json — o mesmo arquivo que a
  // página do gabarito consome e que o teste de sincronização confere
  // byte a byte contra o corpus do joaju-lirica. Fonte única: nada de
  // lista hardcoded paralela no modal. O mapeamento gabarito ->
  // exemplo mora no módulo puro exemplos-corpus.js (testável); a
  // época do corpus vira o selo "gênero" do cartão. Licenciamento: o
  // corpus do gabarito já é o conjunto auditado para vitrine pública
  // (autores com direito vigente ficaram fora dele no joaju-lirica).
  try {
    const resposta = await fetch('gabarito.json');
    if (!resposta.ok) throw new Error(`gabarito.json respondeu ${resposta.status}`);
    exemplos = mapearCorpusParaExemplos(await resposta.json());
    renderExemplosGrid('');
  } catch (e) {
    console.error('Erro ao carregar exemplos:', e);
  }

  // Poema vindo de outra página (ex.: docs/gabarito.html): entra como
  // rascunho novo, arquivando o atual antes. Nunca sobrescreve a tela.
  try {
    const customPoemJson = sessionStorage.getItem('lirica_custom_poem');
    if (customPoemJson) {
      sessionStorage.removeItem('lirica_custom_poem');
      const customPoem = JSON.parse(customPoemJson);
      if (customPoem && customPoem.texto) {
        const titulo = customPoem.titulo || '';
        const autor = customPoem.autor || '';
        const cabecalho = [titulo ? `# ${titulo}` : '', autor ? `## ${autor}` : '']
          .filter(Boolean)
          .join('\n');
        const texto = cabecalho && !customPoem.texto.trimStart().startsWith('#')
          ? `${cabecalho}\n\n${customPoem.texto}`
          : customPoem.texto;
        const novo = loja.criarRascunho({
          titulo: titulo || 'Poema importado',
          autor,
          texto,
          origem: 'usuario',
          configuracao: capturarConfiguracao(),
          versaoMotor: versaoMotorAtual,
          versaoOrigem: 'manual',
          atual: estadoAtualDaTela(),
        });
        aplicarRascunhoNaTela(novo, false);
      }
    }
  } catch (e) {
    console.warn('Erro ao carregar poema de sessionStorage:', e);
  }

  // Configuração dos modais (Exemplos, Legendas, Exportar, Rascunhos)
  configurarEventosModais();
  atualizarBadgeContadorRascunhos();

  window.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') {
      if (modalExemplos && !modalExemplos.hidden) fecharModal();
      if (modalLegenda && !modalLegenda.hidden) fecharModalLegenda();
      if (modalExportar && !modalExportar.hidden) fecharModalExportar();
      if (modalRascunhos && !modalRascunhos.hidden) fecharModalRascunhos();
      const modalHistorico = document.getElementById('modal-historico');
      if (modalHistorico && !modalHistorico.hidden) fecharHistorico();
    }
  });
  if (inputBuscaExemplos) {
    inputBuscaExemplos.addEventListener('input', (e) => {
      renderExemplosGrid(e.target.value.toLowerCase().trim());
    });
  }

  // Botões de Limpeza
  if (btnHeaderLimpar) btnHeaderLimpar.addEventListener('click', limparLaboratorio);
  if (btnLimpar) btnLimpar.addEventListener('click', limparLaboratorio);

  const aoMudarConfiguracao = () => {
    renderWorkspace();
    agendarSalvamentoRascunho();
  };
  selectModo.addEventListener('change', aoMudarConfiguracao);
  chkCastilho.addEventListener('change', aoMudarConfiguracao);
  chkPontuacao.addEventListener('change', aoMudarConfiguracao);
  chkDierese.addEventListener('change', aoMudarConfiguracao);
  chkRima.addEventListener('change', aoMudarConfiguracao);
  if (inputMetroAlvo) inputMetroAlvo.addEventListener('input', aoMudarConfiguracao);

  const btnGuardarVersao = document.getElementById('btn-guardar-versao');
  if (btnGuardarVersao) btnGuardarVersao.addEventListener('click', guardarVersaoManual);

  btnAddVerso.addEventListener('click', () => {
    verses.push('');
    salvarRascunhoImediato();
    renderWorkspace();
    focusVerse(verses.length - 1);
  });

  if (btnAddEstrofe) {
    btnAddEstrofe.addEventListener('click', () => {
      if (verses.length > 0 && verses[verses.length - 1] !== '') {
        verses.push('');
      }
      verses.push('');
      salvarRascunhoImediato();
      renderWorkspace();
      focusVerse(verses.length - 1);
    });
  }

  // Listeners de Título e Autor (Ticket #24)
  if (inputTitulo) {
    inputTitulo.addEventListener('input', () => {
      isDirty = true;
      agendarSalvamentoRascunho();
    });
  }
  if (inputAutor) {
    inputAutor.addEventListener('input', () => {
      isDirty = true;
      agendarSalvamentoRascunho();
    });
  }

  btnToggleRaw.addEventListener('click', toggleRawEditor);

  btnApplyRaw.addEventListener('click', () => {
    const rawVal = rawTextarea.value;
    const meta = extrairMetadadosMarkdown(rawVal.split('\n'));

    if (inputTitulo) inputTitulo.value = meta.titulo;
    if (inputAutor) inputAutor.value = meta.autor;
    verses = meta.verses;

    isDirty = true;
    salvarRascunhoImediato();
    rawEditorBox.style.display = 'none';
    btnToggleRaw.textContent = 'Modo Texto Livre';
    renderWorkspace();
  });

  btnCopiar.addEventListener('click', copiarAnalise);

  renderWorkspace();
}

function toggleRawEditor() {
  if (rawEditorBox.style.display === 'none') {
    rawTextarea.value = getFullText();
    rawEditorBox.style.display = 'flex';
    btnToggleRaw.textContent = 'Fechar Texto Livre';
    rawTextarea.focus();
  } else {
    rawEditorBox.style.display = 'none';
    btnToggleRaw.textContent = 'Modo Texto Livre';
  }
}

function getFullText() {
  const parts = [];
  const tit = inputTitulo ? inputTitulo.value.trim() : '';
  const aut = inputAutor ? inputAutor.value.trim() : '';
  if (tit) parts.push(`# ${tit}`);
  if (aut) parts.push(`## ${aut}`);
  if (parts.length > 0) parts.push('');
  return parts.concat(verses).join('\n');
}

function updateStats(webData) {
  const nonEmptyVerses = verses.filter(v => v.trim().length > 0);
  const count = nonEmptyVerses.length;
  counterVersos.textContent = `${count} ${count === 1 ? 'verso' : 'versos'}`;

  // Stanzas count
  if (webData && Array.isArray(webData.estrofes) && webData.estrofes.length > 1) {
    if (counterEstrofes) {
      counterEstrofes.style.display = 'inline-block';
      counterEstrofes.textContent = `${webData.estrofes.length} estrofes`;
    }
  } else if (counterEstrofes) {
    counterEstrofes.style.display = 'none';
  }

  // Rhyme Badge in toolbar: esquema por estrofe (schema 1.1), com as
  // letras reiniciando em A a cada estrofe; o esquema contínuo do
  // poema inteiro continua no card de rimas. '-' é verso sem
  // terminação extraível, como veio do contrato.
  const esquema = webData ? webData.esquema_rima : null;
  const porEstrofe = webData && Array.isArray(webData.esquema_rima_por_estrofe)
    ? webData.esquema_rima_por_estrofe
    : [];
  if (chkRima.checked && esquema) {
    schemeBadge.textContent = porEstrofe.length > 1
      ? `Rima por estrofe: ${porEstrofe.join(' / ')}`
      : `Rima: ${esquema}`;
    schemeBadge.title = `Esquema contínuo do poema: ${esquema}` +
      (porEstrofe.length > 0 ? ` · por estrofe: ${porEstrofe.join(' / ')}` : '');
    schemeBadge.style.display = 'inline-block';
  } else {
    schemeBadge.style.display = 'none';
  }

  // Status do metro-alvo (schema 1.2): lido de versos[].selecao e dos
  // avisos, sem recalcular nada aqui.
  const statusAlvoEl = document.getElementById('metro-alvo-status');
  if (statusAlvoEl) {
    const alvo = webData && webData.config ? webData.config.metro_alvo : null;
    if (!alvo || !webData || !Array.isArray(webData.versos) || webData.versos.length === 0) {
      statusAlvoEl.textContent = '';
    } else if ((webData.avisos || []).some(a => a.codigo === 'metro_alvo_desconhecido')) {
      statusAlvoEl.textContent = `Metro-alvo "${alvo}" não reconhecido pelo motor; leitura padrão mantida.`;
    } else {
      const atingidos = webData.versos.filter(v => v.selecao && v.selecao.alvo_atingido === true).length;
      const total = webData.versos.length;
      statusAlvoEl.textContent = atingidos === total
        ? `Alvo ${alvo}: atingido em todos os ${total} versos.`
        : `Alvo ${alvo}: atingido em ${atingidos} de ${total} versos; nos demais, a leitura padrão foi mantida.`;
    }
  }

  // Avisos do contrato (ex.: numero_ignorado): o que o motor não pôde
  // honrar aparece na tela, sem descarte silencioso.
  const avisosEl = document.getElementById('avisos-contrato');
  if (avisosEl) {
    const avisos = webData && Array.isArray(webData.avisos) ? webData.avisos : [];
    if (avisos.length > 0) {
      avisosEl.hidden = false;
      avisosEl.textContent = avisos
        .map(a => `${a.verso ? `Verso ${a.verso}: ` : ''}${a.mensagem}`)
        .join(' ');
    } else {
      avisosEl.hidden = true;
      avisosEl.textContent = '';
    }
  }

  // Top Dashboard: Poetic Form Card (forma.codigo do contrato).
  // Com erro de análise, o cartão mostra a falha — nunca o padrão
  // "Forma Livre 100%", que apresentaria erro como resultado (#55).
  if (erroAnaliseAtual) {
    formName.textContent = 'Erro de análise';
    formScoreBadge.textContent = '—';
    formScoreBadge.className = 'score-badge low';
    formDesc.textContent = `O motor não conseguiu analisar o texto (${erroAnaliseAtual.codigo}): ${erroAnaliseAtual.mensagem || ''}`;
    formStructureTag.textContent = 'Estrutura: —';
    formPatternTag.textContent = 'Corrija o texto e a análise volta';
    formAlerts.style.display = 'none';
    formIcon.textContent = '❦';
    anunciarResumoEscansao(`Erro de análise: ${erroAnaliseAtual.mensagem || erroAnaliseAtual.codigo}`);
  } else if (webData && webData.forma) {
    const forma = webData.forma;
    anunciarResumoEscansao(`Escansão atualizada: ${forma.nome}, ${count} versos.`);
    formName.textContent = forma.nome;
    formScoreBadge.textContent = `${forma.confianca_percentual}%`;
    formScoreBadge.className = 'score-badge ' + (forma.confianca_percentual >= 85 ? 'high' : forma.confianca_percentual >= 70 ? 'medium' : 'low');
    formDesc.textContent = forma.descricao;
    formStructureTag.textContent = `Estrutura: ${forma.estrutura_detectada}`;
    formPatternTag.textContent = `Padrão: ${forma.padrao_esperado}`;

    formIcon.textContent = '❦';

    if (forma.observacoes && forma.observacoes.length > 0) {
      // Observações vêm do contrato (prosa do motor sobre o poema):
      // entram como texto, uma div por observação (ticket #63).
      formAlerts.innerHTML = '';
      forma.observacoes.forEach(o => {
        const obsEl = document.createElement('div');
        obsEl.textContent = o;
        formAlerts.appendChild(obsEl);
      });
      formAlerts.style.display = 'flex';
    } else {
      formAlerts.style.display = 'none';
    }
  } else {
    anunciarResumoEscansao(`Escansão atualizada: forma livre, ${count} versos.`);
    formName.textContent = 'Forma Livre';
    formScoreBadge.textContent = '100%';
    formScoreBadge.className = 'score-badge high';
    formDesc.textContent = 'Composição sem forma fixa estrita catalogada.';
    formStructureTag.textContent = `Estrutura: ${count} versos`;
    formPatternTag.textContent = 'Ritmo e métrica livres';
    formAlerts.style.display = 'none';
    formIcon.textContent = '❦';
  }

  // Top Dashboard: Rhyme Card (rimas.avaliacao do contrato)
  if (webData && webData.rimas && webData.rimas.avaliacao && chkRima.checked) {
    const ar = webData.rimas.avaliacao;
    rhymeSchemeTitle.textContent = ar.esquema ? `Rima: ${ar.esquema}` : 'Sem Rimas';
    rhymePurityBadge.textContent = ar.pureza_acustica;

    let morfResumo = '';
    if (Array.isArray(webData.rimas.pares) && webData.rimas.pares.length > 0) {
      let ricas = 0, pobres = 0, cliches = 0, provaveis = 0, toantes = 0, identicas = 0, mesmaRaiz = 0, semRima = 0;
      webData.rimas.pares.forEach(p => {
        if (p.qualidade.codigo === 'rica') ricas++;
        else if (p.qualidade.codigo === 'pobre') pobres++;
        else if (p.qualidade.codigo === 'toante') toantes++;
        else if (p.qualidade.codigo === 'identica') identicas++;
        else if (p.qualidade.codigo === 'mesma_raiz') mesmaRaiz++;
        else if (p.qualidade.codigo === 'sem_rima') semRima++;
        else if (p.qualidade.grau === 'provavel') provaveis++;
        if (p.eh_cliche) cliches++;
      });
      const parts = [];
      if (ricas > 0) parts.push(`${ricas} Rica${ricas > 1 ? 's' : ''}`);
      if (pobres > 0) parts.push(`${pobres} Pobre${pobres > 1 ? 's' : ''}`);
      if (toantes > 0) parts.push(`${toantes} Toante${toantes > 1 ? 's' : ''}`);
      if (identicas > 0) parts.push(`${identicas} Idêntica${identicas > 1 ? 's' : ''}`);
      if (mesmaRaiz > 0) parts.push(`${mesmaRaiz} Mesma raiz`);
      if (semRima > 0) parts.push(`${semRima} Sem rima`);
      if (provaveis > 0) parts.push(`${provaveis} Provável`);
      if (cliches > 0) parts.push(`${cliches} Clichê${cliches > 1 ? 's' : ''}`);
      if (parts.length > 0) {
        morfResumo = ` • ${parts.join(', ')}`;
      }
    }

    // Esquema por estrofe e assonante (schema 1.1): o assonante só
    // aparece quando difere do consoante, para não repetir o mesmo.
    let esquemasTexto = '';
    const porEstrofe = Array.isArray(webData.esquema_rima_por_estrofe)
      ? webData.esquema_rima_por_estrofe : [];
    const assonante = Array.isArray(webData.esquema_assonante_por_estrofe)
      ? webData.esquema_assonante_por_estrofe : [];
    if (porEstrofe.length > 0) {
      esquemasTexto = ` • Por estrofe: ${porEstrofe.join(' / ')}`;
      if (assonante.length > 0 && assonante.join('/') !== porEstrofe.join('/')) {
        esquemasTexto += ` • Assonante: ${assonante.join(' / ')}`;
      }
    }
    rhymeDispositionDesc.textContent = `${ar.tipo_disposicao}${morfResumo}${esquemasTexto}`;
    rhymePercentTag.textContent = `${ar.percentual_rimado}% Versos Rimados`;
  } else {
    rhymeSchemeTitle.textContent = 'Rima: --';
    rhymePurityBadge.textContent = 'Desativada';
    rhymeDispositionDesc.textContent = 'Análise de rimas desativada ou sem versos.';
    rhymePercentTag.textContent = '0% Versos Rimados';
  }
}

let activeRhymePair = null;

function highlightActiveRhymeVerses() {
  const rows = versesContainer.querySelectorAll('.verse-row');
  rows.forEach(r => {
    const lineNum = parseInt(r.dataset.lineNumber, 10);
    if (activeRhymePair && (lineNum === activeRhymePair.versos[0] || lineNum === activeRhymePair.versos[1])) {
      r.classList.add('verse-highlight-rhyme');
    } else {
      r.classList.remove('verse-highlight-rhyme');
    }
  });
}

function populateStanzaHeaderBlock(block, stanzaIdx, webData, canDelete, onDelete) {
  block.innerHTML = '';

  const row = document.createElement('div');
  row.className = 'stanza-header-row';

  const left = document.createElement('div');
  left.className = 'stanza-header-left';

  const badge = document.createElement('span');
  badge.className = 'stanza-badge';
  badge.innerHTML = `❦ Estrofe ${stanzaIdx + 1}`;
  left.appendChild(badge);

  // Esquema de rimas desta estrofe (schema 1.1): letras reiniciam em
  // A; '-' é verso sem terminação extraível. O assonante só entra
  // quando difere do consoante.
  const estrofeDados = webData && Array.isArray(webData.estrofes)
    ? webData.estrofes[stanzaIdx] : null;
  const esquemaEstrofe = estrofeDados && estrofeDados.esquema_rima
    ? estrofeDados.esquema_rima
    : (webData && Array.isArray(webData.esquema_rima_por_estrofe)
      ? webData.esquema_rima_por_estrofe[stanzaIdx] : null);
  const esquemaAssonante = estrofeDados && estrofeDados.esquema_assonante
    ? estrofeDados.esquema_assonante
    : (webData && Array.isArray(webData.esquema_assonante_por_estrofe)
      ? webData.esquema_assonante_por_estrofe[stanzaIdx] : null);
  if (esquemaEstrofe) {
    const esquemaEl = document.createElement('span');
    esquemaEl.className = 'stanza-esquema';
    esquemaEl.textContent = esquemaAssonante && esquemaAssonante !== esquemaEstrofe
      ? `Rimas: ${esquemaEstrofe} · assonante: ${esquemaAssonante}`
      : `Rimas: ${esquemaEstrofe}`;
    esquemaEl.title = 'Esquema de rimas da estrofe (letras reiniciam em A a cada estrofe; "-" é verso sem terminação extraível)' +
      (esquemaAssonante && esquemaAssonante !== esquemaEstrofe
        ? '; o assonante agrupa versos que só compartilham as vogais a partir da tônica'
        : '');
    left.appendChild(esquemaEl);
  }

  const drawer = document.createElement('div');
  drawer.className = 'stanza-audit-drawer';
  drawer.style.display = 'none';

  const paresEstrofe = webData && webData.rimas && Array.isArray(webData.rimas.pares)
    ? webData.rimas.pares.filter(p => p.estrofe === stanzaIdx)
    : [];

  if (
    activeRhymePair &&
    activeRhymePair.stanzaIdx === stanzaIdx &&
    !paresEstrofe[activeRhymePair.pairIdx]
  ) {
    activeRhymePair = null;
  }

  if (paresEstrofe.length > 0) {
    const strip = document.createElement('div');
    strip.className = 'stanza-rhyme-strip';

    paresEstrofe.forEach((par, pIdx) => {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'rhyme-pair-badge';

      let qualityClass = 'quality-pobre';
      const icoHref = obterIcoHrefRima(par.qualidade.codigo);
      const icon = `<svg class="ico-svg"><use href="${icoHref}"></use></svg> `;
      let qualLabel = rotuloQualidade(par);

      switch (par.qualidade.codigo) {
        case 'rica':
          qualityClass = 'quality-rica';
          break;
        case 'preciosa':
          qualityClass = 'quality-preciosa';
          break;
        case 'rara':
          qualityClass = 'quality-rara';
          break;
        case 'toante':
          qualityClass = 'quality-toante';
          break;
        case 'provavel_pobre':
        case 'provavel_rica':
        case 'identica':
        case 'mesma_raiz':
        case 'sem_rima':
        case 'indeterminada':
          qualityClass = 'quality-indeterminada';
          break;
        default:
          qualityClass = 'quality-pobre';
          break;
      }

      btn.classList.add(qualityClass);
      // O ícone é marcação nossa; rótulo, grau e tokens são dados do
      // poema e entram como nó de texto, nunca como HTML (ticket #63).
      btn.innerHTML = icon;
      btn.append(document.createTextNode(textoBadgePar(par, qualLabel)));

      if (par.eh_cliche) {
        const cTag = document.createElement('span');
        cTag.className = 'cliche-tag';
        cTag.innerHTML = '<svg class="ico-svg"><use href="#ico-cliche"></use></svg> Clichê';
        btn.appendChild(cTag);
      }

      const openDrawerForPair = () => {
        activeRhymePair = { stanzaIdx, pairIdx: pIdx, versos: par.versos };
        btn.classList.add('is-selected');
        drawer.innerHTML = gerarConteudoAuditoriaRima(par, qualLabel);
        drawer.style.display = 'block';
        drawer.querySelector('.btn-close-audit').addEventListener('click', () => {
          drawer.style.display = 'none';
          btn.classList.remove('is-selected');
          activeRhymePair = null;
          highlightActiveRhymeVerses();
        });
      };

      if (activeRhymePair && activeRhymePair.stanzaIdx === stanzaIdx && activeRhymePair.pairIdx === pIdx) {
        openDrawerForPair();
      }

      btn.addEventListener('click', () => {
        const isCurrent = activeRhymePair &&
          activeRhymePair.stanzaIdx === stanzaIdx &&
          activeRhymePair.pairIdx === pIdx;

        document.querySelectorAll('.rhyme-pair-badge').forEach(b => b.classList.remove('is-selected'));
        document.querySelectorAll('.stanza-audit-drawer').forEach(d => { d.style.display = 'none'; });

        if (isCurrent) {
          activeRhymePair = null;
          highlightActiveRhymeVerses();
        } else {
          openDrawerForPair();
          highlightActiveRhymeVerses();
        }
      });

      strip.appendChild(btn);
    });

    left.appendChild(strip);
  }

  row.appendChild(left);

  if (canDelete && typeof onDelete === 'function') {
    const btnDel = document.createElement('button');
    btnDel.className = 'btn-del-stanza';
    btnDel.title = 'Remover quebra de estrofe';
    btnDel.innerHTML = '&times;';
    btnDel.addEventListener('click', onDelete);
    row.appendChild(btnDel);
  }

  block.appendChild(row);
  block.appendChild(drawer);
}

function createStanzaHeaderBlock(stanzaIdx, webData, canDelete, onDelete) {
  const block = document.createElement('div');
  block.className = 'stanza-header-block';
  if (stanzaIdx === 0) {
    block.classList.add('first-stanza');
  }
  block.dataset.stanzaIndex = String(stanzaIdx);
  block.dataset.canDelete = canDelete ? '1' : '0';
  block._onDelete = onDelete || null;

  populateStanzaHeaderBlock(block, stanzaIdx, webData, canDelete, onDelete);
  return block;
}

// gerarConteudoAuditoriaRima mora em rima-audit.js, com escape
// sistemático dos dados do par (tokens, prosa, detalhe, motivo de
// clichê) que entram no template (ticket #63).

function parseVisualEscansao(poemText, castilho, pontuacao, dierese, rima, metroAlvo = null) {
  let webData = null;
  let parsed = [];
  if (poemText.trim().length > 0) {
    try {
      // Uma chamada ao contrato JSON do joaju-lirica; a tela renderiza
      // a resposta (versos/estrofes/forma/rimas/avisos) como veio.
      const jsonStr = analisar_contrato(
        montarEntradaContrato(poemText, { pontuacao, dierese, castilho, rima, metroAlvo }),
      );
      const data = JSON.parse(jsonStr);
      // Schema antes de renderizar (ticket #65): major incompatível ou
      // ausente vira o diagnóstico do canal de erro e a resposta não
      // vira resultado — webData/parsed ficam vazios, como num erro.
      const erroSchema = verificarSchemaResposta(data);
      if (erroSchema) {
        definirErroAnalise(erroSchema);
      } else if (data && !data.erro && Array.isArray(data.versos)) {
        webData = data;
        parsed = data.versos;
        registrarProveniencia(data);
        definirErroAnalise(null);
      } else if (data && data.erro) {
        // Erro do contrato é diagnóstico visível (ticket #55), não
        // só console: a tela mostra a falha e as exportações travam.
        definirErroAnalise(data.erro);
      }
    } catch (e) {
      console.error('Falha de escansão:', e);
      definirErroAnalise({
        codigo: 'falha_escansao',
        mensagem: e && e.message ? e.message : String(e),
      });
    }
  } else {
    definirErroAnalise(null);
  }
  return { webData, parsed };
}

function renderVerseColRight(colRight, vData, lineNum, webData, isIgnored = false, isEmpty = false) {
  colRight.innerHTML = '';

  if (vData) {
    // Compact Rhyme badge (rima.letra/terminacao do contrato).
    // <button> nativo (ticket #56): foco e ativação por teclado vêm
    // do elemento, sem role/tabindex/keydown manuais.
    if (vData.rima && vData.rima.letra) {
      const rhymeBadge = document.createElement('button');
      rhymeBadge.type = 'button';
      rhymeBadge.className = 'badge-rima-compact rhyme-badge';

      let verseIsCliche = false;
      let clicheMotivo = '';
      if (webData && webData.rimas && Array.isArray(webData.rimas.pares)) {
        for (const p of webData.rimas.pares) {
          if (p.eh_cliche && (p.versos[0] === lineNum || p.versos[1] === lineNum)) {
            verseIsCliche = true;
            clicheMotivo = p.motivo_cliche || '';
            break;
          }
        }
      }

      if (verseIsCliche) {
        rhymeBadge.classList.add('is-cliche');
        // A letra do esquema é dado do contrato: entra como texto; só
        // o ícone (marcação nossa) usa innerHTML (ticket #63).
        rhymeBadge.textContent = `${vData.rima.letra} `;
        const icoCliche = document.createElement('span');
        icoCliche.className = 'ico-cliche';
        icoCliche.innerHTML = '<svg class="ico-svg"><use href="#ico-cliche"></use></svg>';
        rhymeBadge.appendChild(icoCliche);
        rhymeBadge.title = `Rima: ${vData.rima.letra} (Clichê lírico: ${clicheMotivo}) • Clique/toque para ver o diagnóstico`;
      } else {
        rhymeBadge.textContent = vData.rima.letra;
        const term = vData.rima.terminacao ? ` (som: "${vData.rima.terminacao}")` : '';
        const naEstrofe = vData.rima.letra_estrofe && vData.rima.letra_estrofe !== vData.rima.letra
          ? `, na estrofe: ${vData.rima.letra_estrofe}` : '';
        const assonante = vData.rima.letra_assonante && vData.rima.letra_assonante !== vData.rima.letra_estrofe
          ? `, assonante: ${vData.rima.letra_assonante}` : '';
        rhymeBadge.title = `Rima: ${vData.rima.letra}${term}${naEstrofe}${assonante} • Clique/toque para ver o diagnóstico`;
      }
      vincularBadgeRima(rhymeBadge, vData, lineNum, webData);
      colRight.appendChild(rhymeBadge);
    }

    // Compact Meter badge: count + icon with tooltip (<button>
    // nativo, ticket #56, como o badge de rima acima).
    const meterBadge = document.createElement('button');
    meterBadge.type = 'button';
    meterBadge.className = 'badge-metro-compact meter-badge';
    const metroRotulo = vData.metro ? vData.metro.rotulo : 'Forma Livre';
    const metroCodigo = vData.metro ? vData.metro.codigo : 'forma_livre';
    meterBadge.title = `${metroRotulo} (${vData.total_metricas} sílabas métricas)${vData.override_aplicado ? ' • tônicas manuais (override)' : ''} • Clique/toque para ver detalhes do metro`;
    // A contagem é dado do contrato: entra como texto; só o ícone
    // (marcação nossa, glifo casado por código) usa innerHTML (#63).
    meterBadge.textContent = `${vData.total_metricas} `;
    const icoMetro = document.createElement('span');
    icoMetro.className = 'ico';
    icoMetro.innerHTML = `<svg class="ico-svg"><use href="${glifo_metro(metroCodigo)}"></use></svg>`;
    meterBadge.appendChild(icoMetro);
    vincularBadgeMetro(meterBadge, vData, lineNum);
    colRight.appendChild(meterBadge);

    // Syllables strip
    const strip = document.createElement('div');
    strip.className = 'syllables-strip';

    vData.silabas.forEach(s => {
      const syl = document.createElement('span');
      syl.className = 'syl-pill';
      if (s.tonica) syl.classList.add('tonica');
      if (s.fusao) syl.classList.add('elidida');
      if (s.numero_metrico === null) syl.classList.add('extrametrica');

      const idxSpan = document.createElement('span');
      idxSpan.className = 'idx';
      idxSpan.textContent = s.numero_metrico !== null ? s.numero_metrico : '·';

      const txtSpan = document.createElement('span');
      txtSpan.className = 'txt';
      txtSpan.textContent = s.texto;

      syl.appendChild(idxSpan);
      syl.appendChild(txtSpan);
      strip.appendChild(syl);

      if (s.numero_metrico !== null && vData.cesuras && vData.cesuras.includes(s.numero_metrico)) {
        syl.classList.add('com-cesura');
        const caesuraDiv = document.createElement('span');
        caesuraDiv.className = 'caesura-divider';
        caesuraDiv.title = 'Cesura métrica clássica (divisão em hemistíquios)';
        caesuraDiv.textContent = '‖';
        strip.appendChild(caesuraDiv);
      }
    });

    colRight.appendChild(strip);

    // Leituras alternativas (schema 1.2): só quando o motor marca o
    // verso como ambíguo. Tudo vem do JSON — contagem, custo,
    // operações, escolhida e sugerida pelo metro dominante da
    // estrofe; nada é recalculado aqui.
    const alternativas = Array.isArray(vData.alternativas) ? vData.alternativas : [];
    if (vData.ambiguo && alternativas.length > 1) {
      const detalhes = document.createElement('details');
      detalhes.className = 'alternativas-verso';

      const resumo = document.createElement('summary');
      resumo.className = 'alternativas-resumo';
      const sugerida = alternativas.find(a => a.sugerida_por_dominante);
      resumo.textContent = `Verso ambíguo · ${alternativas.length} leituras` +
        (sugerida ? ` · dominante da estrofe sugere ${sugerida.total_metricas}` : '');
      resumo.title = 'Outra leitura com contagem diferente existe dentro de uma licença comum; abra para ver as alternativas e seus custos';
      detalhes.appendChild(resumo);

      const selecao = vData.selecao || {};
      const motivos = {
        padrao: 'leitura padrão do motor (sem metro-alvo)',
        metro_alvo: 'leitura de menor custo que atinge o metro-alvo',
        metro_alvo_nao_atingido: 'nenhuma leitura atinge o metro-alvo; leitura padrão mantida',
        metro_alvo_desconhecido: 'metro-alvo não reconhecido; leitura padrão mantida',
      };
      const selecaoEl = document.createElement('p');
      selecaoEl.className = 'alternativas-selecao';
      selecaoEl.textContent = `Seleção: ${motivos[selecao.motivo] || selecao.motivo || 'padrão'}` +
        (selecao.metro_dominante_estrofe
          ? ` · metro dominante da estrofe: ${selecao.metro_dominante_estrofe} sílabas`
          : '') +
        (selecao.alvo_atingido === true ? ' · alvo atingido neste verso'
          : selecao.alvo_atingido === false ? ' · alvo não atingido neste verso' : '');
      detalhes.appendChild(selecaoEl);

      const lista = document.createElement('ul');
      lista.className = 'alternativas-lista';
      alternativas.forEach(alt => {
        const item = document.createElement('li');
        item.className = 'alternativa-item' + (alt.escolhida ? ' is-escolhida' : '');

        const cabecalho = document.createElement('span');
        cabecalho.className = 'alternativa-cabecalho';
        const rotuloMetro = alt.metro && alt.metro.rotulo ? ` · ${alt.metro.rotulo}` : '';
        cabecalho.textContent = `${alt.total_metricas} sílabas${rotuloMetro} · custo ${alt.custo}` +
          (alt.escolhida ? ' · escolhida' : '') +
          (alt.sugerida_por_dominante ? ' · sugerida pelo dominante da estrofe' : '') +
          (alt.atinge_metro_alvo === true ? ' · atinge o metro-alvo'
            : alt.atinge_metro_alvo === false ? ' · não atinge o metro-alvo' : '');
        item.appendChild(cabecalho);

        if (Array.isArray(alt.silabas) && alt.silabas.length > 0) {
          const silabasEl = document.createElement('span');
          silabasEl.className = 'alternativa-silabas';
          silabasEl.textContent = alt.silabas.join('-');
          item.appendChild(silabasEl);
        }

        if (Array.isArray(alt.operacoes) && alt.operacoes.length > 0) {
          const opsEl = document.createElement('span');
          opsEl.className = 'alternativa-operacoes';
          opsEl.textContent = alt.operacoes
            .map(op => `${op.descricao || op.codigo} (custo ${op.custo})`)
            .join('; ');
          item.appendChild(opsEl);
        }

        lista.appendChild(item);
      });
      detalhes.appendChild(lista);
      colRight.appendChild(detalhes);
    }
  } else {
    const emptySpan = document.createElement('span');
    emptySpan.style.color = 'var(--text-muted)';
    emptySpan.style.fontSize = '0.75rem';
    emptySpan.style.fontStyle = 'italic';
    emptySpan.textContent = (!isEmpty && isIgnored) ? 'Metadado / diretiva' : 'Verso vazio';
    colRight.appendChild(emptySpan);
  }
}

function renderWorkspace() {
  cancelarUpdateSingleRowLive();

  const modo = selectModo.value;
  const castilho = chkCastilho.checked;
  const pontuacao = chkPontuacao.checked;
  const dierese = chkDierese.checked;
  const rima = chkRima.checked;
  const metroAlvo = obterMetroAlvo();

  const poemText = verses.join('\n');

  if (modo === 'visual') {
    alignedWorkspace.style.display = 'flex';
    codeWorkspace.style.display = 'none';
    renderAlignedRows(poemText, castilho, pontuacao, dierese, rima, metroAlvo);
  } else {
    alignedWorkspace.style.display = 'none';
    codeWorkspace.style.display = 'block';
    const entrada = montarEntradaContrato(poemText, { pontuacao, dierese, castilho, rima, metroAlvo });
    // Os modos textuais também renderizam análise (ticket #65): a
    // resposta do contrato passa pelo mesmo portão de schema antes de
    // renderizar_saida. Incompatível → diagnóstico visível no lugar da
    // saída e erro registrado (exportações bloqueadas); erro do
    // próprio contrato segue o comportamento de sempre (a saída o
    // mostra como texto) e não mexe no estado de erro da tela.
    let erroSchema = null;
    if (poemText.trim().length > 0) {
      try {
        erroSchema = verificarSchemaResposta(JSON.parse(analisar_contrato(entrada)));
      } catch (_) {
        erroSchema = null;
      }
    }
    if (erroSchema) {
      definirErroAnalise(erroSchema);
      codeContent.textContent =
        `A análise falhou (${erroSchema.codigo}): ${erroSchema.mensagem}`;
    } else {
      const output = renderizar_saida(entrada, modo);
      codeContent.textContent = output || '// Nenhum texto para analisar.';
    }
    updateStats(null);
  }
}

function renderAlignedRows(poemText, castilho, pontuacao, dierese, rima, metroAlvo = null) {
  const { webData, parsed } = parseVisualEscansao(poemText, castilho, pontuacao, dierese, rima, metroAlvo);

  updateStats(webData);

  versesContainer.innerHTML = '';

  // Render first stanza header block if poem has stanzas
  if (webData && Array.isArray(webData.estrofes) && webData.estrofes.length > 0) {
    versesContainer.appendChild(createStanzaHeaderBlock(0, webData, false, null));
  }

  const mappedVerses = mapVersesToParsed(verses, parsed);
  let lastRenderedStanzaIdx = 0;

  mappedVerses.forEach((entry) => {
    const idx = entry.verseIndex;
    const verseText = verses[idx];

    // Quebra de estrofe (linha vazia entre versos)
    if (entry.isEmpty) {
      // Calcula o índice da próxima estrofe apenas quando há versos depois desta quebra
      const nextVerse = mappedVerses.slice(idx + 1).find(m => !m.isIgnored);
      const targetStanzaIdx = nextVerse && nextVerse.stanzaIndex > lastRenderedStanzaIdx
        ? nextVerse.stanzaIndex
        : lastRenderedStanzaIdx + 1;
      lastRenderedStanzaIdx = targetStanzaIdx;

      const block = createStanzaHeaderBlock(targetStanzaIdx, webData, true, () => {
        verses.splice(idx, 1);
        salvarRascunhoImediato();
        renderWorkspace();
      });
      versesContainer.appendChild(block);
      return;
    }

    const row = document.createElement('div');
    row.className = 'verse-row';
    row.dataset.verseIndex = `${idx}`;
    row.dataset.lineNumber = entry.lineNumber !== null ? `${entry.lineNumber}` : '';

    // Coluna Esquerda: Verso Editável
    const colLeft = document.createElement('div');
    colLeft.className = 'verse-col-left';

    const numSpan = document.createElement('span');
    numSpan.className = 'line-num';
    numSpan.textContent = entry.lineNumber !== null ? `${entry.lineNumber}` : '·';

    const input = document.createElement('input');
    input.type = 'text';
    input.className = 'verse-input';
    input.value = verseText;
    input.setAttribute('aria-label', `Verso ${idx + 1}`);
    input.placeholder = `Verso ${idx + 1}...`;
    input.dataset.index = idx;

    input.addEventListener('input', (e) => {
      verses[idx] = e.target.value;
      agendarUpdateSingleRowLive();
      agendarSalvamentoRascunho();
    });

    input.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') {
        cancelarUpdateSingleRowLive();
        e.preventDefault();
        if (e.shiftKey) {
          // Shift+Enter insere quebra de estrofe
          verses.splice(idx + 1, 0, '', '');
          salvarRascunhoImediato();
          renderWorkspace();
          focusVerse(idx + 2);
        } else {
          verses.splice(idx + 1, 0, '');
          salvarRascunhoImediato();
          renderWorkspace();
          focusVerse(idx + 1);
        }
      } else if (e.key === 'Backspace' && e.target.value === '' && verses.length > 1) {
        e.preventDefault();
        verses.splice(idx, 1);
        salvarRascunhoImediato();
        renderWorkspace();
        focusVerse(Math.max(0, idx - 1));
      }
    });

    const btnDel = document.createElement('button');
    btnDel.className = 'btn-del-verse';
    btnDel.title = 'Remover verso';
    btnDel.innerHTML = '&times;';
    btnDel.addEventListener('click', () => {
      if (verses.length > 1) {
        verses.splice(idx, 1);
      } else {
        verses = [''];
      }
      salvarRascunhoImediato();
      renderWorkspace();
    });

    colLeft.appendChild(numSpan);
    colLeft.appendChild(input);
    colLeft.appendChild(btnDel);

    // Coluna Direita: Escansão Irmã
    const colRight = document.createElement('div');
    colRight.className = 'verse-col-right';
    renderVerseColRight(colRight, entry.vData, entry.lineNumber, webData, entry.isIgnored, entry.isEmpty);

    row.appendChild(colLeft);
    row.appendChild(colRight);
    versesContainer.appendChild(row);
  });

  highlightActiveRhymeVerses();
}

let debounceUpdateRowTimer = null;
function cancelarUpdateSingleRowLive() {
  if (debounceUpdateRowTimer) {
    clearTimeout(debounceUpdateRowTimer);
    debounceUpdateRowTimer = null;
  }
}

function agendarUpdateSingleRowLive() {
  cancelarUpdateSingleRowLive();
  debounceUpdateRowTimer = setTimeout(() => {
    updateSingleRowLive();
    debounceUpdateRowTimer = null;
  }, 150);
}

function updateSingleRowLive() {
  const poemText = verses.join('\n');
  const castilho = chkCastilho.checked;
  const pontuacao = chkPontuacao.checked;
  const dierese = chkDierese.checked;
  const rima = chkRima.checked;

  const { webData, parsed } = parseVisualEscansao(poemText, castilho, pontuacao, dierese, rima, obterMetroAlvo());

  updateStats(webData);

  // Atualiza os blocos de cabeçalho de estrofe (avaliador morfológico de rimas e drawer)
  const stanzaBlocks = versesContainer.querySelectorAll('.stanza-header-block');
  stanzaBlocks.forEach((block) => {
    const stanzaIdx = Number(block.dataset.stanzaIndex);
    if (Number.isNaN(stanzaIdx)) return;
    const canDelete = block.dataset.canDelete === '1';
    populateStanzaHeaderBlock(block, stanzaIdx, webData, canDelete, block._onDelete);
  });

  // Atualiza cada linha de verso pelo índice real em `verses`, sem deslocamento posicional
  const rowByVerseIndex = new Map();
  versesContainer.querySelectorAll('.verse-row').forEach((row) => {
    const vIdx = Number(row.dataset.verseIndex);
    if (!Number.isNaN(vIdx)) {
      rowByVerseIndex.set(vIdx, row);
    }
  });

  const mappedVerses = mapVersesToParsed(verses, parsed);
  mappedVerses.forEach((entry) => {
    const row = rowByVerseIndex.get(entry.verseIndex);
    if (!row) return;

    row.dataset.lineNumber = entry.lineNumber !== null ? `${entry.lineNumber}` : '';
    const numSpan = row.querySelector('.line-num');
    if (numSpan) {
      numSpan.textContent = entry.lineNumber !== null ? `${entry.lineNumber}` : '·';
    }

    const colRight = row.querySelector('.verse-col-right');
    if (!colRight) return;

    renderVerseColRight(colRight, entry.vData, entry.lineNumber, webData, entry.isIgnored, entry.isEmpty);
  });

  highlightActiveRhymeVerses();
}

function focusVerse(index) {
  setTimeout(() => {
    const input = versesContainer.querySelector(`input[data-index="${index}"]`);
    if (input) {
      input.focus();
    }
  }, 30);
}

async function copiarAnalise() {
  const poemText = verses.join('\n');
  if (!poemText.trim()) return;
  if (exportacaoBloqueadaPorErro()) return;

  const modo = selectModo.value;
  const castilho = chkCastilho.checked;
  const pontuacao = chkPontuacao.checked;
  const dierese = chkDierese.checked;
  const rima = chkRima.checked;

  const content = renderizar_saida(
    montarEntradaContrato(poemText, { pontuacao, dierese, castilho, rima, metroAlvo: obterMetroAlvo() }),
    modo === 'visual' ? 'painel' : modo,
  );

  try {
    await navigator.clipboard.writeText(content);
    const orig = btnCopiar.textContent;
    btnCopiar.textContent = 'Copiado! ✓';
    btnCopiar.style.borderColor = 'var(--accent-green)';
    btnCopiar.style.color = 'var(--accent-green)';
    setTimeout(() => {
      btnCopiar.textContent = orig;
      btnCopiar.style.borderColor = '';
      btnCopiar.style.color = '';
    }, 1800);
  } catch (err) {
    console.error('Falha ao copiar:', err);
  }
}

main().catch(err => {
  console.error('Falha crítica na inicialização do Lírica:', err);
});

// Flush imediato de rascunho em saída da página ou troca de aba (Ticket #20)
window.addEventListener('beforeunload', flushRascunhoPendente);
document.addEventListener('visibilitychange', () => {
  if (document.visibilityState === 'hidden') {
    flushRascunhoPendente();
  }
});
