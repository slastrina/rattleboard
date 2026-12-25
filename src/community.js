// Settings → Sources → Community plugins: browse github.com/slastrina/rattleboard-plugins,
// read about a plugin, see its preview card, and install it through the same confirm step as
// a plugin link. sources.js draws this in place of the Sources tab while CM.open; the
// fetching (only from that repository) and the day-long cache are in src-tauri/src/community.rs.
const CM = { open: false, data: null, loading: false, error: null, q: '', tag: '', id: null, detail: {}, confirm: null, busy: null, msg: null, added: null };
const CM_TAGS = ['news', 'weather', 'sport', 'finance', 'transport', 'space', 'calendar', 'fun', 'home', 'tech', 'other'];
const cmBoard = document.createElement('rattle-board');
cmBoard.id = 'cmBoard';

const cmEntry = id => (CM.data ? CM.data.plugins.find(p => p.id === id) : null);
const cmA = (act, v, text, title) => `<a href="#" data-act="${act}" data-v="${esc(v)}" ${title ? `title="${esc(title)}"` : ''} style="color:${RB.ACC}; text-decoration:none">${esc(text)}</a>`;
const cmBadge = (text, bg, fg) => `<span style="font-size:10.5px; font-weight:600; padding:1px 7px; border-radius:8px; background:${bg}; color:${fg}; white-space:nowrap">${esc(text)}</span>`;
const cmState = p => (p.update ? cmBadge('Update available', '#fff1cc', '#8a5a00') : p.installed ? cmBadge('Installed', '#e2f3e7', '#2f8a4c') : '');
// What it's drawn for: split flaps, unless it says otherwise, and flip dots when it has pictures.
const cmBoards = p => { const d = (p.displays || []).length ? p.displays : ['flap']; return (d.includes('flap') ? cmBadge('Split flap', '#e8eef9', '#2a4f8f') : '') + (d.includes('dots') ? cmBadge('Flip dot', '#fdf6d3', '#6e5800') : ''); };
const cmKey = p => (p.needsApp ? cmBadge(`Needs Rattleboard ${p.needsApp} or later`, '#fdecea', '#a8321f') : '') + cmBoards(p) + (p.kind === 'script' ? cmBadge('Script', '#efe8fb', '#5b3a9a') : '') + (p.needsSecrets ? cmBadge('Needs a key', '#eef0f3', '#55575c') : '');
const cmBox = inner => `<div style="display:flex; flex-direction:column; border-radius:8px; background:#fff; box-shadow:0 0 0 1px rgba(0,0,0,.1); overflow:hidden">${inner}</div>`;
const cmSizeKey = id => { const z = RB.sizeOf(S.settings); return `${id}@${z.rows}x${z.cols}${S.settings.display}`; };

function cmLoad(refresh) {
  CM.loading = true; CM.error = null; render(true);
  return RB.invoke('community_index', { refresh: !!refresh })
    .then(d => { CM.data = d; })
    .catch(e => { CM.error = String(e); if (refresh) CM.data = null; })
    .finally(() => { CM.loading = false; render(true); });
}
function cmOpen() {
  Object.assign(CM, { open: true, id: null, confirm: null, msg: null, added: null });
  SR.picker = false;
  render(true);
  cmLoad(false);
}
function cmShow(id) {
  Object.assign(CM, { id, confirm: null, msg: null });
  render(true);
  const k = cmSizeKey(id);
  if (CM.detail[k] && !CM.detail[k].error) return;
  CM.detail[k] = { loading: true };
  RB.invoke('community_detail', { id })
    .then(d => { CM.detail[k] = d; })
    .catch(e => { CM.detail[k] = { error: String(e) }; })
    .finally(() => render(true));
}

// ---------------------------------------------------------------- the list

