# Design: cor Cinza e sombra suave no texto

## Context

Ver `proposal.md` (Why). O estado atual que molda a solução:

- **Paleta**: `AccentColor` (`crates/lume-core/src/theme.rs`) lista 10 presets em `ALL`; `palette()` devolve `primary`, `on_primary`, `splash_bg`, `menu_focus_bg/fg`, `contrast_ring` e `primary_hex`. O Branco é o único com `menu_focus_bg` próprio (`#1D2730`). O editor desenha os swatches a partir de `AccentColor::ALL` (`ACCENT_BASE + índice`), e a fileira alinha à direita em `x = 1160`; com 11 swatches de 40 e vão de 12 ela vai de `x = 600` a `1160`.
- **Sombra**: `Painter::text_shadowed` desenha o texto 17 vezes em preto (`SHADOW_RINGS`: centro a 35%, 8 cópias a 1/3 do blur a 12%, 8 a 2/3 a 5%) e depois o texto. Cada cópia tem a borda nítida do glifo, o que produz os degraus. Só o relógio do quadro (`frame.rs`) usa essa função.
- **Texto**: o `fontdue` rasteriza cada glifo no processador, no tamanho final, para um atlas de 8 bits (`text/atlas.rs`, empacotamento em prateleiras, até 1024x512 = 512 KB), chaveado por `GlyphKey { font, glyph, size4 }`. O atlas pode ser refeito no meio do quadro quando enche.

## Goals / Non-Goals

**Goals:**
- Desfoque real e liso, sem custo de GPU além de 2 quadrados por glifo (contato e halo).
- Caber no atlas atual sem crescer além do teto de 1024x512.
- Um único caminho de desenho com sombra para todos os textos sobre o papel, incluindo os ícones de fonte.

**Non-Goals:**
- Shader de desfoque, FBO ou textura extra de tela cheia.
- Sombra em formas que não são glifo (quadrado do logo, sublinhado da aba, ícones dos apps).
- Mudar o papel de parede (continua sem faixa escura).

## Decisions

### 1. Sombra desfocada no processador e guardada no atlas (por texto, não por glifo)

> Revisão (2026-12-13): a primeira versão desfocava cada glifo em separado; vista sobre um papel branco na TV, as sombras das letras vizinhas se somavam e o halo ficava manchado, com borda em bolhas. A camada passou a ser **do texto inteiro**: os glifos da linha são compostos num só bitmap (cobertura mais alta onde se encontram), desfocado uma vez com margem de 4σ (a 3σ ainda aparecia uma borda fraca no branco) e guardado no atlas com o texto, o estilo e a camada como chave (`RunKey`), como o CSS faz. São 2 quadrados por texto, mais 1 por letra. Os ícones de fonte, que são um glifo só, continuam pela variante do glifo. O texto do relógio muda a cada minuto e gera uma camada nova; as antigas saem na próxima reconstrução do atlas, que guarda só as usadas no quadro. A descrição original segue abaixo.

A sombra é uma variante do glifo no mesmo atlas: `GlyphKey` ganha um campo de variante (`Plain`, `ShadowContact`, `ShadowHalo`). Na primeira vez que uma variante é pedida, o bitmap do glifo é copiado com margem de 3σ, desfocado com 3 passadas de caixa separáveis (aproximação de gaussiana, O(n) por pixel, independente do raio) e empacotado. A cada quadro, desenha-se o halo, depois o contato e depois o texto: 3 quadrados por letra, contra os 18 de hoje.

- *Alternativa: shader de desfoque em duas passadas com FBO.* Rejeitada: precisa de alvo de renderização e de passadas de tela, o que pesa na GPU da TCL (a camada translúcida de tela cheia já custou 54% dos quadros) e cria texturas extras.
- *Alternativa: atlas SDF com `smoothstep` no shader.* Rejeitada: troca o rasterizador de todo o texto e muda a aparência do texto normal.
- *Alternativa: manter as cópias, só que com mais anéis.* Rejeitada: continua com degraus e custa mais quadrados.

### 2. Camadas de sombra em resolução reduzida
Um desfoque não tem detalhe mais fino que o próprio espalhamento, então as duas camadas são guardadas menores e esticadas com filtragem linear na hora de desenhar: o halo em 1/8 da resolução de cada lado (σ ≈ 1,5 texel) e o contato em 1/2 (σ ≈ 1,1 texel). Na tela de 1080p (escala 1,5), o halo de 16 px CSS tem σ ≈ 12 px de dispositivo e margem de 3σ ≈ 36 px, maior que uma letra da barra superior; o contato (σ ≈ 2 px) tem margem de ~8 px.

