# Tasks

## 1. Configuração e tokens

- [x] 1.1 Adicionar a `HomeConfig` os enums `FrameAfter`, `FrameClock`, `FrameClockPosition` e o campo `frame_date`, com `as_str`/`from_str`, leitura e gravação das chaves `frame_after`, `frame_clock`, `frame_clock_pos` e `frame_date`, padrões de primeiro uso e "Restaurar padrão". Verificar com testes em `home/config.rs`: arquivo antigo sem as chaves, valor desconhecido (`frame_after=7`) e ida e volta de cada valor.
- [x] 1.2 Adicionar ao `themes/lume/theme.css` e a `theme.rs` os tokens `--font-display`, `--line-display`, `--text-shadow`, `--frame-fade-out` e `--frame-fade-in`, com o aviso do build para `--font-display` usado fora do relógio do quadro. Atualizar no mesmo grupo a doc do formato (`docs/theme-format.md`). Verificar com `cargo test -p lume-core theme` e com um teste que lê os valores resolvidos.

## 2. Estado, prazo e teclas

- [x] 2.1 Criar `FrameState` (`Off`, `FadingOut`, `On`, `FadingIn`) e `last_input_ms` em `LumeApp`, com a regra de elegibilidade (tela Início, estágio do dock, sem menu de contexto, diálogo ou aviso). Verificar com testes em `app/tests.rs`: o prazo vence só na tela Início elegível e não vence com o menu aberto nem em Apps ou na grade do modo `Descer`.
- [x] 2.2 Incluir o prazo do modo quadro em `next_deadline` e tirar a virada do minuto quando o estado é `On` com o relógio oculto. Verificar com testes de `Shell::next_timeout`: parado em `30 min`, o laço acorda só no minuto e no prazo; em `On` com relógio oculto, `next_timeout` devolve `None`.
- [x] 2.3 Interceptar as teclas no início de `handle_key` (depois da escuta de tecla, antes do splash e do retorno pendente): em `FadingOut` ou `On`, ir para `FadingIn` e consumir a tecla. Verificar com testes: OK no modo quadro não abre o app; uma seta não move o foco; Home mantém o foco no quarto item e o segundo Home vai ao primeiro; Voltar durante o fade de entrada não é executado.
- [x] 2.4 Reiniciar a contagem na troca de tela, na abertura de sobreposição e em `Shell::wake`, e zerar o estado em `Shell::sleep`. Verificar com teste: dormir no modo quadro e acordar mostra a interface com a contagem nova.

## 3. Desenho do modo quadro

- [x] 3.1 Aplicar `ui_opacity` (animada com `--frame-fade-out`/`--frame-fade-in`, valor inicial passado em `animate_to`) à barra superior, ao dock, ao nome em foco e aos elementos dos modos sem abas, sem despachar esses elementos quando a opacidade é 0 e sem camada de tela cheia. Verificar com teste de que, em `On`, a lista de desenho só tem o papel de parede (e o relógio do quadro), e com uma captura `--screenshot frame`.
- [x] 3.2 Implementar `Painter::text_shadowed` com o `--text-shadow` do tema (várias passadas do glifo). Verificar com captura do relógio sobre a Aurora e sobre o papel mais claro, comparando a legibilidade com e sem sombra.
- [x] 3.3 Desenhar o relógio do quadro: hora em `--font-display`, posições `Fixo` (5) e `Alternando` (`minutos % 4`, sentido horário, corte seco) na régua do design system, com opacidade `1 - ui_opacity`. Verificar com `uv run scripts/measure-ink.py` nas capturas `--frame-clock fixed:tr`, `fixed:bl`, `fixed:c` e `cycle` (tinta da hora em y=56 e x=1216 no canto sup. dir.; última linha-base em y=664 embaixo) e com um teste de que o canto muda na virada do minuto.
- [x] 3.4 Calcular a data local a partir de `WallClock` (dia da semana, dia e mês, sem crate) e desenhá-la em `--font-primary` 44 abaixo da linha-base da hora, mudando na virada do dia. Adicionar os nomes dos dias, os nomes dos meses e o padrão da frase nos 5 idiomas (`values`, `values-pt-rBR`, `values-es`, `values-id`, `values-ru`) e atualizar `docs/translations.md` se o formato pedir. Verificar com testes da data civil (virada de ano, ano bissexto, fuso negativo) e com captura em `--locale pt-BR` e `--locale en`.
- [x] 3.5 Adicionar ao `lume-desktop` as opções `--screenshot frame`, `--frame-clock <modo[:pos]>`, `--frame-date` e `--frame-after-secs N`. Verificar gerando as capturas usadas em 3.3 e 3.4.

