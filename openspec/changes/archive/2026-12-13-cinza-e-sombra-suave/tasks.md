# Tarefas

## 1. Cor Cinza e cinza de apoio

- [x] 1.1 Adicionar `AccentColor::Gray` entre `White` e `Black` em `ALL`, `as_str`/`from_str` (`"gray"`), `palette()` (`#9AA0A6`, `on_primary` `#0C171F`, `splash_bg` `#121416`, `primary_hex` `"#9AA0A6"`) e `title_string_id`; verificar com `cargo test -p lume-core theme` (contraste de 4,5:1 de `on_primary` e `menu_focus_*` para todas as cores).
- [x] 1.2 Criar a constante do cinza de apoio `#5F6368` e usá-la em `menu_focus_bg` de `White` e `Gray` (texto `#F1F4F9`); atualizar os testes do Branco em `theme.rs` (o foco do menu deixa de ser `#1D2730`) e adicionar o teste equivalente do Cinza; documentar o par em comentário no `themes/lume/theme.css`.
- [x] 1.3 Adicionar `StringId::AccentGray` nos 5 idiomas (pt-BR "Cinza", en "Gray", es "Gris", id "Abu-abu", ru "Серый"); verificar com os testes de paridade de `lume-strings`.
- [x] 1.4 Conferir a fileira de 11 swatches do editor (`x = 600..1160`), a navegação Esquerda/Direita até `Cinza` e `Preto`, a pré-visualização e a gravação de `accent_color=gray`; atualizar os testes de layout e de foco do editor e capturar `--screenshot editor` em pt-BR e com `--pseudo-locale` (rótulo sem colidir com o 1º swatch).
- [x] 1.5 Conferir a página do celular com `gray` (`companion/page.rs`, teste `primary_color_follows_active_accent_at_runtime` com o novo preset).

## 2. Glifo de sombra desfocado no atlas

- [x] 2.1 Acrescentar a variante (`Plain`, `ShadowContact`, `ShadowHalo`) à chave do glifo e gerar as variantes de sombra: cópia do bitmap com margem de 3σ (depois 4σ, e por texto inteiro; ver design, decisão 1), desfoque de 3 passadas de caixa separáveis; o halo em 1/8 da resolução e o contato em 1/2 (ver design, decisão 2). Testes de unidade: o desfoque conserva a soma de alfa (dentro de 1%), não tem degraus (monotonia radial num disco) e a margem contém a cauda.
- [x] 2.2 Desenhar o halo esticado com filtragem linear na posição certa (deslocamento do token, escala de 8x) e o contato esticado 2x; teste com `DisplayList` que confere 3 quadrados por letra (halo, contato, texto) e as cores com a opacidade do texto.
- [x] 2.3 Trocar `--text-shadow` para `0 2px 16px rgba(0,0,0,.35)` e criar `--text-shadow-contact: 0 1px 3px rgba(0,0,0,.5)` no `theme.css` e nos `vars`; atualizar `the_frame_mode_tokens_match_the_design_system`.
- [x] 2.4 Reescrever `Painter::text_shadowed` sobre as variantes (remover `SHADOW_RINGS`) e criar `icon_shadowed` para ícones de fonte; verificar com `cargo test --workspace`.
- [x] 2.5 Medir a ocupação do atlas com a tela Início e o quadro com data em pt-BR e ru, em 1920x1080; teste que falha se as variantes de sombra passarem de 10% do atlas ou se ele for refeito em dois quadros seguidos.

## 3. Sombra nos textos sobre o papel

