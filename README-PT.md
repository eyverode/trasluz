<div align="center">
  <img src=".github/icon.svg" alt="Trasluz" width="96">
  <h1>Trasluz</h1>
  <p><strong>Seu papel de parede aparece através de tudo.</strong></p>
  <p>A aparência do macOS 27 Golden Gate para o GNOME no Arch, Ubuntu e Debian: área de trabalho, Notes, Chrome e os atalhos do dia a dia.</p>
  <p><sub>Antes se chamava Bisel. <a href="#para-quem-vem-do-bisel">Veja o que muda.</a></sub></p>

  <p>
    <a href="https://github.com/eyverode/trasluz/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/trasluz?style=flat-square&color=8a5fd0" alt="Versão mais recente"></a>
    <a href="https://github.com/eyverode/trasluz/releases"><img src="https://img.shields.io/github/downloads/eyverode/trasluz/total?style=flat-square&color=8a5fd0" alt="Downloads"></a>
    <img src="https://img.shields.io/badge/platform-Arch%20%7C%20Ubuntu%20%7C%20Debian-333?style=flat-square" alt="Plataformas">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/trasluz?style=flat-square&color=333" alt="Licença: MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/trasluz/">Site</a> ·
    <a href="https://eyver.top/trasluz/#film">Assistir ao vídeo</a> ·
    <a href="#instalação">Instalação</a> ·
    <a href="#recursos">Recursos</a> ·
    <a href="#uso">Uso</a> ·
    <a href="#compatibilidade">Compatibilidade</a> ·
    <a href="#voltar-atrás">Voltar atrás</a> ·
    <a href="https://github.com/eyverode/trasluz/issues">Problemas</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · <a href="README-FR.md">français</a> · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · Português · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Trasluz. Seu papel de parede aparece através de tudo: a aparência do macOS para Arch, Ubuntu e Debian" width="100%">
</p>

https://github.com/user-attachments/assets/79842950-6ca3-4a97-b748-3645e1483200

## Por que o Trasluz

Deixar o GNOME com cara de Mac na mão significa juntar um tema, ícones, ponteiros, fontes e várias extensões, cada uma na sua página e para a sua versão do GNOME. Aqui é uma linha, e outra devolve tudo como era.

| | Trasluz | Na mão |
| --- | --- | --- |
| Instalar | **Uma linha no terminal** | Tema, ícones, ponteiros, fontes e cada extensão, um por um |
| Sua versão do GNOME | **Ele escolhe o que funciona, da 42 à 51** | Você confere cada extensão |
| Atualizar | **Uma linha, e o que você mudou continua** | Cada parte separadamente |
| Voltar atrás | **Uma linha, e os ajustes de antes voltam** | O que você lembrou de salvar |
| Notas, editor de fotos e barra de captura | **Incluídos** | Não vêm em nenhum tema |
| Escolher cada peça | Opções do tema, e o que você remove não volta | **O que você quiser** |

