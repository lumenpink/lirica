/**
 * Loja de rascunhos e versionamento do Lírica (Ticket #52).
 *
 * Módulo puro e testável: nenhuma referência a DOM. O armazenamento é
 * injetado (interface mínima de localStorage: getItem/setItem/removeItem),
 * o relógio e o gerador de ids também, para os testes em Node serem
 * determinísticos. O app.js é só a camada de apresentação sobre isto.
 *
 * Decisões da Lumen (2026-12-12), árvore para Natasha:
 * - Exemplo só com armazenamento vazio. Apagar todos os rascunhos deixa
 *   marcador de "já esteve aqui" e o exemplo não volta.
 * - Com rascunhos, o bootstrap carrega o mais recente por atualizadoEm.
 * - Clicar em exemplo grava o texto atual antes (com snapshot), sem
 *   criar rascunho lixo de texto vazio e sem duplicar conteúdo idêntico.
 * - Limpar arquiva o atual e começa em branco, com desfazer.
 * - Blob corrompido ou armazenamento cheio: erro visível para a UI e
 *   nenhuma sobrescrita silenciosa. Blob corrompido entra em modo
 *   protegido: persistir() recusa gravar até a usuária baixar os dados
 *   brutos ou descartar explicitamente.
 * - Versionamento por rascunho: texto, título, autor, configuração,
 *   versão do motor, proveniência do contrato JSON do joaju-lirica
 *   (schema_version, engine_version e config efetiva, ticket #54),
 *   origem e horário. Snapshot em pausa longa de
 *   edição, antes de ação destrutiva e manual com nota. Restaurar cria
 *   versão nova, nunca sobrescreve o passado.
 * - Retenção: 50 versões automáticas (origem "autosave") por rascunho,
 *   deduplicadas por hash; manuais (e de exemplo/restauração) sem limite
 *   de contagem e nunca podadas em silêncio. Se encher, o autosave de
 *   snapshot para e a UI avisa para exportar backup.
 * - Corrupção parcial (ticket #64): item malformado dentro de um array
 *   válido (ou versão malformada dentro de um rascunho válido) nunca é
 *   descartado em silêncio. O bruto rejeitado vai para a quarentena
 *   (chave própria, gravada antes do blob principal a cada persistir()),
 *   a UI avisa com o conteúdo visível e a usuária decide: baixar os
 *   itens preservados ou descartá-los explicitamente.
 * - Datas saneadas na leitura e na importação (ticket #64):
 *   `atualizadoEm`/`criadoEm` inválidos viram a época (1970), que nunca
 *   vence a ordenação de "mais recente" nem renderiza "Invalid Date";
 *   datas futuras são limitadas ao agora injetado, para um backup com
 *   relógio errado não dominar a ordenação para sempre.
 */

export const CHAVES = {
  rascunhos: 'lirica_drafts_v1',
  ativoId: 'lirica_active_draft_id',
  legado: 'lirica_draft_poem',
  jaEsteveAqui: 'lirica_ja_esteve_aqui_v1',
  quarentena: 'lirica_drafts_quarentena_v1',
};

/** Instante de recurso para datas inválidas: nunca vence ordenação. */
export const EPOCA_ISO = new Date(0).toISOString();

/**
 * Saneia uma data vinda de armazenamento ou backup (ticket #64):
 * - não-string ou ilegível → época (nunca "Invalid Date", nunca vence
 *   a ordenação de mais recente);
 * - futura → limitada ao agora de referência (data no futuro é, por
 *   definição, relógio errado; tratá-la como "agora" é a normalização
 *   honesta e impede que ela domine a ordenação para sempre);
 * - válida → forma canônica ISO.
 */
export function sanearData(valor, agoraRef) {
  if (typeof valor !== 'string') return EPOCA_ISO;
  const instante = Date.parse(valor);
  if (Number.isNaN(instante)) return EPOCA_ISO;
  const referencia = typeof agoraRef === 'string' ? Date.parse(agoraRef) : NaN;
  const teto = Number.isNaN(referencia) ? Date.now() : referencia;
  return new Date(Math.min(instante, teto)).toISOString();
}

export const LIMITE_VERSOES_AUTOMATICAS = 50;
export const SCHEMA_BACKUP = 'lirica-drafts-v1';

