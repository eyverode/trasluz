// Writes docs/ (English, and Spanish in es/) from the texts below: node site/build.mjs
// docs/ is a worktree of the branch gh-pages, with the films: the installer clones main and must not download them.
// First time: git worktree add docs gh-pages. Publish: commit and push inside docs/
import { cpSync, existsSync, mkdirSync, writeFileSync } from 'node:fs';
const root = new URL('..', import.meta.url), at = p => new URL(p, root);
const REPO = 'https://github.com/eyverode/trasluz', SITE = 'https://eyver.top/trasluz/', RAW = 'https://raw.githubusercontent.com/eyverode/trasluz/main/install.sh';
const RUN = `curl -fsSL ${RAW.replace(/\/(?=[a-z])/g, '/<wbr>')}`, LINE = `${RUN} | <b>bash</b>`, BACK = `${RUN} | bash -s -- <b>--restore</b>`;
const EXT = 'https://discourse.gnome.org/t/gnome-shell-breaks-catastrophically-every-few-months/8124', ZOR = 'https://forum.zorin.com/t/messed-with-the-theme/39113', ACT = 'https://forum.zorin.com/t/installing-the-whitesur-gtk-theme-has-replaced-the-activities-icon-of-the-default-zorin-themes/27479';
const SHOTS = ['windows', 'dock', 'menus', 'photos', 'snip', 'notes'], SYS = ['arch', 'u26', 'u2510', 'u24', 'u22', 'deb'];
const CLEAR = { arch: 0, u26: 0, u2510: 0, u24: 5, u22: 16, deb: 0 }; // pixels of blur: the clearer the glass, the more of it works
const VTT = [['en', 'English'], ['zh', '简体中文'], ['de', 'Deutsch'], ['es', 'Español'], ['fr', 'Français'], ['ja', '日本語'], ['ko', '한국어'], ['pt', 'Português'], ['ru', 'Русский']];
const BASE = '/trasluz/', IDS = ['look', 'film', 'changes', 'system', 'back', 'install'];
const ROUTES = { en: IDS, es: ['mira', 'video', 'cambios', 'sistema', 'volver', 'instalar'] }; // one folder for each section, so that the address is clean and reloads

