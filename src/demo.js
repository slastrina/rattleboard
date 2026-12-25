// The board's demo, played when a kind of board is chosen in Settings: a few scenes that show
// what split flaps or flip dots can do, at whatever size the board is.
(() => {
  const CODE = {}; for (let c = 1; c <= 62; c++) { const g = RB.glyph(c); if (g) CODE[g] = c; }
  const RAINBOW = [63, 64, 65, 66, 67, 68];

  // Lines in the middle of the board. {63} is a colour tile; a line with a shorter form uses it
  // when the board is narrow, and one that still doesn't fit is left out.
  function text(rows, cols, lines, stripes) {
    const g = Array.from({ length: rows }, () => Array(cols).fill(0));
    const codes = l => [...l.matchAll(/\{(\d+)\}|(.)/g)].map(m => (m[1] ? +m[1] : CODE[m[2]] || 0));
    const fit = lines.map(l => [].concat(l).map(codes).find(l => l.length <= cols)).filter(Boolean).slice(0, rows);
    const top = (rows - fit.length) >> 1;
    fit.forEach((l, r) => l.forEach((c, i) => { g[top + r][((cols - l.length) >> 1) + i] = c; }));
    if (stripes && rows >= fit.length + 2) for (let c = 0; c < cols; c++) g[0][c] = g[rows - 1][c] = RAINBOW[Math.floor(c * 6 / cols)];
    return g;
  }

  const FISH = ['..xxx..x', '.xxxxxxx', 'xx.xxxxx', '.xxxxxxx', '..xxx..x'];
  const FPS = 12;
  // A clip as the board takes it. draw(put, k) lights the dots of frame k.
  function clip(W, H, n, draw) {
    const frames = Array.from({ length: n }, (_, k) => {
      const p = new Uint8Array(W * H);
      draw((x, y, c) => { x = Math.round(x); y = Math.round(y); if (x >= 0 && y >= 0 && x < W && y < H) p[y * W + x] = c; }, k);
      return RattleBoard.encode(p);
    });
    return { width: W, height: H, fps: FPS, loop: true, sync: false, frames };
  }

  // A sun over the sea, with fish. Colours: 3 orange, 4 yellow, 6 blue, 8 white.
  const sea = (W, H) => clip(W, H, 60, (put, k) => {
    const turn = k / 60 * 2 * Math.PI, level = H * 0.5, r = H * 0.24, sx = W * 0.72, sy = level - r * 0.55;
    for (let y = -r; y <= r; y++) for (let x = -r; x <= r; x++) if (x * x + y * y <= r * r) put(sx + x, sy + y, 4);
    for (let a = 0; a < 12; a++) for (let d = r + 2; d < r + (a + (k >> 3) & 1 ? 4 : 6); d++) put(sx + d * Math.cos(a * Math.PI / 6), sy + d * Math.sin(a * Math.PI / 6), 3);
    for (let x = 0; x < W; x++) {
      const y0 = Math.round(level + Math.sin(x * 6 * Math.PI / W + turn) * H * 0.045);
      for (let y = y0; y < H; y++) put(x, y, 0);
      put(x, y0, 6); put(x, y0 + 1, 6);
    }
    [[0, 0.68, 1, 3], [0.45, 0.84, 1, 8]].forEach(([at, y, dir, c]) => {
      const fx = ((at + k / 60) % 1) * (W + 16) - 8, fy = H * y + Math.sin(turn * 2 + at * 9) * 1.2 - 2;
      FISH.forEach((l, j) => [...l].forEach((ch, i) => { if (ch === 'x') put(fx + 4 - i, fy + j, c); }));
    });
  });

  const fireworks = (W, H) => {
    const shots = [[0.22, 0.38, 0, 2], [0.75, 0.3, 9, 5], [0.48, 0.45, 18, 4], [0.86, 0.5, 27, 7], [0.13, 0.55, 34, 6]];
    return clip(W, H, 60, (put, k) => shots.forEach(([x, y, from, c], s) => {
      const t = (k + 24 - from + 60) % 60, up = 9, cx = x * W, cy = y * H;
      if (t < up) { for (let i = 0; i < 3; i++) put(cx, H - (H - cy) * t / up + i, 8); return; }
      const age = (t - up) / 20; if (age > 1) return;
      const R = H * 0.42 * Math.sqrt(age);
      for (let ring = 1; ring <= 3; ring++) for (let a = 0; a < 16; a++) {
        if (age > 0.65 && (a + ring + k) % 3 === 0) continue;
        const an = (a + s * 0.3) * Math.PI / 8, d = R * ring / 3;
        put(cx + d * Math.cos(an), cy + d * Math.sin(an) + age * age * H * 0.12, ring === 1 ? 8 : c);
      }
    }));
  };

  // Scenes: {grid, dots, ms}, `ms` counting the time the board takes to turn over.
  window.boardDemo = (kind, rows, cols) => {
    if (kind !== 'dots') return [
      { grid: text(rows, cols, ['SPLIT FLAPS', 'FOR EVERY MESSAGE'], true), ms: 6000 },
      { grid: text(rows, cols, [['UA 2481 TO DENVER', 'UA 2481'], 'GATE B12', ['BOARDING 6:40 PM', 'BOARDS 6:40'], '{66} ON TIME']), ms: 6000 },
      { grid: text(rows, cols, [['{65}{65} GOOD MORNING {65}{65}', 'HELLO'], ['SUNNY  24°', '24°'], 'COFFEE IS READY']), ms: 6000 }
    ].map(s => ({ dots: null, ...s }));
    const W = cols * 6, H = rows * 8, art = f => ({ grid: text(rows, cols, []), dots: f(W, H), ms: 5000 });
    return [{ grid: text(rows, cols, ['FLIP DOTS', 'WORDS AND PICTURES'], true), dots: null, ms: 2600 }, art(sea), art(fireworks)];
  };
})();
