'use strict';
const $ = (id) => document.getElementById(id),
  all = (selector) => Array.from(document.querySelectorAll(selector));
const icons = {
  lock: '<rect x="5" y="10" width="14" height="11" rx="2.5"/><path d="M8 10V7a4 4 0 0 1 8 0v3m-4 5v1.5"/>',
  display: '<rect x="2" y="4" width="20" height="13" rx="2"/><path d="M8 21h8m-4-4v4"/>',
  print:
    '<path d="M6 9V3h12v6M6 17H4a2 2 0 0 1-2-2v-4a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2h-2M6 14h12v7H6zM18 12h.1"/>',
  ruler: '<path d="m3 15 12-12 6 6L9 21Zm4-4 2 2m1-5 2 2m1-5 2 2"/>',
  fit: '<path d="M3 9V4h5M16 4h5v5M3 15v5h5m8 0h5v-5"/><rect x="7" y="8" width="10" height="8" rx="1"/>',
  padded: '<rect x="2" y="4" width="20" height="16" rx="2"/><path d="M7 4v16M17 4v16"/>',
  folder:
    '<path d="M3 17.5V6a2 2 0 0 1 2-2h5l2.4 2.5H19a2 2 0 0 1 2 2V10M3 18l2.4-6.5A2.2 2.2 0 0 1 7.5 10H21a1 1 0 0 1 1 1.4l-2.4 7a2.3 2.3 0 0 1-2.2 1.6H5a2 2 0 0 1-2-2Z"/>',
  sample:
    '<path d="M14 3H6.5A1.5 1.5 0 0 0 5 4.5v15A1.5 1.5 0 0 0 6.5 21h11a1.5 1.5 0 0 0 1.5-1.5V8l-5-5ZM14 3v5h5M9 16l2-2 2 2M15 16l-1-1M9 10h.1"/>',
  plus: '<path d="M4.5 12h15M12 4.5v15"/>',
  minus: '<path d="M5 12h14"/>',
  x: '<path d="m5.5 5.5 13 13m-13 0 13-13"/>',
  square: '<rect x="5" y="5" width="14" height="14" rx="1.5"/>',
  down: '<path d="m6 9 6 6 6-6"/>',
  left: '<path d="m14.5 6-6 6 6 6"/>',
  right: '<path d="m9.5 6 6 6-6 6"/>',
  moon: '<path d="M20.7 13.8A9 9 0 1 1 10.2 3.3a7.5 7.5 0 0 0 10.5 10.5Z"/>',
  sun: '<circle cx="12" cy="12" r="4.3"/><path d="M12 2v2M12 20v2M2 12h2M20 12h2M5 5l1.5 1.5M17.5 17.5 19 19M5 19l1.5-1.5M17.5 6.5 19 5"/>',
  shield:
    '<path d="M12 2.3c2.4 2 5 2.9 8 3.5v5.7c0 4.8-4 8.3-8 10.2-4-1.9-8-5.4-8-10.2V5.8c3-.6 5.6-1.5 8-3.5Z"/><path d="m8.5 12 2.3 2.4 4.8-5"/>',
  help: '<circle cx="12" cy="12" r="9.25"/><path d="M9.4 9a2.7 2.7 0 1 1 4 2.5c-1 .5-1.4 1-1.4 2M12 16.8h.01"/>',
  info: '<circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 7.8h.01"/>',
  sliders:
    '<path d="M3 6h3m5 0h10M3 12h10m5 0h3M3 18h4m5 0h9"/><circle cx="8.5" cy="6" r="2.25"/><circle cx="15.5" cy="12" r="2.25"/><circle cx="9.5" cy="18" r="2.25"/>',
  reset: '<path d="M3.5 4v5h5M4 8.8a8.3 8.3 0 1 1 .5 7"/>',
  pages:
    '<rect x="8" y="3" width="12" height="15" rx="2"/><path d="M4 7v12a2 2 0 0 0 2 2h10m-4-10h4m-4-4h3"/>',
  check: '<path d="m4.5 12.5 5 5 10-11"/>',
  download: '<path d="M12 3v12m-5-5 5 5 5-5M4 15v3a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-3"/>',
  expand: '<path d="M9 4H4v5m11-5h5v5M4 15v5h5m6 0h5v-5"/>',
  shrink: '<path d="M4 9h5V4m11 5h-5V4M4 15h5v5m6 0v-5h5"/>',
};
const icon = (name) =>
  '<svg aria-hidden="true" class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.8">' +
  icons[name] +
  '</svg>';
const fileIcon =
  '<svg class="fileIcon" viewBox="0 0 30 34" aria-hidden="true"><path d="M7 1h12l8 8v21a3 3 0 0 1-3 3H7a3 3 0 0 1-3-3V4a3 3 0 0 1 3-3Z" fill="#fff0f0" stroke="#fd9e99"/><path d="M19 1v6a2 2 0 0 0 2 2h6" fill="#ffcfcd" stroke="#fd9e99"/><rect y="14" width="25" height="13" rx="3" fill="#f44b44"/><text x="12.5" y="23.5" font-size="9" font-weight="700" fill="white" text-anchor="middle">PDF</text></svg>';
