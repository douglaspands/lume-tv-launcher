## MODIFIED Requirements

### Requirement: Legibilidade sobre o papel de parede
Os papéis de parede SHALL NOT levar sombra assada no topo nem na base (decisão do autor de 2026-10-21). O texto branco sobre o papel sem escurecimento SHALL ficar legível sobre qualquer papel, inclusive os mais claros e "Minha imagem", pela sombra de texto que acompanha cada letra (ver `design-system`), não pela imagem (decisão do autor de 2026-12-13). As telas de texto continuam escurecidas e mantêm 4,5:1.

#### Scenario: Verificação sobre a captura
- **WHEN** os testes de contraste rodam
- **THEN** `all_wallpapers_dark_top_and_bottom_for_ui` continua com `#[ignore]`, porque a imagem segue sem escurecimento, e a legibilidade da barra superior é medida sobre a captura com a sombra

#### Scenario: Barra superior legível
- **WHEN** a parte mais clara de um papel de parede está sob a barra superior da tela Início
- **THEN** o texto e os ícones da barra levam a sombra de texto, e logo em volta de cada letra o fundo escurecido pela sombra dá pelo menos 2,6:1 de contraste com o texto branco nos papéis do catálogo e 1,5:1 sobre uma imagem quase branca (a aba inativa, em `--text-muted`, pode ficar abaixo, por decisão do autor, para a sombra não pesar), enquanto as telas de texto continuam com pelo menos 4,5:1

#### Scenario: Papel sem sombra assada
- **WHEN** um papel de parede do catálogo é desenhado na tela Início
- **THEN** a imagem não leva faixa escura no topo nem na base; só as letras têm sombra

### Requirement: Catálogo de papéis de parede de alta definição
O lume SHALL oferecer um catálogo de papéis de parede de alta definição embutidos, cada um guardado em 1920x1080 sem perda e com dither nos degradês escuros. O catálogo tem 6 papéis de parede, produzidos pelo autor em 3840x2160: a Aurora (o padrão do projeto), três paisagens de natureza noturna (montanhas estreladas, lago espelhado, floresta enevoada), uma fachada moderna de vidro e uma grade synthwave. Cada papel de parede SHALL possuir um identificador estável para persistência e um rótulo traduzido.

#### Scenario: Contraste do topo com os detalhes da imagem
- **WHEN** o papel de parede é mostrado sem escurecimento atrás da barra superior (a tela Início)
- **THEN** a imagem não leva sombra no topo nem na base, por decisão do autor, e o texto da barra superior fica legível pela sombra de texto que acompanha as letras

#### Scenario: Listagem de papéis de parede no editor
- **WHEN** o usuário abre o seletor de papéis de parede no modo edição
- **THEN** todas as opções do catálogo aparecem disponíveis com suas miniaturas de prévia e rótulos

#### Scenario: Identificador preservado
- **WHEN** um papel de parede existente tem a imagem trocada por uma versão nova
- **THEN** o identificador continua o mesmo, e a escolha gravada em `config.v1` continua valendo
