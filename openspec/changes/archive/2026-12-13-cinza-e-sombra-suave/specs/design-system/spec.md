## ADDED Requirements

### Requirement: Sombra do texto sobre o papel de parede
Todo texto, ícone de fonte e sublinhado de aba direto sobre o papel sem escurecimento SHALL levar a sombra de texto `--text-shadow` (0 1 6, alargada 1, preto a 45%), colada às letras e sem halo largo: um desfoque real do texto inteiro que some sem borda nem manchas, na opacidade do texto. Outras formas e textos sobre superfícies SHALL NOT levar a sombra, sem camada translúcida de tela cheia.

#### Scenario: Onde a sombra pode aparecer
- **WHEN** a tela Início e o modo quadro são desenhados
- **THEN** podem levar a sombra a marca "Lume", as abas e o sublinhado delas, o botão de entradas, a engrenagem e o relógio da barra superior, o nome do favorito em foco acima do dock, a dica `v Todos os apps` do modo `Descer` e a hora e a data do quadro; o quadrado do logo e os ícones dos apps não levam

#### Scenario: Sombra lisa no relógio do quadro
- **WHEN** o relógio do quadro é capturado em 1920x1080 sobre um fundo liso claro e a borda de um algarismo é ampliada
- **THEN** a sombra cai de forma contínua a partir da letra, sem degraus nem contornos repetidos da forma do glifo

#### Scenario: Texto sobre painel sem sombra
- **WHEN** a tela Configurações, a grade de Apps ou o modo edição é desenhado
- **THEN** nenhum texto leva a sombra de texto, porque o papel é escurecido e o texto fica sobre painéis

#### Scenario: Sombra acompanha o fade
- **WHEN** a barra superior entra com o fade da revelação do splash ou some na entrada do modo quadro
- **THEN** a sombra aparece e some junto com o texto, na mesma opacidade

### Requirement: Sombra adaptativa ao brilho do papel
A força da sombra de texto de cada elemento SHALL seguir o brilho do papel logo atrás dele: a luminância relativa mais alta na área do elemento e 8 px em volta, lida na miniatura 128x72 do papel (uma vez por papel). A força SHALL ser nula até 0,25, subir de forma suave e chegar aos valores dos tokens em 0,7; sobre as partes escuras do papel a sombra SHALL NOT ser desenhada nem percebida (decisão do autor de 2026-12-13).

#### Scenario: Papel escuro sem sombra
- **WHEN** a tela Início mostra a Aurora, escura atrás da barra superior
- **THEN** nenhum texto da barra superior leva sombra, nem o sublinhado: nada da sombra é desenhado

#### Scenario: Papel claro com sombra
- **WHEN** a tela Início mostra a fachada de vidro, ou uma imagem do celular quase branca, sob a barra superior
- **THEN** a marca, as abas e o sublinhado, os ícones e o relógio aparecem com a sombra escura colada em volta, a forma das letras pode ser lida, e o papel de parede continua sem sombra assada; nos papéis do catálogo o texto branco fica com pelo menos 2,6:1 logo fora da letra e, sobre a imagem quase branca, com pelo menos 1,5:1 (sombra suave sem halo, escolha do autor), e a aba inativa (`--text-muted`) pode ficar abaixo disso (para a sombra não pesar)

#### Scenario: Força por elemento
- **WHEN** só uma parte do papel atrás da barra superior é clara (o céu da fachada de vidro, por exemplo)
- **THEN** os elementos sobre a parte clara levam mais sombra que os sobre a parte escura, cada um pela sua área

### Requirement: Sombra de texto em telas novas
Um elemento novo sobre o papel sem escurecimento SHALL usar o caminho comum, sem valores próprios: `Painter::text_shadowed`, `text_line_shadowed`, `text_at` ou `icon_shadowed`, com a força `LumeApp::shadow_strength(área)` vezes a parte do papel sem escurecimento (modo Espiada). Um traço junto de um texto com sombra SHALL usar `DisplayList::shadow` com `--text-shadow` e a mesma força. Sobre papel escurecido ou superfície, a força SHALL ser 0.

#### Scenario: Elemento novo na tela Início
- **WHEN** um texto novo é acrescentado sobre o papel da tela Início
- **THEN** ele é desenhado por uma das funções com sombra, com a força do brilho atrás dele, e some sem sombra sobre um papel escuro, como a barra superior