function cmMatches(p) {
  if (CM.tag && !p.tags.includes(CM.tag)) return false;
  const hay = [p.name, p.summary, p.tags.join(' '), p.author.name, KINDS[p.kind] || p.kind].join(' ').toLowerCase();
  return CM.q.toLowerCase().split(/\s+/).filter(Boolean).every(w => hay.includes(w));
}
function cmRows() {
  const list = CM.data.plugins.filter(cmMatches).sort((a, b) => a.name.localeCompare(b.name));
  if (!list.length) return `<div class="hint" style="padding:14px">${CM.data.plugins.length ? 'No plugins match.' : 'No plugins in the directory yet.'}</div>`;
  return list.map((p, i) => `<div class="cmRow" role="button" tabindex="0" data-act="cmShow" data-v="${esc(p.id)}" style="display:flex; align-items:center; gap:12px; padding:9px 14px; cursor:pointer; border-top:${i ? '1px solid rgba(0,0,0,.06)' : '0'}">
      <div style="display:flex; flex-direction:column; gap:3px; flex:1; min-width:0">
        <span style="display:flex; align-items:center; gap:6px; min-width:0"><b style="font-weight:600; white-space:nowrap; overflow:hidden; text-overflow:ellipsis">${esc(p.name)}</b>${cmKey(p)}${cmState(p)}</span>
        <span style="font-size:11.5px; color:#55575c; white-space:nowrap; overflow:hidden; text-overflow:ellipsis">${esc(p.summary)}</span>
        <span class="hint" style="font-size:11px">${esc(p.author.name || p.author.github || 'Unknown')} · ${esc(KINDS[p.kind] || p.kind)}</span>
      </div>
      <span style="color:#a0a2a7; font-size:15px">›</span>
    </div>`).join('');
}
function cmHeader(back, title) {
  const d = CM.data;
  return `<div style="display:flex; align-items:center; gap:10px">
      <button class="btn" data-act="${back}">‹ ${back === 'cmClose' ? 'Sources' : 'All plugins'}</button>
      <span style="font-weight:600; font-size:14px; flex:1; min-width:0; white-space:nowrap; overflow:hidden; text-overflow:ellipsis">${esc(title)}</span>
      ${d && d.fetched ? `<span class="hint">Updated ${esc(clock(d.fetched))}</span>` : ''}
      <button class="btn" data-act="cmRefresh" ${CM.loading ? 'disabled' : ''}>${CM.loading ? 'Loading…' : 'Refresh'}</button>
    </div>`;
}
const cmFooter = () => `<div class="hint" style="display:flex; gap:6px; flex-wrap:wrap; align-items:center; padding-top:2px">
    ${cmA('cmGitHub', 'repo', 'Browse on GitHub')}<span>·</span>${cmA('cmGitHub', 'contribute', 'Contribute a plugin')}
    <span style="flex-basis:100%; text-wrap:pretty">Made by people in the community and reviewed before they're listed. Each one is shown to you before it's installed, and it only fetches from the addresses it lists.</span></div>`;

function viewCommunity() {
  const d = CM.data, p = CM.id && cmEntry(CM.id);
  if (p) return viewCommunityDetail(p);
  let body;
  if (!d && CM.error) {
    body = `<div style="display:flex; flex-direction:column; align-items:center; gap:10px; padding:28px 12px; text-align:center">
      <span>Couldn't load community plugins. Check your connection.</span>
      <span class="hint" style="text-wrap:pretty">${esc(CM.error.replace(/^Couldn't load community plugins\. Check your connection\.\s*/, '').replace(/^\((.*)\)$/, '$1'))}</span>
      <button class="btn" data-act="cmRetry">Retry</button></div>`;
  } else if (!d) {
    body = `<div class="hint" style="padding:28px 0; text-align:center">Loading community plugins…</div>`;
  } else {
    const tags = CM_TAGS.filter(t => d.plugins.some(p => p.tags.includes(t)));
    body = `${d.warning ? `<div style="font-size:12px; color:#8a5a00">${esc(d.warning)}</div>` : ''}
      ${CM.error ? `<div style="font-size:12px; color:#c0392b">${esc(CM.error)}</div>` : ''}
      <input class="field" style="width:100%" placeholder="Search by name, description or tag" value="${esc(CM.q)}" data-cm-q="1" spellcheck="false" autocomplete="off">
      <div style="display:flex; flex-wrap:wrap; gap:6px">
        <button class="chip ${CM.tag ? '' : 'on'}" data-act="cmTag" data-v="">All</button>
        ${tags.map(t => `<button class="chip ${CM.tag === t ? 'on' : ''}" data-act="cmTag" data-v="${esc(t)}">${esc(t.charAt(0).toUpperCase() + t.slice(1))}</button>`).join('')}
      </div>
      ${cmBox(`<div id="cmList">${cmRows()}</div>`)}`;
  }
  return `<div style="display:flex; flex-direction:column; gap:12px" id="cmRoot">
    ${cmHeader('cmClose', 'Community plugins')}
    ${body}
    ${cmFooter()}
  </div>`;
}