/** Hash FNV-1a de 32 bits, só para deduplicação. Não é criptográfico. */
export function hashTexto(texto) {
  const s = String(texto ?? '');
  let h = 0x811c9dc5;
  for (let i = 0; i < s.length; i++) {
    h ^= s.charCodeAt(i);
    h = Math.imul(h, 0x01000193);
  }
  return (h >>> 0).toString(16).padStart(8, '0');
}

/**
 * Texto "vazio" para fins de rascunho lixo: sem versos de verdade.
 * Linhas de metadado markdown (#, ##) e diretivas (%%) não contam.
 */
export function textoVazio(texto) {
  if (typeof texto !== 'string') return true;
  return texto
    .split('\n')
    .every((linha) => {
      const t = linha.trim();
      return t === '' || t.startsWith('#') || t.startsWith('%%');
    });
}

function hashConteudo({ titulo = '', autor = '', texto = '', configuracao = null }) {
  return hashTexto(
    [titulo, autor, texto, configuracao ? JSON.stringify(configuracao) : ''].join('\u0000'),
  );
}

/** Proveniência do contrato: só os campos conhecidos, cópia rasa. */
export function normalizarProveniencia(p) {
  if (!p || typeof p !== 'object') return null;
  const schema = typeof p.schema_version === 'string' ? p.schema_version : null;
  const engine = typeof p.engine_version === 'string' ? p.engine_version : null;
  if (!schema && !engine) return null;
  return {
    schema_version: schema,
    engine_version: engine,
    config: p.config && typeof p.config === 'object' ? { ...p.config } : null,
  };
}

export function criarVersao({
  id,
  titulo = '',
  autor = '',
  texto = '',
  configuracao = null,
  versaoMotor = 'desconhecida',
  proveniencia = null,
  origem = 'autosave',
  nota = '',
  agora = new Date().toISOString(),
} = {}) {
  const versao = {
    id,
    criadoEm: agora,
    origem,
    titulo,
    autor,
    texto,
    configuracao: configuracao ? { ...configuracao } : null,
    versaoMotor,
    proveniencia: normalizarProveniencia(proveniencia),
    hash: hashConteudo({ titulo, autor, texto, configuracao }),
  };
  if (nota) versao.nota = nota;
  return versao;
}

/**
 * Aplica a retenção: mantém todas as versões não-automáticas e as
 * LIMITE_VERSOES_AUTOMATICAS automáticas mais recentes. A ordem da
 * lista (cronológica) é preservada.
 */
export function aplicarRetencao(versoes, limite = LIMITE_VERSOES_AUTOMATICAS) {
  if (!Array.isArray(versoes)) return [];
  const automaticas = versoes.filter((v) => v.origem === 'autosave');
  if (automaticas.length <= limite) return [...versoes];
  const manter = new Set(automaticas.slice(automaticas.length - limite).map((v) => v.id));
  return versoes.filter((v) => v.origem !== 'autosave' || manter.has(v.id));
}

/**
 * Diff verso a verso (LCS sobre linhas). Devolve lista de
 * { tipo: 'igual' | 'removido' | 'adicionado', texto }.
 * Para textos enormes, cai para comparação posicional simples.
 */
export function diffVersos(textoA, textoB) {
  const a = String(textoA ?? '').split('\n');
  const b = String(textoB ?? '').split('\n');
  if (a.length > 1000 || b.length > 1000) {
    const resultado = [];
    const max = Math.max(a.length, b.length);
    for (let i = 0; i < max; i++) {
      if (a[i] === b[i]) {
        if (a[i] !== undefined) resultado.push({ tipo: 'igual', texto: a[i] });
      } else {
        if (a[i] !== undefined) resultado.push({ tipo: 'removido', texto: a[i] });
        if (b[i] !== undefined) resultado.push({ tipo: 'adicionado', texto: b[i] });
      }
    }
    return resultado;
  }

  const dp = Array.from({ length: a.length + 1 }, () => new Uint32Array(b.length + 1));
  for (let i = a.length - 1; i >= 0; i--) {
    for (let j = b.length - 1; j >= 0; j--) {
      dp[i][j] = a[i] === b[j] ? dp[i + 1][j + 1] + 1 : Math.max(dp[i + 1][j], dp[i][j + 1]);
    }
  }
  const resultado = [];
  let i = 0;
  let j = 0;
  while (i < a.length && j < b.length) {
    if (a[i] === b[j]) {
      resultado.push({ tipo: 'igual', texto: a[i] });
      i++;
      j++;
    } else if (dp[i + 1][j] >= dp[i][j + 1]) {
      resultado.push({ tipo: 'removido', texto: a[i] });
      i++;
    } else {
      resultado.push({ tipo: 'adicionado', texto: b[j] });
      j++;
    }
  }
  while (i < a.length) resultado.push({ tipo: 'removido', texto: a[i++] });
  while (j < b.length) resultado.push({ tipo: 'adicionado', texto: b[j++] });
  return resultado;
}