#### Scenario: Elemento novo numa tela escurecida
- **WHEN** um texto novo é acrescentado a uma tela de texto (Configurações, editor, grade)
- **THEN** ele é desenhado sem sombra, por `Painter::text`

## MODIFIED Requirements

### Requirement: Superfícies e papel de parede
O fundo de toda tela SHALL ser o papel de parede (ver `wallpaper`) sobre `--bg`, escurecido no próprio desenho nas telas de texto, exceto os padrões de tela cheia das Ferramentas, sem papel. Cartões e painéis SHALL usar `.panel` (`--surface`, raio 12), sem sombra; o menu de contexto é o cartão claro `.menu` (`--menu-surface`, raio 20, `--elevation-1`); o dock é translúcido (`rgba(15,23,30,.55)`, raio 28, contorno de 1 px a 14% de branco, `--elevation-3`); o aviso usa `--elevation-2`. O desenho SHALL NOT usar camada translúcida de tela cheia, exceto o escurecimento do diálogo de confirmação aberto.

#### Scenario: Nome do favorito em foco
- **WHEN** um favorito do dock recebe o foco
- **THEN** o nome aparece acima do dock em fundo transparente, só o texto (`--text`, 18, peso 700) com a sombra de texto adaptativa, sem balão

#### Scenario: Escurecimento
- **WHEN** a tela de Configurações, Sobre ou Editar é desenhada
- **THEN** o escurecimento vem do desenho do papel de parede, sem camada translúcida por cima

#### Scenario: Camadas com sombra
- **WHEN** a tela Início é desenhada com o menu de contexto aberto
- **THEN** só o dock (`--elevation-3`) e o menu (`--elevation-1`) têm sombra de camada, e os textos sobre o papel (barra superior e nome do favorito) têm só a sombra de texto

#### Scenario: Padrão de diagnóstico
- **WHEN** um padrão sólido das Ferramentas é desenhado
- **THEN** o quadro é limpo com a cor do padrão, sem papel de parede nem camada translúcida

### Requirement: Níveis de elevação
Sombra SHALL existir só em camadas que flutuam e no texto sobre o papel, por quatro tokens: `--elevation-1` (0 4 24, preto a 45%: menu, modal e diálogo claros), `--elevation-2` (0 8 24, 40%: aviso), `--elevation-3` (0 16 40, 45%: dock) e `--text-shadow` (0 1 6 1, 45%) (ver "Sombra do texto sobre o papel de parede"). Tile, mini-card, item e painel SHALL NOT ter sombra, e nenhuma tela SHALL desenhar sombra com valores no código.

#### Scenario: Tile em foco
- **WHEN** um tile da grade de Apps recebe o foco
- **THEN** ele ganha o anel azul de 4 px e a escala 1,05, sem sombra

#### Scenario: Aviso
- **WHEN** um aviso (`.toast`) aparece
- **THEN** ele usa `--elevation-2`

#### Scenario: Relógio do quadro sobre papel claro
- **WHEN** o relógio do quadro aparece sobre a parte mais clara de um papel de parede
- **THEN** a hora e a data levam `--text-shadow` na força que o brilho do papel atrás delas pede, acompanhando a forma das letras, e o papel de parede é desenhado sem escurecimento nem sombra

### Requirement: Paleta de cores de destaque
O design system SHALL oferecer 11 presets de `--primary` com fundo Splash T7 correspondente: `blue` (`#4DB3FF`, padrão), `aurora` (`#00C0B2`), `emerald` (`#57C071`), `amber` (`#EC9A00`), `coral` (`#FF8163`), `rose` (`#FA7ABC`), `violet` (`#AC96FF`), `red` (`#FF5449`), `white` (`#F1F4F9`), `gray` (`#9AA0A6`) e `black` (`#11151A`, `--on-primary` `#F1F4F9`; nos demais, `#0C171F`), acompanhados pelo logo do Lume. `white` e `gray` SHALL usar o cinza de apoio `#5F6368` no foco dos cartões claros.

