/**
 * Utilitários puros de sincronização entre as linhas do editor (`verses`) e a saída
 * estruturada do motor WASM (`webData.versos` e `webData.estrofes`).
 *
 * Mantém o alinhamento 1-para-1 mesmo quando o usuário apaga o conteúdo de um verso
 * durante a digitação ou insere metadados (`#`, `##`) e diretivas (`%%`).
 */

/**
 * Indica se uma linha é descartada pelo pré-processamento do motor de escansão
 * (`sanitizar_texto_escansao` e `parse_lirica_block` no Rust) sem gerar item em `webData.versos`.
 *
 * @param {string} line
 * @returns {boolean}
 */
export function isIgnoredVerseLine(line) {
  if (typeof line !== 'string') return true;
  if (line.trim().length === 0) return true;
  const trimmedStart = line.trimStart();
  return (
    trimmedStart.startsWith('# ') ||
    trimmedStart.startsWith('## ') ||
    trimmedStart === '#' ||
    trimmedStart === '##' ||
    trimmedStart.startsWith('%%')
  );
}

/**
 * Mapeia cada entrada de `verses` ao seu respectivo objeto `vData` em `parsed` (`webData.versos`),
 * preservando o `verseIndex` original e calculando `lineNumber` (1-based) e `stanzaIndex` (0-based)
 * em paridade com o motor Rust.
 *
 * @param {string[]} verses
 * @param {Array<object>} parsed
 * @returns {Array<{verseIndex: number, isEmpty: boolean, isIgnored: boolean, lineNumber: number|null, stanzaIndex: number, vData: object|null}>}
 */
export function mapVersesToParsed(verses, parsed) {
  const safeParsed = Array.isArray(parsed) ? parsed : [];
  const result = [];
  let parsedIdx = 0;
  let lineCounter = 0;
  let stanzaIndex = 0;
  let seenVerse = false;
  let pendingStanzaBreak = false;

  for (let verseIndex = 0; verseIndex < verses.length; verseIndex++) {
    const text = verses[verseIndex] ?? '';
    const isEmpty = text.trim().length === 0;
    const isIgnored = isEmpty || isIgnoredVerseLine(text);

    if (isEmpty) {
      if (seenVerse) {
        pendingStanzaBreak = true;
      }
      result.push({
        verseIndex,
        isEmpty: true,
        isIgnored: true,
        lineNumber: null,
        stanzaIndex,
        vData: null,
      });
      continue;
    }

    if (isIgnored) {
      result.push({
        verseIndex,
        isEmpty: false,
        isIgnored: true,
        lineNumber: null,
        stanzaIndex,
        vData: null,
      });
      continue;
    }

    if (pendingStanzaBreak) {
      stanzaIndex++;
      pendingStanzaBreak = false;
    }
    seenVerse = true;

    const lineNumber = ++lineCounter;
    const vData = safeParsed[parsedIdx++] ?? null;

    result.push({
      verseIndex,
      isEmpty: false,
      isIgnored: false,
      lineNumber,
      stanzaIndex,
      vData,
    });
  }

  return result;
}
