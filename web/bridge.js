// What the web version of HexaTools needs from the browser. Called from src/web.rs.

export const less_motion = () => matchMedia("(prefers-reduced-motion: reduce)").matches;

export function get_setting(key) {
  try { return localStorage.getItem(key) ?? undefined; } catch { return undefined; }
}
export function set_setting(key, value) {
  try { localStorage.setItem(key, value); } catch { /* private window or full */ }
}

// Keys only count while the canvas has the focus. After a pause or another app it may have lost it.
const awake = () => {
  const on = document.activeElement;
  if (!on || on === document.body || on === document.documentElement) document.getElementById("app")?.focus({ preventScroll: true });
};
addEventListener("keydown", awake, true);
addEventListener("focus", awake);

export const can_back = (on) => { globalThis.hexaCanBack = on };

export function pick_file(kinds, done) {
  const i = document.createElement("input");
  i.type = "file";
  i.accept = kinds;
  i.style.display = "none";
  i.onchange = async () => {
    const f = i.files[0];
    i.remove();
    const b = await f?.arrayBuffer().catch(() => undefined);
    if (b) done(f.name, new Uint8Array(b));
  };
  i.oncancel = () => i.remove();
  document.body.append(i);
  i.click();
}
export function download(name, bytes) {
  const a = document.createElement("a");
  a.href = URL.createObjectURL(new Blob([bytes], { type: name.endsWith(".png") ? "image/png" : "application/octet-stream" }));
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 60000);
}

// ---------- Sound ----------
// Worked out by the app, piece by piece. An old way to do it, but one that also goes on in a page nobody looks at.
let ac;
export function sound_open(fill) {
  try {
    if (!ac) {
      ac = new AudioContext();
      const node = ac.createScriptProcessor(4096, 0, 1);
      node.onaudioprocess = (e) => {
        const o = e.outputBuffer.getChannelData(0);
        o.set(fill(o.length, ac.sampleRate));
      };
      node.connect(ac.destination);
      globalThis.hexaSound = ac;
    }
    if (ac.state !== "running") ac.resume().catch(() => {});
    return true;
  } catch { return false; }
}
for (const e of ["pointerup", "touchend", "keydown"]) addEventListener(e, () => { if (ac && ac.state !== "running") ac.resume().catch(() => {}); }, true);

// Shortcuts that belong to the app and not to the browser.
addEventListener("keydown", (e) => { if ((e.ctrlKey || e.metaKey) && "kf".includes(e.key.toLowerCase())) e.preventDefault(); }, true);
addEventListener("contextmenu", (e) => e.preventDefault());