all('[data-icon]').forEach((el) => (el.outerHTML = icon(el.dataset.icon)));
const bridge = window.chrome?.webview;
const post = (type, data = {}) => bridge?.postMessage({ type, ...data });
function on(id, fn) {
  $(id).onclick = fn;
}
function action(el, name) {
  el.title = name;
  el.setAttribute('aria-label', name);
}
function vis(id, visible) {
  $(id).hidden = !visible;
}
function label(id, value) {
  $(id).textContent = value;
}
function node(tag, cls = '', value = '') {
  const el = document.createElement(tag);
  el.className = cls;
  el.textContent = value;
  return el;
}
function filename(path) {
  return path.split(/[\\/]/).at(-1);
}
function stem(path) {
  return filename(path).replace(/\.pdf$/i, '');
}
function fmt(n, what) {
  return n.toLocaleString() + ' ' + what + (n === 1 ? '' : 's');
}
function bytes(n) {
  return n < 1048576 ? Math.ceil(n / 1024) + ' KB' : (n / 1048576).toFixed(1) + ' MB';
}
let files = [],
  active = null,
  sample = '',
  quality = 2,
  output = null,
  preview = null,
  token = 0,
  zoom = 1,
  busy = false;
let toastTimeout,
  undoAction,
  queuedExport = false,
  job = null,
  viewTimer;
