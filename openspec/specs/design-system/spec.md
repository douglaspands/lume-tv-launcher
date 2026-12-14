# design-system Specification

## Purpose
Fixa o design system do frontend do Lume (tokens, tipografia, medidas, componentes, foco, movimento e regras de desenho) para que toda tela nova ou alterada siga as mesmas regras. A fonte dos valores é `themes/lume/theme.css` (cores, formas, texto e estados) e as constantes de layout do código; esta capacidade registra as regras que os dois devem obedecer.

## Requirements

### Requirement: Fonte única dos valores visuais
Todo valor visual de cor, forma, texto e estado SHALL vir de `themes/lume/theme.css` (variáveis e componentes), e nenhuma tela SHALL fixar no código uma cor, raio, peso ou tamanho de fonte que o tema já nomeia. Medidas de layout (posições, tamanhos de tile, dock, margens) SHALL ficar em constantes nomeadas no módulo da tela. Uma tela nova SHALL reaproveitar os componentes existentes (`.app`, `.topbar`, `.brand`, `.tab`, `.clock`, `.icon-button`, `.button`, `.button-secondary`, `.button-danger`, `.section-title`, `.tile`, `.tile-label`, `.dock`, `.dock-label`, `.editor-row`, `.chip`, `.panel`, `.breadcrumb`, `.settings-item`, `.menu`, `.menu-item`, `.menu-note`, `.menu-button`, `.menu-button-danger`, `.keycap`, `.toast`, `.page-title`, `.page-subtitle`, `.card-heading`, `.about-heading`, `.about-body`, `.about-license`) antes de criar outro; um componente novo SHALL ser registrado no tema e nesta spec no mesmo change.

#### Scenario: Cor nova
- **WHEN** uma tela precisa de uma cor que o tema não tem
- **THEN** a cor entra como variável em `:root` do tema, com o papel dela, e a tela usa a variável

#### Scenario: Componente existente
- **WHEN** uma tela precisa de um cartão, um botão redondo ou uma linha de lista
- **THEN** ela usa `.panel`, `.icon-button` ou `.settings-item`, em vez de desenhar caixas com valores próprios

#### Scenario: Lista de ações sobre um item
- **WHEN** uma tela precisa oferecer ações sobre o item em foco
- **THEN** ela usa o menu de contexto (`.menu`, `.menu-item`), em vez de criar outro painel de opções

### Requirement: Tokens de cor por papel
O design system SHALL nomear as cores por papel, cada uma vinda de um tom de paleta (ver "Paletas tonais"). Superfícies (paleta `surface`): `--bg` `#0C171F` (T7), `--surface` `#121D25` (T10), `--surface-row` `#18232C` (T13), `--surface-icon` `#1B252E` (T14), `--control-disabled` `#1F2932` (T16). Superfícies de destaque (paleta `surface-variant`): `--surface-focus` `#1E303F` (T19), `--control` `#293B4B` (T24), `--border` `#304252` (T27). Texto (paleta `neutral`): `--text` (igual a `--secondary`, `#F1F4F9`, T96), `--text-soft` `#DFE3E8` (T90), `--text-muted` `#B5B9BE` (T75), `--text-disabled` `#5D6165` (T41). Papéis: `--primary` (padrão `#4DB3FF`, configurável entre os 10 presets da paleta de cores de destaque), `--on-primary` (padrão `--bg`, ou `#F1F4F9` quando `--primary` é `Preto`), `--secondary` `#F1F4F9` (neutra); `--accent` e `--on-accent` são apelidos de compatibilidade. Perigo (paleta `error`): `--danger-bg` `#690005` (T20), `--danger-fg` `#FFB4AB` (T80) (só sobre superfícies escuras). Cartões claros de sobreposição (o menu de contexto e, no mapeamento de controle, o modal de escuta de tecla e o diálogo de confirmação): `--menu-surface` `#F1F4F9` (`neutral` T96), `--menu-text` `#1D2730` (`surface` T15, 13,8:1), `--menu-text-muted` `#64696D` (`neutral` T44, 5,0:1 sobre o cartão) e `--menu-danger` `#BA1A1A` (`error` T40, 5,9:1). O tema SHALL ter também os apelidos de papel do M3 (`--surface-container-lowest`, `--surface-container-low`, `--surface-container`, `--surface-container-high`, `--on-surface`, `--on-surface-variant`, `--outline`, `--error`, `--error-container`, `--on-error-container`, `--inverse-surface`, `--inverse-on-surface`) apontando para os tokens acima. Cores de marca dos tiles (`--brand-*`) valem só para apps conhecidos. O texto sobre o papel de parede SHALL manter contraste de pelo menos 4,5:1.

#### Scenario: Cor de foco
- **WHEN** qualquer elemento recebe foco
- **THEN** o contorno, o sublinhado da barra ou o preenchimento de destaque usa `--primary` da cor de destaque ativa (ou o par de contraste definido para `Branco` no cartão claro e `Preto` em superfícies escuras), e o nome do app em foco fica em `--text`

#### Scenario: Contraste
- **WHEN** o texto mudo (`--text-muted`) é desenhado sobre o ponto mais claro do papel de parede de uma tela
- **THEN** a razão de contraste é de pelo menos 4,5:1

#### Scenario: Perigo sobre o cartão claro
- **WHEN** o aviso de tecla reservada (`--menu-danger`) ou o botão "Restaurar" do diálogo de confirmação é desenhado sobre `--menu-surface`
- **THEN** a razão de contraste é de pelo menos 4,5:1, conferida por teste do tema

#### Scenario: Apelido de papel
- **WHEN** um componente novo usa `--surface-container-high`
- **THEN** ele recebe a mesma cor de `--surface-focus`

### Requirement: Tipografia
O texto SHALL usar a família Plus Jakarta Sans embutida, nos pesos 500, 700 e 800, e nenhum outro. O cirílico, que a Plus Jakarta não tem, SHALL usar a Manrope embutida no mesmo peso; as métricas verticais (linha-base, ascendente, altura das maiúsculas) SHALL continuar as da Plus Jakarta. A escala de referência no canvas lógico SHALL ter 6 níveis, todos de tamanho inteiro e par (para cair em pixel inteiro a 1,5x), e cada nível SHALL ser um pacote de tamanho, altura de linha e espaçamento de letras: 40/48, espaçamento -0,8 (título de tela, peso 800); 28/36, -0,5 (marca na barra, peso 800; relógio, peso 500 e espaçamento 0, exceção do autor); 22/28, 0 (abas, títulos de seção, itens de Configurações, texto dos tiles, linhas do editor, títulos da tela Sobre); 20/28, 0 (texto base e corpo da tela Sobre); 18/24, 0 (botões, balão do dock, aviso, subtítulo, caminho de navegação, versão, rótulo de tile, chip, painel e valores do painel de estatísticas) e 16/24, 0 (licenças de terceiros e cabeçalhos de cartão, estes em caixa alta com espaçamento de 1,2, `--tracking-caps`). Fora da escala, por exceção do autor, existe só o nível `--font-display` (64/72, peso 500), usado apenas pela hora do relógio do quadro (requisito "Nível tipográfico do relógio do quadro"). Cada papel SHALL usar um só nível. Os tamanhos, pesos, alturas de linha e espaçamentos SHALL ser tokens do tema (`--font-title`, `--font-brand`, `--font-primary`, `--font-body`, `--font-label`, `--font-caption`, `--font-display`, `--line-*` e `--tracking-*`), e nenhuma tela SHALL fixá-los no código. A altura de linha SHALL valer para texto de várias linhas; texto de uma linha continua posicionado pela linha-base da régua. O texto SHALL NOT usar tamanho menor que 16 (`MIN_FONT_SIZE`). O nome do app sob um tile da grade de Apps SHALL seguir o comportamento da aba: sem foco, cor `--text-muted` e peso 500; com o foco, cor `--text` e peso 700, com a transição de 150 ms. Texto que não cabe SHALL terminar em reticências, exceto o nome no balão do dock, que SHALL aparecer inteiro enquanto couber na área segura.

#### Scenario: Peso fora do conjunto
- **WHEN** um componente pede peso 600
- **THEN** o build do tema avisa, e a tela não usa esse peso

#### Scenario: Tamanho fora da escala
- **WHEN** um componente do tema pede um tamanho que não é um dos 6 níveis (por exemplo 17)
- **THEN** o build do tema avisa, e a tela usa o nível mais próximo

#### Scenario: Texto de várias linhas
- **WHEN** o corpo da tela Sobre quebra em duas linhas
- **THEN** a segunda linha-base fica 28 abaixo da primeira (`--line-body`)

#### Scenario: Cirílico ao lado do latim
- **WHEN** um título em peso 800 mistura cirílico e latim ("Overscan и геометрия")
- **THEN** o cirílico vem da Manrope 800 e o latim da Plus Jakarta Sans 800, na mesma linha-base

