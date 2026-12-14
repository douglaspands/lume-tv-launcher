# Proposal

## Why

Na TCL, o botão de fontes do controle abre o menu de entradas e o fecha em seguida: o sistema já abre o menu ao receber
`KEYCODE_TV_INPUT` (178) e o Lume, que recebe a mesma tecla, pede para abrir de novo; o segundo pedido fecha o menu. O
ícone da barra superior funciona porque faz um único pedido.

Medido na TCL (Android 11, Lume 0.10.1): com o Lume na tela, cada toque gera dois `SHOW_WINDOW` no menu de fontes; com
os Ajustes do Android na frente, gera um só e o menu fica aberto. Na AIWA, a 178 fica com o sistema e nem chega aos apps
(`docs/device-notes.md`). O erro existe desde o mapeamento de controle (#21, `v0.6.0`).

## What Changes

- A tecla 178 passa a ser do sistema: o Lume não abre o menu de entradas nem executa ação alguma ao recebê-la.
- "Entradas da TV", no mapeamento de controle, passa a vir sem tecla. O usuário ainda pode associar outra (ex.: uma tecla
  colorida).
- A 178 não pode mais ser associada a nenhum alvo; o teste do controle remoto a mostra como reservada.
- Uma 178 já gravada em `files/keys.v1` é descartada ao carregar, sem perder os outros mapeamentos.
- A tecla continua acordando o modo quadro.
- O ícone de entradas da barra superior não muda.

## Capabilities

### New Capabilities

Nenhuma.

### Modified Capabilities

- `remote-mapping`: a tecla de entradas fica com o sistema, sai do padrão de "Entradas da TV" e é descartada dos
  mapeamentos já gravados.

## Impact

- `crates/lume-core`: padrão das entradas (`build.rs`), teclas reservadas e leitura de `keys.v1` (`keys.rs`), teste do
  controle remoto, testes.
- `crates/lume-app/src/android/mod.rs`: entrega da tecla 178.
- `docs/device-notes.md` e `CLAUDE.md`: registro da armadilha.
- Sem Java novo, sem dependência nova, sem mudança visual além da linha "Entradas da TV" sem tecla.
