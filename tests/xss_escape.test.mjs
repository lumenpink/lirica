import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { escapeHTML } from '../site/escape.js';
import {
  gerarConteudoAuditoriaRima,
  rotuloQualidade,
  textoBadgePar,
} from '../site/rima-audit.js';

// Regressão do ticket #63 (XSS em innerHTML).
//
// O par abaixo é a saída REAL do motor joaju-lirica dev.21 para o poema
//   flor a<svg/onload=alert(1)>b
//   calor a<svg/onload=alert(1)>b
// (probe do ticket): o motor só limpa as BORDAS de cada palavra ao
// extrair o token terminal, então a carga com < e > no meio da palavra
// atravessa o contrato intacta em `tokens` e em `explicacao_prosa`.
// Antes da correção, gerarConteudoAuditoriaRima interpolava isso cru
// num template atribuído a innerHTML e o navegador materializava um
// <svg onload=...> executável.
const PAR_MALICIOSO = {
  auditoria: 'PalavraIdentica',
  classes_morfologicas: [['Vocábulo'], ['Vocábulo']],
  eh_cliche: false,
  estrofe: 0,
  explicacao_prosa: "Rima idêntica: a mesma palavra ('a<svg/onload=alert(1)>b') se repete no fecho dos versos.",
  motivo_cliche: null,
  qualidade: { codigo: 'identica', detalhe: null, grau: 'confirmada' },
  tokens: ['a<svg/onload=alert(1)>b', 'a<svg/onload=alert(1)>b'],
  versos: [1, 2],
};

test('escapeHTML escapa os cinco caracteres estruturais', () => {
  assert.equal(escapeHTML('<a href="x">&\''), '&lt;a href=&quot;x&quot;&gt;&amp;&#39;');
  assert.equal(escapeHTML('casa & mesa'), 'casa &amp; mesa');
  // & primeiro: entidade pré-existente não pode virar marcação.
  assert.equal(escapeHTML('&lt;svg&gt;'), '&amp;lt;svg&amp;gt;');
  assert.equal(escapeHTML(''), '');
  assert.equal(escapeHTML(null), '');
  assert.equal(escapeHTML(undefined), '');
  assert.equal(escapeHTML(42), '42');
});

test('auditoria de rima: token malicioso do motor sai escapado', () => {
  const html = gerarConteudoAuditoriaRima(PAR_MALICIOSO, undefined);
  assert.ok(!html.includes('<svg/onload'), 'carga crua vazou no template');
  assert.ok(!html.includes('<svg onload'), 'carga crua vazou no template');
  assert.ok(html.includes('a&lt;svg/onload=alert(1)&gt;b'), 'token devia aparecer como texto escapado');
  // A marcação legítima do painel continua de pé.
  assert.ok(html.includes('class="audit-card-header"'));
  assert.ok(html.includes('href="#ico-rima-indeterminada"'));
  assert.ok(html.includes('Rima Idêntica'));
});

test('auditoria de rima: prosa, detalhe, classes e clichê escapados', () => {
  const par = {
    ...PAR_MALICIOSO,
    classes_morfologicas: [['<img src=x>'], ['substantivo']],
    explicacao_prosa: 'Prosa com <script>alert(1)</script> embutido.',
    motivo_cliche: '<b onclick=alert(2)>clique</b>',
    eh_cliche: true,
    qualidade: {
      codigo: 'indeterminada',
      detalhe: 'Motivo <svg/onload=alert(3)>',
      grau: 'indeterminada',
    },
  };
  const html = gerarConteudoAuditoriaRima(par, undefined);
  assert.ok(!html.includes('<script>alert(1)</script>'));
  assert.ok(!html.includes('<img src=x>'));
  assert.ok(!html.includes('<b onclick=alert(2)>'));
  assert.ok(!html.includes('<svg/onload=alert(3)>'));
  assert.ok(html.includes('&lt;script&gt;alert(1)&lt;/script&gt;'));
});

test('auditoria de rima: código desconhecido (fallback do rótulo) escapado', () => {
  const par = {
    ...PAR_MALICIOSO,
    qualidade: { codigo: '<svg/onload=alert(9)>', detalhe: null, grau: '<i>x</i>' },
  };
  assert.equal(rotuloQualidade(par), '<svg/onload=alert(9)>');
  const html = gerarConteudoAuditoriaRima(par, undefined);
  assert.ok(!html.includes('<svg/onload=alert(9)>'));
  assert.ok(!html.includes('<i>x</i>'));
});

test('textoBadgePar devolve texto puro com a carga intacta como texto', () => {
  const texto = textoBadgePar(PAR_MALICIOSO, undefined);
  // Quem chama insere via nó de texto (createTextNode): a carga tem de
  // chegar literal, como texto — é o app.js quem garante o contexto.
  assert.equal(
    texto,
    'Idêntica: a<svg/onload=alert(1)>b × a<svg/onload=alert(1)>b',
  );
});

test('app.js não reintroduz os padrões crus do #63', () => {
  const app = readFileSync(new URL('../site/app.js', import.meta.url), 'utf8');
  // Badge do par interpolava tokens crus em innerHTML.
  assert.ok(!app.includes('${par.tokens['), 'tokens crus em template HTML');
  // Filtro de exemplos interpolado em innerHTML.
  assert.ok(!app.includes('${filtro}'), 'filtro cru em template HTML');
  // Observações da forma interpoladas em innerHTML.
  assert.ok(!app.includes('observacoes.map(o => `<div>${o}</div>`)'), 'observações cruas em innerHTML');
  // A auditoria de rima mora no módulo escapado, não no app.js.
  assert.ok(!app.includes('function gerarConteudoAuditoriaRima'));
  assert.ok(app.includes("from './rima-audit.js"));
  assert.ok(app.includes("from './escape.js"));
});

test('gabarito.html não interpola dado cru nem onclick inline', () => {
  const pagina = readFileSync(
    new URL('../site/docs/gabarito.html', import.meta.url),
    'utf8',
  );
  assert.ok(!pagina.includes('onclick="testarNoLab(\'${'), 'onclick inline com id interpolado');
  assert.ok(!pagina.includes('<strong>${p.titulo}</strong>'), 'título cru em innerHTML');
  assert.ok(pagina.includes('function escapeHTML'));
});