### Requirement: Canvas, margens e grade
O layout SHALL ser desenhado no canvas lógico de 1280x720 (ver `display-adaptation`), com margem lateral de 64 e área segura de 32 na horizontal e 18 na vertical. A barra superior segue o requisito "Barra superior". Telas secundárias começam em x=64 com largura de 1152; nelas o caminho de navegação fica na linha-base 52 (a tela raiz, Configurações, mostra só "Configurações"), o título (40, peso 800) na 116 (64 abaixo do caminho) e, quando a tela possui subtítulo (18, linha-base 152), o conteúdo começa em y=212 (`page::CONTENT_TOP`). Nas telas secundárias sem subtítulo, o conteúdo começa em y=152 no editor e nas Ferramentas (`page::PLAIN_CONTENT_TOP`, 36 abaixo da linha-base do título) ou usa máscara de corte em y=152 com o texto começando em y=192 e passo de rolagem de 96 nas telas Sobre o Lume e Informações da TV. A versão instalada, quando mostrada, fica no canto inferior direito da área segura, em texto mudo de 18. A grade de Apps tem 6 colunas, espaço de 24 e tiles 16:9. A tela de Configurações divide a largura de 1152 em duas colunas iguais de 552, com 48 de vão: os itens (72 de altura, passo 88) na esquerda e o painel de estatísticas ("Recursos da TV", 312 de altura), alinhado ao primeiro item, na direita (x=664, cabeçalho `.card-heading` em y+24, três linhas de métricas em y+72+i·80 com rótulo 18/500 `--text-muted` à esquerda, valor 18/700 `--text` à direita e barra de 8 px de altura e raio 4 em top+36). No editor, o conteúdo em y=152 abre com o painel de aparência (`.panel`, enchimento lateral de 32 e vertical de 24, largura útil interna de 1088 em x=96), que reúne o cabeçalho "APARÊNCIA" em `--primary` à esquerda e o indicador `"1 / 7 ›"` (16/700, `--text-muted`) à direita, 32 acima da faixa horizontal de 7 mini-cards de papel de parede (primeiro o do celular, depois os 6 do catálogo; 178x100, vão 16), um divisor de 1 px (`--surface-row`) 24 abaixo dos mini-cards e, 16 abaixo do divisor, a linha "Favoritos redondos" (`.editor-row`, 64 de altura, largura 1088, chave Liga/Desliga de 48x28 à direita com bolinha de 20). A 24 abaixo do painel de aparência fica o painel "MODO QUADRO" (requisito "Painel Modo quadro na régua") e, 24 abaixo dele, o painel de favoritos (`.panel`, enchimento lateral de 32 e vertical de 24): cabeçalho "ORDEM DOS FAVORITOS" em `--primary` à esquerda e dica (16/500, `--text-muted`) à direita, linha de descrição (48 de altura, texto 16/500 `--text-muted`), cartões de 168x116 (56 de faixa de nome colorida + 60 de faixa de controles em `--surface-row` com 3 botões redondos de 44x44) com 16 de espaço (6 por linha, preenchendo os 1088 úteis), 20 entre os cartões e "Adicionar app", chips de 40 de altura (raio 20) com 16 de espaço entre linhas e 24 abaixo do painel até o botão secundário "Restaurar padrão" (48 de altura, em x=64, precedido por uma linha divisória de 2 px em y-12). O dock tem ícones de 64, espaço de 16, enchimento de 16 e pico de ampliação de 1,6. Valores que mudam SHALL ser alterados na constante do módulo, e esta spec SHALL ser atualizada junto.

#### Scenario: Botão novo na barra
- **WHEN** um botão é adicionado à barra superior
- **THEN** ele tem 48 de diâmetro, glifo de 36, fica 64 à esquerda do vizinho (16 de vão) e segue a tabela do requisito "Barra superior"

#### Scenario: Painel ao lado dos itens
- **WHEN** a tela de Configurações é exibida em 1280x720
- **THEN** a lista ocupa x de 64 a 616 e o painel de estatísticas ocupa x de 664 a 1216 com 312 de altura, em colunas iguais

#### Scenario: Seis cartões por linha no editor
- **WHEN** a tela Editar tela Início é exibida em 1280x720 com 6 favoritos
- **THEN** os 6 cartões de 168 com vão de 16 cabem na mesma linha, preenchendo os 1088 de largura útil do painel sem sobra à direita

### Requirement: Barra superior
A barra superior SHALL seguir estas métricas (canvas lógico; "tinta" é o desenho visível, medido na captura, e "caixa" é o retângulo de layout):

| Item | Caixa | Tinta medida | Regra |
|---|---|---|---|
| Barra | 0 a 88, margens de 64 | — | eixo central em y=44 para todos os itens |
| Logo | 40x40 em x=64, y de 24 a 64 | 64 a 103, altura 40 | âncora da ponta esquerda; cor acompanha `--primary` |
| Marca "Lume" | x=118, 28 peso 800, linha-base 56 | começa a 16 do logo | logo e marca formam um bloco só |
| Abas (`À esquerda`, padrão) | a primeira em x=236, 32 entre os textos; 22, linha-base 52 | 48 da marca à primeira aba | menores que as pontas: o sublinhado as marca |
| Abas (`Centralizadas`) | grupo `Início` + 32 + `Apps` centralizado em `x = 640`, 22, linha-base 52 | centro geométrico do par em `x = 640` | mesmas fontes, peso e sublinhado; sem colidir com marca nem botões |
| Barra `Sem abas` | sem itens de aba | centro livre | apenas logo+marca à esquerda e botões+relógio à direita |
| Botões (entradas, engrenagem) | 48 de diâmetro, y de 20 a 68, 16 de vão | glifo de 36 (Lucide redesenhado com traço 1,75), desenho de 30 a 32 (cerca de 80% do logo), centro 44, traço de tinta igual ao das abas (4 px a 1,5x) | o ícone tem o peso do texto das abas; desenho de traço parece maior que o logo cheio, por isso fica menor que ele |
| Relógio | 28 peso 500, linha-base 56, termina em x=1216 | altura de tinta e linha-base da marca; traço igual ao do texto das abas (4 px a 1,5x) | algarismos da fonte padrão (escolha do autor) |
| Engrenagem → relógio | 24 da caixa da engrenagem ao relógio | 34 de tinta, igual ao vão entre os ícones, em qualquer hora | os botões acompanham a largura do relógio |

O relógio SHALL usar a fonte padrão com os algarismos dela, alinhado à direita em x=1216. Os botões SHALL ser posicionados a partir da largura da hora mostrada, para que o vão de tinta entre a engrenagem e o relógio seja sempre o mesmo que entre os dois ícones; eles se movem só quando a largura da hora muda, e nunca chegam às abas. O anel de foco de um botão (3 px, afastado 2, botão ampliado 1,08) SHALL caber na barra e não tocar a tinta do vizinho. Item novo na barra SHALL usar estas métricas, sem tamanho, espaço ou linha-base próprios; se precisar de um, esta tabela é atualizada no mesmo change.

#### Scenario: Mesma escala na barra
- **WHEN** a barra superior é exibida em 1280x720 e medida com `scripts/measure-ink.py`
- **THEN** logo, ícones, marca e relógio têm o centro de tinta em y=44 (1 px de tolerância), os ícones têm de 30 a 32 de altura e traço igual ao das abas, o relógio tem a altura e a linha-base da marca e o traço das abas, e os vãos de tinta são 16 (logo → marca), 48 (marca → abas, 2 px de tolerância pela folga das letras), 34 (ícone → ícone) e 34 (engrenagem → relógio, em qualquer hora)

#### Scenario: Hora mais larga
- **WHEN** o relógio passa de "11:11" para "00:00", ou o formato é de 12 h
- **THEN** o relógio cabe no espaço reservado, nada encosta na engrenagem, e os botões ficam no mesmo lugar

#### Scenario: Abas centralizadas
- **WHEN** o usuário escolhe `Com abas` e `Centralizadas`
- **THEN** o bloco formado por "Início" e "Apps" (com 32 px entre si) fica centralizado em `x = 640`, na linha-base 52, sem sobrepor a marca nem os botões da direita

#### Scenario: Barra sem abas
- **WHEN** o usuário escolhe `Sem abas`
- **THEN** a barra superior exibe apenas o logo e "Lume" à esquerda e os botões (entradas, engrenagem) e o relógio à direita, deixando o centro livre

### Requirement: Régua de layout
Toda tela, existente ou nova, SHALL ser montada sobre uma régua única no canvas lógico de 1280x720, para que espaços, alinhamentos e tamanhos sejam os mesmos em todas as telas e uma tela nova saia alinhada de primeira:

- **Unidade de 4.** Toda posição, tamanho, enchimento, espaço, raio e linha-base SHALL ser múltiplo de 4. O espaço entre blocos de uma tela (seções, cartões, grupos de botões) SHALL ser múltiplo de 8. Série de espaços: 4, 8, 12, 16, 24, 32, 40, 48, 64. Exceções, registradas nesta spec: medida derivada de proporção ou de animação (tile 16:9 de 172x96,75, desenhado com 97; ampliação do dock), espessuras de linha (sublinhado de 2, divisor de 1 e 2, anéis de foco de 3 e 4 e seus afastamentos) e correção ótica pela tinta (marca em x=118, para a tinta ficar a 16 do logo). Os testes `the_layout_is_on_the_ruler` (um por módulo de tela) e `the_component_boxes_are_on_the_ruler` (tema) conferem a unidade.
- **Colunas.** O conteúdo vai de x=64 a x=1216 (1152 de largura). Divisões permitidas: 6 colunas de 172 com vão de 24 (grade de Apps), 2 colunas de 552 com vão de 48 (Configurações) e 2 colunas de ficha técnica em Informações da TV (rótulos de x=64 a x=416 e valores de x=448 a x=1216). Todo bloco SHALL começar e terminar numa borda dessas colunas; o texto e o ícone dentro de um bloco alinham à borda do bloco mais o enchimento do componente.
- **Linhas fixas.** Barra superior de 0 a 88, eixo 44, linha-base 52 (requisito "Barra superior"). Tela secundária com subtítulo: caminho na linha-base 52, título na 116, subtítulo na 152, conteúdo a partir de y=212. Tela secundária sem subtítulo: caminho na 52, título na 116, conteúdo a partir de y=152 (Editar tela Início) ou janela de corte em y=152 com texto a partir de y=192 (Sobre o Lume e Informações da TV). Tela principal sob a barra (Apps): título de seção na linha-base 116 e conteúdo a partir de y=144. O conteúdo termina pelo menos 40 acima do fim da área segura.
- **Tamanhos de componente.** Alturas: 40 (chip e keycap), 48 (botões e botões redondos), 64 (linha do editor `.editor-row`, passo 72), 72 (item de Configurações `.settings-item`, passo 88); ícones: glifo de 24 (setas e ícones dentro de componentes), 36 (barra superior) e 64 (dock); raio `--shape-md` de 12 (cartões, botões, itens) ou `--shape-full`, metade da altura (chip, keycap, botão redondo); enchimento lateral de 24 a 32 em componentes de texto e de 32 em cartões e painéis. Espaço entre ícone e texto num componente: 8; entre itens de um grupo de botões, botões redondos, keycaps ou chips: 16.
- **Texto corrido.** O passo de um parágrafo ou de uma linha de lista SHALL ser múltiplo de 4: 32 para a legenda (16), 40 para corpo e rótulo (18 e 20), 44 para o principal (22). As linhas em que um parágrafo quebra ficam a uma altura de linha do seu nível (`--line-*`: 24 para legenda e rótulo, 28 para corpo e principal), e o parágrafo seguinte começa um passo depois da última.
- **Alinhamento.** Itens lado a lado numa linha compartilham o eixo central (ícone, botão, chip) ou a linha-base (textos); textos empilhados numa coluna compartilham a borda esquerda; valores numéricos de uma lista alinham à direita; um cartão ao lado de uma lista alinha o topo ao do primeiro item.
- **Caixa e tinta.** Um espaço é especificado na caixa (o que o código posiciona), mas o que o olho vê é a tinta; quando a folga da fonte ou a margem do glifo faz vãos iguais parecerem diferentes, a caixa é corrigida para que a tinta fique igual (como os ícones da barra, que têm 16 de vão na caixa e 34 na tinta por causa da margem do glifo). Textos lado a lado alinham pela linha-base; ícones e blocos, pelo centro da tinta.
- **Verificação.** Toda tela nova ou alterada SHALL ser medida na captura de 1280x720 com `scripts/measure-ink.py` (`columns` dá os vãos de uma faixa, `rows` dá altura e centro de cada item), e os números conferidos contra esta régua e contra a tabela do requisito da tela.
- **Receita de tela nova.** Escolher o modelo (principal, sob a barra, ou secundária, com cabeçalho); dividir a largura com uma das divisões de colunas; empilhar os blocos a partir da linha de conteúdo com espaços da série; usar só componentes e tokens existentes. Medida nova SHALL entrar nesta spec e numa constante do módulo, no mesmo change, antes da implementação da tela.

#### Scenario: Medida fora da régua
- **WHEN** uma tela usa um espaço de 14, uma altura de 71 ou uma linha-base de 119
- **THEN** a revisão a recusa, e o valor vira o múltiplo de 4 da série mais próximo (16, 72, 116) ou é registrado aqui como exceção derivada

#### Scenario: Tela nova alinhada de primeira
- **WHEN** um change cria uma tela
- **THEN** o design do change escreve a tela em termos desta régua, numa tabela de métricas como a da barra superior (item, caixa, tinta esperada, regra), antes do código, e a medição da captura em 1280x720 confere com a tabela

#### Scenario: Mesma medida em telas diferentes
- **WHEN** o mesmo papel aparece em duas telas (título, conteúdo, cartão, botão)
- **THEN** ele tem a mesma posição, o mesmo tamanho e o mesmo espaço nas duas

### Requirement: Botões
O design system SHALL ter três botões de 48 de altura, raio `--radius`, texto 18 peso 700 e enchimento horizontal de 28 para superfícies escuras, além dos equivalentes `.menu-button` e `.menu-button-danger` para cartões claros. O **primário** (`.button`) é a ação principal de uma tela e se comporta como uma aba: sem foco fica apagado (fundo `--control`, texto `--text-muted`) e, com o foco, acende, preenchido com `--primary` (a cor do logo do Lume) e texto `--on-primary`; como todo foco do Lume em superfície escura, o dele SHALL ser um anel azul `--primary` de 3 px, afastado do preenchimento por `outline-offset` 4 (o vão escuro deixa o anel visível) e com escala 1,04. O **secundário** (`.button-secondary`) é a alternativa discreta, com fundo `--surface`, contorno de 2 px `--border` e texto `--text`; em foco, fundo `--surface-focus`, anel `--primary` de 3 px e escala 1,04. O **de perigo** (`.button-danger`) confirma o que não se desfaz em superfície escura, com fundo `--danger-bg` e texto `--danger-fg`, e em foco o mesmo anel azul afastado do primário. Cada tela SHALL ter no máximo um botão primário visível; nas telas de configuração em que as alterações são salvas imediatamente (Editar tela Início e Mapeamento de controle), não há botão "Concluído" e o retorno é feito pelo botão Voltar. "Restaurar padrão", "Restaurar padrão de fábrica" e "Cancelar" (no diálogo escuro do editor) SHALL ser secundários (`.button-secondary`), e "Restaurar" (no diálogo escuro do editor, 640x280 em `--surface-row` com contorno de 2 px `--border` e escurecimento `rgba(0,0,0,170)` de tela cheia) SHALL ser de perigo (`.button-danger`). No diálogo claro de Mapeamento de controle, os botões usam `.menu-button` e `.menu-button-danger` (ver "Cartões claros de sobreposição"). Botões SHALL ser desenhados pelo componente do tema, nunca com cores no código.

#### Scenario: Concluído
- **WHEN** a tela Editar tela Início ou Mapeamento de controle é exibida
- **THEN** o rodapé exibe apenas o botão secundário de restauração à esquerda (`x = 64`), sem botão "Concluído", pois toda alteração é aplicada imediatamente e o retorno é pelo botão Voltar

#### Scenario: Restaurar padrão
- **WHEN** a tela Editar tela Início é exibida
- **THEN** "Restaurar padrão" aparece como botão secundário contornado, e em foco ganha anel azul e fundo de foco

#### Scenario: Confirmação
- **WHEN** o diálogo "Restaurar a tela Início padrão?" é exibido no editor
- **THEN** o cartão escuro de 640x280 aparece centralizado sobre a camada escura de tela cheia, com "Restaurar" como botão de perigo (`.button-danger`) e "Cancelar" como secundário (`.button-secondary`), com o foco inicial em "Cancelar"

### Requirement: Itens de configuração
Os itens da tela de Configurações (`.settings-item`) SHALL seguir o comportamento do botão primário: sem foco ficam apagados (fundo `--surface-row`, texto e seta `--text-muted`) e, com o foco, acendem, preenchidos com `--primary`, texto e seta `--on-primary` e anel azul de 3 px afastado de 4, sem ampliar a escala. A seta à direita SHALL acompanhar a cor do texto.

#### Scenario: Item em foco
- **WHEN** o foco chega a "Tela Início" em Configurações
- **THEN** o item acende em azul com texto escuro, e "Sobre o Lume" permanece apagado

### Requirement: Menu de contexto
O menu de contexto (botão Menu na tela Início e na grade de Apps, ou OK numa linha mapeada de Mapeamento de controle; ver `launcher-shell` e `remote-mapping`) SHALL ser um cartão claro (`.menu`: `--menu-surface`, raio 20, sombra próxima e em volta do cartão (0 4 24, preto a 45%), que o separa de um tile branco), como o do launcher do Android TV, para se destacar sobre as telas escuras. Ele SHALL ficar junto do item de origem, sem seta e sem escurecer a tela (sem camada translúcida de tela cheia): acima do favorito no dock, ao lado do tile na grade (à direita, ou à esquerda quando não couber) e sob a linha na tela de Mapeamento de controle (alinhado à borda direita da linha, ou acima quando não couber), sempre dentro da área segura.

Os itens (`.menu-item`) SHALL formar uma lista contínua: texto `--menu-text` (18, peso 500, o mesmo tamanho e peso dos nomes dos apps; em 20 e peso 700 o texto escuro sobre o cartão claro parecia pesado) sem foco e, com o foco, preenchimento `--primary` e texto `--on-primary`, sem anel de contorno. Só um item SHALL aparecer em foco por vez. Um item desabilitado SHALL usar `--menu-text-muted` com opacidade 0,6, mostrar o motivo embaixo em `.menu-note` (16, peso 500) e SHALL NOT receber foco. O menu SHALL aparecer e sumir com fade de 150 ms (`--focus-time`) e uma subida de 8 ao aparecer, aplicados só à área do cartão. Todos os textos SHALL vir de `strings.xml`.

Medidas, na régua de 4:

| Medida | Valor | Por quê |
|---|---|---|
| Margem interna do cartão | 8 | com o raio 20 do cartão e o 12 do item, os cantos ficam concêntricos (20 = 12 + 8) |
| Item | 56 de altura, enchimento lateral de 16 | o texto (18) fica a 24 da borda do cartão (pedido do autor: laterais enxutas) |
| Vão entre itens | 0 | itens de uma lista só; sem anel, não há o que afastar |
| Item desabilitado | 72 | nome e motivo centrados pela tinta |
| Largura | a do texto mais longo + 4 de folga, mínimo 200 | a folga evita reticências por arredondamento em 1,5x; o mínimo só vale para menus muito curtos, para que o texto decida a largura e as duas laterais fiquem iguais |
| Distância ao tile (grade) | 8 do anel de foco, com o topo do cartão no topo do anel | o menu fica junto do tile como ele aparece com o foco (ampliado 1,05, com o anel de 4), perto o bastante para se ler como dele |
| Distância ao nome (dock) | 4 acima da caixa do nome do favorito (~18 até as letras) | perto do app, e o nome continua visível e diz a qual app o menu se refere |
| Distância à linha (mapeamento) | 8 abaixo da linha (ou 8 acima se não couber), borda direita alinhada à da linha | fica colado aos keycaps da linha que o abriu, dentro da área segura |