let contadorId = 0;
function gerarIdPadrao(prefixo) {
  contadorId++;
  return `${prefixo}_${Date.now()}_${contadorId}_${Math.random().toString(36).slice(2, 8)}`;
}

function normalizarVersao(v, agoraRef) {
  if (!v || typeof v !== 'object' || typeof v.texto !== 'string') return null;
  return {
    id: typeof v.id === 'string' && v.id ? v.id : gerarIdPadrao('versao'),
    criadoEm: sanearData(v.criadoEm, agoraRef),
    origem: ['autosave', 'manual', 'exemplo', 'restauracao'].includes(v.origem)
      ? v.origem
      : 'autosave',
    titulo: typeof v.titulo === 'string' ? v.titulo : '',
    autor: typeof v.autor === 'string' ? v.autor : '',
    texto: v.texto,
    configuracao: v.configuracao && typeof v.configuracao === 'object' ? { ...v.configuracao } : null,
    versaoMotor: typeof v.versaoMotor === 'string' ? v.versaoMotor : 'desconhecida',
    proveniencia: normalizarProveniencia(v.proveniencia),
    hash:
      typeof v.hash === 'string' && v.hash
        ? v.hash
        : hashConteudo({
            titulo: v.titulo || '',
            autor: v.autor || '',
            texto: v.texto,
            configuracao: v.configuracao || null,
          }),
    ...(typeof v.nota === 'string' && v.nota ? { nota: v.nota } : {}),
  };
}

/**
 * Normaliza um rascunho bruto. Devolve null se o item é malformado;
 * quem chama decide o destino do bruto (quarentena, ticket #64).
 * Versões malformadas dentro de um rascunho válido são coletadas em
 * `rejeitados` (quando passado) em vez de sumirem em silêncio.
 */
function normalizarRascunho(r, { agoraRef, rejeitados } = {}) {
  if (!r || typeof r !== 'object' || typeof r.texto !== 'string') return null;
  const versoes = [];
  if (Array.isArray(r.versoes)) {
    for (const v of r.versoes) {
      const normalizada = normalizarVersao(v, agoraRef);
      if (normalizada) versoes.push(normalizada);
      else if (rejeitados) rejeitados.push({ origem: 'versao', bruto: v });
    }
  }
  const atualizadoEm = sanearData(r.atualizadoEm, agoraRef);
  return {
    id: typeof r.id === 'string' && r.id ? r.id : gerarIdPadrao('draft'),
    titulo: typeof r.titulo === 'string' ? r.titulo : 'Rascunho sem título',
    autor: typeof r.autor === 'string' ? r.autor : '',
    texto: r.texto,
    origem: typeof r.origem === 'string' ? r.origem : 'usuario',
    configuracao:
      r.configuracao && typeof r.configuracao === 'object' ? { ...r.configuracao } : null,
    proveniencia: normalizarProveniencia(r.proveniencia),
    criadoEm:
      typeof r.criadoEm === 'string' && !Number.isNaN(Date.parse(r.criadoEm))
        ? sanearData(r.criadoEm, agoraRef)
        : atualizadoEm,
    atualizadoEm,
    versoes,
  };
}

export class LojaRascunhos {
  constructor(storage, opcoes = {}) {
    this.storage = storage;
    this.agora = opcoes.agora || (() => new Date().toISOString());
    this.gerarId = opcoes.gerarId || gerarIdPadrao;
    this.rascunhos = [];
    // Brutos rejeitados na normalização (ticket #64): preservados até
    // descarte explícito, nunca apagados por uma gravação comum.
    this.quarentena = [];
    this.ativoId = null;
    this.jaEsteveAqui = false;
    // null | 'corrompido' | 'quota' | 'leitura'
    this.erro = null;
    this.blobCorrompido = null;
    this.autosaveSuspenso = false;
    this.carregado = false;
  }

