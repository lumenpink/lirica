/**
 * Escape HTML de uso único do site (ticket #63).
 *
 * Todo dado que vem do poema, do usuário ou do contrato JSON do motor e
 * entra em uma string atribuída a `innerHTML` passa por aqui antes.
 * Marcação gerada pelo próprio código (ícones SVG, classes, estrutura
 * dos painéis) NÃO é escapada — ela é o template; o que se escapa é o
 * dado interpolado dentro dele.
 *
 * Módulo puro, sem DOM: testado em tests/xss_escape.test.mjs.
 */

const ENTIDADES = {
  '&': '&amp;',
  '<': '&lt;',
  '>': '&gt;',
  '"': '&quot;',
  "'": '&#39;',
};

/**
 * Escapa os cinco caracteres estruturais do HTML em `valor`.
 * Valores não-string são convertidos com String(); null/undefined
 * viram string vazia.
 *
 * @param {*} valor
 * @returns {string}
 */
export function escapeHTML(valor) {
  if (valor === null || valor === undefined) return '';
  return String(valor).replace(/[&<>"']/g, (c) => ENTIDADES[c]);
}
