// Rattleboard script prelude, version 2.
//
// Every engine (Rust/QuickJS on the desktop and Rattleboard Web, QuickJS on Android,
// JavaScriptCore on Apple platforms) evaluates exactly this file as a classic script in a fresh
// context, before the plugin's module, after defining two globals:
//
//   __rbHost   an object with three native functions, strings in and strings out:
//              fetch(id, requestJson) -> '{"ok":true}' or '{"error":"code","message":"..."}'
//              hmac(algo, keyJson, data) -> '{"hex":"..."}' or '{"error":"code","message":"..."}'
//              log(line) -> undefined
//   __rbInput  the run's input as a JSON string (see the porting spec, section "Input")
//
// The script's completion value is the runner: { start(fn), settle(id, payloadJson), poll() }.
// The host never trusts anything this file does: hosts, secrets, limits and the result are all
// checked again on the host side. This file only gives scripts a friendly API.
(function () {
  "use strict";
  const g = globalThis;
  const host = g.__rbHost;
  const input = JSON.parse(g.__rbInput);
  delete g.__rbHost;
  delete g.__rbInput;

  const stringify = JSON.stringify;
  const parse = JSON.parse;
  const freeze = Object.freeze;
  const defineProperty = Object.defineProperty;
  const keysOf = Object.keys;
  const hasOwn = (o, k) => Object.prototype.hasOwnProperty.call(o, k);
  const RealDate = Date;
  const RealPromise = Promise;
  const RealMap = Map;
  const RealWeakMap = WeakMap;

  // ------------------------------------------------------------ no code from strings

  const noEval = function () {
    throw new EvalError("Code generation from strings isn't allowed in Rattleboard scripts");
  };
  delete g.eval;
  for (const f of [function () {}, async function () {}, function* () {}, async function* () {}]) {
    defineProperty(Object.getPrototypeOf(f), "constructor", { value: noEval, writable: false, enumerable: false, configurable: false });
  }
  noEval.prototype = Function.prototype;
  defineProperty(g, "Function", { value: noEval, writable: false, enumerable: false, configurable: false });
  // Atomics.wait could block the thread past every limit; nothing here shares memory anyway.
  delete g.Atomics;
  delete g.SharedArrayBuffer;

  // ------------------------------------------------------------ the clock

  // Date.now() and new Date() are the run's time (ctx.now); it doesn't advance during a run.
  const NOW = input.now;
  function RbDate(...a) {
    if (new.target === undefined) return new RealDate(NOW).toString();
    return a.length === 0 ? new RealDate(NOW) : new RealDate(...a);
  }
  RbDate.prototype = RealDate.prototype;
  RbDate.now = () => NOW;
  RbDate.parse = RealDate.parse;
  RbDate.UTC = RealDate.UTC;
  defineProperty(RealDate.prototype, "constructor", { value: RbDate, writable: true, enumerable: false, configurable: true });
  defineProperty(g, "Date", { value: RbDate, writable: true, enumerable: false, configurable: true });

  // ------------------------------------------------------------ log

  const show = (v) => {
    if (typeof v === "string") return v;
    try {
      const s = stringify(v);
      return s === undefined ? String(v) : s;
    } catch (e) {
      return String(v);
    }
  };
  const log = (...a) => {
    host.log(a.map(show).join(" "));
  };
  defineProperty(g, "console", { value: freeze({ log, info: log, warn: log, error: log, debug: log }), writable: true, enumerable: false, configurable: true });

  // ------------------------------------------------------------ secrets

  const declared = input.secrets;
  const isSet = input.secretsSet;
  const tokens = new RealWeakMap();
  const tokenProto = freeze({
    toString() {
      return `{{secret.${tokens.get(this)}}}`;
    },
    toJSON() {
      return `{{secret.${tokens.get(this)}}}`;
    },
    [Symbol.toPrimitive]() {
      return `{{secret.${tokens.get(this)}}}`;
    },
  });
  function secret(name) {
    name = String(name);
    if (!declared.includes(name)) throw new TypeError(`No secret called ${name} is declared`);
    const t = Object.create(tokenProto);
    tokens.set(t, name);
    return freeze(t);
  }
  function hasSecret(name) {
    return isSet.includes(String(name));
  }

  function hmac(algo, key, data) {
    const k = tokens.has(key) ? { secret: tokens.get(key) } : { text: String(key) };
    const r = parse(host.hmac(String(algo), stringify(k), String(data)));
    if (r.error) throw new TypeError(r.message);
    return r.hex;
  }

  // ------------------------------------------------------------ fetch

  class FetchError extends Error {
    constructor(code, message) {
      super(message);
      this.name = "FetchError";
      this.code = code;
    }
  }
  let seq = 0;
  const pending = new RealMap();

  function fetch(url, init) {
    try {
      if (init === undefined || init === null) init = {};
      if (typeof init !== "object") throw new FetchError("bad_request", "fetch(url, init): init must be an object");
      const headers = {};
      if (init.headers !== undefined && init.headers !== null) {
        if (typeof init.headers !== "object") throw new FetchError("bad_request", "fetch(url, init): headers must be an object");
        for (const k of keysOf(init.headers)) headers[k] = String(init.headers[k]);
      }
      let body = init.body;
      if (body === undefined || body === null) body = null;
      else if (typeof body !== "string") {
        body = stringify(body);
        if (body === undefined) throw new FetchError("bad_request", "fetch(url, init): body must be a string or JSON data");
        if (!keysOf(headers).some((k) => k.toLowerCase() === "content-type")) headers["content-type"] = "application/json";
      }
      const method = init.method === undefined || init.method === null ? "GET" : String(init.method);
      const id = ++seq;
      const r = parse(host.fetch(id, stringify({ url: String(url), method, headers, body })));
      if (r.error) throw new FetchError(r.error, r.message);
      return new RealPromise((resolve, reject) => pending.set(id, { resolve, reject }));
    } catch (e) {
      return RealPromise.reject(e);
    }
  }

  function response(r) {
    const body = r.body;
    return freeze({
      status: r.status,
      ok: r.status >= 200 && r.status < 300,
      url: r.url,
      headers: freeze(r.headers),
      text: () => RealPromise.resolve(body),
      json: () => {
        try {
          return RealPromise.resolve(parse(body));
        } catch (e) {
          return RealPromise.reject(new SyntaxError("The response isn't valid JSON"));
        }
      },
    });
  }

  // ------------------------------------------------------------ store

  const MAX_STORE = 16384;
  const utf8len = (s) => {
    let n = 0;
    for (let i = 0; i < s.length; i++) {
      const c = s.charCodeAt(i);
      if (c < 0x80) n += 1;
      else if (c < 0x800) n += 2;
      else if (c >= 0xd800 && c < 0xdc00 && i + 1 < s.length) {
        n += 4;
        i++;
      } else n += 3;
    }
    return n;
  };
  const data = parse(stringify(input.store));
  const store = freeze({
    get(key) {
      key = String(key);
      return hasOwn(data, key) ? parse(stringify(data[key])) : undefined;
    },
    set(key, value) {
      key = String(key);
      if (key.length === 0 || key.length > 100) throw new RangeError("store keys are 1 to 100 characters");
      if (value === undefined) {
        delete data[key];
        return;
      }
      const s = stringify(value);
      if (s === undefined) throw new TypeError("store.set: the value must be JSON data");
      const before = hasOwn(data, key) ? data[key] : undefined;
      data[key] = parse(s);
      if (utf8len(stringify(data)) > MAX_STORE) {
        if (before === undefined) delete data[key];
        else data[key] = before;
        throw new RangeError("The store is full (16 KB at most)");
      }
    },
    delete(key) {
      delete data[String(key)];
    },
    keys() {
      return keysOf(data);
    },
  });

  // ------------------------------------------------------------ dots

  // Pictures for flip-dot boards (see the porting spec, "Dots"). A canvas is a grid of colours;
  // everything drawn off its edge is left out.
  const FONT_CHARS = "ABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890!@#$()-+&=;:'\"%,./?°";
  const FONT =
    "7e1111117e7f494949363e414141227f4141221c7f494949417f090909013e4149497a7f0808087f00417f41002040413f017f081422417f404040407f020c027f7f0408107f" +
    "3e4141413e7f090909063e4151215e7f09192946464949493101017f01013f4040403f1f2040201f3f4038403f63140814630708700807615149454300427f40004261514946" +
    "2141454b311814127f1027454545393c4a49493001710905033649494936064949291e3e5149453e00005f0000324979413e147f147f14242a7f2a12001c2241000041221c00" +
    "080808080808083e0808364955225014141414140056360000003636000000000700000007000700231308646200503000000060600000201008040202015109060609090600";
  const COLORS = freeze({ off: 0, black: 0, on: 1, red: 2, orange: 3, yellow: 4, green: 5, blue: 6, violet: 7, white: 8 });
  const colorOf = (c) => {
    if (c === undefined || c === null) return 1;
    const n = typeof c === "string" ? COLORS[c.toLowerCase()] : c;
    if (typeof n !== "number" || !(n >= 0 && n <= 8)) throw new RangeError("a dot's color is 0 to 8, or on, off, red, orange, yellow, green, blue, violet or white");
    return n | 0;
  };
  const B64 = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
  function encodeDots(d) {
    // Runs of up to 16 dots, one byte each: length less one, then colour.
    const runs = [];
    for (let i = 0, len = d.length; i < len; ) {
      const c = d[i];
      let j = i + 1;
      const end = i + 16 < len ? i + 16 : len;
      while (j < end && d[j] === c) j++;
      runs.push(((j - i - 1) << 4) | c);
      i = j;
    }
    let s = "";
    for (let i = 0; i < runs.length; i += 3) {
      const a = runs[i], b = runs[i + 1], c = runs[i + 2];
      s += B64[a >> 2] + B64[((a & 3) << 4) | (b >> 4)];
      s += b === undefined ? "==" : B64[((b & 15) << 2) | (c >> 6)] + (c === undefined ? "=" : B64[c & 63]);
    }
    return s;
  }
  class Canvas {
    #d;
    constructor(w, h) {
      this.width = w;
      this.height = h;
      this.#d = new Uint8Array(w * h);
      freeze(this);
    }
    get(x, y) {
      return x >= 0 && y >= 0 && x < this.width && y < this.height ? this.#d[(y | 0) * this.width + (x | 0)] : 0;
    }
    set(x, y, color) {
      x = Math.round(x);
      y = Math.round(y);
      if (x >= 0 && y >= 0 && x < this.width && y < this.height) this.#d[y * this.width + x] = colorOf(color);
      return this;
    }
    clear(color) {
      this.#d.fill(colorOf(color === undefined ? 0 : color));
      return this;
    }
    copy() {
      const c = new Canvas(this.width, this.height);
      c.#d.set(this.#d);
      return c;
    }
    rect(x, y, w, h, color) {
      const c = colorOf(color), W = this.width;
      x = Math.round(x);
      y = Math.round(y);
      const x0 = Math.max(0, x), x1 = Math.min(W, x + Math.round(w)), y1 = Math.min(this.height, y + Math.round(h));
      if (x1 > x0) for (let r = Math.max(0, y); r < y1; r++) this.#d.fill(c, r * W + x0, r * W + x1);
      return this;
    }
    line(x0, y0, x1, y1, color) {
      const c = colorOf(color), n = Math.max(1, Math.ceil(Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0))));
      if (!(n <= 10000)) throw new RangeError("line: the ends are too far apart");
      for (let i = 0; i <= n; i++) this.set(x0 + ((x1 - x0) * i) / n, y0 + ((y1 - y0) * i) / n, c);
      return this;
    }
    circle(cx, cy, r, color) {
      const c = colorOf(color), n = Math.min(2000, Math.max(8, Math.ceil(r * 8)));
      for (let i = 0; i < n; i++) this.set(cx + Math.sin((i / n) * 2 * Math.PI) * r, cy - Math.cos((i / n) * 2 * Math.PI) * r, c);
      return this;
    }
    disc(cx, cy, r, color) {
      const c = colorOf(color), y1 = Math.min(this.height - 1, Math.ceil(cy + r)), x1 = Math.min(this.width - 1, Math.ceil(cx + r));
      for (let y = Math.max(0, Math.floor(cy - r)); y <= y1; y++) for (let x = Math.max(0, Math.floor(cx - r)); x <= x1; x++) if ((x - cx) * (x - cx) + (y - cy) * (y - cy) <= (r + 0.3) * (r + 0.3)) this.#d[y * this.width + x] = c;
      return this;
    }
    // Text in the board's own 5 × 7 letters, its top left at (x, y).
    text(s, x, y, color, scale) {
      const c = colorOf(color), k = Math.max(1, Math.round(scale || 1));
      x = Math.round(x);
      y = Math.round(y);
      for (const ch of String(s).toUpperCase()) {
        const f = FONT_CHARS.indexOf(ch) * 10;
        if (f >= 0) for (let gx = 0; gx < 5; gx++) {
          const col = parseInt(FONT.slice(f + gx * 2, f + gx * 2 + 2), 16);
          for (let gy = 0; gy < 7; gy++) if ((col >> gy) & 1) this.rect(x + gx * k, y + gy * k, k, k, c);
        }
        x += 6 * k;
      }
      return this;
    }
    textWidth(s, scale) {
      return Math.max(0, [...String(s)].length * 6 - 1) * Math.max(1, Math.round(scale || 1));
    }
    toJSON() {
      return { width: this.width, height: this.height, frames: [encodeDots(this.#d)] };
    }
  }
  const side = (v, def, max, name) => {
    if (v === undefined || v === null) return def;
    if (!(v >= 1 && v <= max)) throw new RangeError(`canvas: the ${name} is 1 to ${max}`);
    return Math.floor(v);
  };
  /** A blank canvas, the size of the board unless told otherwise. */
  const canvas = (w, h) => new Canvas(side(w, input.board.cols * 6, 240, "width"), side(h, input.board.rows * 8, 96, "height"));
  /** `count` frames: draw(canvas, i) draws each on a canvas of its own, or returns one. */
  function clip(count, options, draw) {
    if (typeof options === "function") [options, draw] = [{}, options];
    if (!(count >= 1 && count <= 120)) throw new RangeError("clip: 1 to 120 frames");
    const o = options || {}, frames = [];
    let w, h;
    for (let i = 0; i < count; i++) {
      let c = canvas(o.width, o.height);
      const r = draw(c, i);
      if (r instanceof Canvas) c = r;
      if (i > 0 && (c.width !== w || c.height !== h)) throw new RangeError("clip: every frame is the same size");
      w = c.width;
      h = c.height;
      frames.push(c.toJSON().frames[0]);
    }
    return { width: w, height: h, frames, fps: o.fps, loop: o.loop, sync: o.sync };
  }

  // ------------------------------------------------------------ ctx

  const deepFreeze = (v) => {
    if (v && typeof v === "object") {
      for (const k of keysOf(v)) deepFreeze(v[k]);
      freeze(v);
    }
    return v;
  };
  const ctx = freeze({
    settings: deepFreeze(input.settings),
    board: freeze({ rows: input.board.rows, cols: input.board.cols, dots: input.board.dots ? freeze({ width: input.board.cols * 6, height: input.board.rows * 8 }) : null }),
    now: NOW,
    local: input.local,
    utcOffset: input.utcOffset,
    name: input.name,
    fetch,
    secret,
    hasSecret,
    hmac,
    log,
    store,
    canvas,
    clip,
  });

  // ------------------------------------------------------------ the runner

  let outcome = null;
  const errorOf = (e) => {
    if (e !== null && typeof e === "object" && typeof e.message === "string") {
      return { name: typeof e.name === "string" ? e.name : "Error", message: e.message, code: typeof e.code === "string" ? e.code : null };
    }
    return { name: "Error", message: show(e), code: null };
  };
  return {
    start(fn) {
      if (typeof fn !== "function") return "nofn";
      RealPromise.resolve()
        .then(() => fn(ctx))
        .then(
          (v) => {
            outcome = { value: v };
          },
          (e) => {
            outcome = { error: errorOf(e) };
          },
        );
      return "";
    },
    settle(id, payload) {
      const p = pending.get(id);
      if (!p) return;
      pending.delete(id);
      const r = parse(payload);
      if (r.error) p.reject(new FetchError(r.error, r.message));
      else p.resolve(response(r));
    },
    poll() {
      if (outcome === null) return "";
      if (outcome.error) return stringify({ error: outcome.error });
      let value;
      try {
        value = outcome.value === undefined ? "null" : stringify(outcome.value);
      } catch (e) {
        return stringify({ invalid: "The result isn't plain data (JSON): " + errorOf(e).message });
      }
      if (value === undefined) value = "null";
      return '{"value":' + value + ',"store":' + stringify(data) + "}";
    },
  };
})();
