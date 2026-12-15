import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { mapearCorpusParaExemplos } from '../site/exemplos-corpus.js';

// Regressão do ticket #79 (selo de gênero transbordando o cartão).
//
// Guardas de fonte no padrão das suítes irmãs: o defeito mora no CSS de
// apresentação, então os testes leem o style.css real e conferem as
// propriedades que impedem o transbordo. A prova comportamental (medição
// no DOM dos 67 cartões a 1280px e 380px, antes +1,56px/+10,1px no selo
// mais longo e depois 0) está registrada no laudo ph9 do ticket.

const css = readFileSync(new URL('../site/style.css', import.meta.url), 'utf8');
const gabarito = JSON.parse(
  readFileSync(new URL('../site/gabarito.json', import.meta.url), 'utf8'),
);

function blocoCss(seletor) {
  const m = css.match(new RegExp(`${seletor.replace('.', '\\.')}\\s*\\{([^}]*)\\}`));
  assert.ok(m, `regra ${seletor} presente no style.css`);
  return m[1];
}

test('o selo de gênero pode encolher e quebrar dentro do cartão', () => {
  const badge = blocoCss('.exemplo-card-badge');
  assert.ok(
    !/white-space:\s*nowrap/.test(badge),
    'selo sem white-space: nowrap (era a causa do transbordo)',
  );
  assert.match(badge, /min-width:\s*0/, 'selo com min-width: 0 para o flex encolher');
});

test('o título do cartão pode encolher no cabeçalho flex', () => {
  const titulo = blocoCss('.exemplo-card-title');
  assert.match(titulo, /min-width:\s*0/, 'título com min-width: 0 para o flex encolher');
});

test('o gênero mais longo do corpus é o do defeito medido', () => {
  const generos = mapearCorpusParaExemplos(gabarito)
    .map((ex) => ex.genero)
    .filter(Boolean);
  assert.ok(generos.length >= 67, 'corpus com gênero em todos os cartões');
  const maisLongo = generos.reduce((a, b) => (b.length > a.length ? b : a));
  assert.equal(maisLongo, 'Tradição Clássica / Peninsular');
});
