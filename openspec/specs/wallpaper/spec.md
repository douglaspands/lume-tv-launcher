# wallpaper Specification

## Purpose
Define os papéis de parede do lume: o catálogo de imagens desenhado atrás de todas as telas, com a aurora boreal nas cores da marca como padrão, nítido em qualquer resolução de TV, com origem e licença registradas por imagem (hoje Unsplash License, de terceiros) e masters guardados em Git LFS.

## Requirements

### Requirement: Papel de parede de aurora boreal
O lume SHALL desenhar, atrás do conteúdo de todas as telas (Início, Apps, Configurações, Sobre e edição), o papel de parede selecionado pelo usuário a partir de um catálogo integrado de 6 opções, ou a imagem própria "Minha imagem" (capacidade `custom-wallpaper`), ou a Aurora boreal por padrão, cobrindo toda a área visível. As imagens do catálogo SHALL respeitar a paleta do tema Lume (tons escuros de azul-petróleo, ardósia, índigo e ciano), com topo escuro sob a barra superior e metade inferior escura para acomodar o dock; a imagem própria é do usuário e não segue essa regra.

#### Scenario: Papel de parede na tela Início
- **WHEN** a tela Início é exibida
- **THEN** o papel de parede ativo aparece atrás da barra superior e do dock, ocupando a tela inteira, com a parte de baixo escura

#### Scenario: Papel de parede nas outras telas
- **WHEN** o usuário abre a aba Apps, as Configurações, a tela Sobre ou o modo edição
- **THEN** o mesmo papel de parede ativo aparece atrás do conteúdo

#### Scenario: Proporção diferente de 16:9
- **WHEN** a tela tem uma proporção diferente de 16:9
- **THEN** o papel de parede cobre toda a superfície visível, inclusive as sobras laterais ou verticais fora do canvas lógico, sem faixas vazias

#### Scenario: Minha imagem ativa
- **WHEN** "Minha imagem" é o papel de parede ativo
- **THEN** ela aparece atrás de todas as telas, com o enquadramento aplicado, e é escurecida nas telas de texto como os papéis do catálogo

### Requirement: Definição em qualquer resolução
O papel de parede SHALL ser desenhado com um texel por pixel do buffer de renderização: em 1920x1080 (inclusive em TVs 4K, em que o scaler da TV amplia o buffer), direto da imagem de 1920x1080; em buffers menores, de uma imagem reduzida uma vez para o tamanho exato do buffer, com filtro de área e dither refeito nessa resolução. As estrelas fazem parte da imagem do master (a lista de estrelas vetoriais de cada papel de parede é vazia no catálogo atual; o renderizador continua a desenhar pontos de 1 ou 2 pixels do buffer quando a lista não é vazia). O papel de parede SHALL NOT mostrar faixas de cor, blocos nem moiré.

#### Scenario: TV 4K
- **WHEN** a superfície de exibição informa 3840x2160 e o lume renderiza em 1920x1080
- **THEN** o papel de parede é desenhado 1:1 a partir da imagem de 1920x1080, com as estrelas que fazem parte do master reduzidas por média junto com o resto da imagem

#### Scenario: Fidelidade à referência
- **WHEN** o papel de parede é renderizado a 1920x1080, sem escurecimento
- **THEN** a diferença média absoluta por canal em relação à imagem do catálogo é de no máximo 1 em 255

#### Scenario: TV 720p
- **WHEN** a superfície tem 1280x720 pixels
- **THEN** a diferença média absoluta por canal em relação a uma redução Lanczos da imagem do catálogo para 1280x720 é de no máximo 2 em 255

#### Scenario: Linhas finas em 720p
- **WHEN** um papel de parede com linhas finas (como a topografia) é renderizado em 1280x720
- **THEN** a imagem não mostra moiré: a energia de alta frequência da renderização não passa da energia da redução Lanczos de referência em mais de 10%

#### Scenario: Degradês sem faixas
- **WHEN** um degradê escuro do papel de parede é renderizado em 1280x720 ou em 1920x1080
- **THEN** a imagem tem dither na resolução do buffer, e nenhuma faixa contínua de pixels com o mesmo valor ao longo do degradê passa de 32 px de largura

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

