import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { mapearCorpusParaExemplos } from '../site/exemplos-corpus.js';

// Regressão do restante do ticket #53: a galeria de exemplos lista o
// corpus canônico a partir de site/gabarito.json (fonte única,
// sincronizada com o joaju-lirica), aposentando a lista hardcoded de
// 10 exemplos que o WASM servia ao modal.

const gabarito = JSON.parse(
  readFileSync(new URL('../site/gabarito.json', import.meta.url), 'utf8'),
);
const app = readFileSync(new URL('../site/app.js', import.meta.url), 'utf8');

test('o corpus inteiro vira exemplos da galeria (67 poemas)', () => {
  const exemplos = mapearCorpusParaExemplos(gabarito);
  assert.equal(exemplos.length, 67);
  for (const ex of exemplos) {
    assert.equal(typeof ex.titulo, 'string');
    assert.ok(ex.titulo.length > 0);
    assert.equal(typeof ex.autor, 'string');
    assert.equal(typeof ex.texto, 'string');
    assert.ok(ex.texto.trim().length > 0);
    // Nenhum exemplo carrega diretivas %% (invariante da lista antiga).
    assert.ok(!ex.texto.includes('%%'), `diretiva %% em ${ex.id}`);
  }
});

test('época do corpus vira o selo de gênero do cartão', () => {
  const exemplos = mapearCorpusParaExemplos(gabarito);
  const dinis = exemplos.find((e) => e.id === 'dom_dinis_flores');
  assert.ok(dinis);
  assert.equal(dinis.autor, 'Dom Dinis');
  assert.equal(dinis.genero, 'Trovadorismo');
  const camoes = exemplos.find((e) => e.autor === 'Luís de Camões');
  assert.ok(camoes, 'Camões presente no corpus');
  assert.equal(camoes.texto.split('\n').filter((l) => l.trim()).length, 14);
});

test('entradas malformadas do corpus são ignoradas, nunca quebram a galeria', () => {
  const exemplos = mapearCorpusParaExemplos([
    { id: 'ok', titulo: 'Ok', autor: 'Alguém', epoca: 'X', texto: 'verso' },
    { id: 'sem-texto', titulo: 'Sem texto', autor: 'Alguém', epoca: 'X' },
    { id: 'texto-numero', titulo: 'Número', autor: 'Alguém', epoca: 'X', texto: 7 },
    null,
    'lixo',
  ]);
  assert.deepEqual(
    exemplos.map((e) => e.id),
    ['ok'],
  );
  assert.deepEqual(mapearCorpusParaExemplos(null), []);
  assert.deepEqual(mapearCorpusParaExemplos({}), []);
});

test('app.js carrega a galeria do gabarito, não da lista hardcoded do WASM', () => {
  assert.match(app, /from '\.\/exemplos-corpus\.js(\?[^']*)?'/);
  assert.match(app, /fetch\('gabarito\.json'\)/);
  assert.match(app, /mapearCorpusParaExemplos\(/);
  assert.doesNotMatch(app, /carregar_exemplos\(\)/);
});
