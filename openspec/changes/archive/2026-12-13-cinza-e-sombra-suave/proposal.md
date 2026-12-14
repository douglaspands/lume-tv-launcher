# Proposta: cor Cinza e sombra suave no texto sobre o papel de parede

## Why

Sobre papéis de parede claros (fachada de vidro, montanhas estreladas, "Minha imagem" clara), o texto branco da tela Início some: a barra superior e o nome do favorito não têm sombra, e a sombra do relógio do quadro é feita com 17 cópias do texto deslocadas, o que deixa contornos em degrau ("sombra deformada") em vez de um desfoque. Na paleta de destaque falta um tom neutro de cinza, e o Branco usa um quase-preto (`#1D2730`) como apoio no foco dos cartões claros, que o autor acha pesado.

## What Changes

- **Cor Cinza na paleta de destaque**: novo preset `gray` (`#9AA0A6`, `--on-primary` escuro `#0C171F`), na 10ª posição, entre `white` e `black`; a paleta passa de 10 para 11 cores (editor, `config.v1`, página do celular e nome traduzido nos 5 idiomas).
- **Cinza de apoio `#5F6368`**: o foco nos cartões claros (menu de contexto, modal, diálogo) com `Branco` deixa o quase-preto `#1D2730` e passa a usar o cinza `#5F6368` com texto claro; o `Cinza` usa o mesmo apoio, porque `#9AA0A6` quase some sobre o cartão claro.
- **Sombra de texto com desfoque real**: a sombra deixa de ser feita por cópias deslocadas e passa a ser um desfoque de verdade do texto inteiro, colado às letras, suave e sem contorno em degrau, e só aparece onde o papel atrás do texto é claro (sombra adaptativa).
- **Sombra em todo texto sobre o papel sem escurecimento**: além do relógio e da data do quadro, levam a sombra os textos e ícones de fonte da barra superior da tela Início (marca "Lume", abas, botão de entradas, engrenagem, relógio), o nome do favorito em foco acima do dock e a dica `v Todos os apps` do modo sem abas `Descer`.
- **Instalação com e sem as configurações do usuário**: o build de debug passa a ter assinatura estável, e os scripts de instalação (emulador e TVs) instalam por cima mantendo `config.v1` por padrão, ou com `--clean` desinstalam antes e começam do primeiro uso. Serve para testar aqui a gravação do `gray` e a volta ao azul.
- **Decisão do autor revista**: o requisito "Legibilidade sobre o papel de parede" deixa de aceitar o texto branco sem apoio sobre os papéis claros; os papéis de parede continuam sem sombra assada no topo e na base (decisão de 2026-10-21 mantida nessa parte).

## Capabilities

### New Capabilities

(nenhuma)

### Modified Capabilities

- `theming`: a sobrescrita dinâmica da cor de destaque passa a ter 11 presets, e o contraste de `white` e `gray` no cartão claro usa o cinza de apoio.
- `home-editor`: o seletor de cor de destaque mostra 11 swatches.
- `design-system`: paleta de destaque com `gray` e o apoio `#5F6368`; linha de cor com 11 swatches; o nome do favorito em foco ganha sombra; o token `--text-shadow` vira um desfoque real do texto inteiro, adaptativo ao brilho do papel, e passa a valer para todo texto sobre o papel sem escurecimento.
- `wallpaper`: a legibilidade sobre o papel de parede passa a ser garantida pela sombra que acompanha as letras, não pela imagem.

## Impact

- Código: `crates/lume-core/src/theme.rs` (`AccentColor`, `palette()`), `crates/lume-core/src/app/editor.rs` (fileira de swatches), `crates/lume-core/src/app/painter.rs` (`text_shadowed`), `crates/lume-core/src/text/` (glifo de sombra desfocado no atlas), `crates/lume-core/src/app/topbar.rs`, `dock.rs`, `frame.rs` e telas dos modos sem abas, `crates/lume-core/src/companion/page.rs`, `crates/lume-strings` (nome "Cinza" nos 5 idiomas), `crates/lume-core/src/wallpaper/backdrop.rs` (brilho do papel atrás de cada texto).
- Tema: `themes/lume/theme.css` (`--text-shadow` e o novo token da camada de contato).
- Testes: os de paleta e contraste em `theme.rs`, os de layout do editor, o teste do token do quadro e os dois testes de contraste hoje com `#[ignore]`, que são revistos.
- Orçamentos: o desfoque é feito no processador uma vez por glifo e guardado no atlas; o desenho cai de 18 para 2 quadrados por letra. A memória do atlas cresce pouco (só os glifos com sombra). Medir na TCL e na AIWA (quadros e memória).
- Ferramentas: `scripts/container-build.sh`, `docker/Dockerfile`, `android/app/build.gradle` (keystore de debug estável), `scripts/emulator.sh` e novo `scripts/tv-install.sh`; sem mudança de comportamento no app (sem spec).
- Docs: `CLAUDE.md` (decisão do contraste da barra superior) e a memória do agente sobre essa decisão.
