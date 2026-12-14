/**
 * Rótulos e HTML do painel de auditoria de rimas (ticket #63).
 *
 * Módulo puro, sem DOM, no padrão de verse-sync.js/drafts.js: o app.js
 * importa daqui e os testes de regressão (tests/xss_escape.test.mjs)
 * exercem as mesmas funções que vão para a tela.
 *
 * Segurança: `par` vem do contrato JSON do motor e carrega texto do
 * poema (tokens terminais, prosa explicativa, detalhe, motivo de
 * clichê). O motor NÃO sanitiza esse texto — um token como
 * `a<svg/onload=alert(1)>b` atravessa o contrato intacto (probe do
 * ticket #63). Por isso TODO dado de `par` interpolado no template
 * passa por escapeHTML; só a marcação do próprio painel (classes,
 * ícone SVG casado por código) entra crua.
 */

// Sem sufixo ?v= aqui: este import interno precisa resolver também
// no node --test; o cache-busting mora nas importações do app.js.
import { escapeHTML } from './escape.js';

// Rótulos e glifos de rima casados pelo código estável
// qualidade.codigo do contrato; o grau epistêmico
// (confirmada/provavel/indeterminada) é exibido junto do veredito.
export const ROTULOS_QUALIDADE = {
  rica: 'Rica',
  pobre: 'Pobre',
  preciosa: 'Preciosa',
  rara: 'Rara',
  provavel_rica: 'Provável Rica',
  provavel_pobre: 'Provável Pobre',
  indeterminada: 'Indeterminada',
  // Códigos explícitos do schema 1.1: par que não é rima consoante
  // não vira pobre/rica por aproximação.
  identica: 'Idêntica',
  mesma_raiz: 'Mesma raiz',
  toante: 'Toante',
  sem_rima: 'Sem rima',
};

export const ROTULOS_GRAU = {
  confirmada: 'confirmada',
  provavel: 'provável',
  indeterminada: 'indeterminada',
};

export function rotuloQualidade(par) {
  const codigo = par && par.qualidade ? par.qualidade.codigo : '';
  return ROTULOS_QUALIDADE[codigo] || codigo || 'Rima';
}

export function obterIcoHrefRima(codigo) {
  switch (codigo) {
    case 'rica': return '#ico-rima-rica';
    case 'pobre': return '#ico-rima-pobre';
    case 'preciosa': return '#ico-rima-preciosa';
    case 'rara': return '#ico-rima-rara';
    case 'toante': return '#ico-rima-toante';
    case 'provavel_pobre':
    case 'provavel_rica':
    case 'identica':
    case 'mesma_raiz':
    case 'sem_rima':
    case 'indeterminada': return '#ico-rima-indeterminada';
    default: return '#ico-rima-pobre';
  }
}

/**
 * Texto puro do selo de um par no cabeçalho da estrofe
 * (`Rica (grau provável): casa × mesa`). O app.js insere este texto
 * via textContent/anexo de nó de texto — nunca como HTML — então aqui
 * não há escape: a função devolve o texto e quem chama trata como
 * texto.
 */
export function textoBadgePar(par, qualLabel) {
  const rotulo = qualLabel || rotuloQualidade(par);
  const grauTexto = par.qualidade && par.qualidade.grau && par.qualidade.grau !== 'confirmada'
    ? ` (grau ${ROTULOS_GRAU[par.qualidade.grau] || par.qualidade.grau})`
    : '';
  const tokens = Array.isArray(par.tokens) ? par.tokens : [];
  return `${rotulo}${grauTexto}: ${tokens[0] ?? ''} × ${tokens[1] ?? ''}`;
}

/**
 * HTML do cartão de auditoria de um par rimante. Todos os campos de
 * `par` derivados do poema são escapados; a estrutura, as classes e o
 * ícone (casado por código estável) são marcação deste módulo.
 */
export function gerarConteudoAuditoriaRima(par, qualLabel) {
  const c1 = Array.isArray(par.classes_morfologicas?.[0]) && par.classes_morfologicas[0].length > 0
    ? par.classes_morfologicas[0].join(' / ').toLowerCase()
    : 'vocábulo';
  const c2 = Array.isArray(par.classes_morfologicas?.[1]) && par.classes_morfologicas[1].length > 0
    ? par.classes_morfologicas[1].join(' / ').toLowerCase()
    : 'vocábulo';

  const rotulo = qualLabel || rotuloQualidade(par);
  const icoHref = obterIcoHrefRima(par.qualidade.codigo);
  const grau = par.qualidade.grau
    ? ROTULOS_GRAU[par.qualidade.grau] || par.qualidade.grau
    : '';
  const tokens = Array.isArray(par.tokens) ? par.tokens : [];

  return `
    <div class="audit-card-header">
      <span class="audit-card-title"><svg class="ico-svg"><use href="${icoHref}"></use></svg> Rima ${escapeHTML(rotulo)} • v${par.versos[0]} × v${par.versos[1]}</span>
      <button type="button" class="btn-close-audit" aria-label="Fechar">&times;</button>
    </div>
    <div class="audit-card-body">
      <div class="audit-card-row confrontation-row">
        <strong class="token-item">${escapeHTML(tokens[0] ?? '')}</strong> <span class="pos-item">(${escapeHTML(c1)})</span>
        <span class="confrontation-sep">×</span>
        <strong class="token-item">${escapeHTML(tokens[1] ?? '')}</strong> <span class="pos-item">(${escapeHTML(c2)})</span>
      </div>
      ${grau ? `<p class="audit-grau-text">Grau epistêmico do veredito: <strong>${escapeHTML(grau)}</strong>${par.qualidade.detalhe ? ` — ${escapeHTML(par.qualidade.detalhe)}` : ''}</p>` : ''}
      <p class="audit-prose-text">${escapeHTML(par.explicacao_prosa || 'Rima avaliada pelo motor morfológico.')}</p>
      ${par.eh_cliche ? `
        <div class="audit-cliche-alert">
          <strong><svg class="ico-svg"><use href="#ico-cliche"></use></svg> Clichê Lírico:</strong> ${escapeHTML(par.motivo_cliche || 'Par desgastado pelo uso exaustivo na tradição lírica.')}
        </div>
      ` : ''}
    </div>
  `;
}
