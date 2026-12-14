// Verificação de compatibilidade de schema da resposta do contrato
// (ticket #65).
//
// A REGRA de compatibilidade mora no Rust: `schema_compativel`,
// exportada via WASM e testada lá — mesma versão maior do schema
// suportado, menor qualquer (docs/json-contract.md do joaju-lirica).
// Este módulo puro é só a DECISÃO sobre a resposta recebida: recebe a
// função de compatibilidade e a versão suportada por injeção (o app.js
// passa os exports reais do WASM) e devolve `null` quando a resposta
// pode ser renderizada, ou o erro estruturado `{codigo, mensagem}` que
// o canal de erro da análise (ticket #55) exibe e usa para bloquear
// exportações.
//
// Casos:
// - Resposta com `erro` do próprio contrato: NÃO é erro de schema —
//   devolve null para o chamador seguir o canal de erro do contrato.
// - `schema_version` ausente, nula, não-texto ou vazia: erro
//   `schema_ausente` — sem a versão não dá para confiar na análise, e
//   silêncio aqui foi exatamente o buraco do #65.
// - String presente mas rejeitada pela regra (maior diferente ou
//   malformada, ex. "2.0", "10.0", "1"): erro `schema_incompativel`,
//   nomeando a versão recebida e a suportada.
export function erroDeCompatibilidadeSchema(data, compativel, schemaSuportado) {
  if (!data || typeof data !== 'object') {
    return {
      codigo: 'schema_ausente',
      mensagem: 'A resposta do motor não é o objeto do contrato JSON esperado.',
    };
  }
  if (data.erro) return null;
  const schema = data.schema_version;
  if (typeof schema !== 'string' || schema.trim() === '') {
    return {
      codigo: 'schema_ausente',
      mensagem:
        'A resposta do motor não informa a versão do schema do contrato; ' +
        'sem ela não dá para confiar na análise.',
    };
  }
  if (!compativel(schema)) {
    return {
      codigo: 'schema_incompativel',
      mensagem:
        `O motor respondeu no schema ${schema}, incompatível com o schema ` +
        `${schemaSuportado} que esta interface sabe renderizar. Atualize o ` +
        'motor ou a interface para voltarem à mesma versão maior do contrato.',
    };
  }
  return null;
}
