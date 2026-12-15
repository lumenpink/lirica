import test from 'node:test';
import assert from 'node:assert/strict';

import {
  CHAVES,
  LojaRascunhos,
  aplicarRetencao,
  diffVersos,
  textoVazio,
} from '../site/drafts.js';
import { EXEMPLO_PADRAO } from '../site/exemplo-padrao.js';

function storageFalso(inicial = {}) {
  const mapa = new Map(Object.entries(inicial));
  return {
    mapa,
    getItem: (k) => (mapa.has(k) ? mapa.get(k) : null),
    setItem: (k, v) => mapa.set(k, String(v)),
    removeItem: (k) => mapa.delete(k),
  };
}

function relogio() {
  let t = 0;
  return () => new Date(Date.UTC(2026, 11, 12, 12, 0, t++)).toISOString();
}

function lojaNova(storage = storageFalso()) {
  let n = 0;
  return new LojaRascunhos(storage, {
    agora: relogio(),
    gerarId: (prefixo) => `${prefixo}_${++n}`,
  });
}

const CONFIG = { castilho: true, pontuacao: true, dierese: false, rima: true };
const atualDe = (texto, titulo = 'Meu poema', autor = 'Eu') => ({
  titulo,
  autor,
  texto: `# ${titulo}\n## ${autor}\n\n${texto}`,
  configuracao: CONFIG,
  versaoMotor: 'teste',
});

test('bootstrap com armazenamento vazio apresenta o exemplo e cria rascunho dele', () => {
  const storage = storageFalso();
  const loja = lojaNova(storage);
  assert.equal(loja.carregar().acao, 'exemplo');

  const { rascunho } = loja.carregarExemplo(EXEMPLO_PADRAO, null, {
    configuracao: CONFIG,
    versaoMotor: 'teste',
  });
  assert.equal(rascunho.origem, 'exemplo');
  assert.match(rascunho.texto, /Amor é fogo que arde sem se ver/);
  assert.equal(rascunho.versoes.length, 1);
  assert.equal(rascunho.versoes[0].origem, 'exemplo');
  assert.equal(storage.mapa.get(CHAVES.jaEsteveAqui), '1');

  // Segunda visita: carrega o rascunho, não sorteia exemplo novo.
  const loja2 = lojaNova(storage);
  const boot = loja2.carregar();
  assert.equal(boot.acao, 'rascunho');
  assert.equal(boot.rascunho.id, rascunho.id);
});

test('exemplo padrão é soneto inteiro em domínio público, sem Vinicius nem Profana', () => {
  const versos = EXEMPLO_PADRAO.texto.split('\n').filter((l) => l.trim());
  assert.equal(versos.length, 14);
  assert.equal(EXEMPLO_PADRAO.autor, 'Luís de Camões');
  assert.equal(EXEMPLO_PADRAO.licenca, 'Domínio público');
});

test('com rascunhos, bootstrap carrega o mais recente por atualizadoEm', () => {
  const storage = storageFalso({
    [CHAVES.rascunhos]: JSON.stringify([
      { id: 'a', titulo: 'Antigo', autor: '', texto: 'verso antigo', atualizadoEm: '2026-01-01T00:00:00.000Z' },
      { id: 'b', titulo: 'Recente', autor: '', texto: 'verso recente', atualizadoEm: '2026-06-01T00:00:00.000Z' },
    ]),
    [CHAVES.ativoId]: 'a',
  });
  const loja = lojaNova(storage);
  const boot = loja.carregar();
  assert.equal(boot.acao, 'rascunho');
  assert.equal(boot.rascunho.id, 'b');
  // Rascunhos antigos sem histórico ganham versão inicial de migração.
  assert.equal(boot.rascunho.versoes.length, 1);
});