  get protegido() {
    return this.erro === 'corrompido' || this.erro === 'leitura';
  }

  ativo() {
    return this.rascunhos.find((r) => r.id === this.ativoId) || null;
  }

  maisRecente() {
    if (this.rascunhos.length === 0) return null;
    return [...this.rascunhos].sort(
      (a, b) => Date.parse(b.atualizadoEm) - Date.parse(a.atualizadoEm),
    )[0];
  }

  /** Carrega a quarentena já gravada; conteúdo ilegível é ignorado. */
  _carregarQuarentena() {
    try {
      const bruto = this.storage.getItem(CHAVES.quarentena);
      if (bruto === null || bruto === undefined) return;
      const parsed = JSON.parse(bruto);
      if (Array.isArray(parsed)) {
        this.quarentena = parsed.filter(
          (item) => item && typeof item === 'object' && 'bruto' in item,
        );
      }
    } catch {
      // Quarentena ilegível não pode travar o bootstrap; o blob
      // principal continua sendo a fonte da verdade dos rascunhos.
    }
  }

  /** Registra brutos rejeitados na quarentena, sem duplicar a entrada. */
  _registrarRejeitados(rejeitados) {
    for (const item of rejeitados || []) {
      if (!this.quarentena.includes(item)) this.quarentena.push(item);
    }
  }

  /** Descarta explicitamente os itens preservados na quarentena. */
  descartarQuarentena() {
    this.quarentena = [];
    try {
      this.storage.removeItem(CHAVES.quarentena);
    } catch {
      // Se nem remover dá, a próxima persistir() limpa a chave.
    }
    return this.persistir();
  }

  /**
   * Lê o armazenamento e decide o bootstrap.
   * Devolve { acao, rascunho } com acao em:
   * 'rascunho' (carregar o mais recente), 'exemplo' (armazenamento vazio,
   * apresentar o exemplo padrão), 'vazio' (já esteve aqui, sem rascunhos,
   * editor em branco) ou 'corrompido' (modo protegido, não sobrescrever).
   */
  carregar() {
    this.carregado = true;
    let brutoRascunhos = null;
    let brutoLegado = null;
    let brutoAtivo = null;
    let marcador = null;
    try {
      brutoRascunhos = this.storage.getItem(CHAVES.rascunhos);
      brutoLegado = this.storage.getItem(CHAVES.legado);
      brutoAtivo = this.storage.getItem(CHAVES.ativoId);
      marcador = this.storage.getItem(CHAVES.jaEsteveAqui);
    } catch (err) {
      this.erro = 'leitura';
      return { acao: 'corrompido', rascunho: null };
    }

    this.jaEsteveAqui = marcador !== null && marcador !== undefined;
    this._carregarQuarentena();

    if (brutoRascunhos !== null && brutoRascunhos !== undefined) {
      let parsed = null;
      try {
        parsed = JSON.parse(brutoRascunhos);
      } catch {
        parsed = null;
      }
      if (!Array.isArray(parsed)) {
        this.erro = 'corrompido';
        this.blobCorrompido = brutoRascunhos;
        this.jaEsteveAqui = true;
        return { acao: 'corrompido', rascunho: null };
      }
      // Coleção presente, mesmo vazia, é o marcador de "já esteve aqui":
      // apagar todos os rascunhos não ressuscita o exemplo.
      this.jaEsteveAqui = true;
      const agoraRef = this.agora();
      const rejeitados = [];
      this.rascunhos = [];
      for (const bruto of parsed) {
        const normalizado = normalizarRascunho(bruto, { agoraRef, rejeitados });
        if (normalizado) this.rascunhos.push(normalizado);
        else rejeitados.push({ origem: 'rascunho', bruto });
      }
      // Item malformado não some: vai para a quarentena visível (#64).
      this._registrarRejeitados(rejeitados);
      this._garantirVersaoInicial();
      const recente = this.maisRecente();
      this.ativoId =
        recente && this.rascunhos.some((r) => r.id === brutoAtivo) && recente.id === brutoAtivo
          ? brutoAtivo
          : recente
            ? recente.id
            : null;
      if (this.rascunhos.length === 0) return { acao: 'vazio', rascunho: null };
      return { acao: 'rascunho', rascunho: this.ativo() };
    }

    if (typeof brutoLegado === 'string' && !textoVazio(brutoLegado)) {
      // Migração do rascunho legado de chave única (tickets #20/#34).
      const agora = this.agora();
      const migrado = normalizarRascunho(
        {
          id: this.gerarId('draft_legado'),
          titulo: 'Rascunho Inicial',
          autor: '',
          texto: brutoLegado,
          origem: 'legado',
          criadoEm: agora,
          atualizadoEm: agora,
          versoes: [],
        },
        { agoraRef: agora },
      );
      this.rascunhos = [migrado];
      this.ativoId = migrado.id;
      this.jaEsteveAqui = true;
      this._garantirVersaoInicial('Migração do rascunho legado');
      this.persistir();
      return { acao: 'rascunho', rascunho: migrado };
    }

    if (this.jaEsteveAqui) {
      return { acao: 'vazio', rascunho: null };
    }

    return { acao: 'exemplo', rascunho: null };
  }

