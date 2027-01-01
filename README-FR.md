<div align="center">
  <img src=".github/icon.svg" alt="Trasluz" width="96">
  <h1>Trasluz</h1>
  <p><strong>Votre fond d’écran transparaît partout.</strong></p>
  <p>L’apparence de macOS 27 Golden Gate pour GNOME sur Arch, Ubuntu et Debian : le bureau, Notes, Chrome et les raccourcis du quotidien.</p>
  <p><sub>Anciennement Bisel. <a href="#vous-veniez-de-bisel">Ce qui change pour vous.</a></sub></p>

  <p>
    <a href="https://github.com/eyverode/trasluz/releases/latest"><img src="https://img.shields.io/github/v/release/eyverode/trasluz?style=flat-square&color=8a5fd0" alt="Dernière version"></a>
    <a href="https://github.com/eyverode/trasluz/releases"><img src="https://img.shields.io/github/downloads/eyverode/trasluz/total?style=flat-square&color=8a5fd0" alt="Téléchargements"></a>
    <img src="https://img.shields.io/badge/platform-Arch%20%7C%20Ubuntu%20%7C%20Debian-333?style=flat-square" alt="Plateformes">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/eyverode/trasluz?style=flat-square&color=333" alt="Licence : MIT"></a>
  </p>

  <p>
    <a href="https://eyver.top/trasluz/">Site web</a> ·
    <a href="https://eyver.top/trasluz/#film">Voir le film</a> ·
    <a href="#installation">Installation</a> ·
    <a href="#fonctionnalités">Fonctionnalités</a> ·
    <a href="#utilisation">Utilisation</a> ·
    <a href="#compatibilité">Compatibilité</a> ·
    <a href="#revenir-en-arrière">Revenir en arrière</a> ·
    <a href="https://github.com/eyverode/trasluz/issues">Signaler un problème</a>
  </p>

  <p><sub><a href="README.md">English</a> · <a href="README-ZH.md">简体中文</a> · <a href="README-DE.md">Deutsch</a> · <a href="README-ES.md">Español</a> · français · <a href="README-JA.md">日本語</a> · <a href="README-KO.md">한국어</a> · <a href="README-PT.md">Português</a> · <a href="README-RU.md">Русский</a></sub></p>
</div>

<p align="center">
  <img src=".github/banner-en.webp" alt="Trasluz. Votre fond d’écran transparaît partout : l’apparence de macOS pour Arch, Ubuntu et Debian" width="100%">
</p>

https://github.com/user-attachments/assets/79842950-6ca3-4a97-b748-3645e1483200

## Pourquoi Trasluz

Donner à GNOME l’allure d’un Mac à la main oblige à réunir un thème, des icônes, des pointeurs, des polices et de nombreuses extensions, chacun sur sa propre page et pour sa version de GNOME. Ici, une ligne suffit, et une autre remet tout comme avant.

| | Trasluz | À la main |
| --- | --- | --- |
| Installer | **Une ligne dans le terminal** | Thème, icônes, pointeurs, polices et chaque extension, un par un |
| Votre version de GNOME | **Il retient ce qui fonctionne, de la 42 à la 51** | Vous vérifiez chaque extension |
| Mettre à jour | **Une ligne, et vos réglages personnels restent** | Chaque élément à part |
| Revenir en arrière | **Une ligne, et vos anciens réglages reviennent** | Ce que vous aviez pensé à sauvegarder |
| Notes, retouche photo et barre de capture | **Inclus** | Aucun thème ne les fournit |
| Choisir chaque élément | Des options de thème, et ce que vous retirez ne revient pas | **Tout ce que vous voulez** |