Medido no teste de ocupação (tela Início e o quadro com data, em pt-BR e ru, 1920x1080): com o halo em 1/4 e o contato em resolução cheia, a sombra de um quadro chegava a 12,6% do atlas (o contato sozinho, 8,4%); com 1/8 e 1/2, fica em até 6,4%. As capturas ampliadas sobre fundo claro não mostram diferença entre 1/4 e 1/8 no halo. Depois, com os tokens mais suaves (desfoques maiores), o fator passou a vir do próprio desfoque: a maior redução em potência de 2 (até 8) que deixa σ ≥ ~1,1 texel. Com os tokens finais, o contato fica em 1/4 e o halo em 1/8 (o teto: esticado 16x, o halo ficou irregular e com borda visível sobre o branco na TV), e a sombra de um quadro ocupa até 6% do atlas.

- *Alternativa: halo em resolução cheia.* Rejeitada: estimado em quase metade do atlas só para o relógio e a data do quadro.
- *Alternativa: halo em 1/4 e contato em resolução cheia (a primeira versão deste design).* Rejeitada pela medida acima: passava de 10% do atlas na tela Início.

### 3. Dois tokens em vez de lista de sombras
`--text-shadow` passa a ser o halo e nasce `--text-shadow-contact`. Cada um é uma sombra simples, que o `lume-css` já lê (`shadow_variable`); não é preciso ensinar o parser a ler listas separadas por vírgula.

Os valores de partida (contato `0 1px 3px` a 50%, halo `0 2px 16px` a 35%, do protótipo "2 camadas") davam só 1,3 a 1,5:1 sobre um fundo quase branco: depois do desfoque, uma letra fina cobre pouco da faixa ao lado dela, e nem um contato preto a 100% com 8 px chegava a 3:1. O que resolve é alargar a tinta antes do desfoque (`spread`, um filtro de máximo no processador). Afinados com o teste sobre a captura (`tools/lume-desktop/tests/legibility.rs`) e escolhidos pelo autor. A primeira escolha (contato a 75%, halo a 40%), que dava de 3,5 a 5,6:1 sobre o quase branco, ficou forte demais vista na TV; o autor passou à mais leve (contato `0 1px 4px 2px` a 60%, halo `0 2px 16px` a 30%) e, vendo-a sobre um papel todo branco na TV, pediu-a ainda mais suave e em degradê: **contato `0 1px 6px 1px rgba(0,0,0,.45)` e halo `0 2px 24px rgba(0,0,0,.35)`**. Nos papéis do catálogo, os textos brancos ficam em 2,75:1 ou mais (o pior, o relógio do quadro nas montanhas, 2,80:1); sobre o fundo quase branco, de 1,7 a 2,0:1, e as metas passam a essas. A aba inativa (`--text-muted`) fica abaixo disso sobre o quase branco, aceito pelo autor para a sombra não pesar.

### 3b. Sombra adaptativa ao brilho do papel
Vista na TV, a sombra com força fixa pesava nos papéis escuros, onde não faz falta. O autor pediu que ela só apareça sobre papel claro e não seja percebida nos demais (2026-12-13). A força de cada elemento passa a seguir o brilho do papel atrás dele: `wallpaper::backdrop::Backdrop` lê a miniatura 128x72 do papel (a do atlas de miniaturas do catálogo, ou a de "Minha imagem") uma vez por papel, guarda a luminância relativa (9 KB) e dá, para a área de um elemento mais 8 px em volta, a luminância mais alta. A força é nula até 0,25 e sobe em `smoothstep` até 1 em 0,7, multiplicando a opacidade das duas camadas. Na Aurora a força é 0 em toda a barra superior e nada da sombra é desenhado; nas partes claras da fachada de vidro e das montanhas, e numa imagem branca, ela aparece. O sublinhado da aba leva a mesma sombra (sombra de retângulo com os dois tokens), para ficar uniforme com o rótulo.

- *Alternativa: força pela média da área.* Rejeitada: um ponto claro sob uma letra some na média e a letra fica ilegível ali.
- *Alternativa: ler o brilho na GPU.* Rejeitada: pede leitura de volta da textura, cara na TV; a miniatura já existe.

### 3c. Sem halo: só a sombra colada às letras
Vista na TV sobre o papel branco, a sombra em degradê largo (o halo de `0 2px 24px`) pareceu manchar a tela; o autor pediu para tirá-la e ficar só com a sombra colada às letras (2026-12-13). Fica **um token, `--text-shadow: 0 1px 6px 1px rgba(0,0,0,.45)`** (o antigo contato), uma camada por texto, e `--text-shadow-contact` sai. Medido sobre as capturas: 2,6:1 ou mais nos papéis do catálogo (o pior, o relógio do quadro nas montanhas, 2,67:1) e de 1,55 a 1,8:1 sobre o quase branco; as metas passam a 2,6:1 e 1,5:1. As seções 2, 3 e 3b falam em duas camadas: o que vale delas para a camada que ficou é o fator de redução (contato em 1/4) e a força adaptativa.

