"use strict";

const tauri = window.__TAURI__ && window.__TAURI__.core;
const invoke = tauri ? tauri.invoke : null;

const DEMO = {
  projects: [
    { id: "lamsa", name: "لمسة — LAMSA", folder: "~/medusa-3d-store", exists: true,
      ports: [{ port: 8000, open: true }, { port: 9000, open: true }],
      preview_url: "http://localhost:8000/ma", git_branch: "main", git_changes: 0,
      has_start: true, has_stop: true },
    { id: "marketplace", name: "Marketplace", folder: "~/bagisto-marketplace", exists: true,
      ports: [{ port: 8000, open: false }], preview_url: "http://localhost:8000",
      git_branch: "main", git_changes: 3, has_start: false, has_stop: false },
    { id: "jemlaenligne", name: "Jemla en ligne — COD", folder: "~/cod", exists: true,
      ports: [], preview_url: null,
      git_branch: null, git_changes: null, has_start: false, has_stop: false },
    { id: "squidlux", name: "Squidlux", folder: "~/services-store", exists: true,
      ports: [], preview_url: null, git_branch: "main", git_changes: 0,
      has_start: false, has_stop: false },
  ],
  system: { hostname: "demo-pc", os: "Ubuntu (demo)", arch: "x86_64", session: "wayland",
            uptime_hours: 5.5, mem_total_mb: 16000, mem_available_mb: 9000 },
  mouse: { session: "wayland", enabled: false },
};

let projects = [];
let selectedId = "lamsa";

const $ = (id) => document.getElementById(id);
const selected = () => projects.find((p) => p.id === selectedId) || projects[0];

function setOutput(title, text) {
  $("outputTitle").textContent = title;
  $("output").textContent = text;
}

function renderProjects() {
  const nav = $("projects");
  nav.innerHTML = "";
  for (const p of projects) {
    const btn = document.createElement("button");
    btn.className = "project" + (p.id === selectedId ? " active" : "");
    const anyOpen = p.ports.some((x) => x.open);
    const ports = p.ports.length
      ? p.ports.map((x) => `${x.port} ${x.open ? "خدام" : "واقف"}`).join(" · ")
      : "المجلد موجود";
    btn.innerHTML = "";
    const name = document.createElement("span");
    name.className = "name";
    const dot = document.createElement("span");
    // Green only when the folder exists here; amber when it exists but
    // its ports are closed; red when the folder is not on this PC.
    dot.className = "dot" + (!p.exists ? "" : (p.ports.length && !anyOpen ? " warn" : " on"));
    name.append(dot, document.createTextNode(p.name));
    const meta = document.createElement("span");
    meta.className = "meta";
    meta.textContent = (p.exists ? ports : "المجلد ما كاينش هنا");
    btn.append(name, meta);
    btn.addEventListener("click", () => { selectedId = p.id; renderAll(); });
    nav.appendChild(btn);
  }
}

function card(label, value) {
  const div = document.createElement("div");
  div.className = "card";
  const l = document.createElement("div"); l.className = "label"; l.textContent = label;
  const v = document.createElement("div"); v.className = "value"; v.textContent = value;
  div.append(l, v);
  return div;
}

function renderMain() {
  const p = selected();
  if (!p) return;
  $("projectTitle").textContent = p.name;
  $("projectFolder").textContent = p.folder;

  const cards = $("statusCards");
  cards.innerHTML = "";
  cards.appendChild(card("المجلد", p.exists ? "موجود ✅" : "ما كاينش ❌"));
  for (const x of p.ports) cards.appendChild(card(`المنفذ ${x.port}`, x.open ? "خدام ✅" : "واقف"));
  cards.appendChild(card("فرع Git", p.git_branch || "—"));
  cards.appendChild(card("تغييرات Git", p.git_changes === null ? "—" : String(p.git_changes)));

  $("startBtn").disabled = !p.has_start;
  $("stopBtn").disabled = !p.has_stop;
  $("previewBtn").disabled = !p.preview_url;

  const frame = $("preview");
  const anyOpen = p.ports.some((x) => x.open);
  // Preview is opt-in: an always-on iframe is another heavy WebKit process.
  if (p.preview_url && anyOpen && frame.dataset.loadedFor === p.id) {
    frame.classList.remove("hidden");
    $("noPreview").classList.add("hidden");
  } else {
    frame.classList.add("hidden");
    frame.removeAttribute("src");
    delete frame.dataset.url;
    delete frame.dataset.loadedFor;
    $("noPreview").textContent = !p.preview_url
      ? "هاد المشروع ما عندوش معاينة محلية."
      : !anyOpen
        ? "الخدمة واقفة، المعاينة ما غاديش تحمل."
        : "المعاينة واقفة باش يبقى التطبيق خفيف. كليكي «حمّل المعاينة» ملي تحتاجها.";
    $("noPreview").classList.remove("hidden");
  }
  $("previewUrl").textContent = p.preview_url || "";
}

