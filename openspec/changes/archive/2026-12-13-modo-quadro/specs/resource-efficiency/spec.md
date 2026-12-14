# Spec Delta

## ADDED Requirements

### Requirement: Quadros e prazo no modo quadro
O prazo do modo quadro SHALL ser um prazo do laço de quadros, como a virada do minuto, sem consulta periódica nem thread própria. No modo quadro, depois do fade de entrada, o Lume SHALL desenhar no máximo 1 quadro por minuto com o relógio do quadro visível e SHALL NOT desenhar quadros com ele oculto. O fade de entrada e o de volta SHALL animar só a opacidade dos elementos da interface, sem camada de tela cheia.

#### Scenario: Quadro sem relógio
- **WHEN** o modo quadro está ativo há 10 minutos com o relógio `Oculto`
- **THEN** nenhum quadro é desenhado depois do fim do fade de entrada, e o uso de CPU do processo fica abaixo de 1% em média

#### Scenario: Quadro com relógio alternando
- **WHEN** o modo quadro está ativo com o relógio `Alternando` e com data
- **THEN** o Lume desenha um quadro por virada de minuto, que já leva a hora nova no canto novo, e nenhum outro

#### Scenario: Esperando o prazo
- **WHEN** a tela Início está parada, com o modo quadro em `30 min`
- **THEN** o laço acorda só na virada de cada minuto e no fim do prazo

#### Scenario: Fluidez do fade na TV
- **WHEN** o fade de entrada ou o de volta rodam na TCL e na AIWA
- **THEN** no máximo 1% dos quadros leva 33 ms ou mais