  _garantirVersaoInicial(nota = 'Versão inicial (migração)') {
    for (const r of this.rascunhos) {
      if (r.versoes.length === 0 && !textoVazio(r.texto)) {
        r.versoes = [
          criarVersao({
            id: this.gerarId('versao'),
            titulo: r.titulo,
            autor: r.autor,
            texto: r.texto,
            configuracao: r.configuracao,
            origem: 'autosave',
            nota,
            agora: r.atualizadoEm,
          }),
        ];
      }
    }
  }

  /**
   * Grava coleção, ativo, marcador e espelho legado. Em modo protegido
   * recusa (nunca sobrescreve blob corrompido). Em quota, mantém o
   * estado em memória, marca o erro e devolve false para a UI avisar.
   */
  persistir() {
    if (this.protegido) return false;
    try {
      // Quarentena primeiro (ticket #64): se a gravação do blob
      // principal falhar no meio, os itens preservados já estão salvos
      // e o blob antigo ainda contém os brutos rejeitados.
      if (this.quarentena.length > 0) {
        this.storage.setItem(CHAVES.quarentena, JSON.stringify(this.quarentena));
      } else {
        this.storage.removeItem(CHAVES.quarentena);
      }
      this.storage.setItem(CHAVES.rascunhos, JSON.stringify(this.rascunhos));
      if (this.ativoId) {
        this.storage.setItem(CHAVES.ativoId, this.ativoId);
      } else {
        this.storage.removeItem(CHAVES.ativoId);
      }
      this.storage.setItem(CHAVES.jaEsteveAqui, '1');
      this.jaEsteveAqui = true;
      const ativo = this.ativo();
      if (ativo) {
        this.storage.setItem(CHAVES.legado, ativo.texto);
      } else {
        this.storage.removeItem(CHAVES.legado);
      }
      if (this.erro === 'quota') this.erro = null;
      return true;
    } catch (err) {
      this.erro = 'quota';
      return false;
    }
  }

  /** Descarta explicitamente o blob corrompido e sai do modo protegido. */
  descartarCorrompido() {
    try {
      this.storage.removeItem(CHAVES.rascunhos);
      this.storage.removeItem(CHAVES.legado);
      this.storage.removeItem(CHAVES.ativoId);
    } catch {
      // Se nem remover dá, o erro continua visível na UI.
    }
    this.erro = null;
    this.blobCorrompido = null;
    this.rascunhos = [];
    this.ativoId = null;
    this.jaEsteveAqui = true;
    return this.persistir();
  }

  _novoRascunho({ titulo, autor, texto, origem, configuracao, proveniencia = null }) {
    const agora = this.agora();
    return normalizarRascunho(
      {
        id: this.gerarId('draft'),
        titulo: titulo || 'Rascunho sem título',
        autor: autor || '',
        texto: texto || '',
        origem: origem || 'usuario',
        configuracao: configuracao || null,
        proveniencia: normalizarProveniencia(proveniencia),
        criadoEm: agora,
        atualizadoEm: agora,
        versoes: [],
      },
      { agoraRef: agora },
    );
  }