function renderAll() { renderProjects(); renderMain(); }

let loading = false;
async function load() {
  if (loading) return;
  loading = true;
  try {
    if (invoke) {
      projects = await invoke("list_projects");
      const sys = await invoke("system_info");
      $("sysInfo").innerHTML = "";
      for (const text of [sys.hostname, sys.os, sys.arch, `جلسة ${sys.session}`,
                          `خدام ${sys.uptime_hours} ساعة`,
                          `RAM خاوية ${Math.round(sys.mem_available_mb / 1024)}GB`]) {
        const chip = document.createElement("span");
        chip.className = "chip"; chip.textContent = text;
        $("sysInfo").appendChild(chip);
      }
      const mouse = await invoke("mouse_status");
      $("mouseText").textContent = mouse.enabled
        ? "مفعّل في هاد الجلسة."
        : `ماشي مفعّل دابا. الجلسة ديالك ${mouse.session}، والتحكم بالفأرة كيحتاج صلاحيات الشاشة وموافقتك كل جلسة.`;
    } else {
      projects = DEMO.projects;
      $("mouseText").textContent = "وضع التجربة في المتصفح — البيانات غير للعرض.";
      setOutput("وضع التجربة", "هادي معاينة للواجهة فقط. في التطبيق الحقيقي البيانات كتجي من Rust.");
    }
  } catch (err) {
    setOutput("خطأ", String(err));
  } finally {
    loading = false;
  }
  if (!projects.some((p) => p.id === selectedId) && projects.length) selectedId = projects[0].id;
  renderAll();
}

$("chatBtn").addEventListener("click", async () => {
  if (invoke) {
    try { await invoke("open_muse"); }
    catch (err) { setOutput("خطأ", String(err)); }
  } else {
    window.open("https://muse.ai", "_blank");
  }
});

document.querySelectorAll("[data-action]").forEach((btn) => {
  btn.addEventListener("click", async () => {
    const p = selected();
    if (!p) return;
    if (!invoke) { setOutput("وضع التجربة", `الفعل ${btn.dataset.action} على ${p.name} (تجربة فقط)`); return; }
    try {
      const msg = await invoke("project_action", { id: p.id, action: btn.dataset.action });
      setOutput("تم", msg);
      setTimeout(load, 2500);
    } catch (err) { setOutput("خطأ", String(err)); }
  });
});

$("logsBtn").addEventListener("click", async () => {
  const p = selected(); if (!p) return;
  if (!invoke) { setOutput("اللوغات", "(تجربة فقط)"); return; }
  try { setOutput(`لوغات ${p.name}`, await invoke("read_logs", { id: p.id })); }
  catch (err) { setOutput("خطأ", String(err)); }
});

$("diffBtn").addEventListener("click", async () => {
  const p = selected(); if (!p) return;
  if (!invoke) { setOutput("فرق Git", "(تجربة فقط)"); return; }
  try { setOutput(`فرق Git — ${p.name}`, await invoke("git_diff", { id: p.id })); }
  catch (err) { setOutput("خطأ", String(err)); }
});

$("refreshBtn").addEventListener("click", load);
$("reloadPreview").addEventListener("click", () => {
  const p = selected();
  const frame = $("preview");
  if (!p || !p.preview_url) return;
  frame.dataset.loadedFor = p.id;
  frame.dataset.url = p.preview_url;
  frame.src = p.preview_url;
  renderMain();
});

load();
setInterval(load, 30000);
