'use strict';
// ---------- bridge to the program (and a stand-in for a browser, for looking at the design) ----------
const tauri = window.__TAURI__;
const invoke = tauri ? tauri.core.invoke : mockInvoke;
const appWindow = tauri ? tauri.window.getCurrentWindow() : { minimize() {}, close() {} };

function mockInvoke(cmd, args) {
  const q = new URLSearchParams(location.search);
  const vram = +(q.get('vram') || 16);
  const gpu = q.get('gpu') || 'AMD Radeon RX 7800 XT';
  const snap = {
    root: 'C:\\VIXO', first_run: q.get('first') !== '0', console: 'x', game_dir: q.get('game') === '0' ? '' : 'D:\\Games\\GTA6', game_dir_ok: q.get('game') !== '0',
    hw: { gpu, driver: '32.0.21025.10016', vram_gb: vram, ram_gb: +(q.get('ram') || 32), commit_gb: +(q.get('commit') || 64), is_amd: /AMD|Radeon/.test(gpu), is_nvidia: /NVIDIA|GeForce/.test(gpu), is_intel: /Intel/.test(gpu), no_mesh_shaders: /RX 5\d{3}/.test(gpu) },
    options: {}, settings: {}, bindings: {},
    lang: q.get('lang') || 'en', banner: q.get('banner') || 'random',
  };
  const answers = { snapshot: snap, save: { bad_key: null }, save_ui: null, save_panel_theme: null, hero: null, pick_game_dir: 'D:\\Games\\GTA6', start_game: null, open_logs: null, zip_logs: 'x.zip', export_settings: 'x.zip', pick_settings_zip: { path: 'a.zip', count: 4 }, import_settings: { count: 4, backup: 'b.zip' }, prepare_shaders: null, prepare_progress: { running: true, line: 'PROGRESS 24640/25985' } };
  return Promise.resolve(answers[cmd]);
}

// ---------- the launcher's own language and banner colour (i18n.js, launcher.ini) ----------
const I18N = window.LARP_I18N || { langs: [['en', 'English']], dicts: { en: {} } };
let LANG = 'en';
let BANNER = 'random';
const tOrNull = (k) => (I18N.dicts[LANG] || {})[k] ?? I18N.dicts.en[k] ?? null;
const t = (k) => tOrNull(k) ?? k;
const tf = (k, vars) => t(k).replace(/\{(\w+)\}/g, (_, n) => (vars && vars[n] != null ? String(vars[n]) : ''));
const applyLang = (lang) => { LANG = I18N.langs.some(([tag]) => tag === lang) ? lang : 'en'; document.documentElement.lang = LANG; };
// the banner's colour: its hue when one is chosen, a new one each start when it is "random"
const hueOf = () => (BANNER === 'random' ? HUES[Math.floor(Math.random() * HUES.length)] : BANNER_HUE[BANNER]);
const paintBanner = () => { const h = document.querySelector('.hero'); if (h) h.style.setProperty('--h', hueOf()); };
const applyBanner = (banner) => { BANNER = banner; paintBanner(); };
// the texts of the page itself (the pages are rebuilt in their own language)
function paintStatic() {
  document.querySelectorAll('[data-t]').forEach((e) => { e.textContent = t(e.dataset.t); });
  document.querySelectorAll('[data-aria]').forEach((e) => { e.setAttribute('aria-label', t(e.dataset.aria)); });
  document.querySelectorAll('[data-tip]').forEach((e) => { e.title = t(e.dataset.tip); });
  document.title = t('brand');
}

// ---------- this is a program, not a web page: no context menu, no save/print/view-source, no zoom ----------
document.addEventListener('contextmenu', (e) => e.preventDefault(), true);
document.addEventListener('dragstart', (e) => e.preventDefault(), true);
document.addEventListener('drop', (e) => e.preventDefault(), true);
document.addEventListener('dragover', (e) => e.preventDefault(), true);
document.addEventListener('auxclick', (e) => { if (e.button === 1) e.preventDefault(); }, true);
document.addEventListener('keydown', (e) => {
  const k = e.key.toLowerCase(), ctrl = e.ctrlKey || e.metaKey;
  const blocked = k === 'f12' || k === 'f5' || k === 'f7' || k === 'f3' || (e.altKey && (k === 'arrowleft' || k === 'arrowright'))
    || (ctrl && ['s', 'p', 'u', 'r', 'f', 'g', 'j', 'o', 'd', '+', '-', '=', '0'].includes(k))
    || (ctrl && e.shiftKey && ['i', 'j', 'c', 'r', 's'].includes(k));
  if (blocked) e.preventDefault();
}, true);
document.addEventListener('wheel', (e) => { if (e.ctrlKey) e.preventDefault(); }, { passive: false, capture: true });

// ---------- small helpers ----------
const ICONS = {
  home: '<path d="M3 11l9-8 9 8M5 10v10h5v-6h4v6h5V10"/>',
  display: '<rect x="2.5" y="4" width="19" height="13" rx="2"/><path d="M8 21h8M12 17v4"/>',
  gamepad: '<path d="M6 8h12a4 4 0 014 4v2a3 3 0 01-5.4 1.8L15 14H9l-1.600 1.800A3 3 0 012 14v-2a4 4 0 014-4zM8 10.500v3M6.500 12h3M16 11.500h.01M18 13h.01"/>',
  wrench: '<path d="M14.500 6.500a4 4 0 005 5L21 13l-8 8-4-4 8-8zM3 21l4-4"/>',
  gear: '<path d="M4 21v-7M4 10V3M12 21v-9M12 8V3M20 21v-5M20 12V3M1 14h6M9 8h6M17 16h6"/>',
  folder: '<path d="M3 7a2 2 0 012-2h4l2 2h8a2 2 0 012 2v8a2 2 0 01-2 2H5a2 2 0 01-2-2z"/>',
  zip: '<path d="M6 3h9l4 4v14H6zM15 3v4h4M10 11h2M10 14h2M10 17h2"/>',
  play: '<path d="M7 4.500v15l12-7.500z" fill="currentColor"/>',
  check: '<path d="M4 12.500l5 5L20 6.500"/>',
  cross: '<path d="M6 6l12 12M18 6L6 18"/>',
  chev: '<path d="M4 9l8 7 8-7"/>',
};
const icon = (n) => `<svg viewBox="0 0 24 24">${ICONS[n]}</svg>`;
const $ = (s, r = document) => r.querySelector(s);
const el = (tag, cls, html) => { const e = document.createElement(tag); if (cls) e.className = cls; if (html != null) e.innerHTML = html; return e; };
const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
function paintIcons(root = document) { root.querySelectorAll('i[data-i]').forEach((i) => { i.innerHTML = icon(i.dataset.i); }); }

