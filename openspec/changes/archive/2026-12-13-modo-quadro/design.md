# Design

## Context

Motivação e escopo em `proposal.md`. O que no código atual molda a solução:

- Toda tecla, Home incluído (`Key::Home`), passa por `LumeApp::handle_key` (`app/mod.rs`). Antes da ação, esse método já trata dois casos especiais: o splash e a escuta de tecla do mapeamento.
- O laço dorme até `Shell::next_timeout`, que é o mínimo entre os prazos de `LumeApp::next_deadline`: animação em curso, virada do minuto (`clock.millis_to_next_minute`) e fim do aviso. Parado, o Lume só acorda para o relógio.
- `ComputedStyle.opacity` e `painter::fade` já permitem esmaecer um elemento sem camada extra. O papel de parede da tela Início é desenhado sem escurecimento.
- O texto vem de um atlas de cobertura de glifos, sem SDF. As sombras de hoje (`box_shadow`) só existem para retângulos arredondados.
- `WallClock` guarda `unix_secs`, `utc_offset_secs` e `is_24h`: a data local sai daí, sem consulta nova ao Android.
- A configuração mora em `HomeConfig` (`home/config.rs`), em pares `chave=valor` com enums `as_str`/`from_str`, e é retrocompatível por padrão.

## Goals / Non-Goals

**Goals:**
- Prazo sem custo: nenhum timer, thread ou consulta além do prazo do laço.
- Modo quadro com 0 quadros (relógio oculto) ou 1 por minuto (relógio visível).
- Volta à interface sem perder nenhum estado e sem a tecla vazar para a ação normal.
- Tudo em Rust, sem Java nem permissão nova.

**Non-Goals:**
- Manter a tela ligada (`KEEP_SCREEN_ON`) ou mexer na proteção de tela do Android (decisão do autor).
- Animações no quadro, como zoom lento no estilo Ken Burns, troca automática de papel de parede ou relógio flutuando: todas pedem quadros contínuos.
- Modo quadro fora da tela Início.
- Formatos de data configuráveis: só um formato por extenso, por idioma.

## Decisions

### 1. O estado do modo quadro fica em `LumeApp`, ao lado da tela

`frame: FrameState` com `Off`, `FadingOut { since }`, `On` e `FadingIn { since }`, mais `last_input_ms`. O modo quadro **não** é uma `Screen` nova: trocar de tela mexeria no foco, na rolagem e nas linhas de foco, justamente o que precisa ficar intacto. Ele é uma camada de apresentação por cima da tela Início, e a tela, o foco e a rolagem nem chegam a mudar. Isso já garante a "volta ao último estado" sem guardar nada.

*Alternativa descartada*: uma `Screen::Frame` que guarda e restaura o estado anterior. Exigiria um snapshot de foco, rolagem, estágio dos modos sem abas e retorno pendente, e cada estado novo no futuro teria que entrar nele.

### 2. O prazo é mais um termo de `next_deadline`

Quando `frame_after != Off`, a tela está no estágio do dock e não há sobreposição nem animação, `next_deadline` considera `last_input_ms + frame_after`. Ao vencer, o quadro seguinte passa o estado para `FadingOut`. `last_input_ms` é atualizado em `handle_key`, na troca de tela, na abertura de sobreposição e na volta ao primeiro plano (`Shell::wake`). `Shell::sleep` zera o estado para `Off`.

*Alternativa descartada*: um `Instant` checado a cada quadro. Parado, não há quadro, então o modo nunca entraria.

### 3. A tecla que acorda é interceptada no início de `handle_key`

Logo depois do tratamento da escuta de tecla (o modo quadro nunca convive com ela) e antes do splash e do retorno pendente: se `frame` não é `Off`, a tecla passa o estado para `FadingIn` a partir da opacidade atual, atualiza `last_input_ms` e devolve `vec![]`. Home também cai aqui, e por isso não chama `go_home` nem consome o retorno pendente. Teclas que o Lume ignora (`not used`) também acordam, porque a regra é "qualquer tecla que chegue ao Lume".

### 4. O fade é uma opacidade só, aplicada na hora de desenhar

`ui_opacity` (de 1 a 0) vem de `Animations` com `--frame-fade-out` e `--frame-fade-in`. Barra, dock, nome em foco e elementos dos modos sem abas multiplicam a própria opacidade por esse valor no `Painter`. O relógio do quadro usa `1 - ui_opacity`. Quando a opacidade chega a 0, a barra e o dock nem são despachados, e o quadro fica só com o papel de parede e o texto do relógio. Pela armadilha registrada no projeto, não há camada translúcida de tela cheia.