test('apagar todos os rascunhos deixa marcador e o exemplo não volta', () => {
  const storage = storageFalso();
  const loja = lojaNova(storage);
  loja.carregar();
  const { rascunho } = loja.carregarExemplo(EXEMPLO_PADRAO, null, {});
  loja.excluir(rascunho.id);
  assert.equal(loja.rascunhos.length, 0);
  assert.equal(storage.mapa.get(CHAVES.rascunhos), '[]');
  assert.equal(storage.mapa.has(CHAVES.legado), false);

  const loja2 = lojaNova(storage);
  assert.equal(loja2.carregar().acao, 'vazio');
});

test('clicar em exemplo grava o texto atual antes, sem sobrescrever o rascunho', () => {
  const loja = lojaNova();
  loja.carregar();
  loja.salvarAtual(atualDe('meu verso precioso'));
  const meuId = loja.ativoId;

  const { rascunho: exemplo } = loja.carregarExemplo(EXEMPLO_PADRAO, atualDe('meu verso precioso'), {
    configuracao: CONFIG,
    versaoMotor: 'teste',
  });
  assert.notEqual(exemplo.id, meuId);
  const meu = loja.rascunhos.find((r) => r.id === meuId);
  assert.match(meu.texto, /meu verso precioso/);
  assert.ok(meu.versoes.length >= 1, 'snapshot do texto atual antes da troca');

  // Editar o exemplo não toca no rascunho anterior.
  loja.salvarAtual(atualDe('exemplo editado', exemplo.titulo, exemplo.autor));
  assert.match(loja.rascunhos.find((r) => r.id === meuId).texto, /meu verso precioso/);
  assert.equal(loja.ativo().origem, 'usuario');
});

test('texto vazio não cria rascunho lixo e exemplo intacto não duplica', () => {
  const loja = lojaNova();
  loja.carregar();
  loja.salvarAtual({ titulo: '', autor: '', texto: '\n\n', configuracao: CONFIG });
  assert.equal(loja.rascunhos.length, 0);

  const um = loja.carregarExemplo(EXEMPLO_PADRAO, { titulo: '', autor: '', texto: '', configuracao: CONFIG }, {});
  const dois = loja.carregarExemplo(EXEMPLO_PADRAO, atualDe(um.rascunho.texto), {});
  assert.equal(dois.reutilizado, true);
  assert.equal(loja.rascunhos.filter((r) => r.origem === 'exemplo').length, 1);
});

test('limpar arquiva o atual, começa em branco e desfazer restaura', () => {
  const loja = lojaNova();
  loja.carregar();
  loja.salvarAtual(atualDe('não me apague'));
  const { arquivado, branco } = loja.limpar(atualDe('não me apague'), { configuracao: CONFIG });
  assert.equal(loja.ativo().id, branco.id);
  assert.equal(textoVazio(branco.texto), true);
  assert.match(arquivado.texto, /não me apague/);

  const restaurado = loja.desfazerLimpar({ arquivado, branco });
  assert.equal(restaurado.id, arquivado.id);
  assert.equal(loja.ativo().id, arquivado.id);
  assert.equal(loja.rascunhos.some((r) => r.id === branco.id), false);
});

test('blob corrompido entra em modo protegido e nunca é sobrescrito', () => {
  const storage = storageFalso({ [CHAVES.rascunhos]: '{isto não é json' });
  const loja = lojaNova(storage);
  assert.equal(loja.carregar().acao, 'corrompido');
  assert.equal(loja.erro, 'corrompido');

  loja.salvarAtual(atualDe('tentativa de escrita'));
  assert.equal(storage.mapa.get(CHAVES.rascunhos), '{isto não é json');
  assert.equal(loja.blobCorrompido, '{isto não é json');

  // Só sai do modo protegido por descarte explícito.
  loja.descartarCorrompido();
  assert.equal(loja.erro, null);
  assert.equal(storage.mapa.get(CHAVES.rascunhos), '[]');
});