// ---------- dialogs and toasts ----------
function message(text, ask = false) {
  return new Promise((done) => {
    const m = $('#modal'), btns = $('#modal-btns');
    $('#modal-text').textContent = text;
    btns.innerHTML = '';
    const finish = (r) => { m.hidden = true; document.removeEventListener('keydown', onKey); done(r); };
    const mk = (label, cls, r) => { const b = el('button', 'btn ' + cls, label); b.onclick = () => finish(r); btns.append(b); return b; };
    let first;
    if (ask) { mk(t('dlg.no'), '', false); first = mk(t('dlg.yes'), 'primary', true); } else first = mk(t('dlg.ok'), 'primary', true);
    const onKey = (e) => { if (e.key === 'Escape') finish(false); };
    document.addEventListener('keydown', onKey);
    m.hidden = false; first.focus();
  });
}
let toastTimer;
function toast(text, bad = false) {
  const tt = $('#toast');
  $('#toast-text').textContent = text;
  tt.classList.toggle('err', bad);
  tt.classList.add('show');
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => tt.classList.remove('show'), bad ? 5000 : 3000);
}

// ---------- the settings ----------
let snap, hw, notHere, ownUpscaler, lagDefault;
const V = {};            // current value of each control, by id
const rows = {};         // the row of each control (to dim it)
const views = {};        // function that redraws a control after its value changed
const pairs = (list) => list.map(([label, value]) => ({ label, value }));

const getOpt = (k, fb) => (k in snap.options ? snap.options[k] : fb);
const getSet = (k, fb) => (k in snap.settings && snap.settings[k] !== 'default' ? snap.settings[k] : fb);
const only = (items, now) => items.filter((i) => !notHere.includes(i[1]) || i[1] === now);
const L = {};            // the lists

// the game's F10 panel themes (the Settings dialog's "Game overlay panel" row), as
// larp_gpu::overlay names its own panel_theme choices
const THEME_NAMES = ['default', 'midnight', 'amethyst', 'forest', 'ember', 'glacier'];
// the banner's colours (the Start page's `VIXO` title), as launcher.ini's `banner`
// line names them; `random` takes a new hue each start. The hue is what the banner
// and its blobs take shades of (style.css's .hero).
const BANNER_NAMES = ['random', 'green', 'red', 'blue', 'violet', 'orange', 'magenta', 'cyan', 'gold'];
const BANNER_HUE = { green: 160, red: 350, blue: 215, violet: 270, orange: 25, magenta: 320, cyan: 185, gold: 45 };
const HUES = [160, 350, 215, 270, 25, 320, 185, 45];
const BANNER_SWATCH = {
  random: 'linear-gradient(135deg,hsl(160 75% 46%),hsl(215 80% 52%),hsl(350 80% 50%))',
  green: 'linear-gradient(135deg,hsl(160 75% 46%),hsl(160 55% 16%))',
  red: 'linear-gradient(135deg,hsl(350 80% 50%),hsl(350 55% 16%))',
  blue: 'linear-gradient(135deg,hsl(215 80% 52%),hsl(215 55% 16%))',
  violet: 'linear-gradient(135deg,hsl(270 75% 55%),hsl(270 50% 18%))',
  orange: 'linear-gradient(135deg,hsl(25 85% 50%),hsl(25 55% 16%))',
  magenta: 'linear-gradient(135deg,hsl(320 80% 52%),hsl(320 55% 16%))',
  cyan: 'linear-gradient(135deg,hsl(185 80% 45%),hsl(185 55% 16%))',
  gold: 'linear-gradient(135deg,hsl(45 85% 50%),hsl(45 55% 16%))',
};
// the game's overlay panel gradients, as larp_gpu::overlay draws them (its
// THEMES: a top colour to a bottom one, per scanline; the default is flat)
const OVERLAY_SWATCH = {
  default: '#101218',
  midnight: 'linear-gradient(180deg,#121628,#080a14)',
  amethyst: 'linear-gradient(180deg,#1c1028,#0a0616)',
  forest: 'linear-gradient(180deg,#10221e,#060e0c)',
  ember: 'linear-gradient(180deg,#281610,#140a06)',
  glacier: 'linear-gradient(180deg,#0c1a2c,#040a16)',
};

