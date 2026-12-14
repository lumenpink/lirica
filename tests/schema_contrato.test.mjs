import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { erroDeCompatibilidadeSchema } from '../site/contrato.js';

// Regressão do ticket #65 (schema_compativel fora do caminho real).
//
// A REGRA de compatibilidade mora no Rust (`schema_compativel`,
// exportada via WASM; testada em tests/wasm_api.rs): mesma versão
// maior do schema suportado, menor qualquer. O que se testa aqui é a
// DECISÃO de site/contrato.js sobre a resposta recebida, com a regra
// injetada como dublê fiel à política documentada em
// docs/json-contract.md do joaju-lirica — no navegador, o app.js injeta
// os exports reais do WASM (guarda de fonte no fim deste arquivo).
const SUPORTADO = '1.2';
function compativelDuble(schema) {
  const partes = String(schema).split('.');
  if (partes.length !== 2) return false;
  const [maior, menor] = partes;
  if (!/^\d+$/.test(maior) || !/^\d+$/.test(menor)) return false;
  return maior === SUPORTADO.split('.')[0];
}

const decidir = (data) => erroDeCompatibilidadeSchema(data, compativelDuble, SUPORTADO);

test('schema compatível (mesmo major, minor qualquer) não gera erro', () => {
  assert.equal(decidir({ schema_version: '1.0', versos: [] }), null);
  assert.equal(decidir({ schema_version: '1.2', versos: [] }), null);
  assert.equal(decidir({ schema_version: '1.9', versos: [] }), null);
});

test('major incompatível bloqueia com diagnóstico nomeando as versões', () => {
  const erro = decidir({ schema_version: '2.0', versos: [] });
  assert.equal(erro.codigo, 'schema_incompativel');
  assert.match(erro.mensagem, /2\.0/);
  assert.match(erro.mensagem, /1\.2/);
  // "10.0" compartilha prefixo com "1.x" e mesmo assim é outro major.
  assert.equal(decidir({ schema_version: '10.0', versos: [] }).codigo, 'schema_incompativel');
  assert.equal(decidir({ schema_version: '0.9', versos: [] }).codigo, 'schema_incompativel');
});

test('schema malformado (string presente, formato inválido) é incompatível, não silêncio', () => {
  assert.equal(decidir({ schema_version: '1', versos: [] }).codigo, 'schema_incompativel');
  assert.equal(decidir({ schema_version: 'abc', versos: [] }).codigo, 'schema_incompativel');
  assert.equal(decidir({ schema_version: '1.2.3', versos: [] }).codigo, 'schema_incompativel');
});

test('schema ausente ou não-texto é erro visível schema_ausente', () => {
  assert.equal(decidir({ versos: [] }).codigo, 'schema_ausente');
  assert.equal(decidir({ schema_version: null, versos: [] }).codigo, 'schema_ausente');
  assert.equal(decidir({ schema_version: '', versos: [] }).codigo, 'schema_ausente');
  assert.equal(decidir({ schema_version: '  ', versos: [] }).codigo, 'schema_ausente');
  assert.equal(decidir({ schema_version: 2, versos: [] }).codigo, 'schema_ausente');
  assert.equal(decidir(null).codigo, 'schema_ausente');
  assert.equal(decidir('texto solto').codigo, 'schema_ausente');
});

test('erro do próprio contrato não é erro de schema (canal próprio)', () => {
  const respostaErro = { erro: { codigo: 'texto_vazio', mensagem: 'sem versos' } };
  assert.equal(decidir(respostaErro), null);
});

test('app.js injeta os exports reais do WASM e aplica o portão antes de renderizar', () => {
  const app = readFileSync(new URL('../site/app.js', import.meta.url), 'utf8');
  // Importa a função exportada e a versão suportada do pacote WASM.
  assert.match(app, /schema_compativel,\s*\n?\s*gerar_card_svg_contrato|schema_compativel/);
  assert.match(app, /versao_schema/);
  assert.match(app, /from '\.\/contrato\.js\?v=/);
  // O portão roda em parseVisualEscansao ANTES do ramo que aceita e
  // renderiza a resposta (webData = data).
  const inicio = app.indexOf('function parseVisualEscansao');
  const portao = app.indexOf('verificarSchemaResposta(data)', inicio);
  const aceita = app.indexOf('webData = data;', inicio);
  assert.ok(portao > inicio && aceita > portao, 'portão de schema precede a aceitação da resposta');
});

test('lib.rs exporta schema_compativel ao WASM', () => {
  const lib = readFileSync(new URL('../src/lib.rs', import.meta.url), 'utf8');
  assert.match(lib, /#\[wasm_bindgen\]\s*\npub fn schema_compativel/);
});