test('armazenamento cheio marca erro, suspende snapshot e não poda manual', () => {
  const storage = storageFalso();
  const loja = lojaNova(storage);
  loja.carregar();
  loja.salvarAtual(atualDe('verso um'));
  const id = loja.ativoId;
  loja.guardarVersao(id, { ...atualDe('verso um'), origem: 'manual', nota: 'importante' });

  // A partir daqui, toda escrita falha como quota.
  storage.setItem = () => {
    const err = new Error('cheio');
    err.name = 'QuotaExceededError';
    throw err;
  };
  const resultado = loja.guardarVersao(id, { ...atualDe('verso dois'), origem: 'autosave' });
  assert.equal(resultado.adicionada, false);
  assert.equal(resultado.motivo, 'quota');
  assert.equal(loja.erro, 'quota');
  assert.equal(loja.autosaveSuspenso, true);
  assert.ok(loja.ativo().versoes.some((v) => v.origem === 'manual' && v.nota === 'importante'));

  // Autosave suspenso não tenta de novo; manual fica em memória com erro.
  assert.equal(loja.guardarVersao(id, { ...atualDe('verso três'), origem: 'autosave' }).motivo, 'autosave-suspenso');
  const manual = loja.guardarVersao(id, { ...atualDe('verso três'), origem: 'manual' });
  assert.equal(manual.adicionada, true);
  assert.equal(manual.persistido, false);
});

test('versionamento: dedupe por hash, retenção de 50 automáticas, manuais intactas', () => {
  const loja = lojaNova();
  loja.carregar();
  loja.salvarAtual(atualDe('verso 0'));
  const id = loja.ativoId;

  const a = loja.guardarVersao(id, { ...atualDe('verso 0'), origem: 'autosave' });
  const b = loja.guardarVersao(id, { ...atualDe('verso 0'), origem: 'autosave' });
  assert.equal(a.adicionada, true);
  assert.equal(b.adicionada, false);
  assert.equal(b.motivo, 'duplicada');

  loja.guardarVersao(id, { ...atualDe('verso 0'), origem: 'manual', nota: 'guardar' });
  for (let i = 1; i <= 60; i++) {
    loja.guardarVersao(id, { ...atualDe(`verso ${i}`), origem: 'autosave' });
  }
  const versoes = loja.ativo().versoes;
  assert.equal(versoes.filter((v) => v.origem === 'autosave').length, 50);
  assert.equal(versoes.filter((v) => v.origem === 'manual').length, 1);
  assert.match(versoes[versoes.length - 1].texto, /verso 60/);

  // aplicarRetencao isolada também preserva exemplo/restauração.
  const mistas = [
    { id: 'e', origem: 'exemplo' },
    ...Array.from({ length: 55 }, (_, i) => ({ id: `a${i}`, origem: 'autosave' })),
    { id: 'r', origem: 'restauracao' },
  ];
  const retidas = aplicarRetencao(mistas);
  assert.equal(retidas.filter((v) => v.origem === 'autosave').length, 50);
  assert.ok(retidas.some((v) => v.id === 'e') && retidas.some((v) => v.id === 'r'));
});

test('versão guarda texto, título, autor, configuração, motor, origem e horário', () => {
  const loja = lojaNova();
  loja.carregar();
  loja.salvarAtual(atualDe('verso'));
  const { versao } = loja.guardarVersao(loja.ativoId, {
    ...atualDe('verso'),
    origem: 'manual',
    nota: 'antes de mexer',
  });
  assert.equal(versao.titulo, 'Meu poema');
  assert.equal(versao.autor, 'Eu');
  assert.deepEqual(versao.configuracao, CONFIG);
  assert.equal(versao.versaoMotor, 'teste');
  assert.equal(versao.origem, 'manual');
  assert.equal(versao.nota, 'antes de mexer');
  assert.ok(versao.criadoEm && versao.hash);
});