function toast(message, undo = null) {
  clearTimeout(toastTimeout);
  undoAction = undo;
  label('notice', message);
  vis('toast', true);
  vis('undo', !!undo);
  toastTimeout = setTimeout(dismiss, undo ? 7500 : 5500);
}
function dismiss() {
  vis('toast', false);
  undoAction = null;
}
on('dismiss', dismiss);
on('undo', () => {
  const f = undoAction;
  dismiss();
  if (!busy) f?.();
});
all('[data-window]').forEach((el) => (el.onclick = () => post(el.dataset.window)));
$('bar').onmousedown = (e) => {
  if (e.button === 0 && !e.target.closest('button') && e.detail === 1) post('drag');
};
$('bar').ondblclick = (e) => {
  if (!e.target.closest('button')) post('max');
};
function theme(dark) {
  document.documentElement.classList.toggle('dark', dark);
  $('theme').innerHTML = icon(dark ? 'sun' : 'moon');
  action($('theme'), dark ? 'Light mode' : 'Dark mode');
}
on('theme', () => {
  theme(!document.documentElement.classList.contains('dark'));
  savePrefs();
});
on('help', () => $('guide').showModal());
all('[data-dismiss]').forEach((b) => (b.onclick = () => b.closest('dialog').close()));
all('dialog').forEach(
  (d) =>
    (d.onclick = (e) => {
      if (e.target === d && !d.matches(':hover')) d.close();
    }),
);
function hideTip() {
  vis('tooltip', false);
}
for (const b of all('.info')) {
  b.innerHTML = icon('info');
  b.setAttribute('aria-label', b.dataset.tip);
  const show = () => {
    const box = b.getBoundingClientRect(),
      t = $('tooltip');
    label('tooltip', b.dataset.tip);
    vis('tooltip', true);
    t.style.left = Math.min(innerWidth - t.offsetWidth - 14, box.x - 26) + 'px';
    t.style.top =
      (box.bottom + 12 + t.offsetHeight > innerHeight ? box.top - 8 - t.offsetHeight : box.bottom + 8) +
      'px';
  };
  b.onfocus = b.onmouseenter = show;
  b.onmouseleave = b.onblur = hideTip;
  b.onclick = (e) => {
    e.preventDefault();
    show();
  };
}
$('settings').onscroll = hideTip;
function choose() {
  if (!busy) post('choose');
}
on('browse', choose);
on('add', choose);
on('sample', () => add([sample]));
$('empty').onclick = (e) => {
  if (!e.target.closest('button')) choose();
};
let depth = 0;
window.addEventListener('dragenter', (e) => {
  e.preventDefault();
  depth++;
  if (!busy && !document.querySelector('dialog[open]') && e.dataTransfer.types.includes('Files'))
    vis('drag', true);
});
window.addEventListener('dragover', (e) => {
  e.preventDefault();
  e.dataTransfer.dropEffect = busy ? 'none' : 'copy';
});
window.addEventListener('dragleave', () => {
  if (--depth <= 0) {
    depth = 0;
    vis('drag', false);
  }
});
window.addEventListener('drop', (e) => {
  e.preventDefault();
  depth = 0;
  vis('drag', false);
  if (busy || document.querySelector('dialog[open]')) return;
  const dropped = Array.from(e.dataTransfer.files);
  if (!dropped.length) return toast('Drop PDF files from File Explorer.');
  try {
    bridge.postMessageWithAdditionalObjects({ type: 'drop' }, dropped);
  } catch {
    toast('Use Browse files to choose PDFs from this location.');
  }
});
function add(paths) {
  if (!paths?.length || busy) return;
  dismiss();
  let rejected = 0,
    duplicates = 0;
  const seen = new Set(files.map((f) => f.path.toLowerCase()));
  let first;
  for (const path of paths) {
    if (!/\.pdf$/i.test(path)) {
      rejected++;
      continue;
    }
    if (seen.has(path.toLowerCase())) {
      duplicates++;
      continue;
    }
    seen.add(path.toLowerCase());
    const file = { path, page: 1 };
    files.push(file);
    first ??= file;
    post('inspect', { path });
  }
  if (first) select(first);
  if (rejected) toast('Only PDF files can be added. Other files were skipped.');
  else if (duplicates) toast('Files already in the list were skipped.');
}
function remove(file) {
  if (busy) return;
  const old = files.slice(),
    selected = active,
    i = files.indexOf(file);
  files = file ? files.filter((f) => f !== file) : [];
  select(files.includes(active) ? active : files[Math.max(0, Math.min(i, files.length - 1))]);
  toast(file ? 'Removed ' + filename(file.path) : 'Cleared the file list', () => {
    const extras = files.filter((f) => !old.some((x) => x.path === f.path));
    files = [...old, ...extras];
    for (const f of old) if (!f.pages && !f.error) post('inspect', { path: f.path });
    select(selected);
  });
}
on('clear', () => remove(null));
function list() {
  const scroll = $('queue').scrollTop;
  const items = files.map((f) => {
    const row = node('div', 'entry' + (f === active ? ' active' : ''));
    const b = node('button', 'choose');
    b.title = f.path;
    b.setAttribute('aria-pressed', f === active);
    b.innerHTML = fileIcon;
    b.append(
      node('span', 'filename', filename(f.path)),
      node('span', 'grow'),
      node(
        'span',
        f.error ? 'meta bad' : 'meta',
        f.error ? 'Unavailable' : !f.pages ? 'Reading…' : fmt(f.pages, 'page') + ' · ' + bytes(f.bytes),
      ),
    );
    b.onclick = () => select(f);
    const x = node('button', 'icon');
    action(x, 'Remove ' + filename(f.path));
    x.innerHTML = icon('x');
    x.onclick = () => remove(f);
    row.append(b, x);
    return row;
  });
  $('queue').replaceChildren(...items);
  $('queue').scrollTop = scroll;
  label('count', files.length);
  vis('empty', !files.length);
  vis('loaded', !!files.length);
}
function select(file) {
  active = file || null;
  zoom = 1;
  if (!active) expand(false);
  list();
  document.querySelector('.entry.active')?.scrollIntoView({ block: 'nearest' });
  requestPreview();
  refresh();
}
function requestPreview() {
  clearTimeout(viewTimer);
  token++;
  preview = null;
  $('proof').removeAttribute('src');
  vis('canvas', false);
  vis('pending', true);
  label('pending', active?.error || 'Preparing preview…');
  if (active?.pages) {
    viewTimer = setTimeout(
      () =>
        post('preview', { path: active.path, page: active.page, remove: $('remove').checked, token }),
      60,
    );
  }
  pageControls();
}
function pageControls() {
  $('current').value = active?.page || 1;
  $('current').disabled = !active?.pages;
  $('current').style.width = Math.max(36, 15 + String(active?.pages || 0).length * 9) + 'px';
  label('pages', 'of ' + (active?.pages || '–'));
  $('prev').disabled = !(active?.page > 1);
  $('next').disabled = !(active?.page < active?.pages);
  label('zoom', zoom === 1 ? 'Fit' : Math.round(zoom * 100) + '%');
  $('in').disabled = !preview || zoom >= 5;
  $('out').disabled = !preview || zoom <= 1;
}
function go(n) {
  if (!active?.pages) return;
  n = Math.round(Math.min(active.pages, Math.max(1, Number(n) || active.page)));
  if (n !== active.page) {
    active.page = n;
    requestPreview();
    refresh();
  } else pageControls();
}
on('prev', () => go(active.page - 1));
on('next', () => go(active.page + 1));
$('current').onchange = (e) => go(e.target.value);
$('current').onfocus = (e) => e.target.select();
$('current').onkeydown = (e) => {
  if (e.key === 'Enter') e.target.blur();
};
function expand(on) {
  document.body.classList.toggle('expanded', on);
  $('expand').innerHTML = icon(on ? 'shrink' : 'expand');
  action($('expand'), on ? 'Exit expanded preview (Esc)' : 'Expand preview (F)');
  fit();
}
on('expand', () => expand(!document.body.classList.contains('expanded')));
function zoomBy(delta) {
  zoom = delta === 0 ? 1 : Math.max(1, Math.min(5, zoom + delta));
  fit();
  pageControls();
  const v = $('viewport');
  v.scrollTo((v.scrollWidth - v.clientWidth) / 2, (v.scrollHeight - v.clientHeight) / 2);
}
on('zoom', () => zoomBy(0));
on('in', () => zoomBy(0.5));
on('out', () => zoomBy(-0.5));
$('canvas').ondblclick = () => zoomBy(zoom > 1 ? 0 : 1);
all('[data-bg]').forEach(
  (b) =>
    (b.onclick = () => {
      all('[data-bg]').forEach((x) => x.setAttribute('aria-pressed', x === b));
      $('canvas').classList.toggle('checks', b.dataset.bg === 'check');
      $('canvas').style.backgroundColor = { light: '#fff', dark: '#252637' }[b.dataset.bg] || '';
    }),
);
function fit() {
  if (!preview) return;
  const [w, h] = pixels(preview.width, preview.height);
  const v = $('viewport'),
    c = $('canvas');
  v.classList.toggle('zoomed', zoom > 1);
  const ratio = w > 0 && h > 0 ? w / h : preview.width / preview.height;
  const height = Math.max(1, Math.min(v.offsetHeight - 38, (v.offsetWidth - 38) / ratio));
  c.style.height = height * zoom + 'px';
  c.style.width = height * ratio * zoom + 'px';
  // Outline the actual PDF boundary when a fixed canvas inserts transparent margins.
  const [pw, ph] =
    sizing.mode === 'canvas' && exactSize
      ? layoutFor(preview.width, preview.height, { ...sizing, auto: false }, false).fit
      : [w, h];
  const proof = $('proof').style;
  proof.width = (pw / w) * 100 + '%';
  proof.height = (ph / h) * 100 + '%';
  proof.left = (Math.floor((w - pw) / 2) / w) * 100 + '%';
  proof.top = (Math.floor((h - ph) / 2) / h) * 100 + '%';
}
let pan;
$('viewport').addEventListener('pointerdown', (ev) => {
  if (zoom <= 1 || !preview || ev.button !== 0) return;
  const v = ev.currentTarget;
  v.setPointerCapture(ev.pointerId);
  pan = { x: ev.clientX + v.scrollLeft, y: ev.clientY + v.scrollTop };
  v.classList.add('panning');
});
$('viewport').onpointermove = (ev) => {
  if (!pan) return;
  ev.currentTarget.scrollTo(pan.x - ev.clientX, pan.y - ev.clientY);
};
$('viewport').onlostpointercapture = () => {
  pan = null;
  $('viewport').classList.remove('panning');
};
new ResizeObserver(fit).observe($('viewport'));

