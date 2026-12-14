# frame-mode Specification

## Purpose
Define o modo quadro da tela Início: depois de um tempo sem uso, a interface do Lume some e fica só o papel de parede, com um relógio opcional, para a TV parecer um quadro; uma tecla qualquer devolve a interface como estava.

## Requirements

### Requirement: Entrada no modo quadro
Com o "Modo quadro" ligado (`1 min`, `5 min`, `10 min` ou `30 min`), o Lume SHALL entrar no modo quadro quando a tela Início, no estágio do dock e sem menu de contexto, diálogo ou aviso abertos, ficar o tempo escolhido sem nenhuma tecla. Qualquer tecla, troca de tela ou abertura de sobreposição SHALL reiniciar a contagem. Com `Desligado` (padrão), o modo quadro SHALL NOT acontecer.

#### Scenario: Prazo vence na tela Início
- **WHEN** o modo quadro está em `5 min` e a tela Início fica 5 minutos sem tecla, com o foco no dock
- **THEN** a interface some e fica só o papel de parede

#### Scenario: Tecla reinicia a contagem
- **WHEN** o modo quadro está em `1 min` e o usuário move o foco no dock depois de 50 segundos
- **THEN** o modo quadro só começa 1 minuto depois dessa tecla

#### Scenario: Fora da tela Início
- **WHEN** a aba Apps, a grade do modo `Descer`, as Configurações, o editor ou uma ferramenta ficam 30 minutos sem tecla
- **THEN** o modo quadro não começa

#### Scenario: Menu de contexto aberto
- **WHEN** o menu de contexto do dock fica aberto além do prazo
- **THEN** o modo quadro não começa enquanto o menu estiver aberto

#### Scenario: Desligado
- **WHEN** o modo quadro está em `Desligado` e a tela Início fica uma hora sem tecla
- **THEN** a interface continua visível

### Requirement: Interface oculta no modo quadro
No modo quadro, a tela SHALL mostrar só o papel de parede ativo (catálogo ou "Minha imagem"), sem escurecimento, e, se escolhido, o relógio do quadro. A barra superior (logo, marca, abas, botões e relógio da barra), o dock, o nome do app em foco e os elementos dos modos sem abas SHALL sumir juntos com um fade de saída; nenhuma camada translúcida de tela cheia SHALL ser desenhada para isso.

#### Scenario: Só a imagem
- **WHEN** o modo quadro começa com o relógio do quadro `Oculto`
- **THEN** a tela mostra só o papel de parede, sem barra, dock, nome de app nem dica `v Todos os apps`

#### Scenario: Minha imagem
- **WHEN** o papel de parede ativo é "Minha imagem" e o modo quadro começa
- **THEN** a imagem enviada pelo celular aparece inteira, sem a interface

### Requirement: Saída do modo quadro por qualquer tecla
No modo quadro, ou durante o fade de entrada, qualquer tecla que chegue ao Lume, inclusive Home, SHALL fazer a interface voltar com o fade de volta e SHALL ser consumida: ela não move o foco, não abre app, não abre menu e não troca de aba. A interface SHALL voltar exatamente como estava: mesma aba, mesmo estágio, mesmo foco e mesma rolagem.

#### Scenario: OK acorda sem abrir o app
- **WHEN** o modo quadro está ativo com o foco no YouTube e o usuário pressiona OK
- **THEN** a interface volta com o foco no YouTube, e o YouTube não é aberto

#### Scenario: Seta acorda sem mover o foco
- **WHEN** o modo quadro está ativo com o foco no terceiro item do dock e o usuário pressiona a seta para a direita
- **THEN** a interface volta com o foco no terceiro item

#### Scenario: Home acorda sem reiniciar a tela
- **WHEN** o modo quadro está ativo com o foco no quarto item e o usuário pressiona Home
- **THEN** a interface volta com o foco no quarto item, em vez de ir ao primeiro

#### Scenario: Tecla durante o fade de entrada
- **WHEN** a interface está sumindo e o usuário pressiona Voltar
- **THEN** a interface volta do ponto em que estava, e o Voltar não é executado

#### Scenario: Próxima tecla age normalmente
- **WHEN** a interface acabou de voltar por uma tecla e o usuário pressiona OK
- **THEN** o OK abre o app em foco, como sempre

### Requirement: Convivência com o sistema
O Lume SHALL NOT impedir a proteção de tela, o desligamento da tela nem o desligamento automático do Android e da TV, e SHALL NOT pedir permissão nova para o modo quadro. Quando o Lume sai do primeiro plano ou a tela apaga, o modo quadro SHALL terminar, e o Lume SHALL voltar com a interface visível.

#### Scenario: Proteção de tela do sistema
- **WHEN** a proteção de tela do Android começa durante o modo quadro
- **THEN** o sistema a mostra normalmente, e ao voltar ao Lume a interface está visível

#### Scenario: Outro app à frente
- **WHEN** outro app é aberto pelo sistema durante o modo quadro e o usuário volta ao Lume
- **THEN** o Lume aparece com a interface visível e a contagem reiniciada

### Requirement: Relógio do quadro
O modo quadro SHALL mostrar o relógio conforme a opção `Relógio`: `Oculto` (padrão) não mostra nada; `Fixo` mostra o relógio na posição escolhida (canto superior esquerdo, canto superior direito, que é o padrão, centro, canto inferior esquerdo ou canto inferior direito); `Alternando` percorre os quatro cantos no sentido horário e troca de canto na virada de cada minuto. A hora SHALL seguir o requisito "Relógio" do `launcher-shell` (hora local, 12 h ou 24 h do sistema).

#### Scenario: Fixo no canto inferior direito
- **WHEN** o relógio do quadro está em `Fixo`, na posição canto inferior direito, e o modo quadro começa
- **THEN** a hora aparece no canto inferior direito e fica nele enquanto durar o modo quadro

#### Scenario: Alternando
- **WHEN** o relógio está em `Alternando`, aparece no canto superior esquerdo às 21:45 e o minuto vira para 21:46
- **THEN** o relógio passa a aparecer no canto superior direito, com a hora 21:46

#### Scenario: Volta para a interface
- **WHEN** o modo quadro termina com o relógio do quadro visível
- **THEN** o relógio do quadro some junto com a volta da interface, e o relógio da barra reaparece

### Requirement: Data no relógio do quadro
Com o relógio do quadro visível e a opção `Data` ligada, a data local SHALL aparecer embaixo da hora, por extenso e no idioma do sistema, com dia da semana, dia e mês (por exemplo, "domingo, 13 de dezembro" em português e "Sunday, December 13" em inglês), e SHALL mudar na virada do dia. Com `Data` desligada (padrão), só a hora aparece.

#### Scenario: Data em português
- **WHEN** o sistema está em português, a data é 13/12/2026 e `Data` está ligada
- **THEN** embaixo da hora aparece "domingo, 13 de dezembro"

#### Scenario: Virada do dia
- **WHEN** o modo quadro está ativo com a data visível e o relógio passa de 23:59 para 00:00
- **THEN** a hora e a data mudam no mesmo quadro

#### Scenario: Data com o relógio oculto
- **WHEN** o relógio do quadro está `Oculto`
- **THEN** nem a hora nem a data aparecem, seja qual for a opção `Data`