### Requirement: Escurecimento nas telas de texto
Nas telas com muito texto (Apps, Configurações, Sobre e modo edição), o papel de parede SHALL ser escurecido (cerca de 78% em direção à cor de fundo do tema), sem uma camada translúcida de tela cheia por cima (o próprio desenho do papel de parede já sai escurecido, para não custar quadros na TV), de modo que todo texto sobre ele tenha contraste de pelo menos 4.5:1 em qualquer ponto da aurora. Na tela Início o papel de parede SHALL aparecer sem esse escurecimento.

#### Scenario: Aba Apps
- **WHEN** a aba Apps é exibida e o nome de um app fica sobre a parte mais clara da aurora
- **THEN** o texto do nome tem contraste de pelo menos 4.5:1 com o fundo

#### Scenario: Tela Início
- **WHEN** a tela Início é exibida
- **THEN** a aurora aparece sem o escurecimento das telas de texto

### Requirement: Custo de recursos do papel de parede
O papel de parede SHALL ocupar no máximo 6,5 MB de memória gráfica em 1920x1080 e 3 MB em 1280x720 (uma textura do tamanho do buffer), mais a imagem de origem só enquanto a redução está em curso. O APK SHALL levar uma única cópia de cada papel de parede. A textura SHALL ser criada só com o lume em primeiro plano e liberada com o resto da memória gráfica ao ir para segundo plano. O papel de parede SHALL NOT manter animação contínua nem provocar quadros com a tela ociosa.

#### Scenario: Segundo plano
- **WHEN** outro app passa ao primeiro plano
- **THEN** a textura do papel de parede é liberada com o contexto gráfico, e nenhuma cópia da imagem fica na memória do processo

#### Scenario: Retorno
- **WHEN** o usuário pressiona Home com o lume em segundo plano
- **THEN** o papel de parede é recriado e aparece já no primeiro quadro completo

#### Scenario: Retorno sem custo novo
- **WHEN** o retorno a quente e a abertura a frio são medidos na TCL e na AIWA depois do change
- **THEN** cada um fica no máximo 10 ms acima da medida feita antes do change, dentro dos limites de `resource-efficiency`

#### Scenario: Tela ociosa
- **WHEN** a tela Início está visível e sem interação
- **THEN** o papel de parede não provoca nenhum quadro além do relógio

#### Scenario: Uma cópia no APK
- **WHEN** o APK de release é inspecionado
- **THEN** cada papel de parede aparece uma única vez, fora das bibliotecas nativas de cada arquitetura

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

### Requirement: Troca dinâmica de papel de parede
A seleção de papel de parede SHALL ser dinâmica: ao escolher um papel de parede no modo edição, a escolha SHALL ser persistida em `config.v1` na hora, e o fundo SHALL passar para a nova imagem assim que ela estiver pronta, sem travar a navegação. Enquanto a nova imagem é preparada, o papel anterior SHALL continuar na tela; a troca SHALL ser direta, sem transição translúcida de tela cheia.

#### Scenario: Troca de papel de parede no modo edição
- **WHEN** o usuário seleciona um novo papel de parede no modo edição
- **THEN** a preferência é gravada em `config.v1`, e o fundo passa para a nova imagem em até 300 ms na TCL

#### Scenario: Navegação durante a troca
- **WHEN** o usuário passa rapidamente por vários papéis de parede no seletor
- **THEN** nenhum quadro passa de 33 ms, e o fundo mostra o último escolhido quando a navegação para

#### Scenario: Inicialização com papel de parede salvo
- **WHEN** o lume é iniciado e existe um papel de parede válido configurado em `config.v1`
- **THEN** o papel de parede configurado é carregado e exibido atrás de todas as telas

#### Scenario: Padrão no primeiro uso ou configuração ausente
- **WHEN** o lume é aberto pela primeira vez ou o arquivo de configuração não especifica o papel de parede
- **THEN** o papel de parede padrão Aurora é utilizado automaticamente

