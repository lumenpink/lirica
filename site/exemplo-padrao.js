/**
 * Poema exemplo padrão do laboratório (Ticket #52).
 *
 * Provisório: soneto inteiro em domínio público, o mesmo do gabarito
 * canônico (`camoes_amor_e_fogo` em site/gabarito.json), para mostrar
 * escansão, tônicas, rimas e diagnóstico de forma já na primeira visita.
 * Depois a Lumen escreve um poema específico para o Lírica e ele assume
 * este lugar: basta trocar este objeto, nenhum outro arquivo conhece o
 * texto do exemplo.
 *
 * Com o motor joaju-lirica 1.0.1-dev.13, o soneto classifica
 * predominantemente como decassílabo heroico (11 de 14 versos;
 * correção do classificador em joaju-lirica#27).
 */
export const EXEMPLO_PADRAO = {
  id: 'exemplo-padrao-camoes-amor-e-fogo',
  titulo: 'Amor é fogo que arde sem se ver',
  autor: 'Luís de Camões',
  licenca: 'Domínio público',
  texto: [
    'Amor é fogo que arde sem se ver,',
    'É ferida que dói e não se sente;',
    'É um contentamento descontente,',
    'É dor que desatina sem doer.',
    '',
    'É um não querer mais que bem querer;',
    'É um andar solitário entre a gente;',
    'É nunca contentar-se de contente;',
    'É um cuidar que ganha em se perder.',
    '',
    'É querer estar preso por vontade;',
    'É servir a quem vence, o vencedor;',
    'É ter com quem nos mata, lealdade.',
    '',
    'Mas como causar pode seu favor',
    'Nos corações humanos amizade,',
    'Se tão contrário a si é o mesmo Amor?',
  ].join('\n'),
};