test('restaurar cria versão nova e preserva o estado anterior', () => {
  const loja = lojaNova();
  loja.carregar();
  loja.salvarAtual(atualDe('primeira versão do verso'));
  const id = loja.ativoId;
  const { versao: v1 } = loja.guardarVersao(id, { ...atualDe('primeira versão do verso'), origem: 'manual' });
  loja.salvarAtual(atualDe('verso reescrito'));
  const totalAntes = loja.ativo().versoes.length;

  const resultado = loja.restaurarVersao(id, v1.id, { versaoMotor: 'teste' });
  assert.match(resultado.rascunho.texto, /primeira versão do verso/);
  const versoes = loja.ativo().versoes;
  assert.ok(versoes.length > totalAntes);
  assert.equal(versoes[versoes.length - 1].origem, 'restauracao');
  assert.ok(versoes.some((v) => /verso reescrito/.test(v.texto)), 'estado pré-restauração guardado');
  assert.ok(versoes.some((v) => v.id === v1.id), 'versão original continua no histórico');
});

test('backup JSON inclui histórico e importação antiga sem versões migra', () => {
  const loja = lojaNova();
  loja.carregar();
  loja.salvarAtual(atualDe('verso com história'));
  loja.guardarVersao(loja.ativoId, { ...atualDe('verso com história'), origem: 'manual' });
  const backup = loja.exportarBackup();
  assert.equal(backup.schema, 'lirica-drafts-v1');
  assert.equal(backup.rascunhos[0].versoes.length, 1);

  const loja2 = lojaNova();
  loja2.carregar();
  const imp = loja2.importarBackup(backup);
  assert.equal(imp.adicionados, 1);
  assert.equal(imp.persistido, true);
  assert.equal(loja2.rascunhos[0].versoes.length, 1);

  const antigo = {
    schema: 'lirica-drafts-v1',
    versao: '0.1.0',
    rascunhos: [{ id: 'velho', titulo: 'Velho', autor: '', texto: 'verso velho', atualizadoEm: '2026-01-01T00:00:00.000Z' }],
  };
  const imp2 = loja2.importarBackup(antigo);
  assert.equal(imp2.adicionados, 1);
  assert.equal(loja2.rascunhos.find((r) => r.id === 'velho').versoes.length, 1);

  assert.equal(loja2.importarBackup({ schema: 'outro', rascunhos: [] }).motivo, 'schema-invalido');
});

test('migração do rascunho legado de chave única', () => {
  const storage = storageFalso({ [CHAVES.legado]: '# Título\n\nverso legado' });
  const loja = lojaNova(storage);
  const boot = loja.carregar();
  assert.equal(boot.acao, 'rascunho');
  assert.match(boot.rascunho.texto, /verso legado/);
  assert.ok(storage.mapa.has(CHAVES.rascunhos));
});

test('diffVersos marca adicionados, removidos e iguais verso a verso', () => {
  const diff = diffVersos('um\ndois\ntrês', 'um\nDOIS\ntrês\nquatro');
  assert.deepEqual(
    diff.map((d) => `${d.tipo}:${d.texto}`),
    ['igual:um', 'removido:dois', 'adicionado:DOIS', 'igual:três', 'adicionado:quatro'],
  );
  assert.equal(textoVazio('# Só título\n## Só autor\n\n'), true);
  assert.equal(textoVazio('verso'), false);
});

test('proveniência do contrato acompanha rascunho, versão e backup (#54)', () => {
  const proveniencia = {
    schema_version: '1.2',
    engine_version: '1.0.1-dev.17+20261212.95dcf37',
    config: {
      elidir_pontuacao: true,
      dierese_crescente: false,
      contagem_castilho: true,
      analisar_rima: true,
      metro_alvo: 'decassilabo_heroico',
    },
  };
  const loja = lojaNova();
  loja.carregar();
  const { rascunho } = loja.salvarAtual({
    titulo: 'Poema',
    autor: 'Eu',
    texto: 'Amor é fogo que arde sem se ver,',
    configuracao: CONFIG,
    proveniencia,
  });
  assert.deepEqual(rascunho.proveniencia, proveniencia);

  const { versao } = loja.guardarVersao(rascunho.id, {
    titulo: 'Poema',
    autor: 'Eu',
    texto: 'Amor é fogo que arde sem se ver,',
    configuracao: CONFIG,
    versaoMotor: proveniencia.engine_version,
    proveniencia,
    origem: 'manual',
  });
  assert.deepEqual(versao.proveniencia, proveniencia);

  const backup = loja.exportarBackup();
  assert.deepEqual(backup.rascunhos[0].proveniencia, proveniencia);
  assert.deepEqual(backup.rascunhos[0].versoes[0].proveniencia, proveniencia);
});