- [x] 3.1 Relógio e data do quadro com a sombra nova (`frame.rs`); capturar `--screenshot frame --frame-clock fixed:c --frame-date` e ampliar a borda de um algarismo: sem degraus nem contornos repetidos.
- [x] 3.2 Barra superior da tela Início com sombra na marca "Lume", nas abas, no botão de entradas, na engrenagem e no relógio, só na tela Início (sem sombra nas telas escurecidas); o quadrado do logo e o sublinhado da aba sem sombra. Teste com `DisplayList` nas duas situações.
- [x] 3.3 Nome do favorito em foco acima do dock e dica `v Todos os apps` do modo `Descer` com sombra, acompanhando o fade da troca de foco e da revelação.
- [x] 3.4 Adicionar `--wallpaper <id|arquivo.png>` ao `lume-desktop` e trocar o teste ignorado `the_top_bar_texts_have_4_5_to_1_over_the_undimmed_wallpaper_on_home` por um teste sobre a captura: na fachada de vidro e num fundo liso quase branco, a faixa logo fora da tinta da barra superior, do nome do favorito e do relógio do quadro dá o contraste mínimo com a cor do texto (2,75:1 nos papéis do catálogo e 1,7:1 no quase branco, metas do autor; ver design); manter `all_wallpapers_dark_top_and_bottom_for_ui` ignorado.
- [x] 3.5 Afinar os dois tokens de sombra com as capturas dos 6 papéis e do fundo claro (Início e quadro). Se mudarem, atualizar `design-system` neste change; se a aba inativa (`--text-muted`) não chegar a 3:1 sem pesar, levar a escolha ao autor com as capturas.

## 4. Instalação com e sem as configurações do usuário

- [x] 4.1 Chave de debug estável: o build do container passa a assinar o debug com um keystore guardado fora da imagem (gerado uma vez em `cache/`, ignorado pelo git, e passado como segredo de build, como o de release), para que dois builds seguidos tenham a mesma assinatura; verificar com `apksigner verify --print-certs` em dois APKs seguidos (mesmo SHA-256).
- [x] 4.2 `scripts/emulator.sh install [debug|release] [--clean]` e um `scripts/tv-install.sh <serial> <apk> [--clean]` para as TVs: sem `--clean`, instala por cima (`install -r`) e mantém `files/config.v1`; com `--clean`, desinstala antes e começa do primeiro uso. Os dois conferem o `Success` do `adb install` e, se a assinatura não bater, param com a mensagem que manda usar `--clean`; em ambos, `set-home-activity`. Verificar no emulador: escolher `Cinza`, instalar sem `--clean` (a cor continua) e com `--clean` (volta o azul).
- [x] 4.3 Atualizar o `CLAUDE.md` (seção de TVs e de comandos): instalação que mantém as configurações por padrão e `--clean` para perder; tirar a orientação de sempre desinstalar antes.

## 5. Medidas, documentação e fechamento

- [x] 5.1 Na TCL e na AIWA, instalar com o script da 4.2 e medir: quadros perdidos na navegação do dock e da grade e no quadro (`dumpsys SurfaceFlinger --latency`), memória privada suja em primeiro plano e primeiro quadro a frio; registrar em `docs/device-notes.md` e conferir os orçamentos de `resource-efficiency`.
- [x] 5.2 Atualizar o `CLAUDE.md` ("Decisões fixas do autor": o contraste da barra superior agora vem da sombra nas letras, e o papel continua sem faixa escura) e a memória do agente `topbar-contrast-user-decision`.
- [x] 5.3 Capturas novas dos READMEs, se a barra superior mudou visivelmente nelas. (Sem mudança: as capturas usam a Aurora, onde a sombra adaptativa não aparece.)
- [x] 5.4 Rodar `cargo test --workspace && cargo clippy --workspace --all-targets` e `cargo fmt --all`, limpos; `openspec validate cinza-e-sombra-suave --strict`.
- [x] 5.5 Revisar a tela Sobre (Configurações do Lume › Sobre o Lume): sem componente de terceiros, licença, endereço ou versão novos, registrar "Sobre revisado, sem mudança"; verificar com `cargo run -p lume-desktop -- --screenshot about`. Sobre revisado, sem mudança (sem dependência, fonte, licença, endereço ou versão novos).

## Workflow follow-up

- Fechamento com `/opsx:archive` e merge squash na `main`, quando o autor pedir.
