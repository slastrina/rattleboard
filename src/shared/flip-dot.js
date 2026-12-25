// The flip-dot board, and <rattle-board>, which shows a message on whichever kind of board is
// set: split flaps (split-flap.js, loaded first) or flip dots. The picture format, the letters
// and the colour tiles' textures follow crates/rattleboard-core/src/dots.rs.
(function () {
  if (customElements.get('flip-dot-board')) return;
  const CELL_W = 6, CELL_H = 8, DOT_MS = 110, SWEEP_MS = 420;
  const FONT_CODES = [...Array(36).keys()].map(i => i + 1).concat([37, 38, 39, 40, 41, 42, 44, 46, 47, 48, 49, 50, 52, 53, 54, 55, 56, 59, 60, 62]);
  const FONT = '7e1111117e7f494949363e414141227f4141221c7f494949417f090909013e4149497a7f0808087f00417f41002040413f017f081422417f404040407f020c027f7f0408107f3e4141413e7f090909063e4151215e7f09192946464949493101017f01013f4040403f1f2040201f3f4038403f63140814630708700807615149454300427f400042615149462141454b311814127f1027454545393c4a49493001710905033649494936064949291e3e5149453e00005f0000324979413e147f147f14242a7f2a12001c2241000041221c00080808080808083e0808364955225014141414140056360000003636000000000700000007000700231308646200503000000060600000201008040202015109060609090600';
  const GLYPH = {};
  FONT_CODES.forEach((c, k) => { GLYPH[c] = [0, 1, 2, 3, 4].map(i => parseInt(FONT.substr(k * 10 + i * 2, 2), 16)); });

  // The lit side's colour, then red to white for boards of many colours.
  const LIT = { yellow: '#f4d91f', white: '#f3f1ec', green: '#5fdc4a', orange: '#ff7a1f', red: '#f0402f', blue: '#3f9bff' };
  const COLORS = ['', '', '#e23b2e', '#f07c22', '#f4cf2c', '#35b45c', '#3a7fe8', '#9159d8', '#f3f1ec'];
  const FIN = {
    black: { frame: '#0a0a0a', panel: '#0c0c0d', off: '#1d1e1f', hi: 'rgba(255,255,255,.06)' },
    white: { frame: '#ecebe6', panel: '#111112', off: '#222324', hi: 'rgba(255,255,255,.7)' }
  };

  // A colour tile's dots: its colour, or on a board of one colour a texture of its own.
  function chipDot(code, x, y, multi) {
    if (code === 70) return 0;
    if (code === 71) return 1;
    if (multi) return code - 61;
    switch (code) {
      case 63: return x % 3 === 1 && y % 4 === 1 ? 0 : 1;
      case 64: return (x + 2 * y) % 4 ? 1 : 0;
      case 65: return (x + y) % 2 ? 0 : 1;
      case 66: return y % 2 ? 0 : 1;
      case 67: return x % 2 ? 0 : 1;
      case 68: return (x + y) % 3 ? 0 : 1;
      default: return 1;
    }
  }
  function cells(grid, rows, cols, multi) {
    const W = cols * CELL_W, out = new Uint8Array(W * rows * CELL_H);
    for (let r = 0; r < rows; r++) for (let c = 0; c < cols; c++) {
      const code = (grid[r] && grid[r][c]) || 0, g = GLYPH[code];
      if (!g && !(code >= 63 && code <= 71)) continue;
      for (let y = 0; y < CELL_H; y++) for (let x = 0; x < CELL_W; x++)
        out[(r * CELL_H + y) * W + c * CELL_W + x] = g ? (x < 5 ? (g[x] >> y) & 1 : 0) : chipDot(code, x, y, multi);
    }
    return out;
  }
  function decode(s, len) {
    const b = atob(s), out = new Uint8Array(len);
    let at = 0;
    for (let i = 0; i < b.length; i++) { const v = b.charCodeAt(i), n = (v >> 4) + 1; out.fill(v & 15, at, at + n); at += n; }
    return out;
  }
  // A picture's frames in the middle of a rows × cols board, or null when it's larger than the
  // board (the characters show instead).
  function frames(d, rows, cols, multi) {
    const W = cols * CELL_W, H = rows * CELL_H;
    if (!d || !Array.isArray(d.frames) || !d.frames.length || d.width > W || d.height > H) return null;
    const ox = (W - d.width) >> 1, oy = (H - d.height) >> 1;
    try {
      return d.frames.map(f => {
        const p = decode(f, d.width * d.height), out = new Uint8Array(W * H);
        for (let y = 0; y < d.height; y++) for (let x = 0; x < d.width; x++) { const c = p[y * d.width + x]; out[(y + oy) * W + x + ox] = multi || !c ? c : 1; }
        return out;
      });
    } catch (e) { return null; }
  }
  const sameDots = (a, b) => a === b || (!!a && !!b && a.width === b.width && a.height === b.height && a.fps === b.fps && a.loop === b.loop && a.sync === b.sync
    && a.frames.length === b.frames.length && a.frames.every((f, i) => f === b.frames[i]));

  // Dots are a little closer together than letters on flaps would be, so a board of either
  // kind is about as wide at the same tile size.
  const pitchOf = tile => Math.max(1.5, Math.round((tile * 1.17 / 6) * 2) / 2);
  const padOf = tile => Math.max(22, Math.round(tile * 1.15));

  // Every step of a disc turning over, per colour: STEPS wide, drawn once.
  const STEPS = 5;
  function sprites(size, colors) {
    const c = document.createElement('canvas'), s = Math.ceil(size);
    c.width = s * STEPS; c.height = s * colors.length;
    const g = c.getContext('2d'), r = size * 0.45;
    colors.forEach((col, k) => {
      for (let i = 0; i < STEPS; i++) {
        g.save();
        g.translate(s * i + size / 2, s * k + size / 2);
        // The disc turns about its diagonal, from flat on (0) to nearly edge on.
        g.rotate(-Math.PI / 4); g.scale(1, Math.max(0.12, Math.cos((i / STEPS) * Math.PI / 2)));
        g.beginPath(); g.arc(0, 0, r, 0, 2 * Math.PI);
        g.fillStyle = col; g.fill();
        if (i) { g.fillStyle = `rgba(0,0,0,${0.09 * i})`; g.fill(); }
        g.restore();
      }
    });
    return { c, s };
  }

  const palette = (fin, color) => [fin.off, LIT[color] || LIT.yellow, ...COLORS.slice(2)];

  const GROUP = {
    column: (r, c) => c,
    'reverse-column': (r, c, cols) => cols - 1 - c,
    'edges-to-center': (r, c, cols) => Math.min(c, cols - 1 - c),
    row: r => r,
    diagonal: (r, c) => r + c
  };

  const PROPS = ['message', 'rows', 'cols', 'tile', 'speed', 'finish', 'sound', 'soundwhen', 'level', 'seq', 'transition', 'dotcolor', 'multi'];
  const CSS = `
:host{display:block;width:max-content;line-height:0}
.board{background:var(--frame);padding:var(--pad);border-radius:var(--r);
 box-shadow:inset 0 1px 0 var(--hi),0 0 0 1px rgba(0,0,0,.35),0 22px 48px rgba(0,0,0,.38),0 4px 12px rgba(0,0,0,.25)}
canvas{display:block;border-radius:2px}`;

  class FlipDotBoard extends HTMLElement {
    static get observedAttributes() { return PROPS; }
    constructor() {
      super();
      this._p = { rows: '6', cols: '22', tile: '24', speed: '1', finish: 'black', sound: 'off', soundwhen: 'all', level: 'normal', seq: '0', message: '', transition: '', dotcolor: 'yellow', multi: 'false' };
      this._dots = null;
      this.root = this.attachShadow({ mode: 'open' });
      this.root.innerHTML = `<style>${CSS}</style><div class="board"><canvas></canvas></div>`;
      this.board = this.root.querySelector('.board'); this.canvas = this.root.querySelector('canvas');
      this.g = this.canvas.getContext('2d');
      this._q = false; this._running = false; this._lastTick = 0;
      this.n = 0;
    }
    get dots() { return this._dots; }
    set dots(d) { d = d || null; if (sameDots(this._dots, d)) return; this._dots = d; this._schedule(); }
    attributeChangedCallback(n, o, v) { this._p[n] = v; this._schedule(); }
    connectedCallback() { this._schedule(); if (this.n) { this._run(); this._play(); } }
    disconnectedCallback() { cancelAnimationFrame(this._raf); this._running = false; clearTimeout(this._timer); }
    _schedule() { if (this._q) return; this._q = true; queueMicrotask(() => { this._q = false; this._update(); }); }
    _update() {
      const p = this._p, rows = +p.rows || 6, cols = +p.cols || 22, tile = +p.tile || 24, multi = p.multi === 'true';
      let msg; try { msg = JSON.parse(p.message || '[]'); } catch (e) { msg = []; }
      const geom = rows + 'x' + cols;
      if (geom !== this._geom) {
        this._geom = geom; this.rows = rows; this.cols = cols; this.W = cols * CELL_W; this.H = rows * CELL_H;
        this.n = this.W * this.H;
        // What each dot shows, what it's turning to, when it starts and how long it takes.
        this.cur = new Uint8Array(this.n); this.to = new Uint8Array(this.n);
        this.at = new Float64Array(this.n); this.took = new Float32Array(this.n); this.moving = [];
        this._look = '';
      }
      const dpr = Math.max(1, window.devicePixelRatio || 1), look = [tile, p.finish, p.dotcolor, dpr].join();
      if (look !== this._look) { this._look = look; this._style(tile, FIN[p.finish] || FIN.black, p.dotcolor, dpr); this._draw(); }
      if (p.message !== this._msgKey || p.seq !== this._seq || this._dots !== this._dotsKey || multi !== this._multi || geom !== this._shownGeom) {
        const replay = p.seq !== this._seq && p.message === this._msgKey && this._dots === this._dotsKey && geom === this._shownGeom;
        this._msgKey = p.message; this._seq = p.seq; this._dotsKey = this._dots; this._multi = multi; this._shownGeom = geom;
        if (replay) { this.cur.fill(0); this.to.fill(0); this.moving = []; this._draw(); }
        this.clip = frames(this._dots, rows, cols, multi) || [cells(msg, rows, cols, multi)];
        this.began = 0;
        this._go(this.clip[this._frame(Date.now())]);
      }
      this._emit('flaplayout');
    }
    _style(tile, fin, color, dpr) {
      const s = this.board.style, pitch = pitchOf(tile), cw = this.W * pitch, ch = this.H * pitch;
      s.setProperty('--frame', fin.frame); s.setProperty('--hi', fin.hi);
      s.setProperty('--pad', padOf(tile) + 'px'); s.setProperty('--r', tile * 0.4 + 'px');
      this.canvas.width = Math.round(cw * dpr); this.canvas.height = Math.round(ch * dpr);
      this.canvas.style.width = cw + 'px'; this.canvas.style.height = ch + 'px';
      this.pitch = pitch * dpr; this.panel = fin.panel;
      this.sprite = sprites(this.pitch, palette(fin, color));
    }
    _dot(i, color, step) {
      const { c, s } = this.sprite, x = Math.round((i % this.W) * this.pitch), y = Math.round(Math.floor(i / this.W) * this.pitch), z = Math.ceil(this.pitch);
      this.g.fillRect(x, y, z, z);
      this.g.drawImage(c, step * s, color * s, s, s, x, y, s, s);
    }
    _draw() {
      this.g.fillStyle = this.panel; this.g.fillRect(0, 0, this.canvas.width, this.canvas.height);
      for (let i = 0; i < this.n; i++) this._dot(i, this.cur[i], 0);
    }
    _transition() {
      let t; try { t = JSON.parse(this._p.transition || 'null'); } catch (e) { t = null; }
      return t && t.strategy && t.strategy !== 'classic' ? t : null;
    }
    _speed() { return Math.max(0.25, +this._p.speed || 1); }
    // A new message: dots sweep across, or go in the transition's groups of characters.
    _go(next) {
      const now = performance.now(), tr = this._transition(), sp = this._speed(), W = this.W, cols = this.cols;
      let start = x => (x / W) * (SWEEP_MS - 60) / sp + Math.random() * 60 / sp;
      if (tr) {
        const gap = Math.max(1, +tr.stepIntervalMs || 120), size = Math.max(1, +tr.stepSize || 1), group = GROUP[tr.strategy], jitter = Math.min(50, gap / 2);
        let order;
        if (!group) { order = [...Array(this.rows * cols).keys()]; for (let i = order.length - 1; i > 0; i--) { const j = Math.floor(Math.random() * (i + 1)); [order[i], order[j]] = [order[j], order[i]]; } }
        start = (x, y) => { const r = Math.floor(y / CELL_H), c = Math.floor(x / CELL_W); return Math.floor((group ? group(r, c, cols) : order[r * cols + c]) / size) * gap + Math.random() * jitter; };
      }
      // "Big changes only", as split-flap.js settles it, by dots: much of what's lit changes.
      let changed = 0, used = 0;
      for (let i = 0; i < this.n; i++) { if (next[i] !== this.to[i]) changed++; if (next[i] || this.to[i]) used++; }
      this._big = (changed >= 100 && changed >= used * 0.4) || (this.changing && this._big);
      this.changing = true;
      clearTimeout(this._timer);
      const any = this._turn(next, i => now + start(i % W, Math.floor(i / W)), DOT_MS / sp);
      if (!any && !this.moving.length) { setTimeout(() => { this._emit('flapdone'); this._settled(); }, 0); return; }
      this._emit('flapstart');
      this._run();
    }
    // Sets off every dot that isn't already on its way to `next`.
    _turn(next, at, took) {
      let any = false;
      const on = new Set(this.moving);
      for (let i = 0; i < this.n; i++) {
        if (next[i] === this.to[i] && (on.has(i) || this.cur[i] === next[i])) continue;
        this.to[i] = next[i];
        if (this.cur[i] === next[i]) continue;
        this.at[i] = at(i); this.took[i] = took; any = true;
        if (!on.has(i)) this.moving.push(i);
      }
      return any;
    }
    _run() { if (!this._running && this.moving.length) { this._running = true; this._raf = requestAnimationFrame(this._tick); } }
    _tick = now => {
      const left = []; let turned = 0;
      this.g.fillStyle = this.panel;
      for (const i of this.moving) {
        const t = (now - this.at[i]) / this.took[i];
        if (t < 0) { left.push(i); if (this.cur[i] === this.to[i]) this._dot(i, this.cur[i], 0); continue; }
        if (t >= 1 || this.cur[i] === this.to[i]) { if (this.cur[i] !== this.to[i]) turned++; this.cur[i] = this.to[i]; this._dot(i, this.cur[i], 0); continue; }
        left.push(i);
        const k = t < 0.5 ? t * 2 : 2 - t * 2;
        this._dot(i, t < 0.5 ? this.cur[i] : this.to[i], Math.min(STEPS - 1, Math.floor(k * STEPS)));
      }
      this.moving = left;
      if (turned && this.changing && this._p.sound !== 'off' && (this._p.soundwhen !== 'big' || this._big)) this._rattle(turned);
      if (left.length) { this._raf = requestAnimationFrame(this._tick); return; }
      this._running = false;
      if (this.changing) { this._emit('flapdone'); this._settled(); }
    };
    // The message is up: a clip runs from here.
    _settled() { this.changing = false; this.began = Date.now(); this._play(); }
    _frame(now) {
      const n = this.clip.length, d = this._dotsKey;
      if (n < 2) return 0;
      const fps = +d.fps || 10;
      if (d.sync) return Math.floor(now / 1000 * fps + 1e-6) % n;
      const k = this.began ? Math.floor((now - this.began) / 1000 * fps + 1e-6) : 0;
      return d.loop === false ? Math.min(k, n - 1) : k % n;
    }
    // Shows the clip's frame for now, and comes back for the next one.
    _play() {
      clearTimeout(this._timer);
      if (!this.clip || this.clip.length < 2 || this.changing || !this.isConnected) return;
      const d = this._dotsKey, fps = +d.fps || 10, now = Date.now(), from = d.sync ? 0 : this.began, k = this._frame(now), t = performance.now();
      if (this._turn(this.clip[k], () => t, Math.min(DOT_MS, 480 / fps))) this._run();
      if (d.loop === false && !d.sync && k === this.clip.length - 1) return;
      const step = Math.floor((now - from) / 1000 * fps + 1e-6) + 1;
      this._timer = setTimeout(() => this._play(), Math.max(4, from + step * 1000 / fps - now));
    }
    // Every dot straight to where it's going (see split-flap.js).
    settle() {
      cancelAnimationFrame(this._raf); this._running = false;
      if (this.moving.length) { for (const i of this.moving) this.cur[i] = this.to[i]; this.moving = []; this._draw(); }
      if (this.changing) { this._emit('flapdone'); this._settled(); }
    }
    async unlockSound() { const ctx = audio(); if (ctx.state === 'suspended') await ctx.resume(); }
    _emit(n) { this.dispatchEvent(new CustomEvent(n, { bubbles: true, composed: true })); }
    // Dots landing: a dry patter of tiny ticks, denser the more of them turn at once.
    _rattle(n) {
      const now = performance.now(); if (now - this._lastTick < 14) return; this._lastTick = now;
      try {
        const ctx = audio();
        if (ctx.state !== 'running') { if (ctx.state === 'suspended') ctx.resume().catch(() => {}); return; }
        if (!tick) {
          tick = ctx.createBuffer(1, Math.floor(ctx.sampleRate * 0.007), ctx.sampleRate);
          const b = tick.getChannelData(0);
          for (let i = 0; i < b.length; i++) b[i] = (Math.random() * 2 - 1) * Math.pow(1 - i / b.length, 5);
        }
        const count = Math.min(5, 1 + Math.floor(Math.sqrt(n) / 4));
        for (let k = 0; k < count; k++) {
          const src = ctx.createBufferSource(), f = ctx.createBiquadFilter(), g = ctx.createGain();
          src.buffer = tick; src.playbackRate.value = 0.8 + Math.random() * 0.7;
          f.type = 'bandpass'; f.frequency.value = 3200 + Math.random() * 2600; f.Q.value = 1.4;
          g.gain.value = Math.min(0.3, 0.035 * Math.sqrt(n)) / Math.sqrt(count) * (this._p.level === 'quiet' ? 0.35 : 1);
          src.connect(f).connect(g).connect(ctx.destination); src.start(ctx.currentTime + Math.random() * 0.014);
        }
      } catch (e) {}
    }
  }
  let tick = null;
  // One audio context for both kinds of board: browsers unlock them one at a time.
  function audio() {
    const C = customElements.get('split-flap-board') || FlipDotBoard;
    return C.ctx || (C.ctx = new (window.AudioContext || window.webkitAudioContext)());
  }
  PROPS.forEach(p => Object.defineProperty(FlipDotBoard.prototype, p, {
    get() { return this._p[p]; }, set(v) { this._p[p] = String(v); this._schedule(); }, configurable: true
  }));
  customElements.define('flip-dot-board', FlipDotBoard);

  // ---------------------------------------------------------------- either kind of board

  const ALL = [...PROPS, 'display'];
  class RattleBoard extends HTMLElement {
    static get observedAttributes() { return ALL; }
    constructor() {
      super();
      this._v = {}; this._dots = null;
      this.attachShadow({ mode: 'open' }).innerHTML = '<style>:host{display:block;width:max-content;line-height:0}</style>';
      this._make();
    }
    _make() {
      const kind = this._v.display === 'dots' ? 'flip-dot-board' : 'split-flap-board';
      if (this.child && this.child.localName === kind) return;
      const el = document.createElement(kind);
      for (const k of PROPS) if (this._v[k] != null) el[k] = this._v[k];
      if (kind === 'flip-dot-board') el.dots = this._dots;
      if (this.child) this.child.remove();
      this.child = el; this.shadowRoot.appendChild(el);
    }
    _set(k, v) {
      this._v[k] = v == null ? null : String(v);
      if (k === 'display') this._make();
      else if (v != null && k in this.child) this.child[k] = v;
    }
    attributeChangedCallback(k, o, v) { this._set(k, v); }
    get dots() { return this._dots; }
    set dots(d) { this._dots = d || null; if (this.child.localName === 'flip-dot-board') this.child.dots = this._dots; }
    settle() { this.child.settle(); }
    unlockSound() { return this.child.unlockSound(); }
    // The size of a board, frame included, in CSS pixels.
    static size(display, tile, rows, cols) {
      const pad = 2 * padOf(tile);
      if (display === 'dots') return [cols * CELL_W * pitchOf(tile) + pad, rows * CELL_H * pitchOf(tile) + pad];
      return [cols * tile + (cols - 1) * Math.max(2, Math.round(tile * 0.17)) + pad, rows * Math.round(tile * 1.42) + (rows - 1) * Math.max(3, Math.round(tile * 0.3)) + pad];
    }
    // The largest tile, from `min`, at which the board fits in W × H.
    static fitTile(display, rows, cols, W, H, min) {
      let lo = min, hi = 1000;
      while (lo < hi) { const mid = Math.ceil((lo + hi) / 2), [w, h] = RattleBoard.size(display, mid, rows, cols); if (w <= W && h <= H) lo = mid; else hi = mid - 1; }
      return lo;
    }
    // A still of a board of dots as an image, `pitch` device pixels a dot (for small previews).
    static still(grid, { rows, cols, color, multi, dots, finish, pitch, frame }) {
      const W = cols * CELL_W, H = rows * CELL_H, c = document.createElement('canvas'), p = pitch || 4, fin = FIN[finish] || FIN.black;
      const all = frames(dots, rows, cols, multi), d = all ? all[(frame || 0) % all.length] : cells(grid, rows, cols, multi), pal = palette(fin, color);
      c.width = W * p; c.height = H * p;
      const g = c.getContext('2d'), s = sprites(p, pal);
      g.fillStyle = fin.panel; g.fillRect(0, 0, c.width, c.height);
      for (let i = 0; i < d.length; i++) g.drawImage(s.c, 0, d[i] * s.s, s.s, s.s, (i % W) * p, Math.floor(i / W) * p, s.s, s.s);
      return c;
    }
    // For Compose's dots: pictures as arrays of dots, and back.
    static decode(d) { return d.frames.map(f => decode(f, d.width * d.height)); }
    static encode(p) {
      let s = '';
      for (let i = 0; i < p.length;) { let n = 1; while (n < 16 && i + n < p.length && p[i + n] === p[i]) n++; s += String.fromCharCode(((n - 1) << 4) | p[i]); i += n; }
      return btoa(s);
    }
    static cells(grid, rows, cols, multi) { return cells(grid, rows, cols, multi); }
  }
  RattleBoard.LIT = LIT; RattleBoard.COLORS = COLORS;
  ALL.forEach(p => Object.defineProperty(RattleBoard.prototype, p, { get() { return this._v[p]; }, set(v) { this._set(p, v); }, configurable: true }));
  customElements.define('rattle-board', RattleBoard);
  window.RattleBoard = RattleBoard;
})();