<sub>Na primeira vez, o instalador também copia o sistema inteiro com o Timeshift, se couber no disco. O que cada sistema recebe está em[Compatibilidade](#compatibilidade).</sub>

## Sumário

- [Por que o Trasluz](#por-que-o-trasluz)
- [Recursos](#recursos)
- [Demonstração](#demonstração)
- [Capturas de tela](#capturas-de-tela)
- [Instalação](#instalação)
- [Uso](#uso)
- [Atualizar](#atualizar)
- [Compatibilidade](#compatibilidade)
- [Voltar atrás](#voltar-atrás)
- [Compilar a partir do código](#compilar-a-partir-do-código)
- [Observações](#observações)
- [Como contribuir](#como-contribuir)
- [Licença](#licença)
- [Agradecimentos](#agradecimentos)
- [Histórico de estrelas](#histórico-de-estrelas)

## Recursos

| Parte | O que você ganha |
|---|---|
| Aparência | Tema MacTahoe para o shell e o GTK, os ícones e pastas do macOS 27, claros e escuros, os ponteiros do macOS 27, SF Pro e SF Mono, e destaque azul. Claro e escuro seguem a chave Estilo escuro e fazem a transição na tela inteira |
| Papel de parede | Dois feitos por nós, Golden Gate e Iridescence, cada um claro e escuro |
| Firefox | A barra de ferramentas, as abas e os menus arredondados do macOS 27, com os três botões da janela à esquerda |
| Barra superior | Menu do sistema e menus do aplicativo à esquerda, relógio e notificações à direita, menus de vidro. O texto fica preto sobre um papel de parede claro |
| Central de Controle | Os ajustes rápidos organizados como na Central de Controle do macOS. Cada chave é uma pílula única, toda azul enquanto está ligada: a seta abre o menu e o restante liga ou desliga |
| Dock | Animado, com Arquivos, Notes, Chrome, Terminal, Downloads, Lixeira e a grade de aplicativos |
| Widgets | Calendário, relógio, bateria e clima na área de trabalho, que viram vidro enquanto você trabalha em uma janela. O clima aparece quando o GNOME Clima tem uma cidade. Arraste-os pela tela principal: cada um ocupa o lugar mais próximo de uma grade e fica ali. O clique direito remove |
| Ícones da área de trabalho | Os arquivos da sua pasta Área de trabalho e seus discos, a partir do canto superior direito. Segure o botão e arraste para selecionar vários. No Arch, o instalador adiciona a extensão que os exibe |
| Aplicativos | Arquivos, Configurações, Monitor do sistema e as demais janelas GTK 4 com as formas e cores do macOS 27 e barra lateral translúcida, no claro e no escuro. Toda caixa de diálogo, de aplicativos ou do sistema, é uma folha de vidro com botões em cápsula: a resposta principal em azul e a que exclui em vermelho. As preferências do terminal têm um controle de opacidade. O VLC também é instalado |
| Janelas | Botões à esquerda, inclusive no Telegram, que desenha a própria barra de título, cantos arredondados em todos os aplicativos, efeito lâmpada ao minimizar, Mission Control, um carrossel de janelas com <kbd>Alt</kbd>+<kbd>Tab</kbd> e busca com <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>Espaço</kbd> |
| Tela de bloqueio | A partir do GNOME 46, <kbd>Super</kbd>+<kbd>L</kbd> mostra a data e a hora no alto, e sua foto e a senha embaixo, sobre o seu papel de parede. Quem pede a senha continua sendo o GNOME: nem ela nem o tempo até o bloqueio mudam |
| Terminal | No Arch, o Console ganha o melhor do Windows Terminal: abas com nome e cor, painéis, paleta de comandos, um teclado para todos os painéis e abas fechadas que voltam. |
| Extras | Histórico da área de transferência, layouts de janelas, conexão com o celular, rolagem com o botão do meio e novos documentos pelo Arquivos |
| Também com o tema | Tela de login, aplicativos Flatpak, o terminal e o volume no canto superior direito; a barra de espaço pré-visualiza um arquivo. Todas as variantes do tema estão no Ajustes extra |

### Notes

Um aplicativo de notas próprio, no estilo do Notas do macOS. Ele abre onde você parou, mesmo depois de uma queda, e nunca pergunta se você quer salvar. Pastas, etiquetas, listas de tarefas, tabelas, imagens, desenho com caneta, lápis, marcador e borracha, busca e arquivos `.txt`, que abrem nele em vez do editor de texto do sistema. Arraste qualquer espaço vazio fora da nota para mover a janela. Tudo fica no seu computador.

<p align="center">
  <img src=".github/shots/notes.gif" alt="Duas notas sendo escritas, cada uma em sua aba" width="100%">
</p>

### Photos

Imagens (JPEG, PNG, WebP, BMP e TIFF) abrem no Photos com um clique duplo. Para usar outro visualizador, escolha-o em *Abrir com…* no Arquivos: as atualizações respeitam a escolha. GIFs continuam abrindo no visualizador que você já tinha, porque o Photos só mostra o primeiro quadro.

No Photos você pode cortar, endireitar e girar, ajustar luz e cor, aplicar um filtro, desenhar por cima, remover objetos, desfocar ou trocar o fundo e adicionar uma luz. A remoção de objetos, o fundo e as luzes usam modelos de IA que rodam no seu computador: na primeira vez, ele pergunta antes de baixá-los e informa o tamanho. Suas imagens nunca saem dele. *Revert* traz o original de volta mesmo depois de salvar.

*Format* salva como JPEG, PNG, WebP, TIFF ou BMP ao lado do original, que continua como está. No Arquivos, *Convert to* faz o mesmo sem abrir nada, com vários arquivos de uma vez, e também com vídeos (MP4, MOV, MKV, WebM ou só o som em MP3) e áudios (MP3, M4A, WAV, FLAC, OGG). Um vídeo que já serve no formato novo é copiado sem perda de qualidade, em segundos; os outros são codificados de novo, com barra de progresso e botão para cancelar. Áreas transparentes ficam brancas em JPEG e BMP, e de uma imagem animada só o primeiro quadro é convertido.

<p align="center">
  <img src=".github/shots/convert.gif" alt="Três imagens selecionadas e convertidas para JPEG pelo menu do Arquivos" width="100%">
</p>

<p align="center">
  <img src=".github/shots/photos.gif" alt="A colher circulada em uma foto para ser removida, e depois um filtro" width="100%">
</p>

### Chrome

Em PCs de 64 bits (amd64), o Trasluz instala o Google Chrome pelo repositório assinado do Google, define-o como navegador padrão e dá a ele cores parecidas com as do Safari pelo tema GTK, no claro e no escuro. Seus perfis do Chrome não são tocados. O Chrome mantém as próprias formas e botões, então não vira uma cópia do Safari. Em ARM, você continua com o seu navegador.

<p align="center">
  <img src=".github/shots/chrome.gif" alt="Chrome com a página inicial e uma nova aba" width="100%">
</p>

### Barra de captura

<kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> abre uma barra de vidro: capture um retângulo, uma forma livre, uma janela ou a tela, grave, pegue uma cor ou copie o texto de uma imagem. A barra fecha na hora e deixa o resultado na área de transferência e em *Imagens/Capturas de tela* ou *Vídeos/Gravações*.

Ela lembra a última coisa que você fez: abra e aperte <kbd>Enter</kbd> ou <kbd>Espaço</kbd> para repetir. Para marcar uma captura com caneta, marca-texto, linhas, setas, retângulos e elipses, escolha *Draw on it* na notificação ou ligue *Draw after the snip* na barra. Nas opções você define se ela copia e salva.

Se a barra cobrir o que você quer capturar, arraste-a por qualquer parte sem botões; da próxima vez ela abre no lugar de sempre. Ou ligue *Hide the bar until the pointer is near* nas opções: ela deixa só uma pequena alça e volta quando você se aproxima.

<p align="center">
  <img src=".github/shots/snip.gif" alt="Captura de um retângulo: a barra fecha, a notificação oferece desenhar, e uma elipse e uma seta destacam a colher" width="100%">
</p>

### Liquid Glass e ícones

A partir do GNOME 46, abra *Configurações > Aparência* para ligar ou desligar o Liquid Glass nas janelas, no dock, nos menus e nos widgets. Ele mostra o que está de fato atrás, inclusive outras janelas. Escolha *Transparente* ou *Colorido* e ajuste o desfoque (30 por padrão). Em *Ícones e widgets*, escolha *Colorido* para usar uma cor ou seguir a cor de destaque do sistema. O Ubuntu 22.04 mantém a aparência atual.

Em *Aparência*, escolha **MacTahoe** para ter o par de papéis de parede de dia e de noite. O padrão é o Golden Gate. Agenda, Calculadora e outras janelas GTK 4 acompanham os ajustes de vidro mesmo abertas. O Arquivos mantém a lista opaca e usa vidro na barra lateral. Aplicativos que desenham o próprio fundo podem continuar opacos. A Calculadora abre em uma janela básica compacta, a menos que você já tenha salvo um tamanho ou um lançador próprio.

O instalador também ativa [GNOME 4x UI Improvements](https://extensions.gnome.org/extension/4158/gnome-40-ui-improvements/), [Space Bar](https://extensions.gnome.org/extension/5090/space-bar/), [Vitals](https://extensions.gnome.org/extension/1460/vitals/) e [Compiz windows effect](https://extensions.gnome.org/extension/3210/compiz-windows-effect/) nas versões compatíveis. Role sobre os números das áreas de trabalho para alternar entre elas.

<p align="center">
  <img src=".github/shots/glass.gif" alt="Liquid Glass desligado e ligado nas Configurações, e os ícones do dock mudando de cor" width="100%">
</p>

### Terminal

No Arch, o Console ganha o melhor do Windows Terminal. <kbd>F2</kbd> renomeia a aba e <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> abre uma paleta com todos os comandos: cores, painéis ou digitar em todos os painéis de uma vez. As teclas estão em[Uso](#uso).

<p align="center">
  <img src=".github/shots/terminal.gif" alt="Duas abas nomeadas, uma cor escolhida na paleta, três painéis e um comando digitado em todos" width="100%">
</p>

### Janelas e layouts

<kbd>Super</kbd>+<kbd>Z</kbd> oferece metades, terços, quartos e mais; você também pode arrastar uma janela para um lado ou um canto. Leve-a até a borda de cima, sobre o relógio, e os layouts aparecem ali: desça para escolher um ou solte para maximizar. <kbd>Super</kbd>+<kbd>Tab</kbd> espalha todas as janelas sobre o papel de parede, e ao minimizar elas entram no próprio ícone do dock.

## Demonstração

<p align="center">
  <a href="https://eyver.top/trasluz/film/"><img src=".github/shots/film.jpg" alt="O filme do Trasluz" width="100%"></a>
</p>

<sub>32 segundos, em inglês, com som. No [site](https://eyver.top/trasluz/film/) ele tem legendas em nove idiomas.</sub>

## Capturas de tela

<p align="center">
  <img src=".github/shots/desktop.jpg" alt="A área de trabalho com o Trasluz: papel de parede Golden Gate, widgets, barra superior transparente e dock" width="100%">
</p>

<p align="center">
  <img src=".github/shots/desktop.gif" alt="O menu do sistema, a Central de Controle e a mudança do claro para o escuro" width="100%">
</p>

<p align="center">
  <img src=".github/shots/settings.gif" alt="As Configurações passando a área de trabalho do claro para o escuro" width="100%">
</p>

<p align="center">
  <img src=".github/shots/windows.gif" alt="Mission Control: todas as janelas espalhadas sobre o papel de parede" width="100%">
</p>

<p align="center">
  <img src=".github/shots/minimize.gif" alt="Uma janela se recolhendo no ícone do dock e voltando" width="100%">
</p>

## Instalação

Abra um terminal na sua área de trabalho.

<details open>
<summary><b>Arch Linux</b></summary>

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/arch.sh | bash
```

Ele atualiza o sistema, instala Node.js, Python, Obsidian, GitHub CLI e outras ferramentas e depois prepara a área de trabalho. Se quiser só a área de trabalho, use a linha abaixo. O Google Chrome vem do AUR, e o próprio script monta o pacote.

</details>

<details open>
<summary><b>Ubuntu e Debian</b></summary>

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash
```

<p align="center">
  <img src=".github/shots/install.gif" alt="A linha de instalação digitada no terminal e o banner do Trasluz" width="760">
</p>

Ele pede sua senha uma vez, mostra o banner e trabalha sozinho. No final, o computador reinicia em 20 segundos: salve seu trabalho antes ou aperte <kbd>Ctrl</kbd>+<kbd>C</kbd> para reiniciar depois. Se algo falhar, ele diz o quê e não reinicia.

Na primeira vez, ele copia o sistema inteiro com o Timeshift, o que pode levar alguns minutos. Se não houver espaço no disco, ele avisa e segue sem a cópia.

</details>

<details>
<summary><b>Manter o seu navegador</b></summary>

Ele também instala o Google Chrome e o define como navegador padrão. Para manter o seu:

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | MACOS27_SKIP_CHROME=1 bash
```

</details>

<details>
<summary><b>Um Debian 13 recém-instalado</b></summary>

Em um Debian 13 recém-instalado com GNOME, o [guia de configuração do Debian (em espanhol)](DEBIAN-ES.md) também prepara o APT, codecs, o Flathub e aplicativos, e depois roda este mesmo instalador.

</details>

## Uso

| Para… | Faça isto |
| --- | --- |
| **Capturar ou gravar a tela** | <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>, e <kbd>Enter</kbd> para repetir a última ação |
| **Ver o que você copiou** | <kbd>Super</kbd>+<kbd>V</kbd> |
| **Posicionar uma janela** | <kbd>Super</kbd>+<kbd>Z</kbd>, ou arraste-a para um lado ou um canto |
| **Ver todas as janelas** | <kbd>Super</kbd>+<kbd>Tab</kbd> |
| **Editar uma foto** | Clique duas vezes no Arquivos, ou clique com o botão direito e escolha *Edit* |
| **Mudar o formato de imagens, vídeos ou áudios** | Clique com o botão direito no Arquivos e escolha *Convert to* |
| **Mudar o vidro ou os ícones** | *Configurações > Aparência*, a partir do GNOME 46 |
| **Alternar entre claro e escuro** | A chave Estilo escuro na Central de Controle |
| **Remover um widget** | Clique nele com o botão direito |
| **Atualizar** | A linha de[Atualizar](#atualizar) |
| **Desfazer tudo** | A linha de[Voltar atrás](#voltar-atrás) |

<details>
<summary><b>Atalhos</b></summary>

Os do Windows 11. Uma tecla que você já usa em um atalho seu continua sendo sua.

| Teclas | Ação |
|---|---|
| <kbd>Super</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> | Capturar, gravar, copiar texto ou pegar uma cor |
| <kbd>Super</kbd>+<kbd>V</kbd> · <kbd>Super</kbd>+<kbd>Z</kbd> | Histórico da área de transferência · layouts de janelas |
| <kbd>Super</kbd>+<kbd>setas</kbd> | Levar a janela para um lado, maximizar ou restaurar |
| <kbd>Super</kbd>+<kbd>Tab</kbd> · <kbd>Alt</kbd>+<kbd>Tab</kbd> | Todas as janelas · carrossel de janelas |
| <kbd>Super</kbd>+<kbd>L</kbd> | Bloquear a tela |
| <kbd>Super</kbd>+<kbd>D</kbd> ou <kbd>Super</kbd>+<kbd>M</kbd> | Mostrar a área de trabalho |
| <kbd>Super</kbd>+<kbd>E</kbd> · <kbd>Super</kbd>+<kbd>I</kbd> · <kbd>Super</kbd>+<kbd>U</kbd> | Arquivos · Configurações · Acessibilidade |
| <kbd>Super</kbd>+<kbd>R</kbd> · <kbd>Super</kbd>+<kbd>S</kbd> | Executar um comando · pesquisar |
| <kbd>Super</kbd>+<kbd>N</kbd> · <kbd>Super</kbd>+<kbd>A</kbd> | Notificações · ajustes rápidos |
| <kbd>Super</kbd>+<kbd>X</kbd> · <kbd>Super</kbd>+<kbd>.</kbd> | Menu do sistema · emojis, que são copiados |
| <kbd>Super</kbd>+<kbd>1</kbd> a <kbd>9</kbd> | Aplicativo do dock. Com <kbd>Shift</kbd>, uma nova janela dele |
| <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>D</kbd> · <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>F4</kbd> | Nova área de trabalho · fechá-la |
| <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>←</kbd> e <kbd>→</kbd> | Trocar de área de trabalho |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Esc</kbd> · <kbd>Alt</kbd>+<kbd>F4</kbd> | Monitor do sistema · fechar a janela |
| <kbd>Super</kbd>+<kbd>Print Screen</kbd> | A tela inteira em um arquivo |

No 22.04, <kbd>Super</kbd>+<kbd>A</kbd>, <kbd>Super</kbd>+<kbd>X</kbd>, <kbd>Shift</kbd> com um número e <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>F4</kbd> não têm essas ações.

</details>

<details>
<summary><b>Atalhos do terminal</b></summary>

Funcionam no Console, no Arch.

| Teclas | Ação |
|---|---|
| <kbd>F2</kbd> | Renomear a aba, também com clique duplo nela ou no título |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> | Paleta de comandos, com tudo o que está abaixo e mais |
| <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>D</kbd> · <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>+</kbd> · <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>-</kbd> | Dividir o painel · à direita · abaixo |
| <kbd>Alt</kbd>+<kbd>setas</kbd> · <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>setas</kbd> | Ir para outro painel · redimensioná-lo |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>D</kbd> · <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>W</kbd> | Duplicar a aba · fechar o painel |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>K</kbd> · <kbd>F11</kbd> | Limpar · tela cheia |

No `htop`, `btop`, `mc` e `dialog`, que usam o <kbd>F2</kbd>, renomeie com clique duplo. O nome dura enquanto a aba existir.

</details>

<details>
<summary><b>Vidro e ícones pelo terminal</b></summary>

Você também pode testar o vidro transparente e os ícones azuis pelo terminal. O esquema vem com a extensão, por isso o `gsettings` precisa da pasta dela.

```sh
dir=~/.local/share/gnome-shell/extensions/macos27@eyverode/schemas
schema=org.gnome.shell.extensions.macos27
gsettings --schemadir "$dir" set "$schema" liquid-glass true  # true, false
gsettings --schemadir "$dir" set "$schema" glass-style clear  # clear, tinted
gsettings --schemadir "$dir" set "$schema" glass-blur 30      # 0–100
gsettings --schemadir "$dir" set "$schema" icon-style tinted  # default, dark, clear, tinted
gsettings --schemadir "$dir" set "$schema" icon-tint blue     # accent, blue, teal, green, yellow, orange, red, pink, purple, slate
```

</details>

<details>
<summary><b>Opções do tema</b></summary>

Algumas opções do[tema MacTahoe](https://github.com/vinceliuice/MacTahoe-gtk-theme) se excluem entre si, e aí quem decide é o vídeo. Para escolher outra, acrescente depois de `-s --`:

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --shell -i ubuntu -h bigger
```

| Opção | Resultado |
|---|---|
| `--shell -i apple` | Ícone do botão Atividades: `apple`, `ubuntu`, `tux`, `gnome`, `debian`... |
| `--shell -h bigger` | Altura da barra superior: `smaller` ou `bigger` |
| `--shell -sf` | Texto menor na barra e nos menus |
| `--shell -ns` | Menus sem sombra |
| `--round` | Janelas maximizadas mantêm os cantos arredondados |
| `--darker` | Variantes escuras ainda mais escuras |
| `-f` | Cor de destaque fixa |
| `-HD` | Tamanhos para telas de alta definição |

</details>

### Seu celular

1. Instale o KDE Connect no celular, conecte-o à mesma rede do computador e abra o aplicativo.
2. Escolha este computador e toque em *Request pairing*.
3. Aceite no computador, depois de conferir se os dois mostram a mesma chave.

Tudo o que você copia é compartilhado, inclusive senhas. Para evitar, desligue a área de transferência nas configurações do GSConnect, nos ajustes rápidos da barra superior. Se você já tinha o KDE Connect no computador, ele continua e isto não é instalado.

## Atualizar

Esta linha traz a versão mais recente do tema, dos ícones e das extensões, e as novidades do Trasluz:

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --update
```

Quando há uma versão nova, uma notificação oferece executá-la. A área de trabalho procura no máximo uma vez por dia em um arquivo público deste repositório e não envia nada sobre você. Para desligar a notificação:

```sh
gsettings --schemadir ~/.local/share/gnome-shell/extensions/macos27@eyverode/schemas set org.gnome.shell.extensions.macos27 update-notice false
```

O que você mudou é preservado: ajustes, cores, o dock, atalhos, modelos e extensões que você desligou ou removeu, as opções do tema e as preferências do Firefox. Ele não reinstala um Chrome que você removeu nem muda o seu navegador padrão. Se você instalou o Trasluz antes de ele trazer o Chrome, atualizar não o adiciona: rode a linha de instalação, que deixa tudo como no primeiro dia.

### Para quem vem do Bisel

O Bisel agora se chama Trasluz. Rode a linha de atualização acima: ela transforma a sua pasta `~/.bisel` em `~/.trasluz` e dá os nomes novos ao que o Bisel deixou (as extensões, Notes, Photos e o seu dock), para que atualizar e voltar atrás continuem encontrando tudo. Nada se perde.

Se as duas pastas já existirem, ele avisa e não mexe em nenhuma: junte você mesmo.

## Compatibilidade

O projeto traz testes que instalam estas versões do Ubuntu e do Debian em um contêiner limpo, iniciam um GNOME Shell de verdade e conferem as extensões; eles rodam nos pull requests e podem ser iniciados manualmente no[GitHub Actions](.github/workflows/test.yml). As telas de login e de bloqueio e a área de trabalho do Debian rodam em[máquinas virtuais](.github/workflows/iso-vm.yml). Os links baixam direto a imagem oficial (PC de 64 bits):

| Sistema | GNOME | Resultado | Download |
|---|---|---|---|
| Arch Linux | 51 | Tudo | [ISO](https://archlinux.org/download/) |
| 22.04 LTS | 42 | Sem widgets na área de trabalho, cantos arredondados em todos os aplicativos, relógio à direita, menu do sistema, menus de aplicativo, Mission Control, volume no canto nem tela de bloqueio própria. A barra de captura é a do GNOME, a área de transferência só guarda texto, que se cola com <kbd>Ctrl</kbd>+<kbd>V</kbd>, e a roda só rola nos navegadores | [ISO,4,8 GB](https://releases.ubuntu.com/22.04/ubuntu-22.04.5-desktop-amd64.iso) |
| 24.04 LTS | 46 | Tudo, menos os menus de aplicativo e, no Arquivos, o envio para o celular | [ISO,6,3 GB](https://releases.ubuntu.com/24.04/ubuntu-24.04.5.1-desktop-amd64.iso) |
| 25.10 | 49 | Tudo. A Canonical não atualiza mais esta versão | [ISO,5,7 GB](https://releases.ubuntu.com/25.10/ubuntu-25.10-desktop-amd64.iso) |
| 26.04 LTS | 50 | Tudo | [ISO,6,5 GB](https://releases.ubuntu.com/26.04/ubuntu-26.04.1-desktop-amd64.iso) |
| 26.10 | 51 | Tudo | [ISO,6,6 GB](https://releases.ubuntu.com/26.10/ubuntu-26.10-desktop-amd64.iso) |
| Debian 13 | 48 | Tudo | [ISO,0,8 GB](https://cdimage.debian.org/cdimage/release/13.8.0/amd64/iso-cd/debian-13.8.0-amd64-netinst.iso) |

O Debian é o mais leve: a imagem oficial baixa o resto durante a instalação. No instalador, deixe a senha de root vazia para que seu usuário possa usar `sudo`, escolha GNOME e, antes da linha acima, rode `sudo apt install curl`.

É preciso ter a área de trabalho GNOME. No Kubuntu, Xubuntu ou Ubuntu Server, ele para sem mudar nada.

Os menus de um aplicativo vêm dos atalhos de teclado dele. No Ubuntu 22.04 e 24.04 e no Debian 13, um aplicativo já aberto só alterna entre claro e escuro depois de ser fechado e aberto de novo.

## Voltar atrás

Antes de mudar um ajuste, ele salva todos em `~/.trasluz/system/backup-<data>`, junto com a pasta do GTK 4, as permissões do Flatpak e o `user.js` e o `chrome` de cada perfil do Firefox. Para restaurar a cópia mais antiga, a de antes da primeira instalação, feche o Firefox e rode:

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --restore
```

Tudo o que o Trasluz adiciona à sua pasta pessoal fica em uma única pasta oculta, `~/.trasluz`; onde o GNOME precisa disso em outro lugar, há um link. Arquivos que só funcionam no próprio lugar ficam lá: perfis de navegador, permissões do Flatpak, seus modelos de documento, as fontes e, se houver snaps instalados, os ícones. Voltar atrás remove a pasta e os links. Suas notas, suas fotos originais e os ajustes salvos vão para `~/.local/share`.

Seus antigos navegador, editor de texto e visualizador de imagens padrão voltam; o Chrome, com os dados dele, e o VLC continuam instalados.

Ele também restaura a tela de login do Arch, Ubuntu ou Debian e remove o Notes, mas não o que você escreveu nele, os modelos que continuam vazios e as portas que abriu no firewall para o celular. Depois, saia da sessão e entre de novo. Extensões, temas, ícones e pacotes ficam no disco, sem uso.

A tela de login é uma só para o computador inteiro, então os outros usuários também a veem. No Ubuntu 22.04 e 24.04, ela divide o estilo com a área de trabalho, por isso a barra superior e os menus deles também mudam. Quando o Ubuntu atualiza o próprio tema, essa tela volta ao normal: rode a linha de atualização para aplicar o tema outra vez.

No Debian 13, o tema continua depois de uma atualização. Quando o próprio GNOME for atualizado, rode a linha de atualização para refazer a tela com os arquivos novos.

No Arch, nenhum arquivo do GNOME é alterado: o estilo é colocado por cima, só nessa tela, e é refeito sozinho a cada atualização do GNOME Shell.

### O sistema inteiro

Se a área de trabalho não iniciar, ou se você quiser os pacotes como antes também, volte para a cópia feita antes da primeira instalação. Seus arquivos em `/home` ficam como estão. Em um terminal, ou no console de texto que <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>F3</kbd> abre, rode:

```sh
sudo timeshift --restore
```

Escolha a cópia chamada “Before Golden Gate” e aceite as opções propostas. Para apagar as cópias e liberar espaço: `sudo timeshift --delete-all`.

## Compilar a partir do código

Você não precisa disso para instalar o Trasluz: o instalador baixa os programas já compilados. Notes, Photos, a rolagem e as peças para o Arquivos e as Configurações são escritos em Rust; o restante é JavaScript para o GNOME Shell, CSS e Bash.

No Ubuntu 22.04 ou mais recente, com o[toolchain do Rust](https://rustup.rs/):

```sh
sudo apt install build-essential pkg-config libsqlite3-dev libgtk-4-dev libwebkitgtk-6.0-dev
git clone https://github.com/eyverode/trasluz.git
cd trasluz
cargo test --workspace --locked --release
cargo build --release -p macos27-notes -p macos27-photos --locked
```

Os programas ficam em `target/release/`. A compilação completa, a das versões publicadas, é a do[`test/build.sh`](test/build.sh).

## Observações

- É uma semelhança, não o macOS. Menus, janelas e aplicativos continuam sendo os do GNOME.
- O Google Chrome exige amd64. No Arch, ele vem do AUR.
- Notes, Photos e as opções deles no Arquivos estão em inglês, espanhol e chinês.
- As imagens vêm dos testes automáticos. Não houve teste em hardware físico.

## Como contribuir

Algo está estranho na sua área de trabalho?[Abra uma issue](https://github.com/eyverode/trasluz/issues) com o seu sistema, sua versão do GNOME e uma captura. Pull requests são bem-vindos. Como fazer está em[Contributing](CONTRIBUTING.md) (em inglês). Para relatar uma vulnerabilidade, siga a[política de segurança](SECURITY.md): em particular, nunca em uma issue.

## Licença

O Trasluz é distribuído sob a licença[MIT](LICENSE). As mudanças para o GNOME 51 em[`ports/`](ports/gnome-51) mantêm a[GPL-3.0](ports/LICENSE) das respectivas extensões, e as licenças das demais partes estão em[NOTICE.txt](NOTICE.txt).

## Agradecimentos

A aparência é trabalho de outras pessoas, baixado das páginas delas quando você roda o script:[GWfox-T](https://github.com/akkva/GWfox-T), de akkva, para o Firefox (MPL-2.0, com[nosso acréscimo para Linux](firefox/linux.css)), os[macOS 27 cursors](https://github.com/Juwan-Hwang/macOS27-Cursors) reunidos por Juwan-Hwang, cujo desenho é da Apple, o[tema MacTahoe](https://github.com/vinceliuice/MacTahoe-gtk-theme) e os[ícones](https://github.com/vinceliuice/MacTahoe-icon-theme) de vinceliuice, os ícones do macOS 27 reunidos por[ljmng7](https://github.com/ljmng7/macOS27-system-icons) (as camadas, com as quais seu computador desenha os escuros) e[zagnut531](https://github.com/zagnut531/macOS-27-Icons) (os claros), cujo desenho é da Apple, a pasta do[folderify](https://github.com/lgarron/folderify), de lgarron,[Dash2Dock Animated](https://github.com/icedman/dash2dock-lite) e[Search Light](https://github.com/icedman/search-light), de icedman, com[mudanças para o GNOME 51](ports/gnome-51) de nilaymallikk, smolpupperino, juanresendiz813 e HackerShohag, sob a[GPL-3.0](ports/LICENSE) como as duas extensões,[Coverflow Alt-Tab](https://github.com/dsheeler/CoverflowAltTab), de dsheeler,[Kiwi](https://extensions.gnome.org/extension/8276/kiwi-is-not-apple/) e[Kiwi Menu](https://extensions.gnome.org/extension/8697/kiwi-menu/), de Arnis K,[Global Menu](https://github.com/Unmade760/orbit-global-menu), de Unmade,[Clipboard Indicator](https://github.com/Tudmotu/gnome-shell-extension-clipboard-indicator), de Tudmotu,[Tiling Shell](https://github.com/domferr/tilingshell), de domferr,[Rounded Window Corners Reborn](https://github.com/flexagoon/rounded-window-corners), de flexagoon,[GSConnect](https://github.com/GSConnect/gnome-shell-extension-gsconnect), de Andy Holmes,[Timeshift](https://github.com/linuxmint/timeshift), do Linux Mint, a interface do Notes, que vem do[NotesCTL](https://github.com/viticci/notesctl), e os autores de cada extensão. A notificação de atualização, a barra que se adapta ao papel de parede e a ideia do Iridescence surgiram ao ver o[macOS Golden Gate para KDE](https://github.com/lestercorderomurillo/macos-golden-gate-liquid-kde), de lestercorderomurillo; nenhum código ou arte foi copiado. San Francisco é a fonte da Apple e tem licença própria; este repositório não a inclui. Sem vínculo com a Apple ou a Canonical.

O Google Chrome é um software do Google, com termos próprios.

macOS é uma marca da Apple Inc. Este projeto não é afiliado à Apple nem endossado por ela.

## Histórico de estrelas

<a href="https://www.star-history.com/?repos=eyverode%2Ftrasluz&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/trasluz&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/trasluz&type=date&legend=bottom-right" />
   <img alt="Histórico de estrelas" src="https://api.star-history.com/chart?repos=eyverode/trasluz&type=date&legend=bottom-right" />
 </picture>
</a>
