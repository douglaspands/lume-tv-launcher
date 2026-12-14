# Spec Delta

## MODIFIED Requirements

### Requirement: Restaurar padrão
O editor SHALL oferecer "Restaurar padrão", que, depois de uma confirmação, devolve os favoritos, o formato dos favoritos (`Redondo`), a cor de destaque (`Azul Lume`), a navegação da tela inicial (`Com abas`, `À esquerda`) e o modo quadro (`Desligado`, relógio `Oculto`, posição canto superior direito, `Data` desligada) à configuração de primeiro uso. O histórico de uso SHALL ser mantido.

#### Scenario: Restaurar com confirmação
- **WHEN** o usuário personalizou a cor para `Coral`, ativou `Sem abas` + `Espiada`, mudou o formato dos favoritos para `Retangular`, seleciona "Restaurar padrão" e confirma
- **THEN** a configuração volta ao padrão de primeiro uso (`Azul Lume`, `Com abas`, `À esquerda`, formato `Redondo` e favoritos padrão)

#### Scenario: Restaurar desliga o modo quadro
- **WHEN** o modo quadro está em `10 min` com relógio `Alternando` e data, e o usuário restaura o padrão e confirma
- **THEN** o modo quadro fica `Desligado`, com relógio `Oculto`, posição canto superior direito e `Data` desligada

#### Scenario: Cancelar restauração
- **WHEN** o usuário seleciona "Restaurar padrão" e cancela
- **THEN** nada muda

## ADDED Requirements

### Requirement: Painel Modo quadro no editor
O modo edição SHALL exibir o painel "MODO QUADRO" entre o painel de aparência e o painel de favoritos, e o foco SHALL passar por ele nessa ordem ao descer e ao subir.

#### Scenario: Painel do modo quadro
- **WHEN** o usuário abre "Tela Início" e desce do último controle do painel de aparência
- **THEN** o foco chega ao painel "MODO QUADRO" antes do painel de favoritos

#### Scenario: Subir dos favoritos
- **WHEN** o foco está no primeiro cartão de favorito e o usuário pressiona para cima
- **THEN** o foco vai para a última linha visível do painel "MODO QUADRO"

### Requirement: Seletor do modo quadro
O painel "MODO QUADRO" SHALL exibir a linha "Ativar depois de" com os chips `Desligado` (padrão), `1 min`, `5 min`, `10 min` e `30 min`. Pressionar OK num chip SHALL aplicar a escolha imediatamente e gravá-la em `files/config.v1`; a contagem do modo quadro SHALL recomeçar com o novo tempo.

#### Scenario: Padrão desligado
- **WHEN** o Lume é aberto pela primeira vez e o usuário entra em "Tela Início"
- **THEN** o chip `Desligado` aparece ativo em "Ativar depois de", e o painel não mostra outras linhas

#### Scenario: Ligar o modo quadro
- **WHEN** o foco está no chip `5 min` e o usuário pressiona OK
- **THEN** o chip `5 min` fica ativo, a escolha é gravada e as linhas do relógio aparecem logo abaixo

### Requirement: Opções condicionais do relógio do quadro
Com o modo quadro ligado, o painel SHALL exibir a linha "Relógio" (`Oculto` | `Fixo` | `Alternando`); com `Fixo`, a linha "Posição" (`Sup. esq.` | `Sup. dir.` | `Centro` | `Inf. esq.` | `Inf. dir.`); e, com o relógio visível, a linha "Data" com chave Liga/Desliga. As linhas SHALL aparecer e sumir na hora, como as linhas condicionais de navegação, e cada OK SHALL gravar a escolha imediatamente.

#### Scenario: Relógio fixo
- **WHEN** o modo quadro está ligado e o usuário escolhe `Fixo` em "Relógio"
- **THEN** aparecem as linhas "Posição", com `Sup. dir.` ativo por padrão, e "Data"

#### Scenario: Relógio alternando
- **WHEN** o usuário escolhe `Alternando` em "Relógio"
- **THEN** a linha "Posição" some e a linha "Data" continua visível

#### Scenario: Relógio oculto
- **WHEN** o usuário escolhe `Oculto` em "Relógio"
- **THEN** as linhas "Posição" e "Data" somem, e as escolhas feitas nelas continuam gravadas

#### Scenario: Modo quadro desligado
- **WHEN** o usuário volta "Ativar depois de" para `Desligado`
- **THEN** as linhas do relógio somem, as escolhas continuam gravadas e reaparecem iguais quando o modo é religado

#### Scenario: Foco numa linha que some
- **WHEN** a escolha de um chip esconde as linhas abaixo dele
- **THEN** o foco fica no chip escolhido

### Requirement: Persistência do modo quadro
As escolhas do modo quadro SHALL ser gravadas em `files/config.v1` nas chaves opcionais `frame_after` (`off`, `1`, `5`, `10`, `30`), `frame_clock` (`hidden`, `fixed`, `cycle`), `frame_clock_pos` (`tl`, `tr`, `c`, `bl`, `br`) e `frame_date` (`0`, `1`). Arquivos sem essas chaves SHALL assumir `off`, `hidden`, `tr` e `0`, e valores desconhecidos SHALL cair nesses padrões sem travar.

#### Scenario: Reinício da TV
- **WHEN** o usuário escolhe `10 min`, relógio `Fixo` em `Inf. esq.` com data, e a TV é desligada da tomada e religada
- **THEN** o editor mostra as mesmas escolhas, e o modo quadro age com elas

#### Scenario: Arquivo de versão anterior
- **WHEN** o Lume lê um `files/config.v1` gravado antes desta mudança
- **THEN** o modo quadro fica `Desligado`, com relógio `Oculto`, `Sup. dir.` e sem data, e o resto da configuração é mantido

#### Scenario: Valor desconhecido
- **WHEN** `files/config.v1` contém `frame_after=7`
- **THEN** o modo quadro fica `Desligado` sem travar

### Requirement: Visualizar o quadro pelo editor
Com o modo quadro ligado, o painel "MODO QUADRO" SHALL terminar com o botão secundário `Visualizar`, sozinho, sem caixa de linha nem rótulo. OK no botão SHALL mostrar na hora o modo quadro com as escolhas atuais, com o fade de entrada. Qualquer tecla SHALL encerrar a prévia, sem agir no editor, e voltar ao editor com o foco no botão. Sair do primeiro plano também SHALL encerrar a prévia.

#### Scenario: Ver o quadro escolhido
- **WHEN** o modo quadro está em `5 min` com relógio `Fixo` em `Inf. dir.` e data, e o usuário pressiona OK em `Visualizar`
- **THEN** o editor some num fade, sem deslocamento, e fica só o papel de parede, com a hora e a data no canto inferior direito

#### Scenario: Voltar ao editor
- **WHEN** a prévia está na tela e o usuário pressiona Voltar
- **THEN** o editor volta com a mesma rolagem e o foco em `Visualizar`, e continua aberto

#### Scenario: Prévia sem relógio
- **WHEN** o relógio está `Oculto` e o usuário pressiona OK em `Visualizar`
- **THEN** a prévia mostra só o papel de parede

#### Scenario: Modo quadro desligado
- **WHEN** "Ativar depois de" está em `Desligado`
- **THEN** o botão `Visualizar` não aparece