No modo de mover um favorito (`home-screen`), os vizinhos se afastam 24 de cada lado e as setas (chevrons Lucide de 24, cor `--text`) ficam no centro desses vãos.

#### Scenario: Menu sobre o dock
- **WHEN** o menu de contexto de um favorito é aberto
- **THEN** o painel aparece acima do favorito, dentro da área segura, sem escurecer o resto da tela

#### Scenario: Menu na última coluna
- **WHEN** o menu de contexto é aberto sobre um app da sexta coluna da grade
- **THEN** o painel aparece à esquerda do tile

#### Scenario: Menu sob linha de mapeamento
- **WHEN** o menu de contexto é aberto sobre uma linha com teclas em Mapeamento de controle
- **THEN** o painel aparece 8 px abaixo da linha (ou 8 px acima quando perto do rodapé), alinhado à borda direita da linha

#### Scenario: Um item em foco por vez
- **WHEN** o usuário abre o menu, leva o foco ao último item, fecha e abre de novo
- **THEN** só o primeiro item aparece em foco

#### Scenario: Item desabilitado
- **WHEN** o menu mostra "Adicionar ao Início" com o limite atingido
- **THEN** o item aparece apagado, com "Limite de 12 favoritos" em texto menor, e o foco o pula

### Requirement: Foco e movimento
O foco SHALL ser sempre visível e azul primário: contorno de 4 px (`--focus-ring`) em tiles, itens e linhas; 3 px em chips, botões e botões redondos, com `outline-offset` de 2 a 3; os botões preenchidos afastam o anel do fundo. A única exceção ao anel é o item do menu de contexto, em que o preenchimento `--primary` sobre o cartão claro basta (decisão do autor). Tiles ampliam 1,05 e botões redondos 1,08, sem sombra (ver "Níveis de elevação"). As abas não têm contorno: o foco é o sublinhado de 2 px. As transições de foco SHALL durar 150 ms (`--duration-short3`) com a curva `--easing-standard-decelerate` (`--focus-time`); a troca de aba SHALL ter fade de 180 ms (`--tab-fade`); o dock SHALL deslizar com a animação de Magnification; quando a ordem dos favoritos muda (mover, remover, desinstalar), cada ícone SHALL deslizar do lugar e do tamanho antigos para os novos em 240 ms (`--dock-reorder`, ease-in-out), e o removido encolhe e some no lugar; o menu de contexto SHALL aparecer com fade de 150 ms e subida de 8, com `--easing-emphasized-decelerate`. Um elemento sem ação (como o painel de estatísticas) SHALL NOT receber foco nem ter animação. Uma animação cujo valor de repouso é 0 SHALL receber o valor inicial em `animate_to`.

#### Scenario: Foco em botão redondo
- **WHEN** o foco chega ao botão de entradas ou à engrenagem
- **THEN** o botão ganha contorno azul de 3 px e cresce 1,08 em 150 ms

#### Scenario: Cartão sem foco
- **WHEN** o usuário navega pela tela de Configurações
- **THEN** o foco passa só pelos itens da lista, nunca pelo cartão de estatísticas

#### Scenario: Tile em foco sem sombra
- **WHEN** o foco chega a um tile da grade de Apps
- **THEN** o tile cresce 1,05 com o anel de 4 px `--primary` em 150 ms, e nenhuma sombra é desenhada em volta dele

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

### Requirement: Ícones, marca e texto de interface
Os ícones de interface SHALL vir do Lucide, desenhados pelo `scripts/subset-fonts.py` a partir dos SVGs com o traço `LUCIDE_STROKE` (1,75 na grade de 24, em vez dos 2 do Lucide), para que no glifo de 36 da barra o traço tenha a espessura do texto das abas e os ícones pareçam da mesma família da fonte; o tamanho é o do requisito "Régua de layout" (36 na barra superior, 24 dentro de componentes). Um ícone novo SHALL ser adicionado ao script e regerado com o mesmo traço, nunca desenhado à mão. O nome do produto SHALL ser escrito "Lume" em todo texto de interface, doc e spec; identificadores técnicos (pacote, crate, biblioteca) ficam em minúsculas. Todo texto de interface SHALL estar em `strings.xml` (en e pt-BR), nunca no código.

#### Scenario: Ícone novo
- **WHEN** uma tela precisa de um ícone que o subconjunto não tem
- **THEN** o nome do ícone do Lucide entra em `ICONS` de `subset-fonts.py`, o script é rodado (`--icons-only` para não regerar a fonte de texto) e a constante nasce em `icons.rs`

#### Scenario: Peso do ícone
- **WHEN** a barra superior é medida na captura em 1920x1080
- **THEN** o traço dos ícones e o do relógio têm a mesma espessura de tinta que o texto das abas (4 px), com 1 px de tolerância

#### Scenario: Texto novo
- **WHEN** uma tela ganha um rótulo
- **THEN** ele entra em `values/strings.xml` e `values-pt-rBR/strings.xml`, e a tela o lê pelo tradutor

### Requirement: Mudança visual segue o design system
Todo change que cria ou altera tela, componente ou token SHALL ler esta spec antes de implementar, SHALL respeitar os requisitos acima e, se precisar divergir ou acrescentar, SHALL incluir a atualização desta spec no mesmo change. Uma captura da tela por `lume-desktop --screenshot` em 1280x720 SHALL ser conferida contra estas regras antes de dar a tarefa visual por concluída.

#### Scenario: Tela nova
- **WHEN** um change adiciona uma tela
- **THEN** as tarefas do change citam os componentes e tokens desta spec, e a captura de 1280x720 é anexada à verificação

#### Scenario: Divergência
- **WHEN** a implementação precisa de um valor que contraria esta spec
- **THEN** o change atualiza esta spec com a decisão, em vez de deixar o código divergir em silêncio

### Requirement: Splash
O splash SHALL ser só o logo do Lume (o quadrado arredondado na cor de destaque ativa com o L e o ponto transparentes/vazados, nas proporções de `logo.rs`) centralizado sobre o fundo escuro T7 correspondente à cor de destaque ativa desde o primeiro quadro, com tamanho definido no tema, sem texto. O splash SHALL NOT exibir o azul padrão `#0C171F` antes de assumir a cor escolhida; a janela inicial do sistema (`windowBackground`) usa um fundo escuro neutro (`#0A0D10`). O tema SHALL reservar abaixo do logo uma faixa para um indicador de carregamento futuro (posição e altura em tokens), que nesta versão fica vazia e não desloca o logo. O logo SHALL entrar com fade de 300 ms (ease-out) e crescimento de 0,96 a 1 no primeiro quadro do splash, e SHALL ficar à vista por no mínimo 600 ms (abertura a frio) ou 300 ms (retorno a quente) desde o primeiro quadro antes da revelação. A revelação SHALL ser um progresso linear dividido em etapas que se sobrepõem, cada uma com curva ease-in-out, de modo que logo e interface fiquem parcialmente visíveis ao mesmo tempo, sem um momento vazio entre eles: o papel de parede passa da intensidade 0 (só o fundo T7) à intensidade normal, pela própria cor com que é desenhado; o logo some nos primeiros 60% da revelação, com fade e encolhendo até 0,92 do tamanho, aplicado só à área do logo; e a interface entra de 30% a 100% da revelação, com fade pela opacidade de cada elemento (como o fade das abas), com o conteúdo (dock ou grade) subindo 16 unidades e a barra superior parada; o papel de parede sobe de 0 a 80%. A revelação SHALL durar 600 ms na abertura a frio e 360 ms no retorno a quente. Um ícone que chegar com a interface na tela SHALL entrar com fade de 150 ms, ease-out (`--icon-in`), enquanto a cor e a inicial do app saem sob ele. Nenhuma etapa SHALL usar camada translúcida de tela cheia.

#### Scenario: Entrada do logo
- **WHEN** a janela do sistema é substituída pelo primeiro quadro do Lume com a cor padrão
- **THEN** o fundo T7 de `Azul Lume` e o logo surgem com fade, com o L e o ponto vazados revelando o fundo T7

#### Scenario: Entrada do logo com cor personalizada
- **WHEN** o usuário usa `Esmeralda` e pressiona Home (abertura a frio ou retorno a quente)
- **THEN** o splash exibe imediatamente o fundo escuro T7 de `Esmeralda` (`#091A10`) e o logo em `Esmeralda` (com L e ponto transparentes) desde o primeiro quadro, sem passar pelo azul padrão `#0C171F` e sem camada translúcida de tela cheia

#### Scenario: Revelação sem camada de tela cheia
- **WHEN** a interface é revelada
- **THEN** o papel de parede ganha intensidade pelo próprio desenho, e só a área do logo é desenhada com transparência

### Requirement: Item de Informações da TV nas Configurações
A tela de Configurações SHALL incluir, na coluna esquerda de itens, as opções "Tela Início", "Mapeamento de controle", "Informações da TV", "Ferramentas" e "Sobre o Lume", respeitando a altura de 72 px e o passo de 88 px na régua.

#### Scenario: Terceiro item de configurações
- **WHEN** a tela de Configurações é desenhada
- **THEN** a lista exibe os itens "Tela Início", "Mapeamento de controle", "Informações da TV", "Ferramentas" e "Sobre o Lume" alinhados à régua de 4 px, sem invadir a área da versão no canto inferior direito

