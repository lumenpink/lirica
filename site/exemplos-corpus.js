/**
 * Galeria de exemplos a partir do corpus canônico (ticket #53).
 *
 * Módulo puro e testável: recebe o conteúdo já lido de gabarito.json
 * (o mesmo arquivo que a página do gabarito consome e que o teste de
 * sincronização confere contra o corpus do joaju-lirica) e devolve a
 * lista no formato que a grade de exemplos consome:
 * { id, titulo, autor, genero, texto }.
 *
 * - `genero` do cartão é a `epoca` do corpus (Trovadorismo,
 *   Parnasianismo, Cordel...), que é o recorte que o corpus declara.
 * - Entrada malformada (sem título ou sem texto string) é ignorada:
 *   um poema quebrado no arquivo não pode derrubar a galeria inteira.
 * - O corpus do gabarito já é o conjunto auditado para vitrine
 *   pública; nenhum poema fora dele entra na galeria.
 * - O antigo export WASM `carregar_exemplos` (catálogo embutido de 10
 *   poemas em src/lib.rs) foi aposentado no ticket #77: sem chamadores
 *   desde esta galeria, ele sobrevivia só como fixture viva dos testes
 *   Rust, que agora leem tests/fixtures/exemplos_classicos.json.
 */
export function mapearCorpusParaExemplos(gabarito) {
  if (!Array.isArray(gabarito)) return [];
  const exemplos = [];
  for (const poema of gabarito) {
    if (!poema || typeof poema !== 'object') continue;
    if (typeof poema.titulo !== 'string' || !poema.titulo) continue;
    if (typeof poema.texto !== 'string' || !poema.texto.trim()) continue;
    exemplos.push({
      id: typeof poema.id === 'string' ? poema.id : '',
      titulo: poema.titulo,
      autor: typeof poema.autor === 'string' ? poema.autor : '',
      genero: typeof poema.epoca === 'string' ? poema.epoca : '',
      texto: poema.texto,
    });
  }
  return exemplos;
}