test('item malformado em array válido vai para a quarentena e nunca some (#64)', () => {
  const blob = JSON.stringify([
    { id: 'bom', titulo: 'Bom', autor: '', texto: 'verso bom', atualizadoEm: '2026-01-01T00:00:00.000Z' },
    { id: 'quebrado', titulo: 'Quebrado', autor: '', texto: 42, atualizadoEm: '2026-02-01T00:00:00.000Z' },
  ]);
  const storage = storageFalso({ [CHAVES.rascunhos]: blob });
  const loja = lojaNova(storage);
  const boot = loja.carregar();
  assert.equal(boot.acao, 'rascunho');
  assert.deepEqual(loja.rascunhos.map((r) => r.id), ['bom']);
  assert.equal(loja.erro, null);
  assert.equal(loja.quarentena.length, 1);
  assert.equal(loja.quarentena[0].bruto.id, 'quebrado');

  // A próxima gravação preserva o item na quarentena em vez de apagá-lo.
  loja.salvarAtual({ titulo: 'Bom', autor: '', texto: 'verso bom editado', configuracao: CONFIG });
  const quarentenaGravada = JSON.parse(storage.mapa.get(CHAVES.quarentena));
  assert.equal(quarentenaGravada.length, 1);
  assert.equal(quarentenaGravada[0].bruto.id, 'quebrado');
  assert.equal(quarentenaGravada[0].bruto.texto, 42);

  // A quarentena sobrevive ao recarregar a página.
  const loja2 = lojaNova(storage);
  loja2.carregar();
  assert.equal(loja2.quarentena.length, 1);

  // Só sai por descarte explícito.
  loja2.descartarQuarentena();
  assert.equal(loja2.quarentena.length, 0);
  assert.equal(storage.mapa.has(CHAVES.quarentena), false);
});

test('versão malformada dentro de rascunho válido também vai para a quarentena (#64)', () => {
  const blob = JSON.stringify([
    {
      id: 'com-versoes',
      titulo: 'Com versões',
      autor: '',
      texto: 'verso atual',
      atualizadoEm: '2026-01-01T00:00:00.000Z',
      versoes: [
        { id: 'v-ok', criadoEm: '2026-01-01T00:00:00.000Z', origem: 'manual', titulo: 'Com versões', autor: '', texto: 'verso guardado', versaoMotor: 'x' },
        { id: 'v-quebrada', criadoEm: '2026-01-02T00:00:00.000Z', origem: 'manual', titulo: 'Com versões', autor: '', texto: null, versaoMotor: 'x' },
      ],
    },
  ]);
  const loja = lojaNova(storageFalso({ [CHAVES.rascunhos]: blob }));
  loja.carregar();
  assert.equal(loja.rascunhos[0].versoes.map((v) => v.id).join(','), 'v-ok');
  assert.equal(loja.quarentena.length, 1);
  assert.equal(loja.quarentena[0].origem, 'versao');
  assert.equal(loja.quarentena[0].bruto.id, 'v-quebrada');
});