## 4. Editor

- [x] 4.1 Adicionar o painel "MODO QUADRO" entre Aparência e Favoritos, com a linha "Ativar depois de" e as linhas condicionais "Relógio", "Posição" e "Data", gravando a cada OK e com o foco ficando no chip escolhido quando linhas somem. Incluir os rótulos traduzidos nos 5 idiomas. Verificar com testes de foco (descer de Aparência chega ao painel; subir do primeiro cartão chega à última linha visível) e de gravação imediata.
- [x] 4.2 Medir o painel na régua (linhas de 64 com passo de 72, controles em x=1160, favoritos 24 abaixo) com `--screenshot editor` e `measure-ink.py`, nos estados recolhido e completo. Conferir que textos longos em russo e indonésio não quebram a linha.
- [x] 4.3 Adicionar ao fim do painel, com o modo ligado, o botão secundário `Visualizar` (`.button-secondary`, não chip), sozinho, sem caixa de linha nem rótulo, que mostra na hora o modo quadro com as escolhas atuais (fade de entrada, papel sem escurecer) e volta ao editor com qualquer tecla, consumida, com o foco no botão. Rótulos nos 5 idiomas. Verificar com testes (OK mostra a prévia; Voltar retorna ao editor com o foco no botão sem fechá-lo; sair do primeiro plano encerra a prévia; linha ausente com o modo desligado) e com captura no `lume-desktop`.

## 5. Specs, documentação e verificação nas TVs

- [x] 5.1 Atualizar o texto da spec principal `design-system` no requisito "Canvas, margens e grade" (painel "MODO QUADRO" entre Aparência e Favoritos) e mencionar `--font-display` no requisito "Tipografia", para que não contradigam os requisitos novos. Verificar com `openspec validate modo-quadro --strict`.
- [x] 5.2 Rodar `cargo test --workspace`, `cargo clippy --workspace --all-targets` e `cargo fmt --all --check`. Verificar que estão limpos.
- [x] 5.3 Testar no emulador `tv_api28` (`scripts/emulator.sh install debug`) com `1 min`: entrada, OK/seta/Home/Voltar acordando sem agir, volta ao mesmo foco e editor. Verificar com capturas `scripts/emulator.sh screenshot`.
- [x] 5.4 Medir na TCL e na AIWA: quadros perdidos nos fades (`dumpsys SurfaceFlinger --latency`, no máximo 1% de 33 ms ou mais), ausência de quadros no modo quadro com o relógio oculto e 1 por minuto com ele visível, e memória privada suja dentro do orçamento. Registrar em `docs/device-notes.md`, junto com o tempo de proteção de tela de fábrica de cada TV. **TCL medida em 2026-12-13 (tudo dentro). AIWA dispensada pelo autor: um problema nela vira fix depois.**
- [x] 5.5 Revisar a tela Sobre (Configurações do Lume › Sobre o Lume): a change não traz componente de terceiros, licença, endereço do repositório nem versão nova; registrar "Sobre revisado, sem mudança" ou atualizar se algo mudou. Verificar com `cargo run -p lume-desktop -- --screenshot about`. **Sobre revisado, sem mudança** (Cargo.lock, fontes, ícones e licenças inalterados; captura `--screenshot about` conferida em 2026-12-13).

## Workflow follow-up

- Arquivar com `/opsx:archive` e fazer merge squash na `main`, quando o autor pedir.