  /**
   * Salva o estado atual da tela no rascunho ativo. Sem rascunho ativo,
   * cria um apenas se houver texto de verdade (sem rascunho lixo).
   * Devolve { rascunho, persistido }.
   */
  salvarAtual({ titulo = '', autor = '', texto = '', configuracao = null, proveniencia = null } = {}) {
    let ativo = this.ativo();
    if (!ativo) {
      if (textoVazio(texto) && !titulo.trim()) {
        return { rascunho: null, persistido: this.persistir() };
      }
      ativo = this._novoRascunho({ titulo, autor, texto, origem: 'usuario', configuracao, proveniencia });
      this.rascunhos.unshift(ativo);
      this.ativoId = ativo.id;
      return { rascunho: ativo, persistido: this.persistir() };
    }
    const mudou =
      ativo.texto !== texto || ativo.titulo !== (titulo || ativo.titulo) || ativo.autor !== autor;
    ativo.titulo = titulo || ativo.titulo;
    ativo.autor = autor;
    ativo.texto = texto;
    if (configuracao) ativo.configuracao = { ...configuracao };
    if (proveniencia) ativo.proveniencia = normalizarProveniencia(proveniencia);
    if (ativo.origem === 'exemplo' && mudou) ativo.origem = 'usuario';
    if (mudou) ativo.atualizadoEm = this.agora();
    return { rascunho: ativo, persistido: this.persistir() };
  }

  /**
   * Registra snapshot de versão no rascunho indicado (ou ativo).
   * Autosave deduplica contra a última versão e respeita a retenção;
   * manual/exemplo/restauração sempre entram e nunca são podadas.
   * Se o armazenamento encher num autosave, o snapshot é desfeito, o
   * autosave de snapshot é suspenso e o erro fica visível. Manual que
   * não coube fica em memória com erro visível, sem poda silenciosa.
   */
  guardarVersao(
    rascunhoId,
    { titulo, autor, texto, configuracao = null, versaoMotor, proveniencia = null, origem = 'manual', nota = '' } = {},
  ) {
    const rascunho = this.rascunhos.find((r) => r.id === (rascunhoId || this.ativoId));
    if (!rascunho) return { adicionada: false, persistido: false, motivo: 'sem-rascunho' };
    if (origem === 'autosave' && this.autosaveSuspenso) {
      return { adicionada: false, persistido: false, motivo: 'autosave-suspenso' };
    }
    const versao = criarVersao({
      id: this.gerarId('versao'),
      titulo: titulo ?? rascunho.titulo,
      autor: autor ?? rascunho.autor,
      texto: texto ?? rascunho.texto,
      configuracao: configuracao ?? rascunho.configuracao,
      versaoMotor,
      proveniencia: proveniencia ?? rascunho.proveniencia,
      origem,
      nota,
      agora: this.agora(),
    });
    const ultima = rascunho.versoes[rascunho.versoes.length - 1];
    if (origem === 'autosave' && ultima && ultima.hash === versao.hash) {
      return { adicionada: false, persistido: true, motivo: 'duplicada', versao: ultima };
    }
    const antes = rascunho.versoes;
    rascunho.versoes = aplicarRetencao([...antes, versao]);
    const persistido = this.persistir();
    if (!persistido && origem === 'autosave') {
      rascunho.versoes = antes;
      this.autosaveSuspenso = true;
      // Tenta gravar ao menos o texto atual, sem o snapshot.
      this.persistir();
      return { adicionada: false, persistido: false, motivo: 'quota' };
    }
    return { adicionada: true, persistido, versao };
  }

  /**
   * Antes de trocar de poema (exemplo, novo, abrir outro, limpar):
   * salva o estado da tela e registra snapshot se houver texto.
   */
  arquivarAtual(atual) {
    if (!atual || textoVazio(atual.texto)) {
      // Texto vazio não vira rascunho lixo nem snapshot.
      if (this.ativo() && atual) this.salvarAtual(atual);
      return { arquivado: null };
    }
    const { rascunho } = this.salvarAtual(atual);
    if (rascunho) {
      this.guardarVersao(rascunho.id, { ...atual, origem: 'autosave' });
    }
    return { arquivado: rascunho };
  }