### Requirement: Masters em alta resolução
Cada papel de parede do catálogo SHALL vir de um master com detalhe nativo de pelo menos 1920x1080 (o recomendado é 3840x2160), sem perda e com cor em resolução cheia, reduzido por média para 1920x1080. O projeto SHALL recusar um master menor que 1920x1080 ou que seja a ampliação de uma imagem menor.

#### Scenario: Master pequeno
- **WHEN** o gerador recebe um master de 1280x720
- **THEN** a geração falha e informa o arquivo e a resolução mínima

#### Scenario: Falso Full HD
- **WHEN** o gerador recebe um master de 1920x1080 que é a ampliação de uma imagem de 1280x720
- **THEN** a geração falha, porque reduzir o master a 1280x720 e ampliar de volta o reproduz quase sem diferença

#### Scenario: Master 4K
- **WHEN** o gerador recebe um master de 3840x2160 com detalhe real
- **THEN** a imagem do catálogo sai em 1920x1080, reduzida por média, com o dither aplicado só no fim

### Requirement: Origem das imagens
Cada imagem do catálogo SHALL ter a origem (quem a produziu ou de onde veio) e a licença registradas, por imagem, na documentação do papel de parede, e SHALL poder ser redistribuída sob os termos do projeto. O projeto SHALL NOT afirmar que uma imagem é gerada pelos scripts em `tools/wallpaper/` se esses scripts não a reproduzem.

#### Scenario: Imagem nova no catálogo
- **WHEN** um master novo entra no catálogo
- **THEN** a documentação do papel de parede registra quem o produziu ou de onde veio, como e sob qual licença

#### Scenario: Imagem de terceiros
- **WHEN** uma imagem do catálogo veio de uma fonte externa
- **THEN** a documentação registra o autor, o endereço de origem e a licença dessa imagem, e a licença permite a redistribuição

### Requirement: Papel de parede pronto ao acordar
O lume SHALL guardar em cache, no armazenamento do app, a imagem já decodificada do papel de parede ativo (RGB cru em 1920x1080), de modo que, ao acordar, só leia o cache e a envie à GPU, sem decodificar de novo; a redução para um buffer menor, que custa poucos milissegundos de GPU, continua a ser feita a cada carga. O cache SHALL ser refeito quando o papel de parede, a versão da imagem, a revisão de "Minha imagem" ou o tamanho do buffer mudam, e a falta dele SHALL NOT impedir o papel de parede de aparecer.

#### Scenario: Retorno com cache
- **WHEN** o lume acorda com o mesmo papel de parede e a mesma versão da última vez
- **THEN** a imagem vem do cache, sem decodificação

#### Scenario: Troca invalida o cache
- **WHEN** o usuário escolhe outro papel de parede, ou o app é atualizado para outra versão
- **THEN** a imagem é decodificada de novo e o cache passa a guardar só a nova versão

#### Scenario: Cache apagado pelo sistema
- **WHEN** o Android apagou o cache do app e o lume acorda
- **THEN** o papel de parede é preparado a partir do APK e aparece no primeiro quadro completo, como sem cache

#### Scenario: Cache de "Minha imagem" apagado pelo sistema
- **WHEN** "Minha imagem" é o papel de parede ativo e o Android apagou o cache do app
- **THEN** o lume decodifica de novo a imagem guardada fora do cache; enquanto isso, o fundo mostra a cor de fundo do tema, sem travar a navegação

### Requirement: Masters em Git LFS
Os masters em `tools/wallpaper/masters/` SHALL ser guardados com Git LFS (`.gitattributes` rastreando `tools/wallpaper/masters/*.png`), e nenhum passo de build, de teste ou de CI SHALL depender do conteúdo deles: o APK usa só os arquivos em `assets/`.

#### Scenario: Checkout sem LFS
- **WHEN** o repositório é clonado ou o CI faz checkout sem baixar objetos LFS
- **THEN** os masters aparecem como ponteiros e `cargo test --workspace` e o build do APK funcionam sem alteração

#### Scenario: Master novo
- **WHEN** um PNG novo é adicionado em `tools/wallpaper/masters/`
- **THEN** o Git o guarda como objeto LFS, e não como blob no histórico