### Requirement: Layout vertical de Informações da TV
A tela Informações da TV SHALL utilizar a largura útil de 1152 px no canvas 1280x720 (`LEFT = 64`), sem subtítulo no cabeçalho, com máscara de corte a partir de `y = 152` (`TV_VIEW_TOP`), texto começando em `y = 192` (`TV_TEXT_TOP`) e passo de rolagem vertical de `96 px` (`TV_STEP`). Cada seção SHALL exibir o título em `.card-heading` (16 px, peso 800, `--text-muted`, altura `32 px`), seguido de linhas de chave/valor com `40 px` de altura (`TV_ROW_HEIGHT`) divididas em duas colunas: rótulo à esquerda (`x = 64`, largura `352 px`, em `.breadcrumb` 18 px peso 500 `--text-muted`) e valor à direita (`x = 448`, `TV_VALUE_X = LEFT + 384`, largura `768 px`, 18 px peso 700 `--text`), com vão de `32 px` (`TV_SECTION_GAP`) entre seções, todas alinhadas à régua de 4 px.

#### Scenario: Rótulo e valor na régua
- **WHEN** as especificações são renderizadas em 1280x720
- **THEN** os títulos de seção têm 32 px de altura, as linhas mantêm 40 px de altura com rótulos em `x = 64` (`--text-muted`, 18/500) e valores em `x = 448` (`--text`, 18/700), e a rolagem corta o texto em `y = 152`

### Requirement: Mini-cards de papel de parede no editor
Os 7 mini-cards de papel de parede no modo edição (primeiro o do celular, ver "Mini-card do celular no editor", depois os 6 do catálogo) SHALL ser desenhados dentro do painel de aparência (`.panel` em `x = 64`, largura `1152 px`, largura útil interna `1088 px` a partir de `inner_left = 96 px`) no canvas lógico 1280x720, com proporção aproximada de 16:9, medindo `178 px` de largura por `100 px` de altura, raio de cantos de `12 px` (`--shape-md`) e vão horizontal de `16 px` entre eles. A faixa SHALL rolar horizontalmente (`Anim::WallpaperScrollX`, transição `--focus-time`) para manter o mini-card focado visível dentro dos `1088 px` úteis do painel, exibindo scrims laterais de `48 px` e setas (`20 px` em `--text-muted`) quando houver conteúdo fora da vista, além do indicador `"<i> / <total>"` no cabeçalho do painel (total 7). Cada mini-card SHALL desenhar a miniatura real com scrim escuro nos `36 px` inferiores para legibilidade do título (16 px em `x + 12`, `bottom - 12`); quando ativo, SHALL exibir anel de `2 px` `--primary` e um selo circular de `18x18 px` (`--primary` com ponto branco de `8x8 px`) no canto superior direito. O mini-card SHALL NOT ter sombra.

#### Scenario: Mini-card em repouso
- **WHEN** o mini-card está sem foco e não é o papel de parede ativo
- **THEN** ele exibe a miniatura com anel de 1 px `--control` e o nome em `--text-muted` na escala `--font-caption` (16 px, peso 500)

#### Scenario: Mini-card em foco
- **WHEN** um mini-card de papel de parede recebe o foco do D-Pad
- **THEN** ele é ampliado em `1.05x`, sem sombra, contornado pelo anel de foco azul `--primary` de `3 px`, e exibe o nome em `--text` com 16 px e peso 700

#### Scenario: Alinhamento horizontal na régua
- **WHEN** o painel de aparência é exibido em 1280x720
- **THEN** os mini-cards começam em `x = 96 px` com passo horizontal de `194 px` (`178 + 16`) dentro da janela útil de `1088 px` do painel e rolam suavemente ao navegar até o último item

### Requirement: Uma única borda suavizada por forma
Toda forma arredondada que leva uma imagem (favorito do dock, tile da grade com banner ou ícone) SHALL ser desenhada com uma única borda suavizada: a imagem é composta sobre a cor do item e o conjunto é recortado uma vez pela forma. Nenhum pixel da borda SHALL receber duas coberturas parciais da mesma forma, e a cor de fundo do item SHALL NOT aparecer como anel em volta da imagem.

#### Scenario: Favorito redondo com ícone
- **WHEN** o dock mostra um favorito redondo cujo ícone é branco e opaco, sobre a cor do app, em 1920x1080
- **THEN** nenhum pixel da borda tem a cor do app: a borda vai do branco do ícone ao papel de parede, sem anel entre eles

#### Scenario: Ícone ainda aparecendo
- **WHEN** o ícone de um favorito está no meio do fade de entrada, sobre a letra inicial
- **THEN** a cor do app continua visível por baixo do ícone e a borda da forma segue com uma única suavização

#### Scenario: Tile com banner
- **WHEN** a grade de Apps mostra um tile com banner
- **THEN** os cantos do banner são recortados pelo raio do tile no tamanho final em pixels, sem anel da cor do tile

### Requirement: Contorno de foco sem fresta
O contorno de foco de um tile com imagem SHALL ficar colado ao tile e passar por baixo da borda da imagem até onde ela é opaca, de modo que nenhum pixel entre o contorno e a imagem mostre o papel de parede ou o fundo do tile. Visto de fora, o contorno SHALL manter a largura de 4 px e a distância ao nome do app.

#### Scenario: Tile com foco em 1920x1080
- **WHEN** um tile com banner recebe o foco em 1920x1080
- **THEN** ao longo de qualquer linha que cruza o contorno e entra na imagem, pelos lados, pelo topo e pelo canto, nenhum pixel é mais escuro que o mais escuro entre o azul do contorno e o pixel da imagem logo depois dele (tolerância de 2 em 255)

#### Scenario: Tile com foco em 1280x720
- **WHEN** um tile com banner recebe o foco em 1280x720
- **THEN** o contorno azul encosta na imagem sem fio escuro, como em 1920x1080

### Requirement: Largura da suavização das bordas
A suavização das bordas de formas e recortes SHALL ter largura definida no tema (`--edge-softness`, em pixels do buffer de renderização, de 1 a 1,5) e igual em toda a interface. A transição entre o interior e o exterior de uma borda SHALL ocupar no máximo 2 px do buffer, em 1280x720 e em 1920x1080, inclusive durante as animações de foco e de Magnification.

#### Scenario: Borda de um favorito redondo
- **WHEN** um favorito redondo de cor sólida é desenhado sobre um fundo sólido, em repouso ou ampliado pela Magnification
- **THEN** a transição entre a cor do item e a do fundo ocupa de 1 a 2 px do buffer em qualquer direção

#### Scenario: Valor no tema
- **WHEN** `--edge-softness` muda no `themes/lume/theme.css`
- **THEN** todas as bordas suavizadas da interface usam a nova largura, sem valor fixo no código

### Requirement: Ícones da fonte com a mesma suavização
Os ícones da fonte de ícones (entradas, engrenagem e os demais Lucide) SHALL ter a borda suavizada com a mesma largura das formas (`--edge-softness`), aplicada uma vez quando o ícone é rasterizado no atlas, sem custo por quadro. O texto SHALL manter a borda da própria fonte.

#### Scenario: Engrenagem na barra superior
- **WHEN** a barra superior desenha a engrenagem e o botão de entradas em 1920x1080
- **THEN** a borda dos traços se espalha pela largura de `--edge-softness`, com a mesma tinta total do glifo da fonte

#### Scenario: Texto ao lado
- **WHEN** o relógio e as abas são desenhados na mesma barra
- **THEN** os glifos do texto têm o tamanho e a borda que a fonte rasteriza, sem a suavização dos ícones

### Requirement: Degradês sem faixas de cor
Os degradês desenhados pela interface (preenchimentos com degradê e o papel de parede, inclusive escurecido nas telas de texto) SHALL ser desenhados com dither de no máximo meio nível de cor (0,5 em 255), calculado na resolução do buffer de renderização, sem passada extra de tela cheia. O dither SHALL NOT ser perceptível como textura e SHALL NOT mudar a cor média.

#### Scenario: Papel de parede escurecido
- **WHEN** a aba Apps desenha o papel de parede escurecido sobre `--bg`
- **THEN** o degradê não forma faixas: a cor média de cada região de 16x16 px difere no máximo 1 em 255 da mesma região desenhada sem dither

#### Scenario: Custo do dither
- **WHEN** a navegação contínua pela grade de Apps é medida na TCL
- **THEN** a fração de quadros de 33 ms ou mais continua em no máximo 1%, como exige `resource-efficiency`

### Requirement: Layout da tela Mapeamento de controle na régua
A tela "Mapeamento de controle" SHALL ser uma tela secundária no canvas lógico de 1280x720 (`LEFT = 64`, `WIDTH = 1152`): três painéis `.panel` com vão de 24, o primeiro em `y = 212`, e o botão secundário "Restaurar padrão de fábrica" (48) 24 abaixo do último, com as medidas da tabela da decisão 5 do design do change. O foco na tela SHALL ser só vertical.

#### Scenario: Tela Mapeamento de controle na régua
- **WHEN** a tela "Mapeamento de controle" é renderizada em 1280x720 e verificada pelo teste `the_layout_is_on_the_ruler`
- **THEN** todas as posições, larguras, alturas, vãos e enchimentos são múltiplos de 4 px e permanecem dentro da largura útil de 1152 px

#### Scenario: Painéis sem atalhos
- **WHEN** a tela é exibida sem atalhos de configuração nem de aplicativo
- **THEN** os painéis 2 e 3 têm 144 de altura, cada um com só a linha "Adicionar", e o botão "Restaurar padrão de fábrica" termina em `y = 836`