function lists() {
  L.consoles = [[t('con.x'), 'x'], [t('con.s'), 's']];
  L.languages = [[t('gamelang.default'), 'default'], [t('gamelang.de'), 'de'], [t('gamelang.fr'), 'fr'], [t('gamelang.pl'), 'pl'], [t('gamelang.tr'), 'tr'], [t('gamelang.zhcn'), 'zh-CN'], [t('gamelang.zhtw'), 'zh-TW']];
  const uw = t('res.uw'), suw = t('res.suw');
  L.resolutions = [[t('res.default'), 'default'], ['3840x2160', '3840x2160'], ['2560x1440', '2560x1440'], ['1920x1080', '1920x1080'], ['1664x936', '1664x936'], ['1280x720', '1280x720'],
    [`3440x1440 (${uw})`, '3440x1440'], [`2560x1080 (${uw})`, '2560x1080'], [`3840x1600 (${uw})`, '3840x1600'], [`5120x1440 (${suw})`, '5120x1440']];
  L.displays = [[t('disp.off'), 'off'], [t('disp.on'), 'on']];
  L.rates = [[t('rate.30'), '30'], [t('rate.40'), '40'], [t('rate.60'), '60']];
  L.modes = [[t('mode.native'), 'native'], [t('mode.quality'), 'quality'], [t('mode.balanced'), 'balanced'], [t('mode.performance'), 'performance'], [t('mode.ultra'), 'ultra performance']];
  L.sharps = [[t('sharp.off'), 'off'], ['0.2', '0.2'], ['0.4', '0.4'], ['0.6', '0.6'], ['0.8', '0.8'], ['1.0', '1']];
  L.textures = [[t('tex.full'), 'full'], [t('tex.1'), '1 level down'], [t('tex.2'), '2 levels down']];
  L.blurs = [[t('blur.default'), 'default'], [t('blur.off'), 'off'], [t('blur.on'), 'on']];
  L.mouse = [[t('mouse.off'), 'off'], [t('mouse.on'), 'on']];
  L.prompts = [[t('prompts.auto'), 'auto'], [t('prompts.keys'), 'keys'], [t('prompts.ps'), 'playstation'], [t('prompts.xbox'), 'xbox']];
  L.firsts = [[t('first.off'), 'off'], [t('first.on'), 'on']];
  L.waits = [[t('wait.full'), 'full'], [t('wait.8'), '8'], [t('wait.4'), '4']];
  L.holds = [[t('hold.all'), 'all'], [t('hold.drawn'), 'drawn']];
  L.cores = [[t('cores.fast'), 'fast'], [t('cores.free'), 'free']];
  L.proxies = [[t('proxy.off'), 'off'], [t('proxy.on'), 'on']];
  L.huds = [[t('hud.on'), 'on'], [t('hud.off'), 'off']];
  L.taa = [[t('taa.auto'), 'auto'], [t('taa.keep'), 'keep']];
  L.debug = [[t('debug.on'), 'on'], [t('debug.off'), 'off']];
  L.heap = [[t('heap.default'), 'default'], [t('heap.on'), 'on'], [t('heap.off'), 'off']];
  L.fgv = [[t('fgv.default'), 'default'], [t('fgv.31'), '3.1'], [t('fgv.40'), '4.0']];
  L.threads = [[t('threads.max'), 'max'], [t('threads.fewer'), 'default']];
  L.waves = [[t('wave.default'), 'default'], [t('wave.32'), '32'], [t('wave.64'), '64']];
  L.only = [[t('only.off'), 'off'], [t('only.on'), 'on']];
  // what the merged backend's F10 menu also holds: the FPS CSV log. The
  // overlay panel's colour gradient is picked in the launcher's own Settings
  // dialog now (OVERLAY_SWATCH), saved at once into settings.ini.
  L.fpslogs = [[t('fpslog.off'), 'off'], [t('fpslog.on'), 'on']];

  // the upscaler, frame generation and low latency lists depend on the card
  const upNow = getSet('upscaler', ownUpscaler);
  L.upscalers = only([[t('up.fsr'), 'fsr'], [t('up.dlss'), 'dlss'], [t('up.off'), 'off']], upNow);
  const x = getOpt('xess_fg', 'off');
  let fgNow;
  if (/^[234]$/.test(x)) fgNow = 'xess' + x;
  else {
    const m = /^([234])x$/.exec(getSet('frame_generation', 'off'));
    fgNow = m ? (getSet('frame_generator', 'fsr') === 'dlss' ? 'dlss' : 'fsr') + m[1] : 'off';
  }
  L.fgs = only([[t('fg.xess2'), 'xess2'], [t('fg.off'), 'off'], [t('fg.xess3'), 'xess3'], [t('fg.xess4'), 'xess4'],
    [t('fg.fsr2'), 'fsr2'], [t('fg.fsr3'), 'fsr3'], [t('fg.fsr4'), 'fsr4'],
    [t('fg.dlss2'), 'dlss2'], [t('fg.dlss3'), 'dlss3'], [t('fg.dlss4'), 'dlss4']], fgNow);
  const lag = getSet('antilag2', '') === 'on' ? 'antilag2'
    : ['on', 'boost'].includes(getSet('reflex', '')) ? (snap.settings.reflex === 'boost' ? 'boost' : 'reflex')
    : (getSet('antilag2', '') === 'off' || getSet('reflex', '') === 'off') ? 'off' : lagDefault;
  L.lags = only([[hw.is_nvidia ? t('lag.amd.only') : t('lag.amd.default'), 'antilag2'], [hw.is_nvidia ? t('lag.reflex.default') : t('lag.reflex.only'), 'reflex'],
    [t('lag.boost'), 'boost'], [t('lag.off'), 'off']], lag);
  return { upNow, fgNow, lag };
}

const idx = (list, value) => Math.max(0, list.findIndex((i) => i[1] === value));
const val = (id, list) => list[idx(list, V[id])][1];

// ---------- controls ----------
let openMenu = null;
function closeMenu() { if (openMenu) { openMenu.menu.remove(); openMenu.btn.classList.remove('open'); openMenu = null; } }
document.addEventListener('mousedown', (e) => { if (openMenu && !openMenu.menu.contains(e.target) && !openMenu.btn.contains(e.target)) closeMenu(); });
window.addEventListener('blur', closeMenu);

function makeSelect(id, list, onChange) {
  const wrap = el('div', 'selwrap');
  const btn = el('button', 'sel'); btn.type = 'button'; btn.setAttribute('aria-haspopup', 'listbox');
  const label = el('span'); const arrow = el('i', '', icon('chev')); btn.append(label, arrow);
  wrap.append(btn);
  const paint = () => { label.textContent = list[idx(list, V[id])][0]; };
  const choose = (value) => { closeMenu(); if (V[id] === value) return; V[id] = value; paint(); onChange(id); };
  const open = () => {
    if (openMenu && openMenu.btn === btn) return closeMenu();
    closeMenu();
    const menu = el('div', 'menu'); menu.setAttribute('role', 'listbox');
    list.forEach(([text, value]) => {
      const o = el('button', 'opt' + (value === V[id] ? ' on' : ''), esc(text)); o.type = 'button';
      o.onclick = () => choose(value); menu.append(o);
    });
    document.body.append(menu);
    const r = btn.getBoundingClientRect();
    menu.style.minWidth = r.width + 'px';
    const room = innerHeight - r.bottom - 14, h = Math.min(menu.scrollHeight, 420);
    if (room < h && r.top > room) { menu.style.maxHeight = Math.min(h, r.top - 14) + 'px'; menu.style.bottom = innerHeight - r.top + 6 + 'px'; }
    else { menu.style.maxHeight = Math.min(h, room) + 'px'; menu.style.top = r.bottom + 6 + 'px'; }
    menu.style.left = Math.min(r.left, innerWidth - menu.offsetWidth - 10) + 'px';
    btn.classList.add('open'); openMenu = { menu, btn };
    const on = menu.querySelector('.on'); if (on) menu.scrollTop = Math.max(0, on.offsetTop - menu.clientHeight / 2 + on.offsetHeight / 2);
  };
  btn.onclick = open;
  btn.onkeydown = (e) => {
    const step = e.key === 'ArrowDown' ? 1 : e.key === 'ArrowUp' ? -1 : 0;
    if (step) { e.preventDefault(); const i = Math.min(list.length - 1, Math.max(0, idx(list, V[id]) + step)); choose(list[i][1]); }
    if (e.key === 'Escape') closeMenu();
  };
  views[id] = paint; paint();
  return wrap;
}
function makeSwitch(id, list, onChange) {
  const b = el('button', 'sw'); b.type = 'button'; b.setAttribute('role', 'switch');
  const paint = () => b.setAttribute('aria-checked', String(V[id] === list[1][1]));
  b.onclick = () => { V[id] = V[id] === list[1][1] ? list[0][1] : list[1][1]; paint(); onChange(id); };
  views[id] = paint; paint();
  return b;
}

