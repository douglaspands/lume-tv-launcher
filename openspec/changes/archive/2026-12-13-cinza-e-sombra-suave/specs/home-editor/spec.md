## MODIFIED Requirements

### Requirement: Seletor de cor de destaque no modo edição
No painel `APARÊNCIA` de `Configurações › Tela Início`, o editor SHALL exibir a linha `"Cor de destaque"` com os 11 swatches circulares da paleta curada, com `Cinza` entre `Branco` e `Preto`. Navegar com Esquerda/Direita SHALL aplicar pré-visualização ao vivo em toda a tela; `OK` SHALL gravar em `config.v1`; sair sem `OK` SHALL reverter para a cor salva.

#### Scenario: Pré-visualização ao vivo no D-pad
- **WHEN** a cor salva é `Azul Lume`, o foco está no seletor de cor e o usuário pressiona Direita até `Esmeralda` sem pressionar OK
- **THEN** os destaques da tela de edição (títulos em `--primary`, anel de foco e nome da cor) mudam imediatamente para `Esmeralda`

#### Scenario: Sair sem confirmar reverte a cor
- **WHEN** o usuário está pré-visualizando `Esmeralda` sem pressionar OK e pressiona Baixo para ir à próxima linha
- **THEN** os destaques voltam para `Azul Lume` e `config.v1` mantém `blue`

#### Scenario: Confirmar nova cor com OK
- **WHEN** o foco está no swatch `Esmeralda` e o usuário pressiona OK
- **THEN** o ícone de ativo (check) passa para `Esmeralda`, a cor `emerald` é gravada em `config.v1` e passa a valer em todo o launcher

#### Scenario: Cinza entre Branco e Preto
- **WHEN** o foco está no swatch `Branco` e o usuário pressiona Direita
- **THEN** o foco vai para o swatch `Cinza`, o nome da cor mostra "Cinza" no idioma do sistema e a tela pré-visualiza `#9AA0A6`; mais um Direita leva ao `Preto`, o último
