# Spec Delta

## ADDED Requirements

### Requirement: Tecla de entradas fica com o sistema
A tecla de entradas do controle (`KEYCODE_TV_INPUT`, 178) SHALL ficar com o sistema: ao recebê-la, o Lume SHALL NOT abrir o menu de entradas nem executar outra ação, e SHALL NOT associá-la a comando, atalho ou aplicativo. O ícone de entradas da barra superior não depende dela.

#### Scenario: Botão de fontes com o Lume na tela
- **WHEN** o Lume está na tela numa TV que abre o menu de entradas pela tecla 178 (a TCL) e o usuário a pressiona
- **THEN** o menu de entradas da TV abre e continua aberto

#### Scenario: Escuta de tecla
- **WHEN** o modal de escuta de tecla está aberto e o usuário pressiona a tecla 178
- **THEN** o Lume mostra o aviso de tecla reservada, mantém o modal aberto e não grava nada

#### Scenario: Teste do controle remoto
- **WHEN** o teste do controle remoto está aberto e o usuário pressiona a tecla 178
- **THEN** a tela mostra o nome e o código da tecla e que ela é reservada

#### Scenario: Acordar o modo quadro
- **WHEN** o modo quadro está ativo e a tecla 178 chega ao Lume
- **THEN** a interface volta, como com qualquer tecla, e o Lume não pede o menu de entradas

### Requirement: Tecla de entradas já gravada é descartada
Ao carregar o mapeamento, o Lume SHALL descartar o código 178 de todo comando, atalho e aplicativo, gravar `files/keys.v1` já sem ele e manter os demais mapeamentos.

#### Scenario: Atualização com a 178 gravada em "Entradas da TV"
- **WHEN** o Lume é atualizado sobre uma instalação cujo `files/keys.v1` tem a 178 em "Entradas da TV"
- **THEN** "Entradas da TV" aparece sem tecla, `files/keys.v1` é regravado e os outros mapeamentos continuam iguais

#### Scenario: A 178 era a única tecla de um atalho
- **WHEN** `files/keys.v1` tem a 178 como única tecla de um atalho de configuração ou de um aplicativo
- **THEN** o atalho sai da lista e volta a poder ser adicionado

## MODIFIED Requirements

### Requirement: Comandos do Lume e remoção individual de teclas
O painel "Comandos do Lume" SHALL exibir "Menu de contexto" e "Entradas da TV" como linhas com as teclas em keycaps à direita (nome amigável e código, ex.: `Menu 82`). "Entradas da TV" SHALL vir sem tecla. OK numa linha com teclas SHALL abrir o menu de contexto da linha, com "Adicionar tecla", "Remover <tecla>" por tecla e "Restaurar padrão"; numa linha sem teclas, abrir direto o modal de escuta. Remover uma tecla SHALL gravar `files/keys.v1` na hora.

#### Scenario: Remover uma tecla invertida do Menu de contexto
- **WHEN** "Menu de contexto" possui as teclas padrão `Menu 82` e `Favorito 174`, o usuário pressiona OK na linha e escolhe "Remover Favorito 174"
- **THEN** o código `174` é removido de "Menu de contexto", restando apenas `Menu 82`, e a alteração é gravada em `files/keys.v1`

#### Scenario: Adicionar nova tecla a um comando
- **WHEN** o usuário pressiona OK na linha "Entradas da TV" sem teclas e pressiona a tecla `Amarelo (185)` no controle remoto
- **THEN** o código `185` é adicionado a "Entradas da TV", o modal fecha e pressionar `185` passa a abrir o painel de entradas da TV

#### Scenario: Comando sem teclas
- **WHEN** "Entradas da TV" não tem tecla, como no padrão de fábrica, e o usuário pressiona OK na linha
- **THEN** o modal de escuta é aberto direto, sem passar pelo menu

### Requirement: Reset pontual por ação modificada
O menu de contexto de uma linha do painel "Comandos do Lume" SHALL ter o item "Restaurar padrão". Quando o conjunto de teclas da linha diverge do padrão da compilação (`DEFAULT_*`), o item SHALL estar habilitado e, ao ser escolhido, devolver apenas aquela ação ao seu conjunto padrão e gravar `files/keys.v1` imediatamente; quando a linha já é igual ao padrão, o item SHALL aparecer desabilitado, com a nota "Já está no padrão", e SHALL NOT receber foco.

#### Scenario: Reset pontual disponível só quando modificado
- **WHEN** "Menu de contexto" está no padrão e "Entradas da TV" recebeu a tecla `Amarelo (185)`
- **THEN** o menu de "Entradas da TV" mostra "Restaurar padrão" habilitado, enquanto o de "Menu de contexto" o mostra desabilitado com a nota "Já está no padrão"

#### Scenario: Executar reset pontual de uma ação
- **WHEN** o usuário escolhe "Restaurar padrão" no menu da linha "Menu de contexto"
- **THEN** "Menu de contexto" volta a ter `Menu 82` e `Favorito 174` e os demais mapeamentos não conflitantes permanecem intactos