<sub>La première fois, l’installateur copie aussi tout le système avec Timeshift, si le disque a la place. Ce que reçoit chaque système figure dans la section [Compatibilité](#compatibilité).</sub>

## Sommaire

- [Pourquoi Trasluz](#pourquoi-trasluz)
- [Fonctionnalités](#fonctionnalités)
- [Démo](#démo)
- [Captures d’écran](#captures-décran)
- [Installation](#installation)
- [Utilisation](#utilisation)
- [Mise à jour](#mise-à-jour)
- [Compatibilité](#compatibilité)
- [Revenir en arrière](#revenir-en-arrière)
- [Compiler depuis les sources](#compiler-depuis-les-sources)
- [Remarques](#remarques)
- [Contribuer](#contribuer)
- [Licence](#licence)
- [Remerciements](#remerciements)
- [Historique des étoiles](#historique-des-étoiles)

## Fonctionnalités

| Élément | Ce que vous obtenez |
|---|---|
| Apparence | Thème MacTahoe pour le shell et GTK, les icônes et dossiers de macOS 27, clairs et sombres, les pointeurs de macOS 27, SF Pro et SF Mono, et une couleur d’accentuation bleue. Clair et sombre suivent l’interrupteur « Style sombre » et se fondent sur tout l’écran |
| Fond d’écran | Deux créations maison, Golden Gate et Iridescence, chacune en clair et en sombre |
| Firefox | La barre d’outils, les onglets et les menus arrondis de macOS 27, avec les trois boutons de fenêtre à gauche |
| Barre supérieure | Le menu système et les menus de l’application à gauche, l’horloge et les notifications à droite, des menus en verre. Son texte passe au noir sur un fond clair |
| Centre de contrôle | Les réglages rapides disposés comme le Centre de contrôle de macOS. Chaque interrupteur est une seule pastille, entièrement bleue quand il est actif : sa flèche ouvre le menu, le reste l’active ou le désactive |
| Dock | Animé, avec Fichiers, Notes, Chrome, Terminal, Téléchargements, la corbeille et la grille des applications |
| Widgets | Calendrier, horloge, batterie et météo sur le bureau, qui se changent en verre pendant que vous travaillez dans une fenêtre. La météo apparaît dès que GNOME Météo connaît une ville. Faites-les glisser sur l’écran principal : chacun prend la case la plus proche d’une grille et y reste. Un clic droit le retire |
| Icônes du bureau | Les fichiers de votre dossier Bureau et vos disques, à partir du coin supérieur droit. Maintenez le bouton et faites glisser pour en sélectionner plusieurs. Sur Arch, l’installateur ajoute l’extension qui les affiche |
| Applications | Fichiers, Paramètres, le Moniteur système et les autres fenêtres GTK 4 avec les formes et les couleurs de macOS 27 et une barre latérale translucide, en clair et en sombre. Chaque boîte de dialogue, des applications comme du système, est une feuille de verre à boutons en capsule : la réponse principale en bleu, celle qui supprime en rouge. Les préférences du terminal ont un curseur d’opacité. VLC est installé aussi |
| Fenêtres | Boutons à gauche, y compris dans Telegram qui dessine sa propre barre de titre, coins arrondis dans toutes les applications, effet génie à la réduction, Mission Control, un carrousel de fenêtres avec <kbd>Alt</kbd>+<kbd>Tab</kbd> et la recherche avec <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>Espace</kbd> |
| Écran de verrouillage | À partir de GNOME 46, <kbd>Super</kbd>+<kbd>L</kbd> affiche la date et l’heure en haut, votre photo et le mot de passe en bas, sur votre fond d’écran. C’est toujours GNOME qui demande le mot de passe : ni lui ni le délai de verrouillage ne changent |
| Terminal | Sur Arch, Console reçoit le meilleur de Windows Terminal : des onglets avec un nom et une couleur, des volets, une palette de commandes, un clavier pour tous les volets et les onglets fermés qui reviennent. |
| En plus | Historique du presse-papiers, dispositions de fenêtres, liaison avec votre téléphone, défilement avec le bouton de la molette, nouveaux documents depuis Fichiers |
| Habillés aussi | L’écran de connexion, les applications Flatpak, le terminal et le volume en haut à droite ; la barre d’espace prévisualise un fichier. Toutes les variantes du thème sont dans Ajustements |

### Notes

Une application de notes maison, redessinée à la manière de Notes sur macOS. Elle se rouvre là où vous l’aviez laissée, même après un plantage, et ne demande jamais d’enregistrer. Dossiers, étiquettes, listes à cocher, tableaux, images, dessin au stylo, au crayon, au marqueur et à la gomme, recherche, et les fichiers `.txt`, qui s’y ouvrent à la place de l’éditeur de texte du système. Faites glisser n’importe quel espace vide hors de la note pour déplacer la fenêtre. Tout reste sur votre ordinateur.

<p align="center">
  <img src=".github/shots/notes.gif" alt="Deux notes en cours d’écriture, chacune dans son onglet" width="100%">
</p>

### Photos

Les images (JPEG, PNG, WebP, BMP et TIFF) s’ouvrent dans Photos d’un double-clic. Pour préférer une autre visionneuse, choisissez-la avec *Ouvrir avec…* dans Fichiers : les mises à jour respectent ce choix. Les GIF continuent de s’ouvrir dans votre visionneuse habituelle, car Photos n’en affiche que la première image.

Dans Photos, vous pouvez recadrer, redresser et pivoter l’image, régler la lumière et la couleur, ajouter un filtre, dessiner dessus, effacer des objets, flouter ou changer l’arrière-plan, ou ajouter un éclairage. L’effacement d’objets, l’arrière-plan et les éclairages reposent sur des modèles d’IA qui tournent sur votre ordinateur : la première fois, Photos demande avant de les télécharger et indique leur taille. Vos images ne le quittent jamais. *Revert* restaure l’original, même après l’enregistrement.

*Format* l’enregistre en JPEG, PNG, WebP, TIFF ou BMP à côté de l’original, qui reste intact. Dans Fichiers, *Convert to* fait de même sans rien ouvrir, sur plusieurs fichiers à la fois, et aussi sur les vidéos (MP4, MOV, MKV, WebM, ou seulement le son en MP3) et les fichiers audio (MP3, M4A, WAV, FLAC, OGG). Une vidéo déjà compatible avec le nouveau format est copiée sans perte de qualité, en quelques secondes ; les autres sont réencodées, avec une barre de progression et un bouton d’annulation. Les zones transparentes deviennent blanches en JPEG et BMP, et d’une image animée seule la première vue est convertie.

<p align="center">
  <img src=".github/shots/convert.gif" alt="Trois images sélectionnées puis converties en JPEG depuis le menu de Fichiers" width="100%">
</p>

<p align="center">
  <img src=".github/shots/photos.gif" alt="La cuillère entourée sur une photo pour l’effacer, puis un filtre" width="100%">
</p>

### Chrome

Sur les PC 64 bits (amd64), Trasluz installe Google Chrome depuis le dépôt signé de Google, en fait le navigateur par défaut et lui donne des couleurs proches de Safari grâce au thème GTK, en clair comme en sombre. Vos profils Chrome ne sont pas touchés. Chrome garde ses formes et ses boutons : ce ne sera donc pas une copie de Safari. Sur ARM, vous conservez votre navigateur.

<p align="center">
  <img src=".github/shots/chrome.gif" alt="Chrome avec la page de démarrage et un nouvel onglet" width="100%">
</p>

### Barre de capture

<kbd>Super</kbd>+<kbd>Maj</kbd>+<kbd>S</kbd> ouvre une barre de verre : capturez un rectangle, une forme libre, une fenêtre ou l’écran, enregistrez, prélevez une couleur ou copiez le texte d’une image. La barre se ferme aussitôt et dépose le résultat dans le presse-papiers et dans *Images/Captures d’écran* ou *Vidéos/Enregistrements*.

Elle retient votre dernière action : ouvrez-la et appuyez sur <kbd>Entrée</kbd> ou <kbd>Espace</kbd> pour la refaire. Pour annoter une capture au stylo, au surligneur, avec des lignes, des flèches, des rectangles et des ellipses, choisissez *Draw on it* dans la notification, ou activez *Draw after the snip* dans la barre. Les options indiquent si elle copie et enregistre.

Si la barre cache ce que vous voulez capturer, faites-la glisser par une zone sans bouton ; à la prochaine ouverture, elle reprend sa place. Ou activez *Hide the bar until the pointer is near* dans ses options : il ne reste qu’une petite poignée, et la barre revient quand vous approchez.

<p align="center">
  <img src=".github/shots/snip.gif" alt="Capture d’un rectangle : la barre se ferme, la notification propose de dessiner dessus, une ellipse et une flèche désignent la cuillère" width="100%">
</p>

### Liquid Glass et icônes

À partir de GNOME 46, ouvrez *Paramètres > Apparence* pour activer ou désactiver Liquid Glass sur les fenêtres, le dock, les menus et les widgets. Il montre ce qui se trouve réellement derrière, autres fenêtres comprises. Choisissez *Transparent* ou *Teinté* et réglez le flou (30 par défaut). Sous *Icônes et widgets*, choisissez *Teinté* pour prendre une couleur ou suivre la couleur d’accentuation du système. Ubuntu 22.04 garde son apparence actuelle.

Dans *Apparence*, choisissez **MacTahoe** pour la paire de fonds jour et nuit. Golden Gate est le fond par défaut. Agenda, Calculatrice et les autres fenêtres GTK 4 suivent les réglages du verre même ouvertes. Fichiers garde la liste des fichiers opaque et met du verre dans la barre latérale. Les applications qui dessinent leur propre fond peuvent rester opaques. La Calculatrice s’ouvre en petite fenêtre de base, sauf si vous aviez déjà enregistré une taille ou un lanceur personnalisé.

L’installateur active aussi [GNOME 4x UI Improvements](https://extensions.gnome.org/extension/4158/gnome-40-ui-improvements/), [Space Bar](https://extensions.gnome.org/extension/5090/space-bar/), [Vitals](https://extensions.gnome.org/extension/1460/vitals/) et [Compiz windows effect](https://extensions.gnome.org/extension/3210/compiz-windows-effect/) sur les versions prises en charge. Faites défiler la molette sur les numéros des espaces de travail pour changer de bureau.

<p align="center">
  <img src=".github/shots/glass.gif" alt="Liquid Glass désactivé puis activé dans les Paramètres, et les icônes du dock qui changent de couleur" width="100%">
</p>

### Terminal

Sur Arch, Console reçoit le meilleur de Windows Terminal. <kbd>F2</kbd> renomme l’onglet et <kbd>Ctrl</kbd>+<kbd>Maj</kbd>+<kbd>P</kbd> ouvre une palette avec toutes les commandes : couleurs, volets, ou saisie dans tous les volets à la fois. Les touches sont dans la section [Utilisation](#utilisation).

<p align="center">
  <img src=".github/shots/terminal.gif" alt="Deux onglets nommés, une couleur choisie dans la palette, trois volets et une commande tapée dans tous à la fois" width="100%">
</p>

### Fenêtres et dispositions

<kbd>Super</kbd>+<kbd>Z</kbd> propose des moitiés, des tiers, des quarts et plus encore ; vous pouvez aussi faire glisser une fenêtre contre un côté ou dans un coin. Amenez-la au bord supérieur, sur l’horloge, et les dispositions apparaissent : descendez pour en choisir une, ou lâchez pour agrandir. <kbd>Super</kbd>+<kbd>Tab</kbd> étale toutes les fenêtres sur le fond d’écran, et une fenêtre réduite rentre dans son icône du dock.

## Démo

<p align="center">
  <a href="https://eyver.top/trasluz/film/"><img src=".github/shots/film.jpg" alt="Le film de Trasluz" width="100%"></a>
</p>

<sub>32 secondes, en anglais, avec du son. Sur [le site](https://eyver.top/trasluz/film/), il a des sous-titres en neuf langues.</sub>

## Captures d’écran

<p align="center">
  <img src=".github/shots/desktop.jpg" alt="Le bureau avec Trasluz : fond Golden Gate, widgets, barre supérieure transparente et dock" width="100%">
</p>

<p align="center">
  <img src=".github/shots/desktop.gif" alt="Le menu système, le Centre de contrôle et le passage du clair au sombre" width="100%">
</p>

<p align="center">
  <img src=".github/shots/settings.gif" alt="Les Paramètres font passer le bureau du clair au sombre" width="100%">
</p>

<p align="center">
  <img src=".github/shots/windows.gif" alt="Mission Control : toutes les fenêtres étalées sur le fond d’écran" width="100%">
</p>

<p align="center">
  <img src=".github/shots/minimize.gif" alt="Une fenêtre se replie dans son icône du dock, puis revient" width="100%">
</p>

## Installation

Ouvrez un terminal sur votre bureau.

<details open>
<summary><b>Arch Linux</b></summary>

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/arch.sh | bash
```

Le script met le système à jour, installe Node.js, Python, Obsidian, GitHub CLI et d’autres outils, puis prépare le bureau. Pour le bureau seul, utilisez la ligne ci-dessous. Google Chrome vient de l’AUR, et le script construit lui-même son paquet.

</details>

<details open>
<summary><b>Ubuntu et Debian</b></summary>

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash
```

<p align="center">
  <img src=".github/shots/install.gif" alt="La ligne d’installation tapée dans le terminal, puis la bannière de Trasluz" width="760">
</p>

Le script demande votre mot de passe une seule fois, affiche sa bannière et travaille seul. À la fin, l’ordinateur redémarre au bout de 20 secondes : enregistrez d’abord votre travail, ou appuyez sur <kbd>Ctrl</kbd>+<kbd>C</kbd> pour redémarrer plus tard. En cas d’échec, il dit ce qui a échoué et ne redémarre pas.

La première fois, il copie tout le système avec Timeshift, ce qui peut prendre plusieurs minutes. Si le disque manque de place, il le dit et continue sans la copie.

</details>

<details>
<summary><b>Garder votre navigateur</b></summary>

Le script installe aussi Google Chrome et en fait le navigateur par défaut. Pour garder le vôtre :

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | MACOS27_SKIP_CHROME=1 bash
```

</details>

<details>
<summary><b>Une Debian 13 neuve</b></summary>

Sur une Debian 13 neuve avec GNOME, le [guide de configuration Debian (en espagnol)](DEBIAN-ES.md) prépare aussi APT, les codecs, Flathub et des applications, puis lance ce même installateur.

</details>

## Utilisation

| Pour… | Faites ceci |
| --- | --- |
| **Capturer ou filmer l’écran** | <kbd>Super</kbd>+<kbd>Maj</kbd>+<kbd>S</kbd>, puis <kbd>Entrée</kbd> pour refaire la dernière action |
| **Voir ce que vous avez copié** | <kbd>Super</kbd>+<kbd>V</kbd> |
| **Placer une fenêtre** | <kbd>Super</kbd>+<kbd>Z</kbd>, ou faites-la glisser contre un côté ou dans un coin |
| **Voir toutes les fenêtres** | <kbd>Super</kbd>+<kbd>Tab</kbd> |
| **Retoucher une photo** | Double-cliquez dessus dans Fichiers, ou clic droit puis *Edit* |
| **Changer le format d’images, de vidéos ou de sons** | Clic droit dans Fichiers, puis *Convert to* |
| **Changer le verre ou les icônes** | *Paramètres > Apparence*, à partir de GNOME 46 |
| **Passer du clair au sombre** | L’interrupteur « Style sombre » du Centre de contrôle |
| **Retirer un widget** | Clic droit dessus |
| **Mise à jour** | La ligne de la section [Mise à jour](#mise-à-jour) |
| **Tout annuler** | La ligne de la section [Revenir en arrière](#revenir-en-arrière) |

<details>
<summary><b>Raccourcis</b></summary>

Ceux de Windows 11. Une touche que vous utilisez déjà dans un raccourci à vous reste à vous.

| Touches | Action |
|---|---|
| <kbd>Super</kbd>+<kbd>Maj</kbd>+<kbd>S</kbd> | Capturer, filmer, copier du texte ou prélever une couleur |
| <kbd>Super</kbd>+<kbd>V</kbd> · <kbd>Super</kbd>+<kbd>Z</kbd> | Historique du presse-papiers · dispositions de fenêtres |
| <kbd>Super</kbd>+<kbd>flèches</kbd> | Placer la fenêtre sur un côté, l’agrandir ou la restaurer |
| <kbd>Super</kbd>+<kbd>Tab</kbd> · <kbd>Alt</kbd>+<kbd>Tab</kbd> | Toutes les fenêtres · carrousel de fenêtres |
| <kbd>Super</kbd>+<kbd>L</kbd> | Verrouiller l’écran |
| <kbd>Super</kbd>+<kbd>D</kbd> ou <kbd>Super</kbd>+<kbd>M</kbd> | Afficher le bureau |
| <kbd>Super</kbd>+<kbd>E</kbd> · <kbd>Super</kbd>+<kbd>I</kbd> · <kbd>Super</kbd>+<kbd>U</kbd> | Fichiers · Paramètres · Accessibilité |
| <kbd>Super</kbd>+<kbd>R</kbd> · <kbd>Super</kbd>+<kbd>S</kbd> | Exécuter une commande · rechercher |
| <kbd>Super</kbd>+<kbd>N</kbd> · <kbd>Super</kbd>+<kbd>A</kbd> | Notifications · réglages rapides |
| <kbd>Super</kbd>+<kbd>X</kbd> · <kbd>Super</kbd>+<kbd>.</kbd> | Menu système · emojis, qui sont copiés |
| <kbd>Super</kbd>+<kbd>1</kbd> à <kbd>9</kbd> | Application du dock. Avec <kbd>Maj</kbd>, une nouvelle fenêtre |
| <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>D</kbd> · <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>F4</kbd> | Nouveau bureau · le fermer |
| <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>←</kbd> et <kbd>→</kbd> | Changer de bureau |
| <kbd>Ctrl</kbd>+<kbd>Maj</kbd>+<kbd>Esc</kbd> · <kbd>Alt</kbd>+<kbd>F4</kbd> | Moniteur système · fermer la fenêtre |
| <kbd>Super</kbd>+<kbd>Impr. écran</kbd> | Tout l’écran dans un fichier |

Sur 22.04, <kbd>Super</kbd>+<kbd>A</kbd>, <kbd>Super</kbd>+<kbd>X</kbd>, <kbd>Maj</kbd> avec un chiffre et <kbd>Ctrl</kbd>+<kbd>Super</kbd>+<kbd>F4</kbd> n’ont pas ces actions.

</details>

<details>
<summary><b>Raccourcis du terminal</b></summary>

Ils fonctionnent dans Console, sur Arch.

| Touches | Action |
|---|---|
| <kbd>F2</kbd> | Renommer l’onglet, aussi par un double-clic sur lui ou sur le titre |
| <kbd>Ctrl</kbd>+<kbd>Maj</kbd>+<kbd>P</kbd> | Palette de commandes, avec tout ce qui suit et davantage |
| <kbd>Alt</kbd>+<kbd>Maj</kbd>+<kbd>D</kbd> · <kbd>Alt</kbd>+<kbd>Maj</kbd>+<kbd>+</kbd> · <kbd>Alt</kbd>+<kbd>Maj</kbd>+<kbd>-</kbd> | Diviser le volet · vers la droite · vers le bas |
| <kbd>Alt</kbd>+<kbd>flèches</kbd> · <kbd>Alt</kbd>+<kbd>Maj</kbd>+<kbd>flèches</kbd> | Aller à un autre volet · le redimensionner |
| <kbd>Ctrl</kbd>+<kbd>Maj</kbd>+<kbd>D</kbd> · <kbd>Ctrl</kbd>+<kbd>Maj</kbd>+<kbd>W</kbd> | Dupliquer l’onglet · fermer le volet |
| <kbd>Ctrl</kbd>+<kbd>Maj</kbd>+<kbd>K</kbd> · <kbd>F11</kbd> | Effacer · plein écran |

Dans `htop`, `btop`, `mc` et `dialog`, qui utilisent eux-mêmes <kbd>F2</kbd>, renommez par double-clic. Un nom dure aussi longtemps que son onglet.

</details>

<details>
<summary><b>Verre et icônes depuis un terminal</b></summary>

Vous pouvez aussi essayer le verre transparent et les icônes bleues depuis un terminal. Le schéma est fourni avec l’extension : il faut donc indiquer son dossier à `gsettings`.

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
<summary><b>Options du thème</b></summary>

Certaines options du [thème MacTahoe](https://github.com/vinceliuice/MacTahoe-gtk-theme) s’excluent entre elles, et c’est la vidéo qui tranche. Pour en choisir une autre, ajoutez-la après `-s --` :

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --shell -i ubuntu -h bigger
```

| Option | Résultat |
|---|---|
| `--shell -i apple` | Icône du bouton Activités : `apple`, `ubuntu`, `tux`, `gnome`, `debian`... |
| `--shell -h bigger` | Hauteur de la barre supérieure : `smaller` ou `bigger` |
| `--shell -sf` | Texte plus petit dans la barre et les menus |
| `--shell -ns` | Menus sans ombre |
| `--round` | Les fenêtres agrandies gardent leurs coins arrondis |
| `--darker` | Variantes sombres encore plus sombres |
| `-f` | Couleur d’accentuation fixe |
| `-HD` | Dimensions pour les écrans haute définition |

</details>

### Votre téléphone

1. Installez KDE Connect sur le téléphone, connectez-le au même réseau que l’ordinateur et ouvrez l’application.
2. Choisissez cet ordinateur et touchez *Request pairing*.
3. Acceptez sur l’ordinateur, après avoir vérifié que les deux affichent la même clé.

Tout ce que vous copiez est partagé, mots de passe compris. Pour l’éviter, désactivez le presse-papiers dans les réglages de GSConnect, parmi les réglages rapides de la barre supérieure. Si KDE Connect était déjà sur l’ordinateur, il reste en place et ceci n’est pas installé.

## Mise à jour

Cette ligne apporte la dernière version du thème, des icônes et des extensions, ainsi que les nouveautés de Trasluz :

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --update
```

Quand une nouvelle version sort, une notification propose de la lancer. Le bureau la recherche au plus une fois par jour dans un fichier public de ce dépôt et n’envoie rien sur vous. Pour désactiver la notification :

```sh
gsettings --schemadir ~/.local/share/gnome-shell/extensions/macos27@eyverode/schemas set org.gnome.shell.extensions.macos27 update-notice false
```

Vos changements sont conservés : réglages, couleurs, dock, raccourcis, modèles et extensions que vous avez désactivés ou supprimés, options du thème et préférences de Firefox. Un Chrome que vous avez désinstallé n’est pas réinstallé, et votre navigateur par défaut ne change pas. Si vous avez installé Trasluz avant qu’il n’apporte Chrome, la mise à jour ne l’ajoute pas : lancez la ligne d’installation, qui remet tout comme au premier jour.

### Vous veniez de Bisel

Bisel s’appelle désormais Trasluz. Lancez la ligne de mise à jour ci-dessus : elle transforme votre dossier `~/.bisel` en `~/.trasluz` et donne leurs nouveaux noms à ce que Bisel a laissé (les extensions, Notes, Photos et votre dock), pour que la mise à jour et le retour en arrière le retrouvent. Rien n’est perdu.

Si les deux dossiers existent déjà, le script le signale et ne touche à aucun des deux : réunissez-les vous-même.

## Compatibilité

Le projet contient des tests qui installent ces versions d’Ubuntu et de Debian dans un conteneur vierge, démarrent un vrai GNOME Shell et vérifient les extensions ; ils tournent à chaque pull request et peuvent être lancés à la main dans [GitHub Actions](.github/workflows/test.yml). Les écrans de connexion et de verrouillage ainsi que le bureau de Debian s’exécutent dans des [machines virtuelles](.github/workflows/iso-vm.yml). Les liens téléchargent directement l’image officielle (PC 64 bits) :

| Système | GNOME | Résultat | Téléchargement |
|---|---|---|---|
| Arch Linux | 51 | Tout | [ISO](https://archlinux.org/download/) |
| 22.04 LTS | 42 | Pas de widgets de bureau, de coins arrondis dans toutes les applications, d’horloge à droite, de menu système, de menus d’application, de Mission Control, de volume dans le coin ni d’écran de verrouillage propre. La barre de capture est celle de GNOME, le presse-papiers ne garde que le texte, à coller avec <kbd>Ctrl</kbd>+<kbd>V</kbd>, et la molette ne fait défiler que dans les navigateurs | [ISO, 4,8 Go](https://releases.ubuntu.com/22.04/ubuntu-22.04.5-desktop-amd64.iso) |
| 24.04 LTS | 46 | Tout sauf les menus d’application et, dans Fichiers, l’envoi au téléphone | [ISO, 6,3 Go](https://releases.ubuntu.com/24.04/ubuntu-24.04.5.1-desktop-amd64.iso) |
| 25.10 | 49 | Tout. Canonical ne met plus cette version à jour | [ISO, 5,7 Go](https://releases.ubuntu.com/25.10/ubuntu-25.10-desktop-amd64.iso) |
| 26.04 LTS | 50 | Tout | [ISO, 6,5 Go](https://releases.ubuntu.com/26.04/ubuntu-26.04.1-desktop-amd64.iso) |
| 26.10 | 51 | Tout | [ISO, 6,6 Go](https://releases.ubuntu.com/26.10/ubuntu-26.10-desktop-amd64.iso) |
| Debian 13 | 48 | Tout | [ISO, 0,8 Go](https://cdimage.debian.org/cdimage/release/13.8.0/amd64/iso-cd/debian-13.8.0-amd64-netinst.iso) |

Debian est la plus légère : son image officielle télécharge le reste pendant l’installation. Dans l’installateur, laissez le mot de passe root vide pour que votre utilisateur puisse se servir de `sudo`, choisissez GNOME et, avant la ligne ci-dessus, lancez `sudo apt install curl`.

Le bureau GNOME est nécessaire. Sur Kubuntu, Xubuntu ou Ubuntu Server, le script s’arrête sans rien modifier.

Les menus d’une application viennent de ses raccourcis clavier. Sur Ubuntu 22.04 et 24.04 et sur Debian 13, une application déjà ouverte ne passe du clair au sombre qu’une fois fermée puis rouverte.

## Revenir en arrière

Avant de modifier un réglage, le script les enregistre tous dans `~/.trasluz/system/backup-<date>`, avec votre dossier GTK 4, vos autorisations Flatpak ainsi que le `user.js` et le dossier `chrome` de chaque profil Firefox. Pour restaurer la copie la plus ancienne, celle d’avant la première installation, fermez Firefox et lancez :

```sh
curl -fsSL https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh | bash -s -- --restore
```

Tout ce que Trasluz ajoute à votre dossier personnel tient dans un seul dossier caché, `~/.trasluz` ; là où GNOME en a besoin ailleurs, il y a un lien. Les fichiers qui ne fonctionnent qu’à leur emplacement y restent : profils de navigateur, autorisations Flatpak, vos modèles de documents, les polices et, si des snaps sont installés, les icônes. Le retour en arrière supprime le dossier et ses liens. Vos notes, vos photos originales et les réglages enregistrés vont dans `~/.local/share`.

Vos anciens navigateur, éditeur de texte et visionneuse d’images par défaut reviennent ; Chrome, avec ses données, et VLC restent installés.

Le script rétablit aussi l’écran de connexion d’Arch, d’Ubuntu ou de Debian et supprime Notes, mais pas ce que vous y avez écrit, ni les modèles encore vides, ni les ports ouverts dans le pare-feu pour le téléphone. Déconnectez-vous ensuite puis reconnectez-vous. Les extensions, thèmes, icônes et paquets restent sur le disque, inutilisés.

L’écran de connexion est commun à tout l’ordinateur : les autres utilisateurs le voient donc aussi. Sur Ubuntu 22.04 et 24.04, il partage son style avec le bureau, si bien que leur barre supérieure et leurs menus changent également. Quand Ubuntu met à jour son propre thème, cet écran redevient normal : lancez la ligne de mise à jour pour l’habiller à nouveau.

Sur Debian 13, il reste habillé après une mise à jour. Quand GNOME lui-même est mis à jour, lancez la ligne de mise à jour pour reconstruire cet écran avec ses nouveaux fichiers.

Sur Arch, aucun fichier de GNOME n’est modifié : le style est posé par-dessus, sur cet écran seulement, et il est refait automatiquement à chaque mise à jour de GNOME Shell.

### Le système entier

Si le bureau ne démarre pas, ou si vous voulez aussi retrouver les paquets d’avant, revenez à la copie faite avant la première installation. Vos fichiers dans `/home` restent tels qu’ils sont. Dans un terminal, ou dans la console texte ouverte par <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>F3</kbd>, lancez :

```sh
sudo timeshift --restore
```

Choisissez la copie nommée « Before Golden Gate » et acceptez les options proposées. Pour supprimer les copies et libérer leur espace : `sudo timeshift --delete-all`.

## Compiler depuis les sources

Vous n’en avez pas besoin pour installer Trasluz : l’installateur télécharge les programmes déjà compilés. Notes, Photos, le défilement et les modules pour Fichiers et Paramètres sont écrits en Rust ; le reste est du JavaScript pour GNOME Shell, du CSS et du Bash.

Sur Ubuntu 22.04 ou plus récent, avec la [chaîne d’outils Rust](https://rustup.rs/) :

```sh
sudo apt install build-essential pkg-config libsqlite3-dev libgtk-4-dev libwebkitgtk-6.0-dev
git clone https://github.com/eyverode/trasluz.git
cd trasluz
cargo test --workspace --locked --release
cargo build --release -p macos27-notes -p macos27-photos --locked
```

Les programmes se trouvent dans `target/release/`. La compilation complète, celle des versions publiées, est [`test/build.sh`](test/build.sh).

## Remarques

- C’est une ressemblance, pas macOS. Les menus, les fenêtres et les applications restent ceux de GNOME.
- Google Chrome exige amd64. Sur Arch, il vient de l’AUR.
- Notes, Photos et leurs entrées dans Fichiers existent en anglais, en espagnol et en chinois.
- Les images proviennent des tests automatiques. Aucun essai n’a été fait sur du matériel physique.

## Contribuer

Quelque chose s’affiche mal sur votre bureau ? [Ouvrez une issue](https://github.com/eyverode/trasluz/issues) en indiquant votre système, votre version de GNOME et en joignant une image. Les pull requests sont les bienvenues. La marche à suivre est dans [Contributing](CONTRIBUTING.md) (en anglais). Pour signaler une vulnérabilité, suivez la [politique de sécurité](SECURITY.md) : en privé, jamais dans une issue.

## Licence

Trasluz est distribué sous licence [MIT](LICENSE). Les modifications pour GNOME 51 dans [`ports/`](ports/gnome-51) conservent la [GPL-3.0](ports/LICENSE) de leurs extensions, et les licences des autres composants figurent dans [NOTICE.txt](NOTICE.txt).

## Remerciements

L’apparence est l’œuvre d’autres personnes, téléchargée depuis leurs propres pages quand vous lancez le script : [GWfox-T](https://github.com/akkva/GWfox-T) d’akkva pour Firefox (MPL-2.0, avec [notre ajout pour Linux](firefox/linux.css)), les [macOS 27 cursors](https://github.com/Juwan-Hwang/macOS27-Cursors) réunis par Juwan-Hwang, dont le dessin est d’Apple, le [thème MacTahoe](https://github.com/vinceliuice/MacTahoe-gtk-theme) et les [icônes](https://github.com/vinceliuice/MacTahoe-icon-theme) de vinceliuice, les icônes de macOS 27 réunies par [ljmng7](https://github.com/ljmng7/macOS27-system-icons) (leurs calques, à partir desquels votre ordinateur dessine les sombres) et [zagnut531](https://github.com/zagnut531/macOS-27-Icons) (les claires), dont le dessin est d’Apple, le dossier de [folderify](https://github.com/lgarron/folderify) de lgarron, [Dash2Dock Animated](https://github.com/icedman/dash2dock-lite) et [Search Light](https://github.com/icedman/search-light) d’icedman, avec des [modifications pour GNOME 51](ports/gnome-51) de nilaymallikk, smolpupperino, juanresendiz813 et HackerShohag, sous la [GPL-3.0](ports/LICENSE) comme les deux extensions, [Coverflow Alt-Tab](https://github.com/dsheeler/CoverflowAltTab) de dsheeler, [Kiwi](https://extensions.gnome.org/extension/8276/kiwi-is-not-apple/) et [Kiwi Menu](https://extensions.gnome.org/extension/8697/kiwi-menu/) d’Arnis K, [Global Menu](https://github.com/Unmade760/orbit-global-menu) d’Unmade, [Clipboard Indicator](https://github.com/Tudmotu/gnome-shell-extension-clipboard-indicator) de Tudmotu, [Tiling Shell](https://github.com/domferr/tilingshell) de domferr, [Rounded Window Corners Reborn](https://github.com/flexagoon/rounded-window-corners) de flexagoon, [GSConnect](https://github.com/GSConnect/gnome-shell-extension-gsconnect) d’Andy Holmes, [Timeshift](https://github.com/linuxmint/timeshift) de Linux Mint, l’interface de Notes, issue de [NotesCTL](https://github.com/viticci/notesctl), et les auteurs de chaque extension. La notification de mise à jour, la barre qui s’adapte au fond d’écran et l’idée d’Iridescence viennent de [macOS Golden Gate pour KDE](https://github.com/lestercorderomurillo/macos-golden-gate-liquid-kde) de lestercorderomurillo ; aucun code ni visuel n’en a été repris. San Francisco est la police d’Apple et possède sa propre licence ; ce dépôt ne l’inclut pas. Sans lien avec Apple ni Canonical.

Google Chrome est un logiciel de Google, soumis à ses propres conditions.

macOS est une marque d’Apple Inc. Ce projet n’est ni affilié à Apple ni approuvé par Apple.

## Historique des étoiles

<a href="https://www.star-history.com/?repos=eyverode%2Ftrasluz&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=eyverode/trasluz&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=eyverode/trasluz&type=date&legend=bottom-right" />
   <img alt="Historique des étoiles" src="https://api.star-history.com/chart?repos=eyverode/trasluz&type=date&legend=bottom-right" />
 </picture>
</a>