test('data futura de backup não domina o mais recente para sempre (#64)', () => {
  const blob = JSON.stringify([
    { id: 'atual', titulo: 'Atual', autor: '', texto: 'verso atual', atualizadoEm: '2026-12-12T12:00:00.000Z' },
    { id: 'futuro', titulo: 'Futuro', autor: '', texto: 'verso futuro', atualizadoEm: '2999-01-01T00:00:00.000Z' },
  ]);
  const loja = lojaNova(storageFalso({ [CHAVES.rascunhos]: blob }));
  loja.carregar();
  const futuro = loja.rascunhos.find((r) => r.id === 'futuro');
  // Limitada ao relógio injetado dos testes (2026-12-12), não a 2999.
  assert.ok(Date.parse(futuro.atualizadoEm) <= Date.parse('2026-12-12T12:01:00.000Z'));
  // Empate no teto não basta: o editado de verdade continua vencendo
  // depois de qualquer edição nova.
  loja.abrir('atual', null);
  loja.salvarAtual({ titulo: 'Atual', autor: '', texto: 'verso atual editado', configuracao: CONFIG });
  assert.equal(loja.maisRecente().id, 'atual');
});

test('data inválida vira época: não vence ordenação nem vira Invalid Date (#64)', () => {
  const blob = JSON.stringify([
    { id: 'ok', titulo: 'Ok', autor: '', texto: 'verso ok', atualizadoEm: '2026-01-01T00:00:00.000Z' },
    { id: 'banana', titulo: 'Banana', autor: '', texto: 'verso banana', atualizadoEm: 'banana', criadoEm: 'banana' },
  ]);
  const loja = lojaNova(storageFalso({ [CHAVES.rascunhos]: blob }));
  loja.carregar();
  const banana = loja.rascunhos.find((r) => r.id === 'banana');
  assert.equal(banana.atualizadoEm, '1970-01-01T00:00:00.000Z');
  assert.equal(banana.criadoEm, '1970-01-01T00:00:00.000Z');
  assert.notEqual(new Date(banana.atualizadoEm).toString(), 'Invalid Date');
  assert.equal(loja.maisRecente().id, 'ok');
});

test('importação com item malformado e data futura: quarentena e saneamento (#64)', () => {
  const loja = lojaNova();
  loja.carregar();
  const backup = {
    schema: 'lirica-drafts-v1',
    versao: '0.2.0',
    rascunhos: [
      { id: 'imp-ok', titulo: 'Importado', autor: '', texto: 'verso importado', atualizadoEm: '2026-03-01T00:00:00.000Z' },
      { id: 'imp-quebrado', titulo: 'Quebrado', autor: '', texto: { nao: 'string' }, atualizadoEm: '2026-03-01T00:00:00.000Z' },
      { id: 'imp-futuro', titulo: 'Futuro', autor: '', texto: 'verso do futuro', atualizadoEm: '2999-01-01T00:00:00.000Z' },
    ],
  };
  const resultado = loja.importarBackup(backup);
  assert.equal(resultado.adicionados, 2);
  assert.equal(resultado.rejeitados, 1);
  assert.equal(resultado.persistido, true);
  assert.equal(loja.quarentena.length, 1);
  assert.equal(loja.quarentena[0].bruto.id, 'imp-quebrado');
  const futuro = loja.rascunhos.find((r) => r.id === 'imp-futuro');
  assert.ok(Date.parse(futuro.atualizadoEm) < Date.parse('2999-01-01T00:00:00.000Z'));
});

test('rascunho antigo sem proveniência migra com null, sem quebrar (#54)', () => {
  const antigo = JSON.stringify([
    {
      id: 'antigo',
      titulo: 'Antigo',
      autor: '',
      texto: 'verso antigo',
      atualizadoEm: '2026-01-01T00:00:00.000Z',
      versoes: [
        {
          id: 'v1',
          criadoEm: '2026-01-01T00:00:00.000Z',
          origem: 'manual',
          titulo: 'Antigo',
          autor: '',
          texto: 'verso antigo',
          versaoMotor: 'desconhecida',
        },
      ],
    },
  ]);
  const loja = lojaNova(storageFalso({ [CHAVES.rascunhos]: antigo }));
  const boot = loja.carregar();
  assert.equal(boot.acao, 'rascunho');
  assert.equal(boot.rascunho.proveniencia, null);
  assert.equal(boot.rascunho.versoes[0].proveniencia, null);
});