// A preset is a set of bounds. Fit decisions always use the current PDF page,
// including when a single document contains both portrait and landscape pages.
const screen = (id, label, a, b, auto = true) => ({
  id,
  kind: 'screen',
  mode: 'canvas',
  label,
  a,
  b,
  auto,
});
const printDpi = (a, label) => ({ id: 'dpi' + a, kind: 'print', mode: 'dpi', label, a });
const presets = [
  screen('hd', 'HD', 1280, 720),
  screen('fullhd', 'Full HD', 1920, 1080),
  screen('dci2k', '2K DCI', 2048, 1080),
  screen('qhd', 'QHD', 2560, 1440),
  screen('uhd', '4K UHD', 3840, 2160),
  screen('uhd8', '8K UHD', 7680, 4320),
  screen('classic', 'Classic 4:3', 1600, 1200),
  screen('square', 'Square', 1080, 1080, false),
  screen('portrait', 'Portrait', 1080, 1350, false),
  screen('vertical', 'Vertical', 1080, 1920, false),
  printDpi(72, 'Draft'),
  printDpi(96, 'Screen'),
  printDpi(144, 'Everyday'),
  printDpi(150, 'Proof'),
  printDpi(300, 'Print'),
  printDpi(600, 'Fine detail'),
  printDpi(1200, 'Line art'),
];
const customSize = (mode, a, b) => ({
  id: 'custom',
  kind: 'custom',
  mode,
  a,
  b: mode === 'canvas' ? b : undefined,
  label: { dpi: 'Custom DPI', edge: 'Long edge', canvas: 'Custom' }[mode],
});
const fullHD = presets.find((p) => p.id === 'fullhd');
let sizing = fullHD,
  exactSize = false,
  draft,
  draftMode;
function layoutFor(width, height, p = sizing, exact = exactSize) {
  const { a, b, mode } = p;
  const flip = !!p.auto && ((width < height && a > b) || (width > height && a < b));
  const bounds = flip ? [b, a] : [a, b];
  const scale =
    mode === 'dpi'
      ? a / 72
      : mode === 'edge'
        ? a / Math.max(width, height)
        : Math.min(bounds[0] / width, bounds[1] / height);
  const fit = [width, height].map((n) => Math.max(1, Math.round(n * scale)));
  return {
    fit,
    flip,
    output: mode === 'canvas' && exact ? [a, b] : fit,
    different: mode === 'canvas' && (fit[0] !== a || fit[1] !== b),
  };
}
function pixels(width, height) {
  return layoutFor(width, height).output;
}
const resolutionValue = (p) =>
  p.mode === 'canvas' ? p.a + ' × ' + p.b : p.a + (p.mode === 'dpi' ? ' DPI' : ' px');
