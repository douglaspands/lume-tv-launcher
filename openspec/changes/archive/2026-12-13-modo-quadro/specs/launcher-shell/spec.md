# Spec Delta

## ADDED Requirements

### Requirement: Home no modo quadro
No modo quadro (spec `frame-mode`), o botão Home SHALL só fazer a interface voltar como estava (mesma aba, estágio, foco e rolagem), como exceção ao requisito "Retorno depois de abrir um app", que manda o Home com o Lume visível para a tela Início no topo. Depois que a interface voltou, o Home SHALL seguir aquele requisito.

#### Scenario: Home no modo quadro
- **WHEN** o modo quadro está ativo com o foco no quarto item do dock e o usuário pressiona Home
- **THEN** a interface volta com o foco no quarto item

#### Scenario: Segundo Home
- **WHEN** a interface acabou de voltar do modo quadro por um Home e o usuário pressiona Home de novo
- **THEN** a tela Início é exibida no topo, com o foco no primeiro item do dock