// A row: name, what it does, the control. `kind` is select or switch.
function row(parent, id, label, hint, list, kind = 'select') {
  const r = el('div', 'row');
  const tx = el('div', 't', `<b>${esc(label)}</b><span>${esc(hint)}</span>`);
  const c = el('div', 'c', '');
  c.append(kind === 'switch' ? makeSwitch(id, list, changed) : makeSelect(id, list, changed));
  r.append(tx, c); parent.append(r); rows[id] = r;
  return r;
}
const card = (parent, cls = '') => { const c = el('div', 'card ' + cls); parent.append(c); return c; };
const block = (parent, html, cls = 'para') => { const e = el('div', cls, html); parent.append(e); return e; };

// ---------- pages ----------
const PAGES = [['start', 'nav.start', 'home'], ['graphics', 'nav.graphics', 'display'], ['controls', 'nav.controls', 'gamepad'], ['problems', 'nav.problems', 'wrench']];
const BUILDERS = { start: buildStart, graphics: buildGraphics, controls: buildControls, problems: buildProblems };
const pageEl = {};
const keyBoxes = {};
const KEYS = [['grp.movement', ['MoveUp', 'MoveDown', 'MoveLeft', 'MoveRight']], ['grp.camera', ['LookUp', 'LookDown', 'LookLeft', 'LookRight']], ['grp.dpad', ['DpadUp', 'DpadDown', 'DpadLeft', 'DpadRight']],
  ['grp.buttons', ['A', 'B', 'X', 'Y', 'Menu', 'View']], ['grp.triggers', ['RT', 'LT', 'LB', 'RB', 'LS', 'RS']]];
const NAME_EN = { MoveUp: 'Move forward', MoveDown: 'Move back', MoveLeft: 'Move left', MoveRight: 'Move right', RT: 'RT (right trigger)', LT: 'LT (left trigger)', A: 'A button', B: 'B button', X: 'X button', Y: 'Y button',
  LB: 'LB (left bumper)', RB: 'RB (right bumper)', LS: 'Left stick click', RS: 'Right stick click', Menu: 'Menu button', View: 'View button (map)', DpadUp: 'D-pad up', DpadDown: 'D-pad down', DpadLeft: 'D-pad left', DpadRight: 'D-pad right',
  LookUp: 'Right stick up', LookDown: 'Right stick down', LookLeft: 'Right stick left', LookRight: 'Right stick right' };
const nameOf = (k) => tOrNull('name.' + k) || NAME_EN[k] || k;

function buildStart(w) {
  w.append(el('div', 'hero', `<div class="lava"><div class="glow g1"></div><div class="glow g2"></div><div class="glow g3"></div><div class="glow g4"></div><div class="glow g5"></div></div><div class="img" id="hero-img"></div>
    <div class="cap"><b>Americas</b><span>${esc(t('hero.span'))}</span></div>`));
  // the banner's colour: the one chosen in the settings, or a new hue each start when it is "random"
  w.firstChild.style.setProperty('--h', hueOf());
  const tiles = el('div', 'tiles');
  const tile = (cap, big, under, extra = '') => `<div class="tile"><small>${cap}</small><b title="${esc(big)}">${esc(big)}</b><span>${under}</span>${extra}</div>`;
  const share = Math.min(hw.vram_gb / 16, 1) * 100;
  tiles.innerHTML = tile(esc(t('tile.gpu')), esc(hw.gpu), hw.driver ? esc(tf('tile.driver', { d: hw.driver })) : '\u00a0')
    + tile(esc(t('tile.vram')), hw.vram_gb ? esc(`${hw.vram_gb} ${t('unit.gb')}`) : esc(t('tile.unknown')), hw.vram_gb >= 11 ? esc(t('tile.enough')) : hw.vram_gb ? esc(t('tile.fit')) : '\u00a0',
      hw.vram_gb ? `<div class="meter ${hw.vram_gb >= 11 ? '' : 'low'}"><i style="width:${share}%"></i></div>` : '')
    + tile(esc(t('tile.ram')), hw.ram_gb ? esc(`${hw.ram_gb} ${t('unit.gb')}`) : esc(t('tile.unknown')), hw.commit_gb ? esc(`${hw.commit_gb} ${t('tile.pagefile')}`) : '\u00a0');
  w.append(tiles);
  if (hw.no_mesh_shaders) block(w, tf('banner.mesh', { gpu: esc(hw.gpu) }), 'banner bad');
  if (hw.ram_gb && hw.ram_gb <= 24 && hw.commit_gb < 48)
    block(w, tf('banner.ram', { ram: hw.ram_gb, commit: hw.commit_gb }), 'banner warn');

  block(w, esc(t('start.h2.folder')), 'h2');
  const f = card(w, 'pad');
  f.innerHTML = `<div class="folder"><input class="input" id="game-box" readonly><button class="btn" id="btn-browse">${esc(t('start.browse'))}</button><button class="btn" id="btn-exe" title="${esc(t('start.pickexe.tip'))}">${esc(t('start.pickexe'))}</button></div><div class="state" id="game-state"></div>`;
  $('#btn-browse', f).onclick = () => pickGame(false);
  $('#btn-exe', f).onclick = () => pickGame(true);

  block(w, esc(t('start.h2.rec')), 'h2');
  const rec = card(w, 'pad');
  rec.innerHTML = `<button class="btn accent" id="btn-rec">${esc(t('rec.btn'))}</button>
    <div class="recnote" id="rec-note">${esc(t('rec.note'))}</div>`;
  $('#btn-rec', rec).onclick = () => setRecommended();
  const picks = el('div', 'picks');
  const pickText = [[t('pick.x.b'), t('pick.x.s')], [t('pick.s.b'), t('pick.s.s')]];
  ['x', 's'].forEach((c, i) => {
    const b = el('button', 'pick', `<b>${esc(pickText[i][0])}</b><span>${esc(pickText[i][1])}</span>`); b.type = 'button'; b.dataset.c = c;
    b.onclick = () => { V.console = c; views.console(); changed('console'); }; picks.append(b);
  });
  views.console = () => picks.querySelectorAll('.pick').forEach((b) => b.classList.toggle('on', b.dataset.c === V.console));
  w.append(picks);
  block(w, esc(t('console.explain')));

  block(w, esc(t('start.h2.play')), 'h2');
  block(w, esc(t('start.p1')));
  const prep = card(w, 'pad');
  prep.innerHTML = `<div class="btn-row"><button class="btn accent" id="btn-prepare">${esc(t('prep.btn'))}</button></div>
    <div class="recnote" id="prep-note">${esc(t('prep.h'))}</div>
    <div class="state" id="prep-state">&nbsp;</div>`;
  $('#btn-prepare', prep).onclick = prepareShaders;
  block(w, esc(t('start.p2')));

  block(w, esc(t('start.h2.game')), 'h2');
  row(card(w), 'language', t('start.game.l'), t('start.game.h'), L.languages);

  block(w, esc(t('start.h2.mine')), 'h2');
  const mine = card(w, 'pad');
  mine.innerHTML = `<div class="para" style="margin:0">${esc(t('mine.para'))}</div>
    <div class="btn-row"><button class="btn" id="btn-export">${esc(t('mine.export'))}</button><button class="btn" id="btn-import">${esc(t('mine.import'))}</button></div>`;
  $('#btn-export', mine).onclick = exportSettings; $('#btn-import', mine).onclick = importSettings;
}

