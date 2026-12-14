# Proposal

## Why

Parada na tela Início, a TV mostra o papel de parede coberto pela barra superior e pelo dock, mesmo quando ninguém está usando. O "Modo quadro" esconde a interface depois de um tempo sem uso e deixa só a imagem, para a TV parecer um quadro na parede. Uma tecla qualquer devolve a interface. Os papéis em 4K e a imagem enviada pelo celular (`custom-wallpaper`) já dão o material; falta o comportamento.

## What Changes

- Nova opção "Modo quadro" no modo edição da tela Início (Configurações do Lume › Tela Início), com os tempos `Desligado` (padrão), `1 min`, `5 min`, `10 min` e `30 min`.
- Na tela Início (estágio do dock, sem menu de contexto aberto), passado o tempo sem nenhuma tecla, a interface (barra superior, abas, relógio da barra, dock, nome do app em foco e elementos dos modos sem abas) some com um fade lento e fica só o papel de parede.
- Qualquer tecla, inclusive Home, faz a interface voltar exatamente como estava (aba, estágio, foco e rolagem). A tecla é **consumida**: ela só acorda a tela e não executa a ação dela.
- O Lume não mexe no sistema: não segura a tela ligada, não desliga a proteção de tela do Android nem o desligamento automático da TV. O modo quadro dura até o sistema decidir apagar a tela.
- Com o modo quadro ligado, aparecem no editor as opções do relógio do quadro:
  - **Relógio**: `Oculto` | `Fixo` | `Alternando`.
  - **Posição** (só com `Fixo`): canto superior esquerdo, canto superior direito (padrão), centro, canto inferior esquerdo e canto inferior direito.
  - **Alternando**: o relógio percorre os quatro cantos e muda de lugar na virada de cada minuto.
  - **Data** (com o relógio visível): liga e desliga a data por extenso, no idioma do sistema, embaixo da hora.
- O relógio do quadro usa um nível tipográfico novo, maior que o da barra (`--font-display`), e uma sombra de texto (`--text-shadow`) para ficar legível sobre qualquer papel de parede. A decisão de não ter sombra no papel de parede continua valendo; a sombra fica só no texto.
- No modo quadro, o Lume desenha no máximo 1 quadro por minuto quando o relógio está visível e **nenhum** quando ele está oculto.

## Capabilities

### New Capabilities
- `frame-mode`: o modo quadro da tela Início. Cobre quando entra (prazo sem uso, só no estágio do dock), o que esconde, como volta (tecla consumida, estado restaurado), a convivência com o sistema e o relógio do quadro (oculto, fixo, alternando, data e posições).

### Modified Capabilities
- `home-editor`: novo painel "MODO QUADRO" com o seletor de tempo e as linhas condicionais do relógio, da posição e da data; novas chaves retrocompatíveis em `files/config.v1`.
- `home-screen`: exceção ao requisito "Conteúdo da tela Início" no modo quadro, em que a tela mostra só o papel de parede (e, se escolhido, o relógio do quadro).
- `launcher-shell`: exceção ao requisito "Retorno depois de abrir um app": no modo quadro, o Home só faz a interface voltar como estava, sem ir à tela Início no topo.
- `resource-efficiency`: "Renderização sob demanda" ganha o cenário do modo quadro (0 quadros com o relógio oculto, no máximo 1 por minuto com ele visível) e a regra de que o prazo do modo quadro é um prazo do laço, sem consulta periódica.
- `design-system`: o nível `--font-display` como exceção do autor à escala, o token `--text-shadow` em "Níveis de elevação", o movimento de entrada e volta (durações da escala já existentes) e a régua do relógio do quadro e do painel novo no editor.

## Impact

- `crates/lume-core/src/home/config.rs`: novos campos e enums (`FrameAfter`, `FrameClock`, `FrameClockPosition`, `frame_date`), com leitura e gravação retrocompatíveis.
- `crates/lume-core/src/app/` (`mod.rs`, `home.rs`, `editor.rs`, `topbar.rs`, `dock.rs`, `painter.rs`): estado do modo quadro, prazo em `next_deadline`, desvio de teclas, opacidade da interface, painel novo no editor e desenho do relógio do quadro com sombra.
- `crates/lume-core/src/clock.rs`: data local (dia da semana, dia e mês) calculada a partir de `unix_secs` e `utc_offset_secs`, sem crate nova.
- `themes/lume/theme.css` e `crates/lume-core/src/theme.rs`: tokens `--font-display`, `--line-display`, `--text-shadow`, `--frame-fade-out` e `--frame-fade-in`.
- Traduções (`android/app/src/main/res/values*`, `crates/lume-strings`): rótulos do painel e nomes de dias da semana e meses nos 5 idiomas.
- `lume-desktop`: um jeito de forçar o modo quadro para capturas (`--screenshot frame`).
- Nenhuma mudança em Java, nenhuma dependência nova, nenhuma permissão do Android.