#### Scenario: Contraste da cor Branco no cartão claro
- **WHEN** a cor de destaque `Branco` está ativa e o foco está num item do menu de contexto ou diálogo claro
- **THEN** o item focado usa o preenchimento cinza de apoio (`#5F6368`) e texto claro (`--menu-surface`, `#F1F4F9`), mantendo contraste de pelo menos 4,5:1

#### Scenario: Cinza nas superfícies escuras e no cartão claro
- **WHEN** a cor de destaque `Cinza` está ativa
- **THEN** o anel de foco, o chip ativo e o item de Configurações em foco usam `#9AA0A6` com texto `#0C171F`, e o item focado do menu de contexto ou diálogo claro usa o cinza de apoio `#5F6368` com texto `#F1F4F9`, mantendo contraste de pelo menos 4,5:1 nos dois

#### Scenario: Visibilidade da cor Preto sobre superfícies escuras
- **WHEN** a cor de destaque `Preto` está ativa e o foco está num tile da grade, botão ou item de Configurações
- **THEN** o texto usa `--on-primary` claro (`#F1F4F9`) e o anel/preenchimento exibe uma borda externa sutil de contraste visível sobre o fundo escuro

#### Scenario: Logo acompanha a cor de destaque com L e ponto vazados
- **WHEN** o usuário escolhe `Esmeralda` como cor de destaque
- **THEN** o quadrado arredondado do logo do Lume na barra superior, no tile "Lume" da grade, no breadcrumb e no Splash é desenhado em `Esmeralda`, com o "L" e o ponto transparentes (vazados), revelando o fundo ou papel de parede por trás

### Requirement: Seletor de cor, navegação e formato do dock no painel Aparência
No painel `APARÊNCIA` (`x = 96..1184`), abaixo dos mini-cards e do divisor, o layout SHALL incluir a linha `"Cor de destaque"` (`72 px`, 11 swatches de 40 com vão de 12, de `x = 600` a `x = 1160`), duas linhas `.editor-row` (`64 px`, passo `72 px`) para a navegação condicional em dois níveis e a linha `"Formato dos favoritos"` (`64 px`, chips `Redondo`, `Quadrado` e `Retangular` de `40 px`), todos alinhados em `x = 1160` na régua de 4 px.

#### Scenario: Alinhamento do painel Aparência na régua
- **WHEN** a tela `Configurações › Tela Início` é medida em 1280x720
- **THEN** a linha de cor de destaque, as duas linhas condicionais de navegação e a linha "Formato dos favoritos" ocupam `x = 96..1184`, alinham seus controles em `x = 1160` e usam apenas múltiplos de 4 px

#### Scenario: Foco e selo nos swatches de cor
- **WHEN** o usuário foca um swatch de cor no painel `APARÊNCIA`
- **THEN** o swatch amplia `1,08x` com anel de `3 px` afastado de `4 px` (com borda externa sutil no swatch `Preto`), e o swatch salvo exibe ícone check em `--on-primary`

#### Scenario: Rótulo da cor sem colisão com os 11 swatches
- **WHEN** a tela `Configurações › Tela Início` é capturada em 1280x720 com `--pseudo-locale`
- **THEN** o rótulo "Cor de destaque" e o nome da cor ativa terminam antes do primeiro swatch (`x = 600`), truncados com reticências se preciso

#### Scenario: Métricas do dock retangular 16:9
- **WHEN** o formato dos favoritos está em `Retangular`
- **THEN** cada item parte de `112×64` (16:9 na régua de 4 px) com cantos arredondados proporcionais e reduz proporcionalmente quando necessário para manter até 13 itens (12 favoritos + "Todos os apps") e a ampliação dentro da área segura (`1152 px`)

#### Scenario: Visual do item "Todos os apps" no Dock nos três formatos
- **WHEN** o modo `No Dock` está ativo em qualquer um dos três formatos (`Redondo`, `Quadrado` ou `Retangular`)
- **THEN** o item `"Todos os apps"` exibe fundo sólido liso na cor de destaque ativa `--primary` (sem gradiente, com borda sutil de contraste quando `Preto` está ativo) e uma grade 3×3 de pontos circulares em `--on-primary` (centralizada em `Redondo`/`Quadrado` e à esquerda do rótulo traduzido `"Apps"` em `Retangular` 16:9), desenhada em SDF sem textura extra