function buildGraphics(w) {
  block(w, `<h1>${esc(t('gfx.h1'))}</h1><p class="lead">${esc(t('gfx.lead'))}</p>`, '');
  block(w, esc(t('gfx.h2.screen')), 'h2'); let c = card(w);
  row(c, 'resolution', t('gfx.res.l'), t('gfx.res.h'), L.resolutions);
  row(c, 'display', t('gfx.disp.l'), t('gfx.disp.h'), L.displays);
  row(c, 'rate', t('gfx.rate.l'), t('gfx.rate.h'), L.rates);
  block(w, esc(t('gfx.h2.up')), 'h2'); c = card(w);
  row(c, 'upscaler', t('gfx.up.l'), t('gfx.up.h'), L.upscalers);
  row(c, 'mode', t('gfx.mode.l'), t('gfx.mode.h'), L.modes);
  row(c, 'sharp', t('gfx.sharp.l'), t('gfx.sharp.h'), L.sharps);
  row(c, 'framegen', t('gfx.fg.l'), t('gfx.fg.h'), L.fgs);
  row(c, 'lag', t('gfx.lag.l'), t('gfx.lag.h'), L.lags);
  block(w, '', 'note').id = 'fg-note';
  block(w, esc(t('gfx.h2.detail')), 'h2'); c = card(w);
  row(c, 'texture', t('gfx.tex.l'), t('gfx.tex.h'), L.textures);
  row(c, 'blur', t('gfx.blur.l'), t('gfx.blur.h'), L.blurs);
  // what the new backend's F10 menu also holds: the FPS CSV log. The overlay
  // panel's colour gradient moved to the launcher's Settings dialog.
  row(c, 'fpslog', t('gfx.fpslog.l'), t('gfx.fpslog.h'), L.fpslogs, 'switch');
}

function buildControls(w) {
  block(w, `<h1>${esc(t('ctl.h1'))}</h1><p class="lead">${esc(t('ctl.lead'))}</p>`, '');
  const c = card(w);
  row(c, 'mouse', t('ctl.mouse.l'), t('ctl.mouse.h'), L.mouse, 'switch');
  row(c, 'prompts', t('ctl.prompts.l'), t('ctl.prompts.h'), L.prompts);
  row(c, 'first', t('ctl.first.l'), t('ctl.first.h'), L.firsts, 'switch');
  block(w, esc(t('ctl.keys.h2')), 'h2');
  block(w, esc(t('keys.help'))).id = 'keys-help';
  const grid = el('div', 'keys'), cols = [el('div'), el('div')];
  KEYS.forEach(([grp, names], n) => {
    const g = el('div', 'group', `<h3>${esc(t(grp))}</h3>`);
    names.forEach((k) => {
      const line = el('div', 'key', `<span>${esc(nameOf(k))}</span>`);
      const i = el('input', 'input'); i.value = snap.bindings[k] || ''; i.spellcheck = false; i.autocomplete = 'off';
      i.oninput = () => { i.style.borderColor = ''; }; keyBoxes[k] = i; line.append(i); g.append(line);
    });
    cols[n < 3 ? 0 : 1].append(g);
  });
  grid.append(...cols); w.append(grid);
  const o = card(w); row(o, 'only', t('ctl.only.l'), t('ctl.only.h'), L.only, 'switch');
}

function buildProblems(w) {
  block(w, `<h1>${esc(t('prb.h1'))}</h1><p class="lead">${esc(t('prb.lead'))}</p>`, '');
  block(w, esc(t('prb.banner')), 'banner warn');
  block(w, esc(t('prb.h2.common')), 'h2'); let c = card(w);
  row(c, 'wait', t('prb.wait.l'), t('prb.wait.h'), L.waits);
  row(c, 'hold', t('prb.hold.l'), t('prb.hold.h'), L.holds);
  row(c, 'cores', t('prb.cores.l'), t('prb.cores.h'), L.cores);
  row(c, 'proxy', t('prb.proxy.l'), t('prb.proxy.h'), L.proxies);
  row(c, 'hud', t('prb.hud.l'), t('prb.hud.h'), L.huds);
  row(c, 'taa', t('prb.taa.l'), t('prb.taa.h'), L.taa);
  row(c, 'debug', t('prb.debug.l'), t('prb.debug.h'), L.debug);
  block(w, esc(t('prb.h2.expert')), 'h2'); c = card(w);
  row(c, 'heap', t('prb.heap.l'), t('prb.heap.h'), L.heap);
  row(c, 'fgv', t('prb.fgv.l'), t('prb.fgv.h'), L.fgv);
  row(c, 'threads', t('prb.threads.l'), t('prb.threads.h'), L.threads);
  row(c, 'wave', t('prb.wave.l'), t('prb.wave.h'), L.waves);
  const b = el('button', 'btn', esc(t('prb.reset'))); b.style.marginTop = '8px'; b.onclick = () => { resetProblems(); update(); }; w.append(b);
}

