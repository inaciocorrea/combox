const invoke = window.__TAURI__.core.invoke;
const listen = window.__TAURI__.event.listen;

const LINUX_CHROME_UA =
  "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

const PRESETS = [
  {
    key: "whatsapp",
    name: "WhatsApp",
    short_label: "WA",
    url: "https://web.whatsapp.com",
    allowed_hosts: ["web.whatsapp.com", "whatsapp.com"],
    user_agent: navigator.userAgent.includes("Linux") ? LINUX_CHROME_UA : null,
  },
  {
    key: "telegram",
    name: "Telegram",
    short_label: "TG",
    url: "https://web.telegram.org/k/",
    allowed_hosts: ["web.telegram.org", "telegram.org"],
    user_agent: null,
  },
  {
    key: "slack",
    name: "Slack",
    short_label: "SL",
    url: "https://app.slack.com/client",
    allowed_hosts: ["app.slack.com", "slack.com"],
    user_agent: null,
  },
  {
    key: "discord",
    name: "Discord",
    short_label: "DC",
    url: "https://discord.com/app",
    allowed_hosts: ["discord.com", "discordapp.com"],
    user_agent: null,
  },
  {
    key: "teams",
    name: "Teams",
    short_label: "TM",
    url: "https://teams.microsoft.com",
    allowed_hosts: ["teams.microsoft.com", "login.microsoftonline.com", "microsoftonline.com"],
    user_agent: null,
  },
  {
    key: "google-chat",
    name: "Google Chat",
    short_label: "GC",
    url: "https://mail.google.com/chat",
    allowed_hosts: ["mail.google.com", "chat.google.com", "accounts.google.com"],
    user_agent: null,
  },
  {
    key: "custom",
    name: "",
    short_label: "",
    url: "",
    allowed_hosts: null,
    user_agent: null,
    label: "Personalizado",
    badge: "URL",
  },
];

let services = [];
let activeId = null;
let panelOpen = false;
let selectedPresetKey = null;
const unreadCounts = new Map();

function getInitials(name) {
  return name
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((part) => part[0].toUpperCase())
    .join("");
}

function getSelectedPreset() {
  return PRESETS.find((p) => p.key === selectedPresetKey) || null;
}

function renderSidebar() {
  const container = document.getElementById("services");
  container.innerHTML = "";

  for (const service of services) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "service-btn" + (!panelOpen && service.id === activeId ? " active" : "");
    btn.title = service.name;
    btn.textContent = service.short_label || getInitials(service.name);

    const count = unreadCounts.get(service.id) || 0;
    if (count > 0) {
      const badge = document.createElement("span");
      badge.className = "badge";
      badge.textContent = count > 99 ? "99+" : String(count);
      btn.appendChild(badge);
    }

    btn.addEventListener("click", async () => {
      activeId = service.id;
      panelOpen = false;
      renderAll();
      await invoke("switch_service", { serviceId: service.id });
    });

    container.appendChild(btn);
  }

  document.getElementById("btn-add").classList.toggle("active", panelOpen);
  document.getElementById("btn-reload").hidden = services.length === 0 || panelOpen;
}

function renderPresets() {
  const container = document.getElementById("presets");
  container.innerHTML = "";

  for (const preset of PRESETS) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "preset-btn" + (preset.key === selectedPresetKey ? " selected" : "");

    const badge = document.createElement("span");
    badge.className = "preset-badge";
    badge.textContent = preset.badge || preset.short_label;

    const name = document.createElement("span");
    name.className = "preset-name";
    name.textContent = preset.label || preset.name;

    btn.appendChild(badge);
    btn.appendChild(name);

    btn.addEventListener("click", () => {
      selectedPresetKey = preset.key;
      document.getElementById("input-name").value = preset.name;
      document.getElementById("input-label").value = preset.short_label;
      document.getElementById("input-url").value = preset.url;
      document.getElementById("input-ua").value = preset.user_agent || "";
      hideError();
      renderPresets();
      document.getElementById("input-name").focus();
    });

    container.appendChild(btn);
  }
}