  criarRascunho({ titulo = 'Novo Poema', autor = '', texto = '', origem = 'usuario', configuracao = null, versaoMotor, proveniencia = null, versaoOrigem = null, atual = null } = {}) {
    if (atual) this.arquivarAtual(atual);
    const novo = this._novoRascunho({ titulo, autor, texto, origem, configuracao, proveniencia });
    this.rascunhos.unshift(novo);
    this.ativoId = novo.id;
    this.persistir();
    if (!textoVazio(texto) && versaoOrigem) {
      this.guardarVersao(novo.id, {
        titulo,
        autor,
        texto,
        configuracao,
        versaoMotor,
        proveniencia,
        origem: versaoOrigem,
      });
    }
    return novo;
  }

  /**
   * Carrega um exemplo como cópia em rascunho novo, gravando o atual
   * antes. Se já existe cópia intacta do mesmo exemplo, reativa ela em
   * vez de duplicar a cada clique.
   */
  carregarExemplo(exemplo, atual, { configuracao = null, versaoMotor, proveniencia = null } = {}) {
    const textoExemplo = `# ${exemplo.titulo}\n## ${exemplo.autor}\n\n${exemplo.texto}`;
    const ativo = this.ativo();
    if (
      ativo &&
      ativo.origem === 'exemplo' &&
      hashTexto(ativo.texto) === hashTexto(textoExemplo)
    ) {
      return { rascunho: ativo, reutilizado: true };
    }
    if (atual) this.arquivarAtual(atual);
    const intacta = this.rascunhos.find(
      (r) => r.origem === 'exemplo' && hashTexto(r.texto) === hashTexto(textoExemplo),
    );
    if (intacta) {
      this.ativoId = intacta.id;
      this.persistir();
      return { rascunho: intacta, reutilizado: true };
    }
    const novo = this.criarRascunho({
      titulo: exemplo.titulo,
      autor: exemplo.autor,
      texto: textoExemplo,
      origem: 'exemplo',
      configuracao,
      versaoMotor,
      proveniencia,
      versaoOrigem: 'exemplo',
    });
    return { rascunho: novo, reutilizado: false };
  }

  /**
   * Limpar: arquiva o atual, começa em branco e devolve o necessário
   * para desfazer (reativar o arquivado e descartar o branco intacto).
   */
  limpar(atual, { configuracao = null } = {}) {
    const tinhaTexto = atual && !textoVazio(atual.texto);
    const { arquivado } = tinhaTexto ? this.arquivarAtual(atual) : { arquivado: null };
    const branco = this._novoRascunho({
      titulo: 'Novo Poema',
      autor: '',
      texto: '',
      origem: 'usuario',
      configuracao,
    });
    this.rascunhos.unshift(branco);
    this.ativoId = branco.id;
    this.persistir();
    return { arquivado, branco };
  }

  desfazerLimpar({ arquivado, branco }) {
    if (!arquivado) return null;
    if (branco && textoVazio(branco.texto)) {
      this.rascunhos = this.rascunhos.filter((r) => r.id !== branco.id);
    }
    this.ativoId = arquivado.id;
    this.persistir();
    return arquivado;
  }

  abrir(id, atual) {
    const destino = this.rascunhos.find((r) => r.id === id);
    if (!destino) return null;
    if (atual && this.ativoId !== id) this.arquivarAtual(atual);
    this.ativoId = id;
    this.persistir();
    return destino;
  }

  duplicar(id, atual) {
    if (atual) this.arquivarAtual(atual);
    const original = this.rascunhos.find((r) => r.id === id);
    if (!original) return null;
    const agora = this.agora();
    const copia = normalizarRascunho(
      {
        ...JSON.parse(JSON.stringify(original)),
        id: this.gerarId('draft'),
        titulo: `${original.titulo || 'Poema'} (Cópia)`,
        origem: 'usuario',
        criadoEm: agora,
        atualizadoEm: agora,
      },
      { agoraRef: agora },
    );
    this.rascunhos.unshift(copia);
    this.persistir();
    return copia;
  }

  renomear(id, novoTitulo) {
    const rascunho = this.rascunhos.find((r) => r.id === id);
    if (!rascunho || !novoTitulo || !novoTitulo.trim()) return null;
    rascunho.titulo = novoTitulo.trim();
    rascunho.atualizadoEm = this.agora();
    this.persistir();
    return rascunho;
  }