#### Scenario: Todos os atalhos mapeados
- **WHEN** os 20 atalhos de configuração têm tecla
- **THEN** a linha "Adicionar atalho" não é desenhada e o painel tem `72 + 72·20` de altura

#### Scenario: Estrutura dos painéis
- **WHEN** a tela é exibida
- **THEN** o primeiro painel começa em `y = 212` e tem 216 de altura, cada painel tem cabeçalho `.card-heading` em `--primary` (32 de altura, a 12 do topo, centrado entre o topo do painel e a primeira linha) e linhas `.editor-row` de 64 (passo 72, a primeira a 56 do topo, em `x = 96` com 1088 de largura)

#### Scenario: Altura dos painéis de atalhos
- **WHEN** um painel de atalhos tem `n` linhas mapeadas
- **THEN** a altura é `144 + 72·n` com a linha "Adicionar" ou `72 + 72·n` sem ela

### Requirement: Linha de mapeamento e keycap
Uma linha de mapeamento (`.editor-row`) SHALL mostrar o rótulo do alvo à esquerda (22/700, `--text`) e as teclas à direita como `.keycap`s, o último terminando em `x = 1160`. O `.keycap` é um componente do tema, não focável, com largura medida com `p.measure` e texto nunca truncado. Uma ação sobre a linha (adicionar tecla, remover tecla, restaurar padrão, remover atalho) SHALL ser oferecida pelo menu de contexto, sem chips ou botões dentro da linha.

#### Scenario: Keycaps de larguras diferentes
- **WHEN** a linha "Menu de contexto" mostra `Menu 82` e `Favorito 174`
- **THEN** cada keycap tem a largura do seu texto mais 32 de enchimento, com 16 entre eles, e o último termina em `x = 1160`

#### Scenario: Linha em foco
- **WHEN** o foco chega a uma linha de mapeamento
- **THEN** a linha ganha `--surface-focus` e o anel azul de `.editor-row:focus`, o rótulo continua em `--text` e os keycaps não mudam

#### Scenario: Medidas do keycap
- **WHEN** um keycap é desenhado
- **THEN** ele tem 40 de altura, raio 20, enchimento de 16 e fundo `--control`, com o nome da tecla em 18/700 `--text` e o código em 16/500 `--text-muted`, 8 entre os dois, e 16 de vão entre keycaps

#### Scenario: Linha "Adicionar"
- **WHEN** a linha "Adicionar atalho" ou "Adicionar aplicativo" é desenhada
- **THEN** ela tem a caixa de uma linha de mapeamento (64), contorno de 2 `--border`, sem fundo, glifo "+" de 24 e texto 18/700 com 8 de vão, e em foco ganha `--surface-focus` e o anel de `.editor-row:focus`

### Requirement: Cartões claros de sobreposição
O modal de escuta de tecla e o diálogo de confirmação da tela "Mapeamento de controle" SHALL ser cartões claros como o menu de contexto (`--menu-surface`, raio `--shape-lg` de 20, sombra `--elevation-1` (`0 4 24` preto a 45%), texto `--menu-text` e `--menu-text-muted`), centrados no canvas, **sem camada escura de tela cheia** e sem animação contínua, com enchimento de 32 e medidas múltiplas de 4.

#### Scenario: Modal de escuta sobre a tela
- **WHEN** o modal de escuta de tecla é aberto
- **THEN** o cartão claro de 560x188 aparece no centro com sombra, a tela atrás não escurece, e não há botão nem item em foco

#### Scenario: Tecla reservada no modal
- **WHEN** o modal de escuta está aberto e o usuário pressiona uma tecla reservada
- **THEN** a faixa de 116 a 156 mostra o aviso em `--menu-danger`, e a altura e a posição do cartão não mudam

#### Scenario: Diálogo de confirmação claro
- **WHEN** o diálogo "Restaurar o padrão de fábrica?" é exibido
- **THEN** o cartão claro de 560x244 aparece sem camada escura, "Cancelar" está aceso em `--primary` com texto `--on-primary`, e "Restaurar" tem contorno e texto em `--menu-danger`

#### Scenario: Medidas do modal de escuta
- **WHEN** o modal de escuta de tecla é aberto
- **THEN** o cartão claro de 560x188 aparece em `x = 360, y = 264` com sombra, a tela atrás não escurece, e não há botão nem item em foco

#### Scenario: Faixa de dica e aviso do modal
- **WHEN** o modal está aberto
- **THEN** o título "Pressione uma tecla" (28/800) ocupa `y 32 a 76`, o subtítulo "Para: <alvo>" (18/500) `y 76 a 116` e a faixa de `y 116 a 156` mostra a dica "Voltar para cancelar" (18/500, `--menu-text-muted`), que ao pressionar uma tecla reservada troca para o aviso (18/700, `--menu-danger`) sem mudar a altura do cartão

#### Scenario: Medidas do diálogo de confirmação
- **WHEN** o diálogo "Restaurar o padrão de fábrica?" é exibido
- **THEN** o cartão claro de 560x244 aparece em `x = 360, y = 240` sem camada escura, com título (28/800, `y 32 a 76`), corpo de até 2 linhas a 24 uma da outra (18/500, `--line-label`, `y 76 a 140`) e dois botões de 48 (`y 164 a 212`, vão 16, alinhados à direita)

#### Scenario: Botões do diálogo claro
- **WHEN** os botões do diálogo de confirmação são desenhados
- **THEN** "Cancelar" tem contorno de 2 `--menu-text-muted` e texto `--menu-text`, "Restaurar" tem contorno de 2 e texto `--menu-danger`, e o botão em foco tem fundo `--primary`, texto `--on-primary` e nenhum anel, com o foco inicial em "Cancelar"

### Requirement: Tela Escolher aplicativo na régua
A tela "Escolher aplicativo" (`Configurações › Mapeamento de controle › Escolher aplicativo`) SHALL ser uma tela secundária no canvas de 1280x720: caminho na linha-base 52, título "Escolher aplicativo" (40/800) na 116, subtítulo (18) na 152 e a grade de tiles da aba Apps (6 colunas de 172, vão 24, tiles 16:9, ordem alfabética pelo nome mostrado) a partir de `y = 212`, com a mesma rolagem e o mesmo foco da aba Apps, listando só os aplicativos sem atalho.

#### Scenario: Grade de escolha
- **WHEN** a tela "Escolher aplicativo" é exibida em 1280x720
- **THEN** a primeira linha de tiles começa em `y = 212`, os 6 tiles de 172 com vão de 24 ocupam os 1152 da largura útil e o foco está no primeiro tile

### Requirement: Tela Escolher atalho na régua
A tela "Escolher atalho" (`Configurações › Mapeamento de controle › Escolher atalho`) SHALL ser uma tela secundária no canvas de 1280x720, com o cabeçalho das outras telas e, a partir de `y = 212`, uma lista de linhas `.editor-row` de 64 (passo 72, `x = 64`, largura 1152) só com os atalhos sem tecla. O foco SHALL ser só vertical e a lista SHALL rolar para manter a linha em foco visível.

#### Scenario: Lista de escolha
- **WHEN** a tela "Escolher atalho" é exibida em 1280x720
- **THEN** a primeira linha começa em `y = 212`, tem 64 de altura e 1152 de largura, as seguintes vêm a cada 72, e o foco está na primeira

#### Scenario: Lista maior que a tela
- **WHEN** há mais atalhos do que cabem na tela e o foco desce até o último
- **THEN** a lista rola e a linha em foco fica inteira dentro da área visível

### Requirement: Paletas tonais
Toda cor neutra e de perigo do tema SHALL ser um tom (HCT) de uma paleta declarada no tema: `surface` (matiz 245, croma 12), `surface-variant` (246, 18), `neutral` (240, 6) e `error` (25, 84). Cada token SHALL trazer, ao lado do hex, a paleta e o tom de origem. `--primary` SHALL ter `#4DB3FF` (`Azul Lume`) como padrão compilado e poder ser sobrescrito em tempo de execução por qualquer um dos 10 presets da paleta de cores de destaque, mantendo inalteradas as superfícies neutras e de perigo; apenas o fundo T7 do Splash acompanha o preset escolhido. As cores de marca dos tiles ficam fora das paletas. A cor SHALL NOT variar automaticamente com o papel de parede.

#### Scenario: Token gerado
- **WHEN** o hex de um token neutro ou de perigo é comparado ao tom declarado da sua paleta
- **THEN** ele é igual ao tom calculado, conferido pelo script de geração

#### Scenario: Papel de parede trocado
- **WHEN** o usuário troca o papel de parede no editor
- **THEN** nenhuma cor de superfície, texto ou foco muda automaticamente

### Requirement: Contraste por diferença de tom
Um par de texto e fundo SHALL ter pelo menos 50 tons de diferença (4,5:1). Um contorno ou componente gráfico sobre o fundo SHALL ter pelo menos 40 (3:1). Texto desativado (`--text-disabled`) fica fora da regra. A exceção já registrada da barra superior sobre o papel de parede continua valendo, porque o papel de parede não é uma paleta.

#### Scenario: Texto mudo sobre superfície
- **WHEN** um teste do tema compara `--text-muted` (tom 75) com `--surface` (tom 10)
- **THEN** a diferença é de pelo menos 50 tons e a razão de contraste, de pelo menos 4,5:1

#### Scenario: Token novo sem contraste
- **WHEN** um token de texto novo fica a menos de 50 tons do fundo em que é usado
- **THEN** o teste de contraste do tema falha