// ---------- how the settings depend on each other ----------
let busy = false;
function changed(id) { sync(id); }
function sync(changedId) {
  if (busy) return; busy = true;
  try {
    let f = val('framegen', L.fgs), up = val('upscaler', L.upscalers);
    const note = $('#fg-note'); note.textContent = '';
    // Frame generation takes its inputs from larp's upscaler: picking one sets FSR (or DLSS), and the game's own upscaler turns it off.
    if (f !== 'off' && up === 'off') {
      if (changedId === 'upscaler') { V.framegen = 'off'; note.textContent = t('note.fg.off'); }
      else {
        V.upscaler = f.startsWith('dlss') ? 'dlss' : f.startsWith('fsr') ? 'fsr' : ownUpscaler;
        note.textContent = tf('note.fg.up', { name: L.upscalers[idx(L.upscalers, V.upscaler)][0] });
      }
    }
    up = val('upscaler', L.upscalers); f = val('framegen', L.fgs);
    const dim = (id, on) => rows[id].classList.toggle('off', !on);
    dim('mode', up !== 'off'); dim('sharp', up !== 'off'); dim('proxy', f.startsWith('fsr')); dim('fgv', f.startsWith('fsr'));
    const mouse = V.mouse === 'on';
    Object.values(keyBoxes).forEach((i) => { i.disabled = !mouse; });
    rows.only.classList.toggle('off', !mouse);
    const kh = $('#keys-help');
    kh.textContent = mouse ? t('keys.help') : t('keys.off');
    kh.style.color = mouse ? '' : 'var(--warn)';
    Object.values(views).forEach((v) => v());
    summary();
  } finally { busy = false; }
}
function update() { sync('start'); }

function summary() {
  const c = V.console === 's' ? t('pick.s.b') : t('pick.x.b');
  let res = V.resolution; if (res === 'default') res = t('sum.res.default');
  const disp = V.display === 'on' ? t('sum.border') : t('sum.win');
  const up = val('upscaler', L.upscalers);
  const upText = up === 'off' ? t('sum.up.own') : up.toUpperCase() + ' ' + V.mode;
  const f = val('framegen', L.fgs);
  let fg = t('sum.nofg');
  if (f !== 'off') fg = t('sum.fg') + ' ' + f.replace(/^(xess|fsr|dlss)(\d)$/, '$1 $2x').replace('xess', 'XeSS').replace('fsr', 'FSR').replace('dlss', 'DLSS');
  if (f.startsWith('fsr')) fg += V.proxy === 'on' ? t('sum.amd') : t('sum.larp');
  $('#summary').textContent = `${t('sum.starts')} ${c}, ${res} ${t('sum.in')} ${disp}, ${upText}, ${tf('sum.cap', { rate: V.rate })}, ${V.mouse === 'on' ? t('sum.mnk') : t('sum.pad')}; ${fg}.`;
}

// ---------- reading the values from the files, and recommending ----------
function load(lag) {
  const { upNow, fgNow } = lag;
  Object.assign(V, {
    console: snap.console, language: snap.settings.language ?? 'default',
    resolution: getSet('resolution', 'default'), display: getSet('borderless', 'off'), rate: getSet('frame_rate', '60'),
    upscaler: upNow, mode: getSet('upscaler_mode', 'balanced'), sharp: getSet('upscaler_sharpening', 'off'), framegen: fgNow, lag: lag.lag,
    texture: getSet('texture_detail', 'full'), blur: snap.settings.motion_blur ?? 'default',
    panel: getSet('panel_theme', 'default'), fpslog: getSet('fps_log', 'off'),
    mouse: ['on', 'off'].includes(getOpt('darner_mouse', 'default')) ? getOpt('darner_mouse', 'off') : getSet('darner_mouse', 'off'),
    prompts: getOpt('prompts', 'auto'), first: getSet('first_person', 'off'), only: getOpt('bindings_only', 'off'),
    wait: getOpt('pipeline_wait', 'full'), hold: getOpt('pipeline_hold', 'all'), cores: getOpt('cpu_cores', 'fast'), proxy: getOpt('fg_proxy', 'off'),
    hud: getOpt('fg_hudless', 'on'), taa: getOpt('game_taa', 'auto'), debug: getOpt('gpu_debug', 'on'),
    heap: getOpt('heap_first_lane', 'default'), fgv: getOpt('fsr_fg_version', 'default'), threads: getOpt('compile_threads', 'max'), wave: getOpt('wave_lanes', 'default'),
  });
}
function resetProblems() {
  Object.assign(V, { wait: 'full', hold: 'all', cores: 'fast', proxy: 'off', taa: 'auto', debug: 'on', hud: 'on', heap: 'default', fgv: 'default', threads: 'max', wave: 'default' });
}
// Series X from 12 GB on (11 GB cards report a little less), Series S below; textures one level down on 8 GB; the card's own upscaler and
// low latency; XeSS 2x frame generation (NVIDIA: DLSS 2x; below 12 GB none: XeSS frame generation cost an RX 7600 8 GB most of its fps).
function setRecommended() {
  const x = hw.vram_gb === 0 || hw.vram_gb >= 11;
  V.console = x ? 'x' : 's';
  V.texture = hw.vram_gb > 0 && hw.vram_gb <= 8 ? '1 level down' : 'full';
  V.upscaler = ownUpscaler; V.mode = 'balanced';
  V.framegen = hw.is_nvidia ? 'dlss2' : x ? 'xess2' : 'off';
  V.lag = lagDefault; V.rate = '60';
  resetProblems(); update();
  const n = $('#rec-note'); n.classList.add('ok');
  const mem = hw.vram_gb ? `${hw.vram_gb} ${t('unit.gb')}` : t('rec.mem.unknown');
  n.textContent = `${t('rec.set')} ${hw.gpu} (${mem}): ${L.consoles[idx(L.consoles, V.console)][0]}, ${t('rec.tex')} ${V.texture}, ${L.upscalers[idx(L.upscalers, V.upscaler)][0]} balanced, ${t('rec.fg')} ${L.fgs[idx(L.fgs, V.framegen)][0]}, ${L.lags[idx(L.lags, V.lag)][0]}. ${t('rec.saved')}`;
}

