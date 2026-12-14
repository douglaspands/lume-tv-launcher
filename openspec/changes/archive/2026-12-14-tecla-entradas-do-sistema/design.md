# Design

## Context

Ver `proposal.md` (Why). O que condiciona a solução:

- Na TCL o sistema pede o menu de fontes no `ACTION_DOWN` da 178, antes de o app receber a tecla, e entrega a tecla ao app
  assim mesmo. Devolver `Unhandled` não impede o primeiro pedido; só não fazer o segundo resolve.
- O serviço do menu da TCL alterna: um pedido com o menu aberto o fecha.
- `files/keys.v1` de quem já instalou tende a ter `inputs=178` gravado; mudar só o padrão não os corrige.
- `lume-app` só entrega ao núcleo as teclas que o Lume usa. Sem mapeamento, a 178 deixaria de acordar o modo quadro, que
  hoje acorda com ela.

## Goals / Non-Goals

**Goals:**

- Um só pedido de menu por toque no botão de fontes.
- Corrigir instalações existentes sem o usuário mexer no mapeamento.

**Non-Goals:**

- Mudar o ícone de entradas ou o `openInputs` do Java.
- Detectar o modelo da TV.
- Mexer no tratamento de outras teclas globais.

## Decisions

### A 178 vira tecla reservada

`KEYCODE_TV_INPUT` entra em `is_reserved_code` (recusa na escuta e em `add_code`) e nas teclas "do sistema" do teste do
controle remoto. `DEFAULT_INPUTS` passa a ser vazio. O comando "Entradas da TV" continua existindo para outras teclas.

Alternativas descartadas:

- **Só tirar do padrão**: não corrige quem já tem a 178 gravada e deixa o usuário recriar o erro.
- **Esperar cerca de 300 ms e abrir só se o Lume ainda tiver o foco**: atende uma TV hipotética ao custo de atraso e de
  uma corrida com a janela do sistema.
- **Reservar só na TCL**: a AIWA já não recebe a tecla; a detecção de modelo não acrescenta nada.

### Descarte na leitura

`from_kv` e o mapa padrão tiram a 178 de entradas, menu, atalhos e aplicativos (o que cobre um `LUME_KEYS_FILE` que a
liste) e marcam `needs_save`; um atalho que fique sem tecla sai. Só a 178 é descartada: filtrar todas as reservadas
mudaria o comportamento de arquivos que não têm relação com o erro.

### A tecla chega ao núcleo e volta ao sistema

Em `lume-app`, a 178 é enviada ao núcleo no `ACTION_DOWN` e o evento devolve `Unhandled`, como já se faz com o volume no
teste do controle remoto. No núcleo ela reinicia a contagem ou acorda o modo quadro, aparece no teste do controle e no
aviso de reservada da escuta, e não tem ação.

## Risks / Trade-offs

- [Uma TV que entregue a 178 só ao app, sem abrir nada, fica com o botão sem efeito] → Nenhuma das duas TVs de referência
  faz isso; o ícone da barra continua abrindo as entradas. Se aparecer, decidir numa change própria, com o log dela.
- [Na AIWA o comportamento foi visto com a tecla injetada, não com o botão do controle] → Conferir na verificação final.

## Migration Plan

Automática, na primeira leitura de `keys.v1`. Voltar de versão mantém `inputs=` vazio, que as versões anteriores aceitam.