### 4. Uma função de desenho para todo texto sobre o papel
`Painter::text_shadowed` mantém a assinatura (texto, posição, estilo, opacidade) e ganha uma irmã para ícones de fonte (`icon_shadowed`). A barra superior (marca, abas, entradas, engrenagem, relógio), o nome do favorito em foco no dock, a dica do modo `Descer` e o quadro passam a chamá-las. A sombra usa a mesma opacidade do texto, então os fades (splash, troca de aba, entrada no quadro) valem sem código extra. Na grade de Apps e nas telas escurecidas, a barra continua sem sombra: o critério é a tela Início, onde o papel aparece sem escurecimento.

### 5. Cinza na paleta e cinza de apoio
- `AccentColor::Gray` entra entre `White` e `Black` em `ALL` (a ordem é a da fileira), com `as_str`/`from_str` `"gray"`, `primary` `#9AA0A6`, `on_primary` `#0C171F` (escuro, como as cores claras), `splash_bg` neutro `#121416`, `primary_hex` `"#9AA0A6"` e sem `contrast_ring`.
- `menu_focus_bg`/`menu_focus_fg` de `White` e `Gray` passam a ser `#5F6368`/`#F1F4F9` (contraste de 5,5:1). O cinza de apoio vira uma constante nomeada no `theme.rs` (e um comentário no `theme.css`), não um token de CSS, porque é um par de contraste da paleta como os demais de `palette()`.
- Como `config.v1` guarda o nome da cor, as versões antigas não leem `gray`: um arquivo com `gray` aberto numa versão antiga cai no azul padrão (o requisito de valor desconhecido já cobre isso).
- Novo `StringId::AccentGray` nos 5 idiomas: pt-BR "Cinza", en "Gray", es "Gris", id "Abu-abu", ru "Серый".

### 6. Verificação da legibilidade pela captura
O teste de contraste da barra superior mede hoje a luminância do papel sem sombra e está com `#[ignore]`. Ele é trocado por um teste sobre a captura: o `lume-desktop` ganha a opção `--wallpaper <id>` (escolhe um papel do catálogo, ou uma imagem PNG como "Minha imagem") para renderizar a tela Início e o quadro sobre a fachada de vidro e sobre um fundo liso quase branco. O teste mede, numa faixa logo fora da tinta de cada letra, se o fundo escurecido pela sombra dá pelo menos 3:1 com a cor do texto. O `all_wallpapers_dark_top_and_bottom_for_ui` continua ignorado (a imagem não muda).

### 7. Instalar mantendo ou perdendo as configurações
Hoje cada build no container gera uma chave de debug nova, então `adb install -r` falha por assinatura e a única saída é desinstalar, o que apaga `files/config.v1`. Um keystore de debug gerado uma vez em `cache/` (ignorado pelo git) e passado ao container como segredo de build, do jeito que o de release já é, deixa a assinatura igual entre builds. Os scripts oferecem os dois caminhos: por padrão, `install -r` (mantém as configurações); com `--clean`, `uninstall` antes (primeiro uso). Se a assinatura não bater (APK antigo de outra chave), o script para e manda usar `--clean`, em vez de desinstalar sozinho.

- *Alternativa: guardar e restaurar `config.v1` com `adb backup`/`run-as`.* Rejeitada: `run-as` só vale para APK depurável e o `adb backup` está obsoleto nas versões novas do Android.
- *Alternativa: keystore de debug no repositório.* Rejeitada: chave versionada é chave pública; ficar em `cache/` basta para a máquina do autor.

## Risks / Trade-offs

- [O atlas enche com as variantes de sombra em idiomas com muitos glifos (cirílico) e é refeito a cada quadro] → halo em 1/8 e contato em 1/2 da resolução; só os textos sobre o papel pedem variantes; teste que mede a ocupação do atlas com a tela Início e o quadro em ru e pt-BR.
- [O desfoque no processador atrasa o primeiro quadro de um glifo novo] → é feito só uma vez por glifo e tamanho; os algarismos do relógio já aparecem no primeiro quadro. Medir o primeiro quadro a frio na TCL (orçamento atual: 89 a 98 ms).
- [O halo de 35% não basta sobre o branco puro, e a aba inativa (`--text-muted`, cinza claro) fica abaixo de 3:1] → afinar os dois tokens com as capturas; se a aba inativa não chegar a 3:1 sem pesar, levar ao autor a escolha entre mais sombra ou aceitar a aba inativa mais fraca.
- [As camadas esticadas (8x e 2x) aparecem serrilhadas] → filtragem linear e margem de 3σ; conferir numa captura ampliada (cenário "Sombra lisa" do design system).
- [O Cinza `#9AA0A6` com texto escuro lembra estado desabilitado] → o anel de foco continua com 6,5:1 contra o fundo; a escolha é do autor, feita sobre a maquete.

- [A TV já tem um Lume assinado com uma chave antiga] → a primeira instalação depois da mudança precisa de `--clean`; o script diz isso.

## Migration Plan

Sem migração de dados: `accent_color=gray` é um valor novo, e os valores existentes não mudam. Para desfazer, basta reverter o change; uma configuração já gravada com `gray` cai no azul padrão.
