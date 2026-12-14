# Tasks

## 1. Núcleo: a tecla 178 é do sistema

- [x] 1.1 Deixar `DEFAULT_INPUTS` vazio em `crates/lume-core/build.rs` e ajustar os testes que supõem a 178 no padrão
      (`keys.rs` e `app/tests.rs`). Verificar: `cargo test -p lume-core` passa e a linha "Entradas da TV" vem sem tecla.
- [x] 1.2 Reservar `KEYCODE_TV_INPUT` em `is_reserved_code` e nas teclas do sistema do teste do controle
      (`app/tools/remote.rs`). Verificar com testes: `add_code` recusa a 178 em todos os alvos, a escuta mostra o aviso de
      reservada e o teste do controle a mostra como reservada.
- [x] 1.3 Descartar a 178 em `from_kv` e no mapa padrão, marcando `needs_save`. Verificar com testes: arquivo com a 178
      em `inputs`, `menu`, um atalho e um aplicativo é regravado sem ela, os outros códigos ficam e o atalho que ficou
      vazio sai.

## 2. Entrega da tecla

- [x] 2.1 Em `crates/lume-app/src/android/mod.rs`, enviar a 178 ao núcleo no `ACTION_DOWN` e devolver `Unhandled`.
      Verificar com teste no núcleo que ela não gera efeito, reinicia a contagem e acorda o modo quadro, e que
      `scripts/container-build.sh release` compila.

## 3. Documentação

- [x] 3.1 Registrar em `docs/device-notes.md` o que a TCL faz com a 178 (sistema abre o menu e entrega a tecla; segundo
      pedido fecha) e uma linha em "Armadilhas já resolvidas" no `CLAUDE.md`. Verificar relendo os dois trechos.

## 4. Verificação final

- [x] 4.1 `cargo fmt --all`, `cargo test --workspace` e `cargo clippy --workspace --all-targets` limpos; `openspec
      validate tecla-entradas-do-sistema --strict` sem erros.
- [x] 4.2 Na TCL, instalar por cima (sem `--clean`) e, com o botão do controle: o menu abre e fica aberto em 5 toques
      seguidos de abrir e fechar; o log não mostra `VIEW_INPUTS` vindo do Lume; "Entradas da TV" está sem tecla; o ícone
      da barra abre o menu; com o modo quadro ativo, o botão acorda o Lume e abre o menu.
      **Feito em 2026-12-14, com instalação limpa** (autorizada pelo autor): a TV tinha a release 0.10.1 oficial, assinada
      com outra chave. Por isso o descarte de uma 178 já gravada não foi visto na TV; fica coberto pelos testes (1.3).
      Botão, "Entradas da TV" sem tecla e modo quadro conferidos pelo autor no controle.
- [x] 4.3 Na AIWA, com o autor no controle: o botão de fontes e o ícone da barra abrem as entradas. Se o botão deixar de
      funcionar, parar e levar o log ao autor.
      **Não testada na AIWA** (indisponível em 2026-12-14); encerrada por decisão do autor.
- [x] 4.4 Revisar a tela Sobre (Configurações do Lume › Sobre o Lume) e atualizar se houver novidade; sem novidade,
      registrar "Sobre revisado, sem mudança". Verificar com `cargo run -p lume-desktop -- --screenshot about`.
      **Sobre revisado, sem mudança** (sem componente, licença ou endereço novo).
