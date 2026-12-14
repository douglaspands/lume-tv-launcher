# Spec Delta

## MODIFIED Requirements

### Requirement: Níveis de elevação
Sombra SHALL existir só em camadas que flutuam sobre outras, por quatro tokens: `--elevation-1` (0 4 24, preto a 45%: menu de contexto, modal e diálogo claros), `--elevation-2` (0 8 24, 40%: aviso) e `--elevation-3` (0 16 40, 45%: dock) e `--text-shadow` (0 2 12, 60%: texto do relógio do quadro). Elemento que não flutua (tile, mini-card, item, painel) SHALL NOT ter sombra, e nenhuma tela SHALL desenhar sombra com valores no código.

#### Scenario: Tile em foco
- **WHEN** um tile da grade de Apps recebe o foco
- **THEN** ele ganha o anel azul de 4 px e a escala 1,05, sem sombra

#### Scenario: Aviso
- **WHEN** um aviso (`.toast`) aparece
- **THEN** ele usa `--elevation-2`

#### Scenario: Relógio do quadro sobre papel claro
- **WHEN** o relógio do quadro aparece sobre a parte mais clara de um papel de parede
- **THEN** a hora e a data levam `--text-shadow`, que acompanha a forma das letras, e o papel de parede é desenhado sem escurecimento nem sombra

## ADDED Requirements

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