// ---------- saving ----------
function payload() {
  const fgPick = val('framegen', L.fgs);
  const m = /^xess([234])$/.exec(fgPick), g = /^(fsr|dlss)([234])$/.exec(fgPick);
  let up = val('upscaler', L.upscalers);
  if (fgPick !== 'off' && up === 'off') up = ownUpscaler;
  const lag = val('lag', L.lags);
  return {
    console: V.console,
    options: [['heap_first_lane', V.heap], ['wave_lanes', V.wave], ['fsr_fg_version', V.fgv], ['gpu_debug', V.debug], ['pipeline_wait', V.wait], ['cpu_cores', V.cores],
      ['compile_threads', V.threads], ['pipeline_hold', V.hold], ['fg_proxy', V.proxy], ['xess_fg', m ? m[1] : 'off'], ['game_taa', V.taa], ['fg_hudless', V.hud],
      ['bindings_only', V.only], ['prompts', V.prompts]],
    settings: [['resolution', V.resolution], ['borderless', V.display], ['frame_rate', V.rate], ['upscaler', up], ['upscaler_mode', V.mode], ['upscaler_sharpening', V.sharp],
      ['frame_generation', g ? g[2] + 'x' : 'off'], ['frame_generator', fgPick.startsWith('dlss') ? 'dlss' : 'fsr'], ['antilag2', lag === 'antilag2' ? 'on' : 'off'],
      ['reflex', lag === 'reflex' ? 'on' : lag === 'boost' ? 'boost' : 'off'], ['texture_detail', V.texture], ['motion_blur', V.blur], ['first_person', V.first],
      ['darner_mouse', V.mouse], ['language', V.language], ['panel_theme', V.panel], ['fps_log', V.fpslog]],
    bindings: Object.entries(keyBoxes).map(([k, i]) => [k, i.value]),
  };
}
async function save() {
  try {
    const r = await invoke('save', { payload: payload() });
    if (r.bad_key) {
      const b = r.bad_key; goto('controls');
      if (keyBoxes[b.button]) keyBoxes[b.button].style.borderColor = 'var(--bad)';
      await message(tf('save.badkey', { name: nameOf(b.button), keys: b.keys.join(', ') }));
      return false;
    }
    return true;
  } catch (e) { await message(t('save.not') + e); return false; }
}

// ---------- the buttons ----------
async function showGame() {
  const s = await invoke('snapshot');
  snap.game_dir = s.game_dir; snap.game_dir_ok = s.game_dir_ok; paintGame();
}
function paintGame() {
  $('#game-box').value = snap.game_dir;
  const st = $('#game-state');
  st.className = 'state ' + (snap.game_dir_ok ? 'ok' : 'no');
  st.innerHTML = `<i>${icon(snap.game_dir_ok ? 'check' : 'cross')}</i><span>${snap.game_dir_ok ? esc(t('state.ok')) : esc(t('state.no'))}</span>`;
  st.querySelector('i').style.cssText = 'width:14px;height:14px;display:inline-flex';
}
async function pickGame(exe = false) {
  try { const dir = await invoke('pick_game_dir', { exe }); if (dir) { snap.game_dir = dir; snap.game_dir_ok = true; paintGame(); } }
  catch (e) { await message(String(e)); await showGame(); }
}
async function start() {
  if (!(await save())) return;
  if (!snap.game_dir_ok) { goto('start'); await pickGame(); if (!snap.game_dir_ok) return; }
  try { await invoke('start_game', { console: V.console }); appWindow.close(); } catch (e) { await message(String(e)); }
}

// ---------- building every shader ahead, all in one go ----------
let prepTimer = null;
async function prepareShaders() {
  if (!(await save())) return;
  if (!snap.game_dir_ok) { await pickGame(); if (!snap.game_dir_ok) return; }
  try { await invoke('prepare_shaders'); } catch (e) { await message(String(e)); return; }
  const btn = $('#btn-prepare');
  if (btn) btn.disabled = true;
  const st = $('#prep-state');
  if (st) { st.className = 'state'; st.textContent = t('prep.running'); }
  clearInterval(prepTimer);
  prepTimer = setInterval(async () => {
    let p;
    try { p = await invoke('prepare_progress'); } catch (e) { return; }
    if (!p) return;
    const s = $('#prep-state');
    if (s && p.line) s.textContent = p.line;
    if (!p.running) {
      clearInterval(prepTimer); prepTimer = null;
      const b = $('#btn-prepare');
      if (b) b.disabled = false;
      if (s) s.className = 'state ok';
      await message(t('prep.done'));
    }
  }, 500);
}
async function exportSettings() {
  if (!(await save())) return;
  try { const to = await invoke('export_settings'); if (to) await message(t('export.saved') + to); } catch (e) { await message(t('export.fail') + e); }
}
async function importSettings() {
  try {
    const p = await invoke('pick_settings_zip'); if (!p) return;
    if (!(await message(tf('import.ask', { count: p.count }), true))) return;
    await invoke('import_settings', { path: p.path });
    await message(t('import.done'));
    await boot();
  } catch (e) { await message(t('import.fail') + e); }
}

// ---------- the launcher's own settings dialog: the language and the banner colour ----------
let settingsEl = null, settingsBox = null, settingsKey = null;