function sizeSpec() {
  if (sizing.mode === 'edge') return String(sizing.a);
  if (sizing.mode === 'dpi') return sizing.a + 'dpi';
  return (exactSize ? '' : sizing.auto ? 'auto:' : 'fit:') + sizing.a + 'x' + sizing.b;
}
function sizeError(p = sizing, exact = exactSize) {
  if (!Number.isInteger(p.a) || p.a < 1 || (p.mode === 'canvas' && (!Number.isInteger(p.b) || p.b < 1)))
    return 'Enter a whole number greater than zero.';
  if ((p.mode === 'canvas' && Math.max(p.a, p.b) > 32768) || (p.mode === 'edge' && p.a > 32768))
    return 'Choose up to 32,768 pixels per side.';
  if (exact && p.mode === 'canvas' && p.a * p.b > 150000000)
    return 'Choose a canvas up to 150 megapixels.';
  // Do not reject a selected range because an excluded cover page is oversized.
  const range = selectedPages();
  const dims = [
    ...(range.first > 1 ? [] : files.filter((f) => f.width)),
    ...(preview && !range.excluded ? [preview] : []),
  ];
  for (const page of dims) {
    const [w, h] = layoutFor(page.width, page.height, p, exact).output;
    if (w > 32768 || h > 32768 || w * h > 150000000)
      return 'Reduce the size to 32,768 px per side and 150 megapixels or less.';
  }
  return '';
}
function updateResolution(error) {
  label('resLabel', sizing.label);
  label('resValue', resolutionValue(sizing));
  $('resIcon').innerHTML = icon(
    sizing.mode === 'dpi' ? 'print' : sizing.mode === 'edge' ? 'ruler' : 'display',
  );
  vis('fitModes', sizing.mode === 'canvas');
  $('fitPage').setAttribute('aria-pressed', !exactSize);
  $('exact').setAttribute('aria-pressed', exactSize);
  const plan = preview && sizing.mode === 'canvas' ? layoutFor(preview.width, preview.height) : null;
  const show = plan?.different && !error;
  vis('fitNote', show);
  $('canvas').classList.toggle('padded', !!show && exactSize);
  if (!show) return;
  const dims = plan.fit.join(' × ') + ' px';
  if (exactSize) {
    label('fitText', 'This page has a different aspect ratio. Exact size adds transparent margins.');
    label('useFit', 'Fit to ' + dims);
    $('useFit').title = 'Use the best fit for each page, without extra margins';
  } else {
    label(
      'fitText',
      'Using ' + dims + ' to match ' + (plan.flip ? 'this portrait page.' : 'this page’s proportions.'),
    );
  }
  vis('useFit', exactSize);
}
function changeFit(exact) {
  exactSize = exact;
  refresh();
  savePrefs();
}
on('exact', () => changeFit(true));
on('fitPage', () => changeFit(false));
on('useFit', () => {
  changeFit(false);
  $('fitPage').focus({ preventScroll: true });
});

function savePrefs() {
  post('preferences', {
    data: {
      dark: document.documentElement.classList.contains('dark'),
      quality,
      preset: sizing.id,
      mode: sizing.mode,
      a: sizing.a,
      b: sizing.b,
      exact: exactSize,
    },
  });
}
function applyPrefs(p) {
  if (p?.dark !== undefined) theme(!!p.dark);
  setQuality([1, 2, 3, 4].includes(p?.quality) ? p.quality : 2);
  const legacy = !!p?.sizes && !p?.preset;
  const mode = p?.mode;
  const a = Number(legacy ? p.sizes[mode] : p?.a);
  const b = Number(legacy ? p.height : p?.b);
  const valid = (n) => Number.isInteger(n) && n > 0 && n <= 99999;
  const match = presets.find((x) =>
    legacy ? x.mode === mode && x.a === a && (mode !== 'canvas' || x.b === b) : x.id === p?.preset,
  );
  const validCustom =
    ['edge', 'dpi', 'canvas'].includes(mode) && valid(a) && (mode !== 'canvas' || valid(b));
  sizing = match || (validCustom ? customSize(mode, a, b) : fullHD);
  // Preserve old fixed-canvas projects exactly on upgrade.
  exactSize = sizing.mode === 'canvas' && (legacy || p?.exact === true);
  refresh();
}
function setQuality(n) {
  quality = n;
  all('[data-q]').forEach((b) => b.setAttribute('aria-pressed', Number(b.dataset.q) === quality));
}
all('[data-q]').forEach(
  (b) =>
    (b.onclick = () => {
      setQuality(+b.dataset.q);
      savePrefs();
    }),
);