O repouso de `ui_opacity` em `On` é 0, e uma animação que repousa em 0 é descartada por `Animations::prune`. Por isso o valor inicial vai sempre em `animate_to`, como já se faz em outros pontos.

### 5. O relógio do quadro e a troca de canto seguem a virada do minuto

O canto do modo `Alternando` é `minutos_desde_época % 4`, na ordem sup. esq. → sup. dir. → inf. dir. → inf. esq. Ele é calculado do relógio e não guardado, então o quadro da virada do minuto já sai com a hora e o canto novos, sem estado nem quadro extra. O prazo da virada já existe; com o relógio oculto, `next_deadline` **deixa de considerar** a virada do minuto enquanto o estado for `On`, porque nada visível muda.

### 6. A data é calculada em Rust, a partir de `WallClock`

Dia da semana e data civil saem de `unix_secs + utc_offset_secs` (algoritmo "days from civil", sem crate). Os nomes dos dias da semana e dos meses entram como strings traduzidas (`StringId`, `values*/strings.xml`) nos 5 idiomas, e o padrão da frase é uma string com argumentos (`{weekday}, {day} de {month}` em pt-BR, `{weekday}, {month} {day}` em en), pelo mecanismo de `Arg` que já existe.

*Alternativa descartada*: pedir a data formatada ao Android (`DateFormat`). Exigiria Java, e a regra do projeto é Rust primeiro.

### 7. A sombra de texto é feita com várias passadas do próprio glifo

O atlas é de cobertura, e um blur de verdade exigiria um passe extra na GPU ou um atlas desfocado. `--text-shadow` (0 2 12, 60%) é aproximado desenhando o mesmo texto em preto antes do texto final, em cerca de 8 deslocamentos num anel de raio proporcional ao blur, mais um no centro, deslocados 2 para baixo e com alfa dividido entre as passadas. Isso custa algumas dezenas de quads a mais por quadro, num quadro que acontece uma vez por minuto. Ganha um método `Painter::text_shadowed`, e o valor vem do tema (`--text-shadow`), nunca do código.

*Alternativas descartadas*: um atlas de glifos desfocado (mais memória e outro cache) e um blur em dois passes com FBO (mais estado de GPU para um único texto).

### 8. Os tempos e as opções são enums em `HomeConfig`

`FrameAfter { Off, Min1, Min5, Min10, Min30 }`, `FrameClock { Hidden, Fixed, Cycle }`, `FrameClockPosition { TopLeft, TopRight, Center, BottomLeft, BottomRight }` e `frame_date: bool`. As chaves e os valores estão no delta de `home-editor`. `Restaurar padrão` volta tudo ao primeiro uso.

### 9. Captura no `lume-desktop`

`--screenshot frame` força o estado `On` com a opacidade final, e opções como `--frame-clock fixed:br --frame-date` permitem medir a régua com `scripts/measure-ink.py`. Para testar o prazo de verdade, `--frame-after-secs N` só existe no desktop.

## Risks / Trade-offs

- [A sombra em várias passadas pode ficar com cara de "contorno" e não de sombra suave] → Ajustar o raio e o número de passadas comparando capturas sobre a Aurora e sobre o papel mais claro. Se não ficar bom, o plano B é o atlas desfocado, só para os glifos do relógio (são cerca de 40 glifos).
- [A proteção de tela da TCL ou da AIWA pode entrar antes do modo quadro em `30 min`] → É decisão do autor não mexer no sistema. Fica registrado em `docs/device-notes.md` qual tempo de fábrica cada TV usa.
- [Retenção de imagem com o relógio `Fixo` por horas] → O modo `Alternando` existe para isso. As TVs de referência são LCD, então o risco é baixo.
- [Uma tecla que o sistema consome, como volume, não chega ao Lume e não acorda o quadro] → Comportamento aceito: o sistema mostra o próprio indicador de volume por cima do quadro.
- [O painel novo empurra os favoritos para baixo no editor] → O editor já rola. Conferir com captura que o foco nos cartões continua visível.

## Migration Plan

Sem migração: as chaves novas são opcionais, e arquivos antigos abrem com o modo quadro `Desligado`. Uma versão anterior que leia um `config.v1` novo ignora as chaves `frame_*`.