function renderInstalledList() {
  const section = document.getElementById("installed-section");
  const list = document.getElementById("installed-list");
  list.innerHTML = "";

  section.hidden = services.length === 0;
  for (const service of services) {
    const row = document.createElement("div");
    row.className = "installed-item";

    const meta = document.createElement("div");
    meta.className = "installed-meta";

    const name = document.createElement("div");
    name.className = "installed-name";
    name.textContent = service.name;

    const url = document.createElement("div");
    url.className = "installed-url";
    url.textContent = service.url;

    meta.appendChild(name);
    meta.appendChild(url);

    const removeBtn = document.createElement("button");
    removeBtn.type = "button";
    removeBtn.className = "danger-btn";
    removeBtn.textContent = "Remover";
    removeBtn.addEventListener("click", async () => {
      const nextId = await invoke("remove_service", { serviceId: service.id });
      services = services.filter((s) => s.id !== service.id);
      unreadCounts.delete(service.id);
      activeId = nextId ?? null;
      if (services.length === 0) {
        panelOpen = true;
      }
      renderAll();
    });

    row.appendChild(meta);
    row.appendChild(removeBtn);
    list.appendChild(row);
  }
}

function renderPanel() {
  const panel = document.getElementById("panel");
  panel.hidden = !panelOpen;
  if (!panelOpen) return;

  const isEmpty = services.length === 0;
  document.getElementById("panel-title").textContent = isEmpty
    ? "Bem-vindo ao Combox"
    : "Adicionar aplicativo";
  document.getElementById("panel-subtitle").textContent = isEmpty
    ? "Adicione apenas os aplicativos de comunicação que você usa."
    : "Escolha um preset ou informe a URL de qualquer versão web.";
  document.getElementById("btn-close-panel").hidden = isEmpty;

  renderPresets();
  renderInstalledList();
}

function renderAll() {
  renderSidebar();
  renderPanel();
}

function showError(message) {
  const el = document.getElementById("form-error");
  el.textContent = message;
  el.hidden = false;
}

function hideError() {
  const el = document.getElementById("form-error");
  el.textContent = "";
  el.hidden = true;
}

async function openPanel() {
  panelOpen = true;
  hideError();
  renderAll();
  await invoke("set_panel_mode", { expanded: true });
}

async function closePanel() {
  if (services.length === 0) return;
  panelOpen = false;
  hideError();
  renderAll();
  await invoke("set_panel_mode", { expanded: false });
}

async function init() {
  services = await invoke("get_services");
  activeId = services[0]?.id ?? null;
  panelOpen = services.length === 0;
  renderAll();

  await listen("service-unread", (event) => {
    const { service_id, count } = event.payload;
    unreadCounts.set(service_id, count);
    renderSidebar();
  });

  document.getElementById("btn-add").addEventListener("click", async () => {
    if (panelOpen) {
      await closePanel();
    } else {
      await openPanel();
    }
  });

  document.getElementById("btn-close-panel").addEventListener("click", closePanel);

  document.getElementById("btn-reload").addEventListener("click", async () => {
    if (!activeId) return;
    await invoke("reload_service", { serviceId: activeId });
  });

  document.addEventListener("keydown", async (event) => {
    if (event.key === "Escape" && panelOpen && services.length > 0) {
      await closePanel();
    }
  });

  document.getElementById("add-form").addEventListener("submit", async (event) => {
    event.preventDefault();
    hideError();

    const submitBtn = document.getElementById("btn-submit");
    submitBtn.disabled = true;

    const preset = getSelectedPreset();
    const input = {
      name: document.getElementById("input-name").value.trim(),
      short_label: document.getElementById("input-label").value.trim() || null,
      url: document.getElementById("input-url").value.trim(),
      allowed_hosts: preset?.allowed_hosts || null,
      user_agent: document.getElementById("input-ua").value.trim() || null,
    };

    try {
      const created = await invoke("add_service", { input });
      services.push(created);
      activeId = created.id;
      panelOpen = false;
      selectedPresetKey = null;
      event.target.reset();
      renderAll();
    } catch (err) {
      showError(typeof err === "string" ? err : "Não foi possível adicionar o aplicativo.");
    } finally {
      submitBtn.disabled = false;
    }
  });
}

init();