### Requirement: Escala de forma
Os raios SHALL vir da escala de forma do tema: `--shape-md` 12 (cartões, botões, itens, tiles; `--radius` é apelido dele), `--shape-lg` 20 (cartões claros), `--shape-xl` 28 (dock) e `--shape-full`, metade da altura (chip, keycap, botão redondo). Um componente SHALL NOT usar raio fora da escala.

#### Scenario: Raio do menu
- **WHEN** o menu de contexto é desenhado
- **THEN** o raio é `--shape-lg` (20), e o item dentro dele usa `--shape-md` (12)

### Requirement: Tokens de movimento
Toda transição SHALL usar uma curva com nome (`--easing-standard`, `--easing-standard-decelerate`, `--easing-standard-accelerate`, `--easing-emphasized-decelerate`, `--easing-emphasized-accelerate`, com os valores do M3) e uma duração da escala (`--duration-short1..4`, `--duration-medium1..4`, `--duration-long1..4`, de 50 a 600 ms em passos de 50). Ficam fora da escala, como exceções do autor, `--tab-fade` (180 ms) e `--dock-reorder` (240 ms).

#### Scenario: Elemento que entra
- **WHEN** o menu de contexto, um ícone carregado ou o logo do splash aparecem
- **THEN** a transição usa `--easing-emphasized-decelerate`

#### Scenario: Magnification do dock
- **WHEN** o foco anda pelo dock
- **THEN** os ícones seguem a animação própria da Magnification (210 ms, ease-out, no código), que fica fora da escala e não muda

#### Scenario: Duração fora da escala
- **WHEN** um componente do tema pede 170 ms
- **THEN** o build do tema avisa, e o componente passa a usar um degrau da escala ou uma exceção registrada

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

### Requirement: Referências do Material Design 3
O design system SHALL seguir as regras de sistema do Material Design 3 (paleta tonal, papéis de cor, contraste por tom, escala de forma, movimento, elevação e escala tipográfica) e do Design for TV do Google, adaptadas ao Lume e registradas nesta spec. Componentes, abas em pílula, carrossel, menu escuro, camadas de estado, cor dinâmica e a fonte do M3 SHALL NOT entrar sem decisão do autor.

#### Scenario: Componente novo
- **WHEN** uma tela precisa de uma cor, um raio, uma curva ou uma sombra
- **THEN** ela usa o token do papel correspondente do M3 já registrado no tema, e a página do M3 de onde a regra vem está entre as referências abaixo

Referências:
- Cor: https://m3.material.io/styles/color/system/how-the-system-works (paletas tonais, HCT, papéis, contraste por tom)
- Papéis de cor: https://m3.material.io/styles/color/roles
- Forma: https://m3.material.io/styles/shape/corner-radius-scale
- Movimento: https://m3.material.io/styles/motion/easing-and-duration/tokens-specs
- Elevação: https://m3.material.io/styles/elevation/applying-elevation
- Tipografia: https://m3.material.io/styles/typography/type-scale-tokens
- TV: https://developer.android.com/design/ui/tv (foco, distância de leitura, área segura)

Adaptações do Lume: superfícies com croma maior que o M3 (12 e 18, contra 4 e 8 no M3); textos numa paleta à parte (`neutral`, croma 6); `--primary` fixo, sem cor dinâmica; 6 níveis de texto, em vez de 15; Plus Jakarta Sans, em vez de Roboto; foco por anel azul e escala, em vez de camada de estado; menu de contexto claro (`inverse-surface`); exceções de duração de 180 e 240 ms.

### Requirement: Menu Ferramentas na régua
O menu Ferramentas SHALL usar o layout da tela de Configurações: caminho no topo, itens `.settings-item` na coluna esquerda com altura de 72 px e passo de 88 px, e a descrição do item em foco num `.panel` na coluna direita, no lugar do painel de estatísticas, tudo alinhado à régua de 4 px. O conteúdo SHALL começar em y=152, como o editor (tela secundária sem subtítulo).

#### Scenario: Menu na régua
- **WHEN** o menu Ferramentas é desenhado em 1280x720
- **THEN** os itens ficam no passo de 88 px, e o painel à direita mostra a descrição do item em foco

#### Scenario: Topo do conteúdo
- **WHEN** o menu Ferramentas é desenhado
- **THEN** o primeiro item e o painel começam em y=152, 36 abaixo da linha-base do título

#### Scenario: Último item visível
- **WHEN** o foco desce até "Log", o sexto item
- **THEN** a lista não rola: os seis itens já estão inteiros na área segura (o último termina em y=664), e o painel à direita fica parado

### Requirement: Telas de ferramenta na régua
As telas de cada ferramenta SHALL usar o caminho completo no topo, o conteúdo começando em y=152 (tela secundária sem subtítulo), itens de ação `.settings-item` à esquerda e os resultados (valores, barras, histórico) num `.panel` à direita, com rótulos em `--text-muted` e valores em `--text`, como as linhas de Informações da TV. As barras (progresso de teste, espaço usado) SHALL usar as cores e a forma da barra de memória do painel de estatísticas.

#### Scenario: Resultados no painel
- **WHEN** a ferramenta Armazenamento é desenhada em 1280x720 depois de um teste
- **THEN** o item de ação fica à esquerda, e os rótulos, valores e as barras ficam no `.panel` à direita, na régua de 4 px

#### Scenario: Log em tela inteira
- **WHEN** a ferramenta Log é desenhada
- **THEN** não há itens de ação, e o `.panel` do log ocupa toda a largura do conteúdo, de y=152 até 36 px acima da base da área segura

### Requirement: Aviso de flashes e textos sobre os padrões
O aviso de flashes SHALL usar o cartão claro de sobreposição (`.menu`), com o texto do aviso e os botões "Iniciar" e "Cancelar". Textos sobre os padrões de tela cheia (nome do padrão, dica, tempo restante) SHALL usar um `.toast` no rodapé da tela, que some depois de 3 segundos.

#### Scenario: Aviso de flashes
- **WHEN** o aviso do destravamento de pixel é exibido
- **THEN** ele aparece como cartão claro de sobreposição, com o foco em "Cancelar"

#### Scenario: Dica sobre o padrão
- **WHEN** um padrão de diagnóstico acaba de aparecer
- **THEN** o nome do padrão aparece num `.toast` no rodapé e some depois de 3 segundos

### Requirement: Tela Receber imagem na régua
A tela Receber imagem SHALL ser secundária sem subtítulo: caminho "Configurações › Tela Início › Imagem do celular", título "Imagem do celular" e conteúdo em y=152. À esquerda, em x=64, um quadrado branco de 320x320 (raio `--shape-md`) com o QR e zona de silêncio de pelo menos 4 módulos. À direita, em x=432, um `.panel` até x=1216 com os passos, o endereço, o código e o estado. Abaixo do QR fica "Cancelar" (`.button-secondary`).

#### Scenario: Layout em 1280x720
- **WHEN** a tela Receber imagem é desenhada em 1280x720 com rede
- **THEN** o QR ocupa x 64 a 384 e y 152 a 472 sobre branco, e o painel ocupa x 432 a 1216 a partir de y=152, na régua de 4 px

#### Scenario: QR nítido
- **WHEN** a tela é desenhada em 1280x720 ou 1920x1080
- **THEN** cada módulo do QR tem um número inteiro de pixels do buffer, sem suavização entre módulos

#### Scenario: Painel do endereço
- **WHEN** a tela mostra o endereço e o código
- **THEN** os passos numerados usam 18/500 `--text-muted`, o endereço usa 24/700 `--text`, o código usa 40/800 `--primary` com espaçamento entre letras, e o estado fica na base do painel em 18/700

#### Scenario: Celular conectado
- **WHEN** a página está aberta e sendo usada no celular
- **THEN** o estado na base do painel diz "Celular conectado · editando…" em 18/700 `--primary`, sem relógio

#### Scenario: Último minuto
- **WHEN** falta menos de um minuto para o código expirar
- **THEN** o estado diz "O código expira em 0:45" em 18/700 `--text`, e só então o relógio aparece

### Requirement: Tela Confirmar imagem na régua
A tela Confirmar SHALL mostrar a imagem recebida em tela cheia, sem barra superior, caminho nem escurecimento, e um cartão `.panel` preso à base da área segura, centrado, com 640 de largura: à esquerda, a pergunta "Usar como papel de parede?" em 18/700 `--text`; à direita, "Cancelar" (`.button-secondary`) e "Aplicar" (`.button`, o único primário), com 16 entre eles. O cartão não escurece a imagem fora dele.

#### Scenario: Cartão de confirmação
- **WHEN** a tela Confirmar é desenhada em 1280x720
- **THEN** o cartão ocupa x 320 a 960 e termina 18 acima da base, com a pergunta à esquerda e Cancelar e Aplicar à direita, na régua de 4 px

#### Scenario: Foco inicial
- **WHEN** a tela Confirmar abre
- **THEN** o foco está em Aplicar, com o anel azul de 3 px

### Requirement: Edição na página do celular
A página SHALL ter dois estados. Sem foto, só a escolha: o botão primário "Escolher foto" numa área tracejada (que aceita soltar o arquivo no computador), com os formatos e o tamanho ideal embaixo. Com foto, a escolha some: a prévia 16:9 (raio `--radius` sobre `#000`) vem primeiro, com "Trocar foto" no canto dela, seguida dos modos e dos controles (ver "Controles da edição na página"). A prévia SHALL aceitar pinça e arraste sem rolar a página.

#### Scenario: Depois de escolher a foto
- **WHEN** o usuário escolhe uma foto
- **THEN** a área de escolha some, a prévia aparece no topo com "Trocar foto" no canto, e cada cartão de modo mostra a própria foto naquele modo