const T = {
  en: {
    desc: 'One line in the terminal gives GNOME on Arch, Ubuntu and Debian the look of macOS 27. Another line brings your old desktop back.',
    skip: 'Skip to content', nav: ['Look', 'Film', 'What changes', 'Your system', 'Go back', 'Install'], code: 'Code', other: 'Español', menu: 'Menu', mute: 'Mute the sounds of the page',
    h1: 'Your wallpaper shows through everything.', lead: 'One line in the terminal gives GNOME the look of macOS 27, on Arch, Ubuntu or Debian.', pane: 'Sheet of glass. Move it with the arrow keys', hint: 'Drag the glass',
    copy: 'Copy', done: 'Copied', free: 'Free, with its code in the open. It asks for your password once.',
    lookH: 'Look through it', lookP: 'This is Ubuntu 26.10, freshly installed. Through the glass, the same computer with Trasluz: windows, dock, menus, icons, pointers and fonts. Both captures are real.', before: 'Ubuntu 26.10, freshly installed', after: 'The same computer with Trasluz', whole: 'See it whole', part: 'Back to the glass',
    filmH: 'Watch it happen', filmA: 'Film: Trasluz changes a Linux desktop and brings it back',
    fearH: 'Theming GNOME has a bad name', fears: [
      ['“every time GNOME updates to a new version, basically all extensions break catastrophically”', EXT, 'A thread in the GNOME forum', 'Trasluz knows which extensions work <b>from GNOME 42 to 51</b> and installs only those. After an update of your system, the same line adjusts it to the new version.'],
      ['“I uninstalled them and returned to the default settings, but now there are weird colors and other issues.”', ZOR, 'A thread in the Zorin forum', 'Before it changes anything, Trasluz <b>saves your settings</b>. If the disk has room, it copies the whole system too.'],
      ['Removing a macOS theme left the apple icon behind', ACT, 'Summary of another Zorin thread, solved in the end', 'Going back returns the bar, the icons, the login screen and your default applications. <a href="/trasluz/back/">What stays on the disk</a> is written below.']],
    whatH: 'Look closer', parts: {
      windows: ['Windows', 'Super and Tab spreads your windows over the wallpaper. They keep their buttons on the left and round corners in every application.'],
      dock: ['Dock', 'A window folds into its icon when you minimize it, and comes back out of it.'],
      menus: ['Menus', 'System menu on the left, Control Center on the right, both of glass. One switch turns the whole screen from light to dark.'],
      photos: ['Photos', 'Circle something in a picture and it goes away. The AI model runs on your computer: the first time it asks before downloading it. The wait is cut in this recording.'],
      snip: ['Snips', 'A glass bar to snip, record, pick a colour or copy the text of an image. Then you can draw on it.'],
      notes: ['Notes', 'An application of its own, with folders, checklists and drawing. It never asks to save.'] },
    sysH: 'Will it work on yours?', sysP: 'It depends on your version of GNOME, so here is the answer for each one. It needs the GNOME desktop: on Kubuntu, Xubuntu or Ubuntu Server it stops without changing anything.', sysL: 'My computer has', clear: 'The clearer the glass, the more of it works.',
    systems: {
      arch: ['Arch', 'Everything works', 'With GNOME 51. The terminal also gets tabs with a name and a colour, panes and a command palette.', 'Google Chrome comes from the AUR, and the installer builds its package.'],
      u26: ['Ubuntu 26.04 or 26.10', 'Everything works', 'With GNOME 50 and 51.', 'Liquid Glass can be turned on and off in Settings, with the blur you want.'],
      u2510: ['Ubuntu 25.10', 'Everything works', 'With GNOME 49.', 'Canonical no longer updates this version of Ubuntu, so think about moving to 26.04.'],
      u24: ['Ubuntu 24.04', 'Almost everything', 'With GNOME 46. The menus of each application are missing from the top bar and, in Files, so is <i>Send to phone</i>.', 'An application that is open changes between light and dark when you close it and open it again.'],
      u22: ['Ubuntu 22.04', 'The look, with fewer parts', 'With GNOME 42 there are no desktop widgets, Mission Control, system menu, application menus or Liquid Glass, and corners are not rounded in every application.', 'The snipping bar is the one of GNOME. If you can, move to 24.04 first.'],
      deb: ['Debian 13', 'Everything works', 'With GNOME 48. If it says that curl is missing, run <code>sudo apt install curl</code> first.', 'An application that is open changes between light and dark when you close it and open it again.'] },
    backH: 'And if it’s not for you?', backP: 'Close Firefox and run the other line. Then log out and back in.', two: [['What comes back', 'Your settings from before the first install, the top bar, the icons, the login screen, and your browser, text editor and picture viewer. Your notes and original photos are kept.'], ['What stays', 'Google Chrome with its data and VLC stay installed. The extensions, themes, icons and packages stay on the disk, unused.']],
    endH: 'Let the light in', steps: [['Paste the line', 'It asks for your password once and works on its own.'], ['Let it finish', 'The first time it copies the whole system, which can take several minutes.'], ['It restarts', 'You have 20 seconds to save your work, or Ctrl and C to do it later.']],
    chrome: 'It also installs Google Chrome and makes it your default browser. <a href="https://github.com/eyverode/trasluz#installation">How to keep yours</a>.',
    foot: ['Code', 'Problems and ideas', 'License', 'Notices'],
    credits: 'The theme is based on MacTahoe, by <a href="https://github.com/vinceliuice">vinceliuice</a>. The icons and folders of macOS 27 are Apple’s: they are not in the repository, and each computer downloads them when installing. Trasluz is not affiliated with Apple, Google or Canonical.',
    music: 'Music of the film: “<a href="https://freemusicarchive.org/music/beat-mekanik/single/touch-of-funk/">Touch of Funk</a>” by Beat Mekanik, <a href="https://creativecommons.org/licenses/by/4.0/">CC BY 4.0</a>, shortened and mixed with sound effects. The voice is AI-generated.', by: 'Made by <a href="https://eyver.top/">eyverode</a>',
  },
  es: {
    desc: 'Una línea en la terminal da a GNOME el aspecto de macOS 27 en Arch, Ubuntu y Debian. Otra línea te devuelve tu escritorio.',
    skip: 'Ir al contenido', nav: ['Mira', 'Video', 'Qué cambia', 'Tu sistema', 'Volver atrás', 'Instalar'], code: 'Código', other: 'English', menu: 'Menú', mute: 'Silenciar los sonidos de la página',
    h1: 'Tu fondo se ve a través de todo.', lead: 'Una línea en la terminal da a GNOME el aspecto de macOS 27, en Arch, Ubuntu o Debian.', pane: 'Hoja de vidrio. Muévela con las flechas', hint: 'Arrastra el vidrio',
    copy: 'Copiar', done: 'Copiada', free: 'Gratis y con el código abierto. Pide tu contraseña una sola vez.',
    lookH: 'Míralo al trasluz', lookP: 'Esto es Ubuntu 26.10 recién instalado. A través del vidrio, el mismo equipo con Trasluz: ventanas, dock, menús, iconos, punteros y letra. Las dos capturas son reales.', before: 'Ubuntu 26.10 recién instalado', after: 'El mismo equipo con Trasluz', whole: 'Verlo entero', part: 'Volver al vidrio',
    filmH: 'Mira cómo pasa', filmA: 'Video: Trasluz cambia un escritorio de Linux y lo devuelve',
    fearH: 'Cambiar el tema de GNOME tiene mala fama', fears: [
      ['«cada vez que GNOME pasa a una versión nueva, prácticamente todas las extensiones se rompen de forma catastrófica»', EXT, 'Un hilo del foro de GNOME, traducido', 'Trasluz sabe qué extensiones funcionan <b>de GNOME 42 a 51</b> e instala solo esas. Si actualizas el sistema, la misma línea lo ajusta a la versión nueva.'],
      ['«Los desinstalé y volví a los ajustes de fábrica, pero ahora hay colores raros y otros problemas.»', ZOR, 'Un hilo del foro de Zorin, traducido', 'Antes de cambiar nada, Trasluz <b>guarda tus ajustes</b>. Si cabe en el disco, copia también el sistema entero.'],
      ['Al quitar un tema de macOS, el icono de la manzana se quedó', ACT, 'Resumen de otro hilo de Zorin, resuelto al final', 'Al volver atrás regresan la barra, los iconos, la pantalla de inicio de sesión y tus programas predeterminados. <a href="/trasluz/es/volver/">Lo que se queda en el disco</a> está escrito más abajo.']],
    whatH: 'Míralo de cerca', parts: {
      windows: ['Ventanas', 'Super y Tab reparte tus ventanas sobre el fondo. Llevan los botones a la izquierda y esquinas redondas en todas las aplicaciones.'],
      dock: ['Dock', 'Al minimizarla, la ventana se pliega dentro de su icono, y vuelve a salir de él.'],
      menus: ['Menús', 'El del sistema a la izquierda y el Centro de control a la derecha, los dos de vidrio. Un interruptor pasa toda la pantalla de claro a oscuro.'],
      photos: ['Fotos', 'Rodea algo en una imagen y desaparece. El modelo de IA corre en tu equipo: la primera vez pregunta antes de descargarlo. En esta grabación la espera está recortada.'],
      snip: ['Recortes', 'Una barra de vidrio para recortar, grabar, tomar un color o copiar el texto de una imagen. Después puedes dibujar encima.'],
      notes: ['Notas', 'Una aplicación propia, con carpetas, listas y dibujo. Nunca pregunta si quieres guardar.'] },
    sysH: '¿Funciona en el tuyo?', sysP: 'Depende de tu versión de GNOME, así que aquí tienes la respuesta para cada una. Necesita el escritorio GNOME: en Kubuntu, Xubuntu o Ubuntu Server se detiene sin cambiar nada.', sysL: 'Mi equipo tiene', clear: 'Cuanto más claro el vidrio, más cosas funcionan.',
    systems: {
      arch: ['Arch', 'Funciona todo', 'Con GNOME 51. La terminal gana además pestañas con nombre y color, paneles y paleta de comandos.', 'Google Chrome viene del AUR, y el instalador compila su paquete.'],
      u26: ['Ubuntu 26.04 o 26.10', 'Funciona todo', 'Con GNOME 50 y 51.', 'Liquid Glass se enciende y se apaga en Ajustes, con el desenfoque que quieras.'],
      u2510: ['Ubuntu 25.10', 'Funciona todo', 'Con GNOME 49.', 'Canonical ya no actualiza esta versión de Ubuntu: piensa en pasar a la 26.04.'],
      u24: ['Ubuntu 24.04', 'Casi todo', 'Con GNOME 46. Faltan los menús de cada aplicación en la barra superior y, en Archivos, <i>Enviar al teléfono</i>.', 'Una aplicación abierta pasa de claro a oscuro cuando la cierras y la vuelves a abrir.'],
      u22: ['Ubuntu 22.04', 'El aspecto, con menos piezas', 'Con GNOME 42 no hay widgets, Mission Control, menú del sistema, menús de aplicación ni Liquid Glass, y las esquinas no se redondean en todas las aplicaciones.', 'La barra de recorte es la de GNOME. Si puedes, pasa antes a la 24.04.'],
      deb: ['Debian 13', 'Funciona todo', 'Con GNOME 48. Si dice que falta curl, ejecuta antes <code>sudo apt install curl</code>.', 'Una aplicación abierta pasa de claro a oscuro cuando la cierras y la vuelves a abrir.'] },
    backH: '¿Y si no es para ti?', backP: 'Cierra Firefox y ejecuta la otra línea. Después cierra la sesión y vuelve a entrar.', two: [['Lo que vuelve', 'Tus ajustes de antes de la primera instalación, la barra superior, los iconos, la pantalla de inicio de sesión, y tu navegador, editor de texto y visor de imágenes. Tus notas y tus fotos originales se conservan.'], ['Lo que se queda', 'Google Chrome, con sus datos, y VLC siguen instalados. Las extensiones, los temas, los iconos y los paquetes quedan en el disco, sin usarse.']],
    endH: 'Deja pasar la luz', steps: [['Pega la línea', 'Pide tu contraseña una vez y trabaja sola.'], ['Deja que termine', 'La primera vez copia el sistema entero, y eso puede tardar varios minutos.'], ['Se reinicia', 'Tienes 20 segundos para guardar tu trabajo, o Ctrl y C para hacerlo después.']],
    chrome: 'También instala Google Chrome y lo deja como navegador predeterminado. <a href="https://github.com/eyverode/trasluz/blob/main/README-ES.md">Cómo conservar el tuyo</a>.',
    foot: ['Código', 'Problemas e ideas', 'Licencia', 'Avisos'],
    credits: 'El tema parte de MacTahoe, de <a href="https://github.com/vinceliuice">vinceliuice</a>. Los iconos y carpetas de macOS 27 son de Apple: no están en el repositorio, cada equipo los descarga al instalar. Trasluz no tiene relación con Apple, Google ni Canonical.',
    music: 'Música del video: «<a href="https://freemusicarchive.org/music/beat-mekanik/single/touch-of-funk/">Touch of Funk</a>», de Beat Mekanik, <a href="https://creativecommons.org/licenses/by/4.0/deed.es">CC BY 4.0</a>, recortada y mezclada con efectos de sonido. La voz está generada con IA.', by: 'Hecho por <a href="https://eyver.top/">eyverode</a>',
  },
};
const attr = s => s.replace(/<[^>]+>/g, '').replace(/&/g, '&amp;').replace(/"/g, '&quot;');
const cmd = (t, line) => `<div class="cmd"><code>${line}</code><button type="button" data-copy="${t.copy}" data-done="${t.done}" aria-live="polite">${t.copy}</button></div>`;
const word = '<span class="word"><span>tras</span><span>luz</span></span>';
const icon = d => `<svg viewBox="0 0 24 24" aria-hidden="true">${d}</svg>`;
const DOCK = { // the applications of this dock: what each one shows
  windows: '<rect x="3" y="4.5" width="11" height="8" rx="2"/><rect x="10" y="11.5" width="11" height="8" rx="2"/>',
  dock: '<path d="M8 3.500h8M9 7h6M10.5 10.500h3M12 13.500v3"/><rect x="3" y="17" width="18" height="4" rx="2"/>',
  menus: '<path d="M3 5.500h18"/><rect x="5" y="9" width="9" height="11" rx="2"/><path d="M8 13h3M8 16h3"/>',
  photos: '<rect x="3" y="4.5" width="18" height="15" rx="3"/><path d="m4 17 5-5 4 4 3-2.5 4.5 3.5"/><circle cx="15.5" cy="9" r="1.4"/>',
  snip: '<path d="M4 9V6a2 2 0 0 1 2-2h3M15 4h3a2 2 0 0 1 2 2v3M20 15v3a2 2 0 0 1-2 2h-3M9 20H6a2 2 0 0 1-2-2v-3M12 9v6M9 12h6"/>',
  notes: '<rect x="4" y="3.5" width="16" height="17" rx="3"/><path d="M4 8h16M8 12h8M8 15.500h5"/>',
};

const page = (l, t, go) => {
  const home = BASE + (l === 'es' ? 'es/' : ''), to = id => `${home}${ROUTES[l][IDS.indexOf(id)]}/`, twin = `${BASE}${l === 'es' ? '' : 'es/'}${go ? ROUTES[l === 'es' ? 'en' : 'es'][IDS.indexOf(go)] + '/' : ''}`;
  const links = IDS.map((id, i) => `<a href="${to(id)}" data-go="${id}"${id === 'install' ? ' class="go"' : ''}>${t.nav[i]}</a>`), code = `<a href="${REPO}">${t.code}</a>`;
  return `<!doctype html>
<html lang="${l}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; media-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'">
<title>Trasluz</title>
<meta name="description" content="${attr(t.desc)}">
<meta name="theme-color" content="#1c1612">
<meta property="og:title" content="Trasluz"><meta property="og:description" content="${attr(t.desc)}"><meta property="og:image" content="${SITE}film-en.jpg"><meta property="og:url" content="${SITE}${l === 'es' ? 'es/' : ''}"><meta name="twitter:card" content="summary_large_image">
<link rel="canonical" href="${SITE}${l === 'es' ? 'es/' : ''}"><link rel="alternate" hreflang="en" href="${SITE}"><link rel="alternate" hreflang="es" href="${SITE}es/">
<link rel="icon" href="${BASE}icon.svg" type="image/svg+xml"><link rel="preload" href="${BASE}geologica.woff2" as="font" type="font/woff2" crossorigin><link rel="preload" href="${BASE}img/night.webp" as="image"><link rel="stylesheet" href="${BASE}style.css">
</head>
<body data-home="${home}"${go ? ` data-start="${go}"` : ''}>
<a class="skip" href="#content">${t.skip}</a>
<header class="bar"><a class="name" href="${home}" data-go="top"><img src="${BASE}icon.svg" alt="" width="30" height="30">trasluz</a><nav class="wide">${links.slice(0, 5).join('')}</nav><div class="tools">${code.replace('<a', '<a class="code"')}<a class="lang" href="${twin}" hreflang="${l === 'es' ? 'en' : 'es'}" lang="${l === 'es' ? 'en' : 'es'}">${t.other}</a><button class="mute" type="button" aria-pressed="false" aria-label="${t.mute}" title="${t.mute}">${icon('<path class="box" d="M4 9.500v5h3.500L12 19V5L7.5 9.500z"/><path class="on" d="M15.5 9a4.2 4.2 0 0 1 0 6M18 6.500a8 8 0 0 1 0 11"/><path class="off" d="m16 9.5 5 5m0-5-5 5"/>')}</button>${links[5]}<button class="menu" type="button" aria-expanded="false" aria-controls="sheet" aria-label="${t.menu}"><i></i><i></i></button></div></header>
<nav class="sheet" id="sheet" aria-label="${t.menu}" inert>${links.join('').replace(' class="go"', '')}${code}</nav>
<main id="content">
  <section class="hero" id="top" data-pane="name">
    <div class="face" aria-hidden="true">${word}</div>
    <div class="face lit" aria-hidden="true">${word}</div>
    <div class="pane" tabindex="0" role="slider" aria-label="${t.pane}" aria-valuemin="0" aria-valuemax="100" aria-valuenow="50"></div>
    <div class="say"><div><h1>${t.h1}</h1><p class="lead">${t.lead}</p></div><div>${cmd(t, LINE)}<p class="small">${t.free}</p></div></div>
  </section>
  <section class="look" id="look"><div class="head"><h2>${t.lookH}</h2><p class="lead">${t.lookP}</p></div>
    <div class="desk" data-pane="desk"><img src="${BASE}img/before.webp" alt="${t.before}" width="1600" height="900"><img class="lit" src="${BASE}img/after.webp" alt="${t.after}" width="1600" height="900"><div class="pane" tabindex="0" role="slider" aria-label="${t.pane}" aria-valuemin="0" aria-valuemax="100" aria-valuenow="50"></div></div>
    <div class="under"><p>${t.hint}</p><button class="plain" type="button" data-whole="${t.whole}" data-part="${t.part}" aria-pressed="false">${t.whole}</button></div>
  </section>
  <section class="film" id="film"><h2>${t.filmH}</h2><video data-sonido controls muted playsinline preload="none" poster="${BASE}film-en.jpg" src="${BASE}film-en.mp4" aria-label="${t.filmA}">${VTT.map(([k, n]) => `<track kind="subtitles" srclang="${k}" label="${n}" src="${BASE}film-en.${k}.vtt">`).join('')}</video></section>
  <section class="fears"><h2>${t.fearH}</h2>${t.fears.map(([q, u, by, a]) => `
    <div class="fear"><blockquote cite="${u}"><span class="frost">${q}</span><cite><a href="${u}">${by}</a></cite></blockquote><p>${a}</p></div>`).join('')}</section>
  <section class="changes" id="changes"><h2>${t.whatH}</h2>
    <img class="shot" src="${BASE}img/windows-still.webp" data-base="${BASE}img/" alt="Trasluz: ${t.parts.windows[0]}" width="1120" height="630" loading="lazy">
    <div class="choose"><div class="says" aria-live="polite"><h3>${t.parts.windows[0]}</h3><p>${t.parts.windows[1]}</p></div><div class="dock" role="group" aria-label="${t.whatH}">${SHOTS.map((s, i) => `<button type="button" aria-pressed="${!i}" data-shot="${s}" data-name="${attr(t.parts[s][0])}" data-say="${attr(t.parts[s][1])}"><span class="app">${icon(DOCK[s])}</span><span class="tip">${t.parts[s][0]}</span></button>`).join('')}</div></div>
  </section>
  <section class="system" id="system"><div><h2>${t.sysH}</h2><p class="lead">${t.sysP}</p><fieldset><legend>${t.sysL}</legend>${SYS.map((s, i) => `<label><input type="radio" name="sys" value="${s}"${i === 1 ? ' checked' : ''}><span>${t.systems[s][0]}</span></label>`).join('')}</fieldset></div><div aria-live="polite">${SYS.map((s, i) => `<div class="fits" data-for="${s}"${i === 1 ? '' : ' hidden'}><div class="window"><i style="--blur:${CLEAR[s]}px"></i><h3>${t.systems[s][1]}</h3></div><p>${t.systems[s][2]}</p><p>${t.systems[s][3]}</p></div>`).join('')}<p class="key">${t.clear}</p></div></section>
  <section class="back" id="back"><div class="head"><h2>${t.backH}</h2><div><p class="lead">${t.backP}</p>${cmd(t, BACK)}</div></div><div class="gone"><img src="${BASE}img/before.webp" alt="${t.before}" width="1600" height="900" loading="lazy"><img class="with" src="${BASE}img/after.webp" alt="" width="1600" height="900" loading="lazy"></div><div class="two">${t.two.map(([h, p]) => `<div><h3>${h}</h3><p>${p}</p></div>`).join('')}</div></section>
  <section class="end" id="install" data-day><h2>${t.endH}</h2>${cmd(t, LINE)}<ol>${t.steps.map(([h, p]) => `<li><b>${h}</b>${p}</li>`).join('')}</ol><p class="small">${t.chrome}</p></section>
</main>
<footer><nav aria-label="GitHub"><a href="${REPO}">${t.foot[0]}</a><a href="${REPO}/issues">${t.foot[1]}</a><a href="${REPO}/blob/main/LICENSE">${t.foot[2]}</a><a href="${REPO}/blob/main/NOTICE.txt">${t.foot[3]}</a><a href="${BASE}geologica-OFL.txt">Geologica, OFL</a><a href="${BASE}liquid-glass-LICENSE.txt">Liquid Glass, MIT</a></nav><p>${t.credits}</p><p>${t.music}</p><p>${t.by}</p></footer>
<script src="${BASE}autoplay.js" data-acento="#f0a070" data-icono="#ffffff" data-fondo="#1c1612" defer></script>
<script type="module" src="${BASE}page.js"></script>
</body>
</html>
`;
};
for (const l of ['en', 'es']) for (const go of ['', ...IDS]) {
  const dir = at(`docs/${l === 'es' ? 'es/' : ''}${go && ROUTES[l][IDS.indexOf(go)] + '/'}`);
  mkdirSync(dir, { recursive: true }); writeFileSync(new URL('index.html', dir), page(l, T[l], go));
}
for (const f of ['page.js', 'glass.js', 'autoplay.js', 'style.css', 'icon.svg', 'img', 'geologica.woff2', 'geologica-OFL.txt', 'liquid-glass-LICENSE.txt']) cpSync(at('site/' + f), at('docs/' + f), { recursive: true });
for (const f of ['mp4', 'jpg', ...VTT.map(([k]) => k + '.vtt')]) if (!existsSync(at('docs/film-en.' + f))) console.warn('missing docs/film-en.' + f);