const picker = $('sizePicker');
function placePicker() {
  if (!picker.open) return;
  const r = $('resolution').getBoundingClientRect();
  picker.style.width = Math.round(r.width) + 'px';
  picker.style.left = Math.round(r.left) + 'px';
  const top = Math.min(r.bottom + 6, Math.max(10, innerHeight - picker.offsetHeight - 12));
  picker.style.top = Math.round(top) + 'px';
}
function commitSize(p) {
  sizing = p;
  exactSize = p.mode === 'canvas' && draft.exact;
  picker.close();
  refresh();
  savePrefs();
}
function showGroup(group) {
  all('[data-kind]').forEach((b) => b.setAttribute('aria-pressed', b.dataset.kind === group));
  const custom = group === 'custom';
  vis('presetList', !custom);
  vis('customPanel', custom);
  if (custom) {
    setDraftMode(draftMode);
  } else {
    const rows = presets
      .filter((p) => p.kind === group)
      .map((p) => {
        const b = node('button', 'preset');
        b.dataset.preset = p.id;
        b.setAttribute('aria-pressed', p.id === sizing.id);
        const glyph = node('span', 'presetMark');
        if (group === 'screen') {
          glyph.innerHTML =
            '<svg class="boxIcon" viewBox="0 0 24 24" aria-hidden="true"><rect rx="2" stroke="currentColor" stroke-width="1.7" fill="none"/></svg>';
          const box = glyph.querySelector('rect'),
            factor = 19 / Math.max(p.a, p.b);
          for (const [k, v] of Object.entries({
            width: p.a * factor,
            height: p.b * factor,
            x: (24 - p.a * factor) / 2,
            y: (24 - p.b * factor) / 2,
          }))
            box.setAttribute(k, v);
        } else glyph.innerHTML = icon('print');
        b.append(
          glyph,
          node('span', '', p.label),
          node('span', 'grow'),
          node('span', 'presetDims', resolutionValue(p)),
        );
        const chosen = node('span', 'chosen');
        chosen.innerHTML = icon('check');
        b.append(chosen);
        b.onclick = () => commitSize(p);
        return b;
      });
    $('presetList').replaceChildren(...rows);
    $('presetList').scrollTop = 0;
  }
  placePicker();
}
function draftSize() {
  const parse = (value) => (/^\d+$/.test(value) ? Number(value) : NaN);
  return customSize(draftMode, parse($('size').value), parse($('height').value));
}
function checkDraft() {
  const value = draftSize();
  const problem = sizeError(value, draft.exact);
  $('applySize').disabled = !!problem;
  $('customHint').classList.toggle('invalid', !!problem);
  label(
    'customHint',
    problem ||
      {
        canvas: 'Fit within these dimensions or keep the exact canvas with transparent margins.',
        dpi: 'Use the physical size of each page to calculate pixels.',
        edge: 'The shorter side follows the page proportions.',
      }[value.mode],
  );
  placePicker();
}
function setDraftMode(mode) {
  draftMode = mode;
  $('sizeMode').value = mode;
  $('size').value = draft[mode];
  $('height').value = draft.height;
  $('size').setAttribute(
    'aria-label',
    { dpi: 'Resolution in DPI', edge: 'Long edge in pixels', canvas: 'Width in pixels' }[mode],
  );
  label('unit', mode === 'dpi' ? 'DPI' : 'px');
  vis('heightBox', mode === 'canvas');
  vis('times', mode === 'canvas');
  checkDraft();
}
$('sizeMode').onchange = () => setDraftMode($('sizeMode').value);
for (const id of ['size', 'height']) {
  $(id).oninput = (e) => {
    draft[id === 'size' ? draftMode : 'height'] = e.target.value;
    checkDraft();
  };
  $(id).onfocus = (e) => e.target.select();
  $(id).onkeydown = (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      $('applySize').click();
    }
  };
}
on('applySize', () => {
  const p = draftSize();
  if (!sizeError(p, draft.exact)) commitSize(p);
});
on('resolution', () => {
  hideTip();
  draft = { dpi: 144, edge: 2048, canvas: 1920, height: 1080, exact: exactSize };
  draftMode = sizing.mode;
  draft[draftMode] = sizing.a;
  if (sizing.b) draft.height = sizing.b;
  $('resolution').setAttribute('aria-expanded', 'true');
  showGroup(sizing.kind);
  picker.showModal();
  placePicker();
  const sel = picker.querySelector('#presetList:not([hidden]) .preset[aria-pressed="true"]');
  if (sel) {
    sel.focus({ preventScroll: true });
    sel.scrollIntoView({ block: 'nearest' });
  } else $('size').focus();
});
all('[data-kind]').forEach((b) => (b.onclick = () => showGroup(b.dataset.kind)));
picker.addEventListener('close', () => $('resolution').setAttribute('aria-expanded', 'false'));
picker.onclick = (e) => {
  if (e.target !== picker) return;
  const r = picker.getBoundingClientRect();
  if (e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom)
    picker.close();
};
picker.onkeydown = (e) => {
  if (e.target.matches('input,select')) return;
  if (['ArrowLeft', 'ArrowRight'].includes(e.key)) {
    e.preventDefault();
    const tabs = all('[data-kind]'),
      i = tabs.findIndex((b) => b.getAttribute('aria-pressed') === 'true');
    const b = tabs[(i + (e.key === 'ArrowRight' ? 1 : 2)) % 3];
    b.focus();
    b.click();
  } else if (['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(e.key) && !$('presetList').hidden) {
    e.preventDefault();
    const rows = all('.preset'),
      i = rows.indexOf(e.target);
    const n =
      e.key === 'Home'
        ? 0
        : e.key === 'End'
          ? rows.length - 1
          : e.key === 'ArrowDown'
            ? i + 1
            : i <= 0
              ? rows.length - 1
              : i - 1;
    rows[n % rows.length].focus();
  }
};
window.addEventListener('resize', placePicker);

function pageSpec() {
  return $('rangeMode').value === 'all' ? 'all' : $('range').value.trim().replace(/[–—]/g, '-');
}
function selectedPages() {
  const spec = pageSpec();
  if (spec === 'all') return { total: files.reduce((n, f) => n + (f.pages || 0), 0) };
  if (!/^\d+(\s*-\s*\d+)?(\s*,\s*\d+(\s*-\s*\d+)?)*$/.test(spec))
    return { error: 'Enter page numbers or ranges, such as 1, 3-5.' };
  const ranges = spec
    .split(',')
    .map((part) => {
      const [a, b] = part.split('-').map(Number);
      return [a, b ?? a];
    })
    .sort((a, b) => a[0] - b[0]);
  let end = 0,
    count = 0;
  for (const [a, b] of ranges) {
    if (a < 1 || b < a || b > 2147483647)
      return { error: 'Start at page 1 or higher and use ascending ranges.' };
    count += Math.max(0, b - Math.max(end, a - 1));
    end = Math.max(end, b);
  }
  const short = files.filter((f) => f.pages && f.pages < end);
  if (short.length)
    return {
      error:
        filename(short[0].path) +
        ' has ' +
        fmt(short[0].pages, 'page') +
        '. Adjust the range for all files.',
    };
  return {
    total: count * files.length,
    first: ranges[0][0],
    excluded: active && !ranges.some(([a, b]) => a <= active.page && b >= active.page),
  };
}
$('rangeMode').onchange = () => {
  const custom = $('rangeMode').value === 'range';
  vis('range', custom);
  refresh();
  if (custom) $('range').focus();
};
$('range').oninput = refresh;
$('range').onchange = () => {
  const { first } = selectedPages();
  if (first) go(first);
};
$('remove').onchange = () => {
  requestPreview();
  refresh();
};
$('one').onchange = refresh;
function needsFolder() {
  return !output && ($('one').checked || files.some((f) => f.path === sample));
}
on('folder', () => {
  queuedExport = false;
  post('location');
});
on('auto', () => {
  output = null;
  refresh();
});
on('reset', () => {
  $('rangeMode').value = 'all';
  $('range').value = '';
  vis('range', false);
  $('one').checked = false;
  $('remove').checked = false;
  output = null;
  applyPrefs();
  requestPreview();
  refresh();
  savePrefs();
  $('settings').scrollTop = 0;
  toast('Default export settings restored.');
});
function refresh() {
  const error = sizeError(),
    range = selectedPages(),
    one = $('one').checked;
  vis('excluded', !!range.excluded);
  vis('sizeProblem', !!error);
  label('sizeProblem', error);
  vis('pageProblem', !!range.error);
  label('pageProblem', range.error || '');
  updateResolution(error);
  const dims = preview && !error ? pixels(preview.width, preview.height) : null;
  label('pixels', dims ? dims.join(' × ') + ' px' : '');
  vis('fillNote', !!preview && $('remove').checked);
  label(
    'fillNote',
    preview?.removed ? 'Page fill removed in this preview.' : 'No solid fill found on this page.',
  );
  const target = output || (needsFolder() ? 'Choose on export' : 'Next to original PDFs');
  label('destination', output ? filename(output) || output : target);
  label('browseText', needsFolder() ? 'Browse' : 'Change');
  $('folder').title = target;
  vis('auto', !!output);
  const base = active ? stem(active.path) : 'Drawing';
  const n = (range.excluded ? range.first : active?.page) || range.first || 1;
  const example = one
    ? base + '_' + String(n).padStart(2, '0') + '.png'
    : base +
      '-png\\page-' +
      String(n).padStart(Math.max(3, String(active?.pages || 1).length), '0') +
      '.png';
  label('example', example);
  $('example').title = example;
  vis('example', one);
  const waiting = files.some((f) => !f.pages && !f.error),
    invalid = files.some((f) => f.error);
  vis('summary', !!files.length && !busy);
  $('summary').firstElementChild.textContent = fmt(files.length, 'PDF');
  $('summary').lastElementChild.textContent = invalid
    ? 'Remove unavailable files'
    : waiting
      ? 'Reading files…'
      : error || range.error
        ? 'Check settings'
        : fmt(range.total, 'PNG');
  $('export').disabled = busy || !files.length || invalid || waiting || !!error || !!range.error;
  $('export').querySelector('span').textContent =
    files.length && needsFolder() ? 'Choose folder & export' : 'Export PNGs';
  fit();
}
function lock(enabled) {
  busy = enabled;
  vis('progress', busy);
  vis('export', !busy);
  for (const el of [$('settings'), $('workspace'), $('reset')]) el.inert = busy;
  refresh();
}
function start() {
  if ($('export').disabled) return;
  if (needsFolder()) {
    queuedExport = true;
    post('location');
    return;
  }
  dismiss();
  expand(false);
  hideTip();
  job = { total: selectedPages().total, saved: 0, removed: 0, failures: [], folders: new Set() };
  $('meter').max = job.total;
  $('meter').value = 0;
  label('progressText', 'Preparing export…');
  label('detail', '');
  $('cancel').disabled = false;
  label('cancel', 'Cancel');
  lock(true);
  post('export', {
    files: files.map((f) => f.path),
    output,
    one: $('one').checked,
    size: sizeSpec(),
    pages: pageSpec(),
    quality,
    remove: $('remove').checked,
  });
}
on('export', start);
on('cancel', () => {
  post('cancel');
  $('cancel').disabled = true;
  label('cancel', 'Stopping…');
});
function finish(data) {
  if (!job) return;
  lock(false);
  const { saved, folders, failures, removed } = job;
  if (data.error && !failures.length) failures.push(data.error);
  const issue = data.stopped || failures.length;
  $('resultIcon').innerHTML = icon(issue ? 'info' : 'check');
  label(
    'resultTitle',
    data.stopped
      ? 'Export stopped'
      : failures.length
        ? saved
          ? 'Partial export'
          : 'Export failed'
        : fmt(saved, 'PNG') + ' exported',
  );
  let note = issue
    ? (saved ? fmt(saved, 'PNG') + ' saved. ' : '') +
      (failures.length ? 'Check the details below.' : 'Completed files are ready.')
    : 'Saved to ' + fmt(folders.size, 'folder') + '.';
  if ($('remove').checked && saved) note += ' Removed a solid fill on ' + fmt(removed, 'page') + '.';
  label('resultNote', note);
  $('details').replaceChildren();
  for (const error of failures) $('details').append(node('div', 'errorLine', error));
  for (const path of folders) {
    const line = node('div', 'detailsLine');
    line.innerHTML = icon('folder');
    const text = node('span', '', path);
    line.title = path;
    line.append(text);
    if (folders.size > 1) {
      const open = node('button', 'plain', 'Open');
      open.onclick = () => post('open', { path });
      line.append(open);
    }
    $('details').append(line);
  }
  vis('reveal', folders.size === 1);
  on('reveal', () => {
    post('open', { path: [...folders][0] });
    $('result').close();
  });
  if ($('guide').open) $('guide').close();
  $('result').showModal();
  (folders.size === 1 ? $('reveal') : $('finish')).focus();
  job = null;
}
let redraw = false;
function syncFiles() {
  if (redraw) return;
  redraw = true;
  requestAnimationFrame(() => {
    list();
    refresh();
    redraw = false;
  });
}
function receive(d) {
  const file = d.path && files.find((f) => f.path === d.path);
  switch (d.type) {
    case 'ready':
      sample = d.sample;
      applyPrefs(d.prefs);
      add(d.files);
      break;
    case 'add':
      add(d.files);
      break;
    case 'info':
      if (!file) break;
      Object.assign(file, d);
      if (file === active) requestPreview();
      syncFiles();
      break;
    case 'preview':
      if (d.token !== token || file !== active) break;
      preview = d;
      $('proof').src = 'data:image/png;base64,' + d.image;
      vis('canvas', true);
      vis('pending', false);
      pageControls();
      refresh();
      break;
    case 'folder':
      if (d.path) {
        output = d.path;
        refresh();
        if (queuedExport) start();
      }
      queuedExport = false;
      break;
    case 'pickerError':
      queuedExport = false;
      toast(d.message);
      break;
    case 'notice':
      toast(d.message);
      break;
    case 'rendering':
      label('progressText', 'Exporting ' + (job.saved + 1) + ' of ' + job.total);
      label('detail', filename(d.path) + ' · Page ' + d.page);
      break;
    case 'saved':
      job.folders.add(d.folder);
      $('meter').value = ++job.saved;
      if (d.removed) job.removed++;
      break;
    case 'failed':
      job.failures.push(filename(d.path) + ' — ' + d.message);
      break;
    case 'done':
      finish(d);
      break;
    case 'error':
      if (d.action === 'export') finish({ error: d.message });
      else if (d.action === 'inspect' && file) {
        file.error = d.message;
        if (file === active) requestPreview();
        syncFiles();
      } else if (d.action === 'preview' && d.token === token) label('pending', d.message);
      break;
  }
}
document.addEventListener('keydown', (e) => {
  if (e.key === 'Escape') {
    hideTip();
    dismiss();
  }
  if (document.querySelector('dialog[open]') || busy) return;
  if (e.ctrlKey && e.key.toLowerCase() === 'o') {
    e.preventDefault();
    choose();
    return;
  }
  if (e.ctrlKey && e.key === 'Enter') {
    e.preventDefault();
    start();
    return;
  }
  if (e.key === 'F1') {
    e.preventDefault();
    $('guide').showModal();
    return;
  }
  if (e.key === 'Escape') expand(false);
  if (!active || e.target.matches('input,select') || e.ctrlKey || e.altKey) return;
  if (e.key === 'ArrowLeft') go(active.page - 1);
  if (e.key === 'ArrowRight') go(active.page + 1);
  if (e.key.toLowerCase() === 'f') $('expand').click();
  if (e.key === '0') zoomBy(0);
});
bridge?.addEventListener('message', (e) => receive(e.data));
refresh();
post('ready');