  /**
   * Exclui de verdade (a UI confirma antes e oferece desfazer).
   * Excluir o último deixa coleção vazia + marcador: o exemplo não volta.
   */
  excluir(id) {
    const removido = this.rascunhos.find((r) => r.id === id) || null;
    if (!removido) return { removido: null, proximo: null };
    this.rascunhos = this.rascunhos.filter((r) => r.id !== id);
    let proximo = null;
    if (this.ativoId === id) {
      proximo = this.maisRecente();
      this.ativoId = proximo ? proximo.id : null;
    }
    this.persistir();
    return { removido, proximo };
  }

  desfazerExcluir(removido) {
    if (!removido || this.rascunhos.some((r) => r.id === removido.id)) return null;
    this.rascunhos.unshift(removido);
    this.ativoId = removido.id;
    this.persistir();
    return removido;
  }

  /**
   * Restaura uma versão sem destruir nada: snapshot do estado atual do
   * rascunho, aplica o conteúdo da versão e registra versão nova de
   * origem "restauracao". Devolve a versão restaurada para a UI aplicar
   * também a configuração dela.
   */
  restaurarVersao(rascunhoId, versaoId, { versaoMotor, proveniencia = null } = {}) {
    const rascunho = this.rascunhos.find((r) => r.id === rascunhoId);
    if (!rascunho) return null;
    const versao = rascunho.versoes.find((v) => v.id === versaoId);
    if (!versao) return null;
    this.guardarVersao(rascunho.id, {
      titulo: rascunho.titulo,
      autor: rascunho.autor,
      texto: rascunho.texto,
      configuracao: rascunho.configuracao,
      versaoMotor,
      proveniencia: proveniencia ?? rascunho.proveniencia,
      origem: 'autosave',
      nota: 'Estado antes da restauração',
    });
    rascunho.titulo = versao.titulo;
    rascunho.autor = versao.autor;
    rascunho.texto = versao.texto;
    if (versao.configuracao) rascunho.configuracao = { ...versao.configuracao };
    if (versao.proveniencia) rascunho.proveniencia = normalizarProveniencia(versao.proveniencia);
    if (rascunho.origem === 'exemplo') rascunho.origem = 'usuario';
    rascunho.atualizadoEm = this.agora();
    this.ativoId = rascunho.id;
    this.persistir();
    this.guardarVersao(rascunho.id, {
      titulo: versao.titulo,
      autor: versao.autor,
      texto: versao.texto,
      configuracao: versao.configuracao,
      versaoMotor,
      proveniencia: versao.proveniencia,
      origem: 'restauracao',
      nota: `Restaurada da versão de ${versao.criadoEm}`,
    });
    return { rascunho, versao };
  }

  exportarBackup() {
    return {
      schema: SCHEMA_BACKUP,
      versao: '0.2.0',
      exportadoEm: this.agora(),
      rascunhos: JSON.parse(JSON.stringify(this.rascunhos)),
    };
  }

  /**
   * Importa backup (com ou sem histórico; backups antigos sem versões
   * ganham versão inicial de migração). Devolve contagem e se persistiu:
   * a UI só anuncia sucesso se persistiu de verdade.
   */
  importarBackup(dados) {
    if (!dados || dados.schema !== SCHEMA_BACKUP || !Array.isArray(dados.rascunhos)) {
      return { adicionados: 0, rejeitados: 0, persistido: false, motivo: 'schema-invalido' };
    }
    const agoraRef = this.agora();
    const rejeitados = [];
    let adicionados = 0;
    for (const bruto of dados.rascunhos) {
      const rascunho = normalizarRascunho(bruto, { agoraRef, rejeitados });
      if (!rascunho) {
        // Item malformado de backup não some em silêncio (#64).
        rejeitados.push({ origem: 'rascunho', bruto });
        continue;
      }
      if (this.rascunhos.some((r) => r.id === rascunho.id)) {
        rascunho.id = this.gerarId('draft_imp');
      }
      rascunho.versoes = aplicarRetencao(rascunho.versoes);
      this.rascunhos.unshift(rascunho);
      adicionados++;
    }
    this._registrarRejeitados(rejeitados);
    this._garantirVersaoInicial('Versão inicial (importação)');
    const persistido = this.persistir();
    return { adicionados, rejeitados: rejeitados.length, persistido };
  }
}
