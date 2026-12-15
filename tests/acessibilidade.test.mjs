import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

// Regressão do ticket #56 (acessibilidade do laboratório).
//
// Guardas de fonte no padrão das suítes irmãs: o comportamento mora em
// HTML/CSS/JS de apresentação, então os testes leem os arquivos reais
// e conferem as propriedades que o ticket exige — incluindo o cálculo
// de contraste WCAG sobre os valores efetivos das variáveis do tema.

const css = readFileSync(new URL('../site/style.css', import.meta.url), 'utf8');
const html = readFileSync(new URL('../site/index.html', import.meta.url), 'utf8');
const app = readFileSync(new URL('../site/app.js', import.meta.url), 'utf8');

function variavelCss(nome) {
  const m = css.match(new RegExp(`${nome}:\\s*(#[0-9a-fA-F]{6})`));
  assert.ok(m, `variável ${nome} presente no tema`);
  return m[1];
}

function luminancia(hex) {
  const h = hex.replace('#', '');
  const canal = (i) => {
    const c = parseInt(h.slice(i, i + 2), 16) / 255;
    return c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
  };
  return 0.2126 * canal(0) + 0.7152 * canal(2) + 0.0722 * canal(4);
}

function contraste(fg, bg) {
  const [l1, l2] = [luminancia(fg), luminancia(bg)].sort((a, b) => b - a);
  return (l1 + 0.05) / (l2 + 0.05);
}

test('texto muted e secundário têm contraste AA (4,5:1) em todas as superfícies', () => {
  const superficies = ['--bg-primary', '--bg-secondary', '--bg-tertiary', '--bg-elevated'].map(
    variavelCss,
  );
  for (const texto of ['--text-muted', '--text-secondary']) {
    for (const fundo of superficies) {
      const razao = contraste(variavelCss(texto), fundo);
      assert.ok(razao >= 4.5, `${texto} sobre ${fundo}: ${razao.toFixed(2)}:1 < 4,5:1`);
    }
  }
});

test('inputs de título, autor e texto bruto têm nome acessível', () => {
  for (const id of ['input-titulo', 'input-autor', 'raw-textarea']) {
    const rotulo = new RegExp(`<label[^>]*for="${id}"`);
    const aria = new RegExp(`id="${id}"[^>]*aria-label=`);
    assert.ok(rotulo.test(html) || aria.test(html), `#${id} sem <label> nem aria-label`);
  }
  // Inputs de verso gerados pelo JS anunciam o número do verso.
  assert.match(app, /setAttribute\('aria-label', `Verso \$\{idx \+ 1\}`\)/);
});

test('foco visível: badges compactos e meta-inputs têm regra :focus-visible', () => {
  assert.match(css, /\.badge-rima-compact:focus-visible/);
  assert.match(css, /\.badge-metro-compact:focus-visible/);
  assert.match(css, /\.meta-input:focus-visible/);
  // Classe utilitária para texto só de leitor de tela (labels e resumo).
  assert.match(css, /\.sr-only\s*\{/);
});

test('modais passam pela armadilha de foco com devolução (mostrarModal/ocultarModal)', () => {
  assert.match(app, /function mostrarModal\(modal\)/);
  assert.match(app, /function ocultarModal\(modal\)/);
  // Nenhuma abertura/fechamento direto de modal fora das auxiliares:
  // as atribuições `X.hidden = false/true` restantes são de elementos
  // que não são modais (aviso, toast, painéis).
  const diretos = app.match(/modal\w*\.hidden = (false|true)/g) || [];
  assert.deepEqual(diretos, [], `aberturas diretas restantes: ${diretos.join(', ')}`);
  assert.match(app, /mostrarModal\(modalExemplos\)/);
  assert.match(app, /mostrarModal\(modalLegenda\)/);
  assert.match(app, /mostrarModal\(modalExportar\)/);
  assert.match(app, /mostrarModal\(modalRascunhos\)/);
});

test('badges de verso são <button> nativos, sem role/tabindex manuais', () => {
  assert.match(app, /createElement\('button'\)/);
  assert.doesNotMatch(app, /rhymeBadge\.setAttribute\('role', 'button'\)/);
  assert.doesNotMatch(app, /meterBadge\.setAttribute\('role', 'button'\)/);
});

test('resumo da escansão é anunciado em região aria-live', () => {
  assert.match(html, /id="resumo-escansao"[^>]*aria-live="polite"/);
  assert.match(app, /anunciarResumoEscansao/);
});

test('prefers-reduced-motion é respeitado no CSS', () => {
  // O bloco precisa existir de verdade (não só ser citado em
  // comentário) e anular durações de transição/animação.
  assert.match(css, /@media \(prefers-reduced-motion: reduce\) \{[^}]*transition-duration/s);
  assert.match(css, /@media \(prefers-reduced-motion: reduce\) \{[^}]*animation-duration/s);
});
