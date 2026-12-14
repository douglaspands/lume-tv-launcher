## MODIFIED Requirements

### Requirement: Sobrescrita dinâmica da cor de destaque em tempo de execução
O sistema de tema SHALL sobrescrever em tempo de execução `--primary`, `--on-primary`, foco sobre cartão claro, borda de contraste para foco escuro e fundo T7 do Splash a partir dos 11 presets curados (`blue`..`black`, com `gray` entre `white` e `black`), sem recompilar o CSS, carregar arquivos externos ou alocar texturas extras na GPU.

#### Scenario: Troca imediata de cor em tempo de execução
- **WHEN** o usuário seleciona o preset `aurora` (`#00C0B2`) no editor
- **THEN** todos os componentes que leem `--primary` / `--accent`, o logo do Lume e o fundo T7 do Splash passam a usar os valores de `aurora` no quadro seguinte, sem alocar novas texturas

#### Scenario: Pré-visualização reversível
- **WHEN** o usuário move o foco para o preset `coral` no seletor de cores sem pressionar OK e sai do seletor
- **THEN** o tema aplica `coral` enquanto o foco está no swatch e restaura o preset salvo assim que o foco deixa o seletor

#### Scenario: Contraste específico de Branco e Preto
- **WHEN** o preset ativo é `white`, `gray` ou `black`
- **THEN** o tema expõe o cinza de apoio `#5F6368` com texto claro como foco sobre `--menu-surface` para `white` e `gray`, e `--on-primary` claro com borda externa sutil de contraste em superfícies escuras para `black`

#### Scenario: Cinza gravado e lido
- **WHEN** o usuário confirma o preset `gray` e o Lume é aberto de novo
- **THEN** `config.v1` guarda `accent_color=gray` e o tema volta com `--primary` `#9AA0A6`