function openSettings() {
  if (settingsEl) return;
  closeMenu();
  settingsEl = el('div', 'modal');
  settingsBox = el('div', 'dialog wide');
  settingsEl.append(settingsBox);
  settingsEl.onclick = (e) => { if (e.target === settingsEl) closeSettings(); };
  document.body.append(settingsEl);
  settingsKey = (e) => { if (e.key === 'Escape') closeSettings(); };
  document.addEventListener('keydown', settingsKey);
  buildSettings();
}
function closeSettings() {
  if (!settingsEl) return;
  settingsEl.remove(); settingsEl = null; settingsBox = null;
  document.removeEventListener('keydown', settingsKey); settingsKey = null;
}
function buildSettings() {
  const d = settingsBox;
  d.innerHTML = '';
  d.append(el('h2', 'stitle', esc(t('set.title'))));
  // the language
  const r1 = el('div', 'srow');
  r1.append(el('div', 't', `<b>${esc(t('set.lang.l'))}</b><span>${esc(t('set.lang.h'))}</span>`));
  V.setlang = LANG;
  const c1 = el('div', 'c');
  c1.append(makeSelect('setlang', I18N.langs.map(([tag, name]) => [name, tag]), changedUi));
  r1.append(c1);
  d.append(r1);
  // the banner colour
  const r2 = el('div', 'srow col');
  r2.append(el('div', 't', `<b>${esc(t('set.banner.l'))}</b><span>${esc(t('set.banner.h'))}</span>`));
  const sw = el('div', 'swatches'); sw.id = 'swatches';
  r2.append(sw);
  d.append(r2);
  markSwatches();
  // the game overlay panel's colour gradient (the F10 menu's own
  // panel_theme, moved here from the Graphics page; saved at once)
  const r3 = el('div', 'srow col');
  r3.append(el('div', 't', `<b>${esc(t('set.panel.l'))}</b><span>${esc(t('set.panel.h'))}</span>`));
  const osw = el('div', 'swatches'); osw.id = 'overlay-swatch';
  r3.append(osw);
  d.append(r3);
  markOverlaySwatches();
  const btns = el('div', 'dialog-btns');
  const done = el('button', 'btn primary', esc(t('set.done'))); done.type = 'button';
  done.onclick = () => { closeSettings(); toast(t('set.saved')); };
  btns.append(done);
  d.append(btns);
}
function markSwatches() {
  const sw = $('#swatches'); if (!sw) return;
  sw.innerHTML = '';
  BANNER_NAMES.forEach((v) => {
    const b = el('button', 'swatch' + (v === BANNER ? ' on' : '')); b.type = 'button';
    b.title = t('banner.' + v);
    b.innerHTML = `<i style="background:${BANNER_SWATCH[v]}"></i><span>${esc(t('banner.' + v))}</span>`;
    b.onclick = () => pickBanner(v);
    sw.append(b);
  });
}
function pickBanner(v) {
  if (BANNER === v) return;
  applyBanner(v);
  markSwatches();
  persistUi();
}
function markOverlaySwatches() {
  const sw = $('#overlay-swatch'); if (!sw) return;
  sw.innerHTML = '';
  THEME_NAMES.forEach((v) => {
    const b = el('button', 'swatch' + (v === V.panel ? ' on' : '')); b.type = 'button';
    b.title = t('theme.' + v);
    b.innerHTML = `<i style="background:${OVERLAY_SWATCH[v]}"></i><span>${esc(t('theme.' + v))}</span>`;
    b.onclick = () => pickOverlay(v);
    sw.append(b);
  });
}
function pickOverlay(v) {
  if (V.panel === v) return;
  V.panel = v;
  markOverlaySwatches();
  // the same line the game's F10 menu writes, saved at once
  invoke('save_panel_theme', { theme: v })
    .then(() => toast(t('set.panel.saved')))
    .catch((e) => { message(String(e)); });
}
async function persistUi() {
  try { await invoke('save_ui', { lang: LANG, banner: BANNER }); }
  catch (e) { await message(String(e)); }
}
function changedUi(id) {
  if (id !== 'setlang') return;
  const lang = V.setlang;
  if (lang === LANG) return;
  applyLang(lang); paintStatic(); persistUi();
  // what is typed in the key boxes stays when the pages are rebuilt
  const typed = Object.fromEntries(Object.entries(keyBoxes).map(([k, i]) => [k, i.value]));
  lists(); render();
  Object.entries(typed).forEach(([k, v]) => { if (keyBoxes[k]) keyBoxes[k].value = v; });
  paintGame(); update();
  const keep = current; current = -1; goto(PAGES[Math.max(0, keep)][0]);
  buildSettings();
}

// ---------- pages and navigation ----------
let current = -1;
function goto(name) {
  const i = PAGES.findIndex((p) => p[0] === name); if (i < 0 || i === current) return;
  closeMenu(); current = i;
  $('#pill').style.transform = `translateY(${44 * i}px)`;
  document.querySelectorAll('.nav-item').forEach((b, n) => b.classList.toggle('on', n === i));
  PAGES.forEach(([n]) => pageEl[n].classList.toggle('on', n === name));
  const w = pageEl[name].firstChild; w.querySelectorAll(':scope > *').forEach((c, n) => {
    c.classList.remove('rise'); void c.offsetWidth; c.style.animationDelay = Math.min(n, 9) * 40 + 'ms'; c.classList.add('rise');
  });
  pageEl[name].scrollTop = 0;
}

function render() {
  const nav = $('#nav'); nav.querySelectorAll('.nav-item').forEach((b) => b.remove());
  PAGES.forEach(([name, labelKey, ic]) => {
    const b = el('button', 'nav-item', `<i>${icon(ic)}</i>${esc(t(labelKey))}`); b.type = 'button'; b.onclick = () => goto(name); nav.append(b);
    let p = pageEl[name];
    if (!p) { p = el('section', 'page'); $('#pages').append(p); pageEl[name] = p; }
    p.innerHTML = ''; const w = el('div', 'wrap'); p.append(w);
    BUILDERS[name](w);
  });
}

async function boot() {
  snap = await invoke('snapshot'); hw = snap.hw;
  applyLang(snap.lang ?? 'en'); applyBanner(snap.banner ?? 'random'); paintStatic();
  notHere = [];
  if (hw.is_amd || hw.is_intel) notHere.push('dlss', 'dlss2', 'dlss3', 'dlss4', 'reflex', 'boost');
  if (hw.is_nvidia || hw.is_intel) notHere.push('antilag2');
  if (!hw.is_intel && (hw.is_amd || hw.is_nvidia)) notHere.push('xess3', 'xess4');
  ownUpscaler = hw.is_nvidia ? 'dlss' : 'fsr';
  lagDefault = hw.is_nvidia ? 'reflex' : hw.is_amd ? 'antilag2' : 'off';
  const lag = lists(); load(lag);

  const keep = current; current = -1;
  render();
  paintGame();
  if (snap.first_run) setRecommended(); else update();
  invoke('hero').then((d) => { if (d) $('#hero-img').style.backgroundImage = `url(${d})`; }).catch(() => {});
  goto(PAGES[Math.max(0, keep)][0]);
}

document.addEventListener('DOMContentLoaded', () => {
  paintIcons();
  $('#btn-min').onclick = () => appWindow.minimize();
  $('#btn-close').onclick = () => appWindow.close();
  $('#btn-settings').onclick = openSettings;
  $('#btn-save').onclick = async () => { if (await save()) toast(t('toast.saved')); };
  $('#btn-start').onclick = start;
  $('#btn-logs').onclick = () => invoke('open_logs').catch((e) => message(String(e)));
  $('#btn-zip').onclick = async () => { try { const z = await invoke('zip_logs'); if (!z) await message(t('toast.nologs')); } catch (e) { await message(String(e)); } };
  boot().catch((e) => message(t('boot.fail') + e));
});