// ---------------------------------------------------------------- one plugin

function viewCommunityDetail(p) {
  const det = CM.detail[cmSizeKey(p.id)] || { loading: true }, z = RB.sizeOf(S.settings);
  const rows = det.rows || z.rows, cols = det.cols || z.cols;
  const author = p.author.github ? cmA('cmGitHub', 'author:' + p.author.github, p.author.name || p.author.github, `github.com/${p.author.github}`) : esc(p.author.name || 'Unknown');
  const line = (label, html) => `<div class="lbl">${label}</div><div style="min-width:0; overflow-wrap:anywhere">${html}</div>`;
  const fieldList = (list, none) => (list.length ? list.map(f => esc(f.label || f.key)).join(', ') : `<span class="hint">${none}</span>`);
  const installedText = p.installed && p.installedVersion && p.installedVersion !== p.version ? ` <span class="hint">(${esc(p.installedVersion)} installed)</span>` : '';
  const action = p.needsApp ? `<button class="primary" disabled title="Update Rattleboard to install this plugin">${p.installed ? 'Update' : 'Install'}</button><span class="hint">Needs Rattleboard ${esc(p.needsApp)} or later</span>`
    : CM.busy === p.id ? `<button class="primary" disabled>Checking…</button>`
    : p.update ? `<button class="primary" data-act="cmInstall" data-v="${esc(p.id)}">Update to ${esc(p.version)}</button>`
    : p.installed ? `<button class="btn" disabled style="color:#2f8a4c; font-size:13px; padding:5px 14px">Installed ✓</button>`
    : `<button class="primary" data-act="cmInstall" data-v="${esc(p.id)}">Install</button>`;
  const addRot = p.installed ? `<button class="${CM.added === p.id ? 'primary' : 'btn'}" ${CM.added === p.id ? '' : 'style="font-size:13px; padding:5px 14px"'} data-act="cmAddRot" data-v="${esc(p.id)}">Add to rotation</button>${p.inRotation ? `<span class="hint">In the rotation${p.inRotation > 1 ? ` ×${p.inRotation}` : ''}</span>` : ''}` : '';
  const preview = det.preview
    ? `<div id="cmPreview" style="min-height:${srcPreviewHeight(rows, cols)}px; display:flex; align-items:center; justify-content:center"></div>`
    : `<div class="hint" style="padding:18px 0">${det.loading ? 'Loading the preview…' : det.previewError ? `No preview: ${esc(det.previewError)}` : det.error ? esc(det.error) : 'No preview card for this plugin. Install it to see it live.'}</div>`;
  return `<div style="display:flex; flex-direction:column; gap:12px" id="cmRoot">
    ${cmHeader('cmBack', p.name)}
    <div style="display:flex; align-items:center; gap:6px; flex-wrap:wrap"><span style="text-wrap:pretty">${esc(p.summary)}</span>${cmKey(p)}${cmState(p)}</div>
    <div style="display:flex; justify-content:center; padding:12px 0; border-radius:10px; background:rgba(0,0,0,.05); overflow:hidden">${preview}</div>
    ${det.preview ? `<div class="hint" style="margin-top:-6px; text-align:center">A sample card, at this board's size (${rows} × ${cols}).</div>` : ''}
    <div style="display:flex; align-items:center; gap:8px; flex-wrap:wrap">${action}${addRot}<div style="flex:1"></div>${p.folderUrl ? cmA('cmGitHub', 'folder:' + p.id, 'View on GitHub') : ''}</div>
    ${CM.confirm && CM.confirm.id === p.id ? linkConfirmBox(CM.confirm, 'cmInstallYes', 'cmInstallNo', p.installed ? 'Update' : 'Install') : ''}
    ${CM.msg ? `<div style="font-size:12px; color:${CM.msg.ok ? '#2f8a4c' : '#c0392b'}; text-wrap:pretty">${esc(CM.msg.text)}</div>` : ''}
    <div class="grid" style="grid-template-columns:110px minmax(0,1fr); gap:8px 14px">
      ${line('Author', author)}
      ${line('Version', esc(p.version) + installedText + (p.updated ? ` <span class="hint">· ${esc(p.updated)}</span>` : ''))}
      ${line('License', esc(p.license || 'MIT'))}
      ${line('Kind', esc(KINDS[p.kind] || p.kind))}
      ${line('Tags', p.tags.map(t => `<span class="chip" style="cursor:default; padding:1px 8px; font-size:11px">${esc(t)}</span>`).join(' '))}
      ${line(p.kind === 'script' ? 'Can reach' : 'Contacts', p.hosts.length ? p.hosts.map(h => `<span class="mono" style="font-size:11.5px">${esc(h)}</span>`).join(', ') : '<span class="hint">Nothing; it makes its card on this computer</span>')}
      ${p.kind === 'script' ? line('Runs', '<span class="hint">A sandboxed script: it can only reach the addresses above, never your files or other apps</span>') : ''}
      ${line('Settings', fieldList(p.settings, 'None'))}
      ${line('Secrets', p.secrets.length ? fieldList(p.secrets, '') + ' <span class="hint">· kept in ' + esc(RB.keychain(S)) + '</span>' : '<span class="hint">None</span>')}
      ${p.homepage ? line('Homepage', `<span class="mono" style="font-size:11.5px; user-select:text">${esc(p.homepage.replace(/^https:\/\//, ''))}</span>`) : ''}
    </div>
    ${det.readme ? `<div style="border-radius:8px; background:#fff; box-shadow:0 0 0 1px rgba(0,0,0,.1); padding:12px 16px; line-height:1.5; user-select:text; -webkit-user-select:text; overflow-wrap:anywhere">${cmMarkdown(det.readme)}</div>` : det.readmeError ? `<div class="hint">Couldn't load its README: ${esc(det.readmeError)}</div>` : ''}
    ${cmFooter()}
  </div>`;
}

function communityAfter() {
  const slot = document.getElementById('cmPreview'), det = CM.id && CM.detail[cmSizeKey(CM.id)];
  if (!slot || !det || !det.preview) return;
  slot.appendChild(cmBoard);
  const s = S.settings, set = (k, v) => { if (cmBoard.getAttribute(k) !== String(v)) cmBoard.setAttribute(k, v); };
  set('rows', det.rows); set('cols', det.cols); set('tile', srcTile(det.cols)); RB.look(cmBoard, s); set('sound', 'off');
  cmBoard.dots = det.previewDots || null;
  set('message', JSON.stringify(det.preview));
}

// A README as simple formatted text: headings, paragraphs, lists, code, bold and italics.
// Links show their text and address but aren't followed; images show their description.
function cmMarkdown(md) {
  const inline = t => {
    const code = [];
    t = esc(t).replace(/`([^`]+)`/g, (_, c) => { code.push(c); return `\u0000${code.length - 1}\u0000`; });
    t = t.replace(/!\[([^\]]*)\]\([^)]*\)/g, (_, a) => (a ? `[${a}]` : ''))
      .replace(/\[([^\]]+)\]\(([^)\s]+)[^)]*\)/g, (_, a, u) => (a === u ? `<span class="mono" style="font-size:11.5px">${u}</span>` : `${a} <span class="hint">(${u})</span>`))
      .replace(/\*\*([^*]+)\*\*/g, '<b style="font-weight:600">$1</b>').replace(/__([^_]+)__/g, '<b style="font-weight:600">$1</b>')
      .replace(/(^|[\s(])\*([^*\s][^*]*)\*/g, '$1<i>$2</i>').replace(/(^|[\s(])_([^_\s][^_]*)_/g, '$1<i>$2</i>');
    return t.replace(/\u0000(\d+)\u0000/g, (_, i) => `<code class="mono" style="font-size:11.5px; background:rgba(0,0,0,.05); padding:0 3px; border-radius:3px">${code[i]}</code>`);
  };
  const out = [], lines = String(md).replace(/\r\n?/g, '\n').split('\n');
  let para = [], list = null;
  const flush = () => {
    if (para.length) { out.push(`<p style="margin:0 0 8px">${inline(para.join(' '))}</p>`); para = []; }
    if (list) { out.push(`<${list.tag} style="margin:0 0 8px; padding-left:20px">${list.items.map(i => `<li>${inline(i)}</li>`).join('')}</${list.tag}>`); list = null; }
  };
  for (let i = 0; i < lines.length; i++) {
    const l = lines[i];
    if (/^\s*```/.test(l)) {
      flush();
      const code = [];
      while (++i < lines.length && !/^\s*```/.test(lines[i])) code.push(lines[i]);
      out.push(`<pre class="mono" style="font-size:11.5px; background:rgba(0,0,0,.05); padding:8px 10px; border-radius:6px; margin:0 0 8px; white-space:pre-wrap">${esc(code.join('\n'))}</pre>`);
      continue;
    }
    let m;
    if ((m = l.match(/^\s*(#{1,6})\s+(.*)$/))) { flush(); out.push(`<div style="font-weight:600; font-size:${m[1].length <= 2 ? 14 : 13}px; margin:${out.length ? 6 : 0}px 0 6px">${inline(m[2].replace(/\s#+$/, ''))}</div>`); continue; }
    if ((m = l.match(/^\s*([-*+]|\d+[.)])\s+(.*)$/))) {
      const tag = /\d/.test(m[1]) ? 'ol' : 'ul';
      if (para.length || (list && list.tag !== tag)) flush();
      if (!list) list = { tag, items: [] };
      list.items.push(m[2]);
      continue;
    }
    if (!l.trim()) { flush(); continue; }
    if (/^\s*(---+|\*\*\*+)\s*$/.test(l)) { flush(); continue; }
    if (list && /^\s+\S/.test(l)) { list.items[list.items.length - 1] += ' ' + l.trim(); continue; }
    if (list) flush();
    para.push(l.trim().replace(/^>\s?/, ''));
  }
  flush();
  return out.join('');
}

// ---------------------------------------------------------------- events

function cmAfterInstall(p, verb) {
  return RB.invoke('community_installed', { id: p.id }).catch(() => {})
    .then(() => RB.invoke('community_index', { refresh: false })).then(d => { CM.data = d; }).catch(() => {})
    .then(() => {
      const now = cmEntry(p.id) || p;
      CM.added = now.inRotation ? null : p.id;
      CM.msg = { ok: true, text: now.inRotation ? `${verb} ${p.name}. Its sources in the rotation use it now.` : `${verb} ${p.name}. Add it to the rotation to put it on the board.` };
      render(true); srcRefresh();
    });
}

RB.delegate(root, 'click', {
  cmOpen: (el, e) => { e.preventDefault(); cmOpen(); },
  cmClose: () => { CM.open = false; CM.id = null; render(true); srcPreview(false); },
  cmBack: () => { Object.assign(CM, { id: null, confirm: null, msg: null }); render(true); },
  cmRefresh: () => { CM.detail = {}; cmLoad(true); },
  cmRetry: () => cmLoad(true),
  cmTag: el => { CM.tag = el.dataset.v; render(true); },
  cmShow: el => cmShow(el.dataset.v),
  cmGitHub: (el, e) => { e.preventDefault(); RB.invoke('open_community', { target: el.dataset.v }).catch(err => flash(err)); },
  cmInstall: el => {
    const p = cmEntry(el.dataset.v); if (!p || p.needsApp) return;
    CM.busy = p.id; CM.msg = null; CM.confirm = null; render(true);
    RB.invoke('community_manifest', { id: p.id })
      .then(c => { CM.confirm = c; })
      .catch(e => { CM.msg = { ok: false, text: String(e) }; })
      .finally(() => { CM.busy = null; render(true); });
  },
  cmInstallNo: () => { CM.confirm = null; render(true); },
  cmInstallYes: () => {
    const c = CM.confirm, p = c && cmEntry(c.id); CM.confirm = null; if (!p) return render(true);
    const verb = p.installed ? 'Updated' : 'Installed';
    RB.invoke('import_plugin', { manifest: c.manifest })
      .then(() => cmAfterInstall(p, verb))
      .catch(e => { CM.msg = { ok: false, text: String(e) }; render(true); });
  },
  cmAddRot: el => {
    const p = cmEntry(el.dataset.v); if (!p) return;
    RB.invoke('add_source', { plugin: p.id, settings: null })
      .then(nid => {
        Object.assign(CM, { open: false, id: null, added: null });
        Object.assign(SR, { sel: nid, open: nid, picker: false });
        flash(`Added ${p.name} to the rotation${p.secrets.length ? '. It needs a key: paste it below.' : ''}`, true);
        return srcRefresh();
      })
      .then(() => srcPreview(true))
      .catch(e => { CM.msg = { ok: false, text: String(e) }; render(true); });
  }
});
root.addEventListener('input', e => {
  if (!e.target.dataset || !e.target.dataset.cmQ) return;
  CM.q = e.target.value;
  const list = document.getElementById('cmList');
  if (list && CM.data) list.innerHTML = cmRows();
});
root.addEventListener('keydown', e => {
  if ((e.key === 'Enter' || e.key === ' ') && e.target.classList && e.target.classList.contains('cmRow')) { e.preventDefault(); return cmShow(e.target.dataset.v); }
  if (e.key === 'Escape' && CM.open && L.view === 'settings' && L.tab === 'sources') {
    e.preventDefault(); e.stopPropagation();
    if (CM.confirm) CM.confirm = null; else if (CM.id) CM.id = null; else CM.open = false;
    render(true);
  }
}, true);

// ---------------------------------------------------------------- plugin updates
// Newer versions of plugins installed from Community plugins (src-tauri/src/community.rs
// counts them once a day). Settings → Sources shows a banner; Review opens this sheet, which
// lists each update with what changes against the installed plugin. Nothing is updated until
// the user says so: Update shows the usual confirm step, and Update all is only offered when
// no update adds addresses to reach or secrets to give.
const PU = { open: false, loading: false, error: null, data: null, reviews: {}, confirm: null, busy: null, msg: null };

function puOpen() {
  Object.assign(PU, { open: true, error: null, confirm: null, busy: null, msg: null, reviews: {} });
  CM.open = false;
  render(true);
  return puLoad();
}
// From the tray: once the page has its state.
function puOpenSoon() {
  const go = () => (S ? puOpen() : setTimeout(go, 100));
  go();
}
function puLoad() {
  PU.loading = true; render(true);
  return RB.invoke('community_updates')
    .then(d => {
      PU.data = d;
      // The manifests themselves, for the exact change summary (did the script change?) and
      // the confirm step.
      for (const u of d.updates) if (!u.needsApp && !PU.reviews[u.id]) puReview(u.id);
    })
    .catch(e => { PU.error = String(e); })
    .finally(() => { PU.loading = false; render(true); });
}
function puReview(id) {
  PU.reviews[id] = { loading: true };
  return RB.invoke('community_review', { id })
    .then(r => { PU.reviews[id] = r; })
    .catch(e => { PU.reviews[id] = { error: String(e) }; })
    .finally(() => render(true));
}
const puOffered = () => (PU.data ? PU.data.updates.filter(u => !u.needsApp) : []);
const puChanges = u => (PU.reviews[u.id] && PU.reviews[u.id].changes) || u.changes;
const puOwnConfirm = c => c.hostsAdded.length > 0 || c.secretsAdded.length > 0;
const puAllReady = () => {
  const list = puOffered();
  return list.length > 1 && list.every(u => PU.reviews[u.id] && PU.reviews[u.id].confirm && !puOwnConfirm(PU.reviews[u.id].changes));
};

function puBanner() {
  const n = (S && S.pluginUpdates) || 0;
  if (!n) return '';
  return `<div style="grid-column:1 / -1; display:flex; align-items:center; gap:10px; background:#fff8e6; border-radius:8px; padding:8px 12px; box-shadow:0 0 0 1px rgba(138,90,0,.18)" id="puBanner">
      <span style="color:#8a5a00; font-weight:600">↑</span><span style="flex:1; min-width:0">${n} plugin update${n === 1 ? '' : 's'} available</span>
      <button class="btn" data-act="puOpen">Review</button></div>`;
}

function puChangeLines(u) {
  const c = puChanges(u), r = PU.reviews[u.id], mono = l => l.map(h => `<span class="mono" style="font-size:11.5px">${esc(h)}</span>`).join(', ');
  const names = l => l.map(esc).join(', ');
  const warn = t => `<span style="color:#a8321f">${t}</span>`;
  const out = [];
  if (c.kind) out.push(`Kind: ${esc(KINDS[c.kind[0]] || c.kind[0])} → ${esc(KINDS[c.kind[1]] || c.kind[1])}`);
  if (c.hostsAdded.length) out.push(warn(`Now also reaches ${mono(c.hostsAdded)}`));
  if (c.hostsRemoved.length) out.push(`No longer reaches ${mono(c.hostsRemoved)}`);
  if (c.secretsAdded.length) out.push(warn(`Asks for new secrets: ${names(c.secretsAdded)}`));
  if (c.secretsRemoved.length) out.push(`No longer needs: ${names(c.secretsRemoved)}`);
  if (c.settingsAdded.length) out.push(`New settings: ${names(c.settingsAdded)} <span class="hint">(with their defaults)</span>`);
  if (c.settingsRemoved.length) out.push(`Settings removed: ${names(c.settingsRemoved)}`);
  if (c.scriptChanged === true) out.push('Its script changed');
  else if (c.scriptChanged === false) out.push('<span class="hint">Its script is the same</span>');
  else if (r && r.loading) out.push('<span class="hint">Checking the new version…</span>');
  if (!out.length || (out.length === 1 && c.scriptChanged === false)) out.unshift('<span class="hint">No change to what it reaches, its settings or its secrets</span>');
  if (r && r.error) out.push(warn(esc(r.error)));
  return out.map(l => `<div style="font-size:12px; overflow-wrap:anywhere">${l}</div>`).join('');
}

function puRow(u, i) {
  const r = PU.reviews[u.id], busy = PU.busy === u.id || PU.busy === 'all';
  const actions = u.needsApp
    ? `<span class="hint">Needs Rattleboard ${esc(u.needsApp)} or later</span><div style="flex:1"></div><button class="btn" data-act="puSkip" data-v="${esc(u.id)}">Skip this version</button>`
    : `<button class="primary" data-act="puUpdate" data-v="${esc(u.id)}" ${busy || !r || !r.confirm ? 'disabled' : ''}>${busy ? 'Updating…' : 'Update'}</button>
       <button class="btn" data-act="puSkip" data-v="${esc(u.id)}" ${busy ? 'disabled' : ''}>Skip this version</button>`;
  const link = u.readme || u.folder ? cmA('cmGitHub', 'readme:' + u.id, u.readme ? 'README on GitHub' : 'View on GitHub') : '';
  return `<div class="puRow" data-id="${esc(u.id)}" style="display:flex; flex-direction:column; gap:6px; padding:10px 14px; border-top:${i ? '1px solid rgba(0,0,0,.06)' : '0'}">
      <div style="display:flex; align-items:baseline; gap:8px; min-width:0">
        <b style="font-weight:600; white-space:nowrap; overflow:hidden; text-overflow:ellipsis">${esc(u.name)}</b>
        <span class="mono" style="font-size:11.5px; color:#55575c; white-space:nowrap">${esc(u.from)} → ${esc(u.to)}</span>
        <div style="flex:1"></div>${link}
      </div>
      <div style="display:flex; flex-direction:column; gap:2px">${puChangeLines(u)}</div>
      <div style="display:flex; align-items:center; gap:8px; flex-wrap:wrap">${actions}</div>
      ${PU.confirm === u.id && r && r.confirm ? linkConfirmBox(r.confirm, 'puUpdateYes', 'puUpdateNo', 'Update') : ''}
    </div>`;
}

function puDialog() {
  const d = PU.data, list = d ? d.updates : [], n = puOffered().length;
  const body = PU.error ? `<div style="font-size:12px; color:#c0392b">${esc(PU.error)}</div>`
    : !d ? `<div class="hint" style="padding:18px 0; text-align:center">Checking for plugin updates…</div>`
    : !list.length ? `<div class="hint" style="padding:18px 0; text-align:center">All your community plugins are up to date.</div>`
    : cmBox(list.map(puRow).join(''));
  const all = puAllReady(), ownConfirm = puOffered().some(u => puOwnConfirm(puChanges(u)));
  return modal(`<div style="display:flex; align-items:baseline; gap:10px"><div style="font-size:15px; font-weight:600; flex:1">Plugin updates</div>${d && d.fetched ? `<span class="hint">Checked ${esc(clock(d.fetched))}</span>` : ''}</div>
    <div class="hint" style="line-height:1.45; text-wrap:pretty">Newer versions of plugins you installed from Community plugins. Nothing changes until you update; your sources keep their settings and keys.</div>
    ${d && d.warning ? `<div style="font-size:12px; color:#8a5a00">${esc(d.warning)}</div>` : ''}
    ${body}
    ${PU.msg ? `<div style="font-size:12px; color:${PU.msg.ok ? '#2f8a4c' : '#c0392b'}; text-wrap:pretty">${esc(PU.msg.text)}</div>` : ''}
    <div style="display:flex; align-items:center; justify-content:flex-end; gap:8px; margin-top:4px">
      ${n > 1 && ownConfirm ? `<span class="hint" style="flex:1; text-wrap:pretty">Updates that reach new addresses or ask for new secrets are updated one at a time.</span>` : ''}
      <button class="btn" style="font-size:13px; padding:5px 14px" data-act="puClose">Close</button>
      ${n > 1 ? `<button class="primary" data-act="puAll" ${all && !PU.busy ? '' : 'disabled'}>${PU.busy === 'all' ? 'Updating…' : 'Update all'}</button>` : ''}
    </div>`);
}

// Installs a reviewed update as Community plugins would (import_plugin checks the manifest
// again), then records its version.
function puInstall(id) {
  const r = PU.reviews[id], u = PU.data && PU.data.updates.find(x => x.id === id);
  if (!r || !r.confirm || !u) return Promise.reject(new Error('Nothing to update'));
  return RB.invoke('import_plugin', { manifest: r.confirm.manifest })
    .then(() => RB.invoke('community_installed', { id }))
    .then(() => { delete PU.reviews[id]; return u; });
}
function puDone(names) {
  CM.data = null;
  PU.msg = { ok: true, text: `Updated ${names.join(', ')}. Sources using ${names.length === 1 ? 'it' : 'them'} keep their settings and keys.` };
  return Promise.all([puLoad(), srcRefresh()]);
}

RB.delegate(root, 'click', {
  puOpen: () => puOpen(),
  puClose: () => { PU.open = false; PU.confirm = null; render(true); },
  puUpdate: el => { PU.confirm = el.dataset.v; PU.msg = null; render(true); },
  puUpdateNo: () => { PU.confirm = null; render(true); },
  puUpdateYes: () => {
    const id = PU.confirm; PU.confirm = null; PU.busy = id; render(true);
    puInstall(id).then(u => puDone([u.name]))
      .catch(e => { PU.msg = { ok: false, text: String(e) }; })
      .finally(() => { PU.busy = null; render(true); });
  },
  puAll: () => {
    if (!puAllReady()) return;
    PU.busy = 'all'; PU.confirm = null; PU.msg = null; render(true);
    const names = [];
    puOffered().reduce((p, u) => p.then(() => puInstall(u.id)).then(x => names.push(x.name)), Promise.resolve())
      .then(() => puDone(names))
      .catch(e => { PU.msg = { ok: false, text: (names.length ? `Updated ${names.join(', ')}, then: ` : '') + String(e) }; return puLoad(); })
      .finally(() => { PU.busy = null; render(true); });
  },
  puSkip: el => {
    const u = PU.data && PU.data.updates.find(x => x.id === el.dataset.v); if (!u) return;
    RB.invoke('community_skip', { id: u.id, version: u.to })
      .then(() => { PU.msg = { ok: true, text: `Skipped ${u.name} ${u.to}. You'll be asked again when a newer version comes out.` }; return puLoad(); })
      .catch(e => { PU.msg = { ok: false, text: String(e) }; render(true); });
  }
});
root.addEventListener('keydown', e => {
  if (e.key === 'Escape' && PU.open && L.view === 'settings' && L.tab === 'sources') {
    e.preventDefault(); e.stopImmediatePropagation();
    if (PU.confirm) PU.confirm = null; else PU.open = false;
    render(true);
  }
}, true);
if (location.hash.split('/')[2] === 'updates') puOpenSoon();
