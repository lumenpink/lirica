import test from 'node:test';
import assert from 'node:assert/strict';

import {
  isIgnoredVerseLine,
  mapVersesToParsed,
} from '../site/verse-sync.js';

test('isIgnoredVerseLine identifica linhas vazias, metadados markdown e diretivas %%', () => {
  assert.equal(isIgnoredVerseLine(''), true);
  assert.equal(isIgnoredVerseLine('   \t '), true);
  assert.equal(isIgnoredVerseLine('# Título'), true);
  assert.equal(isIgnoredVerseLine('## Autor'), true);
  assert.equal(isIgnoredVerseLine('#'), true);
  assert.equal(isIgnoredVerseLine('##'), true);
  assert.equal(isIgnoredVerseLine('  %%metro: decassilabo'), true);
  assert.equal(isIgnoredVerseLine('Amor é fogo que arde sem se ver'), false);
  assert.equal(isIgnoredVerseLine('#tag sem espaco'), false);
});

test('mapVersesToParsed não desloca o verso seguinte quando um verso intermediário fica vazio', () => {
  const verses = ['Rosa', '', 'Flor'];
  // O motor Rust ignora a linha vazia e retorna apenas 2 versos em webData.versos
  const parsed = [
    { original: 'Rosa', rima: 'A' },
    { original: 'Flor', rima: 'B' },
  ];

  const mapped = mapVersesToParsed(verses, parsed);

  assert.equal(mapped.length, 3);
  assert.deepEqual(mapped[0], {
    verseIndex: 0,
    isEmpty: false,
    isIgnored: false,
    lineNumber: 1,
    stanzaIndex: 0,
    vData: parsed[0],
  });
  assert.deepEqual(mapped[1], {
    verseIndex: 1,
    isEmpty: true,
    isIgnored: true,
    lineNumber: null,
    stanzaIndex: 0,
    vData: null,
  });
  assert.deepEqual(mapped[2], {
    verseIndex: 2,
    isEmpty: false,
    isIgnored: false,
    lineNumber: 2,
    stanzaIndex: 1,
    vData: parsed[1],
  });
});

test('mapVersesToParsed não desloca versos quando há linhas # ou %% nem duplica índice de estrofe em linhas vazias consecutivas', () => {
  const verses = ['', '# Titulo', 'Verso um', '', '', '%%diretiva', 'Verso dois', ''];
  const parsed = [
    { original: 'Verso um', rima: 'A' },
    { original: 'Verso dois', rima: 'A' },
  ];

  const mapped = mapVersesToParsed(verses, parsed);

  assert.equal(mapped[2].lineNumber, 1);
  assert.equal(mapped[2].stanzaIndex, 0);
  assert.equal(mapped[2].vData.original, 'Verso um');

  assert.equal(mapped[5].isIgnored, true);
  assert.equal(mapped[5].vData, null);

  assert.equal(mapped[6].lineNumber, 2);
  assert.equal(mapped[6].stanzaIndex, 1);
  assert.equal(mapped[6].vData.original, 'Verso dois');
});