### Requirement: Controles da edição na página
Sob "Como a foto ocupa a TV", os cinco modos SHALL ser cartões com a miniatura da própria foto naquele modo e o nome (Inteira, Tela cheia, Esticar, Fundo suave e Mosaico), seguidos da frase do modo escolhido e dos controles dele: na Tela cheia, o slider de zoom e "Centralizar"; no Mosaico, "Iguais | Espelhadas" e o slider "Tamanho das cópias". "Enviar para a TV" SHALL ficar preso à base da tela no celular e virar "Enviar de novo" depois do envio.

#### Scenario: Modo ativo na página
- **WHEN** o modo Tela cheia (Preencher) está ativo na página
- **THEN** o cartão dele tem contorno e nome em `--primary`, a frase "Cobre a tela, cortando as bordas" aparece abaixo dos cartões, e abaixo dela o slider de zoom com "100%", a dica "Arraste a prévia para mover" e "Centralizar"

#### Scenario: Modo desabilitado na página
- **WHEN** a foto é pequena e só o Mosaico (Repetir) está disponível
- **THEN** os outros cartões aparecem esmaecidos com um cadeado, e tocar num deles mostra o motivo, sem trocar de modo

#### Scenario: Enviar sempre à mão
- **WHEN** o usuário ajusta a foto num celular de 360 px
- **THEN** "Enviar para a TV" fica preso à base da tela enquanto ele rola, e depois de enviar o botão diz "Enviar de novo"

#### Scenario: Computador
- **WHEN** a página está em edição num computador de 1440 px
- **THEN** a prévia fica à esquerda e, à direita, os modos em três colunas, os controles e "Enviar para a TV"

### Requirement: Mini-card do celular no editor
O card do celular SHALL seguir as medidas dos outros mini-cards (178x100, raio 12, mesmo foco e selo de ativo). Vazio, ele mostra fundo `--surface` com contorno tracejado de 2 `--border`, o ícone de celular (Lucide, 32 `--text-muted`) centrado e o rótulo "+ Do celular". Com imagem, mostra a miniatura da imagem aplicada e o rótulo "Minha imagem".

#### Scenario: Card vazio
- **WHEN** não há imagem própria e o editor é exibido
- **THEN** o primeiro mini-card mostra o ícone de celular sobre `--surface` com contorno tracejado e o rótulo "+ Do celular"

#### Scenario: Card com imagem ativa
- **WHEN** "Minha imagem" é o papel de parede ativo
- **THEN** o card mostra a miniatura da imagem aplicada, o anel `--primary` de 2 e o selo de ativo, como os outros

### Requirement: Página do celular segue a marca
A página servida ao celular SHALL usar as cores e as formas do tema Lume (`--bg`, `--surface`, `--primary`, `--text`, raio `--radius`), em fundo escuro, com a fonte do sistema do aparelho (sem baixar fonte), o logo do Lume (as mesmas proporções do logo da TV) e o nome "Lume" no topo, sem imagens externas. As cores e formas SHALL vir de `themes/lume/theme.css` na compilação, para não divergir da TV.

#### Scenario: Cores da marca
- **WHEN** a página é aberta no celular
- **THEN** o fundo usa `--bg`, o botão "Enviar para a TV" usa `--primary` com texto `--on-primary`, e o logo aparece ao lado do nome "Lume"

#### Scenario: Tema mudou
- **WHEN** um valor de cor muda em `themes/lume/theme.css` e o app é recompilado
- **THEN** a página usa o novo valor sem edição manual dela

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

### Requirement: Layout dos modos sem abas na régua
Sem abas na barra superior, o canvas lógico de 1280x720 SHALL seguir a régua de 4 e 8 px nos três modos: `Descer` (dock em `y = 568..664` + dica `v Todos os apps` em `y = 676..700`, transição vertical de `250 ms`), `Espiada` (dock em `y = 524..620`, título em `y = 656`, 1ª linha de apps em `y = 672` com ~48 px visíveis e escurecimento progressivo no próprio `Painter::wallpaper`) e `No Dock` (item `"Todos os apps"` no dock, abrindo a grade com `--tab-fade` de `180 ms`).

#### Scenario: Medidas do modo Espiada em 1280x720
- **WHEN** a tela Início é exibida no modo `Espiada` em 1280x720 com o foco no dock
- **THEN** o dock ocupa `y = 524..620`, a primeira linha de tiles começa em `y = 672` com cerca de 48 px visíveis e todas as medidas são múltiplas de 4 px

#### Scenario: Escurecimento progressivo sem camada translúcida
- **WHEN** a tela rola do dock para a grade no modo `Espiada`
- **THEN** o escurecimento do papel de parede é interpolado no próprio desenho do papel sobre `--bg`, sem desenhar camada translúcida de tela cheia

#### Scenario: Dica do modo Descer dentro da área segura
- **WHEN** a tela Início é exibida no modo `Descer` em 1280x720
- **THEN** o dock ocupa `y = 568..664` e a dica não focável `v Todos os apps` (16/500 `--text-muted`) fica centralizada em `y = 676..700`, dentro da área segura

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

### Requirement: Nível tipográfico do relógio do quadro
A hora do relógio do quadro SHALL usar o nível `--font-display` (64/72, peso 500, espaçamento 0, `--line-display`), exceção do autor à escala de 6 níveis do requisito "Tipografia", usado só por ela. A data do relógio do quadro SHALL usar `--font-primary` (22/28, peso 500).

#### Scenario: Hora do relógio do quadro
- **WHEN** o relógio do quadro é desenhado
- **THEN** a hora tem 64 de tamanho e peso 500, e a data tem 22 e peso 500

#### Scenario: Outro papel pede o nível de exibição
- **WHEN** um componente que não é a hora do relógio do quadro pede `--font-display`
- **THEN** o build do tema avisa, como para um tamanho fora da escala

### Requirement: Painel Modo quadro na régua
O painel "MODO QUADRO" SHALL ficar 24 abaixo do painel de aparência, e o painel de favoritos 24 abaixo dele. É um `.panel` (enchimento lateral de 32 e vertical de 24) com o cabeçalho "MODO QUADRO" em `--primary` e, 24 abaixo, linhas `.editor-row` de 64 com passo de 72, com chips de 40 (raio 20), chave Liga/Desliga e o `.button-secondary` `Visualizar` alinhados em `x = 1160`. A altura acompanha as linhas visíveis.

#### Scenario: Painel com todas as linhas
- **WHEN** o modo quadro está ligado com o relógio `Fixo` e a tela é medida em 1280x720
- **THEN** o painel mostra 5 linhas de 64 com passo de 72 (a última é o botão `Visualizar`, sem caixa), controles alinhados em `x = 1160`, e o painel de favoritos começa 24 abaixo dele

#### Scenario: Botão Visualizar
- **WHEN** o modo quadro está ligado
- **THEN** `Visualizar` aparece sozinho na última posição do painel, sem caixa `.editor-row` nem rótulo, como o botão secundário do "Restaurar padrão" (48 de altura, raio 12, contorno `--border`), centrado no passo de 72 e terminando em `x = 1160`, e em foco ganha o anel azul e a escala 1,04

#### Scenario: Painel recolhido
- **WHEN** o modo quadro está `Desligado`
- **THEN** o painel mostra só o cabeçalho e a linha "Ativar depois de"

### Requirement: Relógio do quadro na régua
O relógio do quadro SHALL ser um bloco com a hora e, opcionalmente, a data, com a linha-base 44 abaixo da da hora, ambas em `--text` com `--text-shadow`. Nos cantos, o bloco SHALL alinhar à esquerda em x=64 ou à direita em x=1216, com o topo da tinta da hora em y=56 (em cima) ou a última linha-base em y=664 (embaixo); no centro, SHALL ficar centrado em x=640 com o centro de tinta em y=360.

#### Scenario: Canto superior direito
- **WHEN** o relógio do quadro está em `Sup. dir.` com data, em 1280x720
- **THEN** a tinta da hora começa em y=56 e termina em x=1216, e a data, alinhada à direita, tem a linha-base 44 abaixo da linha-base da hora

#### Scenario: Canto inferior com e sem data
- **WHEN** o relógio está em `Inf. esq.`, primeiro sem data e depois com data
- **THEN** a última linha-base fica em y=664 nos dois casos: sem data é a da hora e, com data, a hora sobe 44

### Requirement: Movimento do modo quadro
A interface SHALL sumir na entrada do modo quadro em 450 ms (`--frame-fade-out`, `--duration-long1` com `--easing-standard`) e voltar em 250 ms (`--frame-fade-in`, `--duration-medium1` com `--easing-standard-decelerate`). Enquanto some, a barra superior SHALL subir e o resto da tela descer até `--frame-shift` (16), na proporção do fade. O relógio do quadro SHALL aparecer e sumir no mesmo tempo, no sentido oposto, e no modo `Alternando` SHALL trocar de canto num corte seco.

#### Scenario: Entrada suave
- **WHEN** o prazo do modo quadro vence
- **THEN** a barra sobe e o dock desce 16 enquanto somem em 450 ms, e o relógio do quadro aparece no mesmo tempo, parado no lugar

#### Scenario: Volta rápida
- **WHEN** o usuário pressiona uma tecla no modo quadro
- **THEN** a interface volta inteira em 250 ms, assentando no lugar

#### Scenario: Troca de canto
- **WHEN** o relógio `Alternando` muda de canto na virada do minuto
- **THEN** o quadro seguinte já mostra o relógio no canto novo, sem quadros intermediários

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
