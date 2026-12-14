# Spec Delta

## ADDED Requirements

### Requirement: Tela Início no modo quadro
No modo quadro (spec `frame-mode`), a tela Início SHALL exibir só o papel de parede e, se escolhido, o relógio do quadro, como exceção ao requisito "Conteúdo da tela Início": a barra superior, o dock e os elementos dos modos sem abas SHALL ficar ocultos até a interface voltar.

#### Scenario: Modo quadro ativo
- **WHEN** o modo quadro começa na tela Início
- **THEN** a barra superior, o dock e os elementos dos modos sem abas somem, e fica o papel de parede com o relógio do quadro, se escolhido

#### Scenario: Interface de volta
- **WHEN** o usuário pressiona uma tecla no modo quadro
- **THEN** a tela Início volta a seguir o requisito "Conteúdo da tela Início"
