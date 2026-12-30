const invoke = window.__TAURI__.core.invoke;
const listen = window.__TAURI__.event.listen;

const { SERVICE_ICONS, PRESET_CATEGORIES, PRESETS } = window.COMBOX_PRESETS;

let services = [];
let workspaces = [];
let activeWorkspaceId = null;
let activeId = null;
let secondaryId = null;
let panelOpen = false;
let panelMode = "settings"; // "add" | "activity" | "settings"
let returnToSettings = false;
let paletteOpen = false;
let paletteIndex = 0;
let paletteItems = [];
let selectedPresetKey = null;
let presetCategory = "all";
let editingServiceId = null;
let dndEnabled = false;
let currentLayout = "top";
let currentLanguage = "en";
let activeTab = "apps";
let splitRatio = 0.5;
let autostartEnabled = false;
const unreadCounts = new Map();
const hibernatedIds = new Set();
const lastActiveByWorkspace = new Map();
let notificationHistory = [];

function availableLanguages() {
  return Object.keys(window.COMBOX_I18N || { en: {} });
}

function resolveLanguage(code) {
  const langs = availableLanguages();
  return langs.includes(code) ? code : langs[0] || "en";
}

function t(key) {
  const dict = window.COMBOX_I18N?.[currentLanguage] || window.COMBOX_I18N?.en || {};
  return dict[key] || window.COMBOX_I18N?.en?.[key] || key;
}

function setStatus(message) {
  const el = document.getElementById("status-message");
  el.textContent = message;
  el.hidden = !message;
}

function applyStaticTranslations() {
  document.documentElement.lang = currentLanguage;
  const bar = document.querySelector(".bar");
  if (bar) bar.setAttribute("aria-label", t("servicesAria"));

  const paletteBtn = document.getElementById("btn-palette");
  paletteBtn.innerHTML = `${t("search")} <span>Ctrl+K</span>`;
  paletteBtn.title = t("searchTitle");

  document.getElementById("btn-split").title = t("splitTitle");
  document.getElementById("btn-split-swap").title = t("splitSwapTitle");
  document.getElementById("btn-split-shrink").title = t("splitShrinkTitle");
  document.getElementById("btn-split-grow").title = t("splitGrowTitle");
  document.getElementById("btn-add").title = t("addTitle");
  document.getElementById("btn-activity").title = t("activityBtnTitle");
  document.getElementById("btn-dnd-quick").title = t("dndQuickTitle");
  document.getElementById("btn-settings").title = t("settingsTitle");
  document.getElementById("btn-reload").title = t("reloadTitle");
  document.getElementById("tab-apps").textContent = t("tabApps");
  document.getElementById("tab-notifications").textContent = t("tabNotifications");
  document.getElementById("tab-general").textContent = t("tabGeneral");
  document.getElementById("tab-system").textContent = t("tabSystem");
  document.getElementById("btn-add-from-settings").textContent = `+ ${t("addSubmit")}`;
  document.getElementById("btn-clear-activity").textContent = t("activityClear");
  document.getElementById("card-layout-title").textContent = t("cardLayoutTitle");
  document.getElementById("card-layout-desc").textContent = t("cardLayoutDesc");
  document.getElementById("btn-layout-top").textContent = t("layoutOptionTop");
  document.getElementById("btn-layout-side").textContent = t("layoutOptionSide");
  document.getElementById("card-language-title").textContent = t("cardLanguageTitle");
  document.getElementById("card-language-desc").textContent = t("cardLanguageDesc");
  document.getElementById("card-startup-title").textContent = t("cardStartupTitle");
  document.getElementById("card-startup-desc").textContent = t("cardStartupDesc");
  document.getElementById("card-dnd-title").textContent = t("cardDndTitle");
  document.getElementById("card-dnd-desc").textContent = t("cardDndDesc");
  document.getElementById("card-calendar-title").textContent = t("cardCalendarTitle");
  document.getElementById("card-calendar-desc").textContent = t("cardCalendarDesc");
  document.getElementById("calendar-enable-label").textContent = t("calendarEnable");
  document.getElementById("input-calendar-url").placeholder = t("calendarPlaceholder");
  document.getElementById("btn-save-calendar").textContent = t("calendarSave");
  document.getElementById("calendar-howto").textContent = t("calendarHowTo");
  document.getElementById("calendar-step-google").textContent = t("calendarStepGoogle");
  document.getElementById("calendar-step-outlook").textContent = t("calendarStepOutlook");
  document.getElementById("calendar-step-other").textContent = t("calendarStepOther");
  document.getElementById("card-spellcheck-title").textContent = t("cardSpellcheckTitle");
  document.getElementById("card-spellcheck-desc").textContent = t("cardSpellcheckDesc");
  document.getElementById("spellcheck-enable-label").textContent = t("spellcheckEnable");
  document.getElementById("input-spellcheck-lang").placeholder = t("spellcheckPlaceholder");
  document.getElementById("btn-save-spellcheck").textContent = t("calendarSave");
  document.getElementById("card-vip-title").textContent = t("cardVipTitle");
  document.getElementById("card-vip-desc").textContent = t("cardVipDesc");
  document.getElementById("input-vip-rules").placeholder = t("vipPlaceholder");
  document.getElementById("btn-save-vip").textContent = t("calendarSave");
  document.getElementById("card-updates-title").textContent = t("cardUpdatesTitle");
  document.getElementById("card-updates-desc").textContent = t("cardUpdatesDesc");
  document.getElementById("card-shortcuts-title").textContent = t("cardShortcutsTitle");
  document.getElementById("sc-palette").textContent = t("shortcutPalette");
  document.getElementById("sc-split").textContent = t("shortcutSplit");
  document.getElementById("sc-switch").textContent = t("shortcutSwitch");
  document.getElementById("sc-reload").textContent = t("shortcutReload");
  document.getElementById("sc-zoom").textContent = t("shortcutZoom");
  document.getElementById("sc-workspace").textContent = t("shortcutWorkspace");
  document.getElementById("sc-close").textContent = t("shortcutClose");
  document.getElementById("group-notifications").textContent = t("groupNotifications");
  document.getElementById("group-privacy-perf").textContent = t("groupPrivacyPerf");
  const langBtn = document.getElementById("btn-lang");
  langBtn.textContent = window.COMBOX_I18N?.[currentLanguage]?.label || currentLanguage.toUpperCase();
  langBtn.title = t("langToggleTitle");
  document.getElementById("btn-dnd").title = t("dndTitle");
  const autoBtn = document.getElementById("btn-autostart");
  autoBtn.textContent = autostartEnabled ? t("autostartOn") : t("autostartOff");
  autoBtn.title = t("autostartTitle");
  autoBtn.classList.toggle("autostart-active", autostartEnabled);
  document.getElementById("memory-heading").textContent = t("memoryHeading");
  document.getElementById("btn-refresh-mem").textContent = t("memoryRefresh");
  document.getElementById("btn-update").textContent = t("checkUpdates");
  document.getElementById("btn-test-notif").textContent = t("testNotif");
  document.getElementById("btn-close-panel").textContent = t("back");

  document.getElementById("presets-heading").textContent = t("presetsHeading");
  document.getElementById("card-workspaces-title").textContent = t("workspacesTitle");
  document.getElementById("card-workspaces-desc").textContent = t("workspacesDesc");
  document.getElementById("input-new-workspace").placeholder = t("workspacePlaceholder");
  document.getElementById("input-new-workspace-short").placeholder = t("workspaceShortPlaceholder");
  document.getElementById("btn-add-workspace").textContent = t("workspaceAdd");
  document.getElementById("installed-heading").textContent = t("installedHeading");

  const setLabel = (inputId, text) => {
    const input = document.getElementById(inputId);
    const span = input?.closest("label")?.querySelector("span");
    if (span) span.textContent = text;
  };
  setLabel("input-name", t("fieldName"));
  document.getElementById("input-name").placeholder = t("namePlaceholder");
  setLabel("input-label", t("fieldLabel"));
  setLabel("input-url", t("fieldUrl"));
  setLabel("input-workspace", t("workspaceField"));
  const summary = document.querySelector(".advanced summary");
  if (summary) summary.textContent = t("advanced");
  setLabel("input-hibernate", t("fieldHibernate"));
  document.getElementById("input-hibernate").placeholder = t("hibernatePlaceholder");
  setLabel("input-ua", t("fieldUserAgent"));
  document.getElementById("input-ua").placeholder = t("uaPlaceholder");
  setLabel("input-muted", t("optMuted"));
  setLabel("input-hide-preview", t("optHidePreview"));
  setLabel("input-audio-muted", t("optAudioMuted"));
  setLabel("input-show-badge", t("optShowBadge"));
  setLabel("input-open-links-inside", t("optOpenLinksInside"));
  setLabel("input-isolated-session", t("optIsolatedSession"));
  setLabel("input-notify-title", t("optNotifyTitle"));
  document.getElementById("btn-cancel-edit").textContent = t("cancelEdit");
  document.getElementById("btn-submit").textContent = editingServiceId
    ? t("saveSubmit")
    : t("addSubmit");
  document.getElementById("palette-input").placeholder = t("palettePlaceholder");
}

function getInitials(name) {
  return name
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((part) => part[0].toUpperCase())
    .join("");
}

function getIconMarkup(service) {
  const key = service.icon || inferIconKey(service.url);
  return key && SERVICE_ICONS[key] ? SERVICE_ICONS[key] : null;
}

function inferIconKey(url) {
  const lower = (url || "").toLowerCase();
  if (lower.includes("whatsapp.com")) return "whatsapp";
  if (lower.includes("telegram.org")) return "telegram";
  if (lower.includes("slack.com")) return "slack";
  if (lower.includes("discord.com") || lower.includes("discordapp.com")) return "discord";
  if (lower.includes("teams.microsoft.com")) return "teams";
  if (lower.includes("chat.google.com") || lower.includes("mail.google.com/chat")) return "google-chat";
  if (lower.includes("messenger.com")) return "messenger";
  if (lower.includes("instagram.com")) return "instagram";
  if (lower.includes("messages.google.com")) return "google-messages";
  if (lower.includes("linkedin.com")) return "linkedin";
  if (lower.includes("x.com") || lower.includes("twitter.com")) return "x-dm";
  if (lower.includes("element.io")) return "element";
  if (lower.includes("mail.google.com")) return "gmail";
  if (lower.includes("outlook.live.com") || lower.includes("outlook.office.com")) return "outlook";
  if (lower.includes("proton.me")) return "proton-mail";
  if (lower.includes("calendar.google.com")) return "google-calendar";
  if (lower.includes("meet.google.com")) return "google-meet";
  if (lower.includes("notion.so")) return "notion";
  if (lower.includes("trello.com")) return "trello";
  if (lower.includes("chatgpt.com")) return "chatgpt";
  if (lower.includes("claude.ai")) return "claude";
  if (lower.includes("gemini.google.com")) return "gemini";
  return null;
}

function getSelectedPreset() {
  return PRESETS.find((p) => p.key === selectedPresetKey) || null;
}

const WORKSPACE_COLORS = ["#4f8cff", "#10b981", "#f59e0b", "#f43f5e", "#8b5cf6", "#06b6d4"];
const WORKSPACE_ICONS = {
  briefcase: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="2" y="7" width="20" height="14" rx="2"/><path d="M16 7V5a2 2 0 0 0-2-2h-4a2 2 0 0 0-2 2v2"/></svg>',
  home: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 10.5 12 3l9 7.5"/><path d="M5 10v10h14V10"/></svg>',
  code: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polyline points="16 18 22 12 16 6"/><polyline points="8 6 2 12 8 18"/></svg>',
  star: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>',
  heart: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78z"/></svg>',
  users: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M17 21v-2a4 4 0 0 0-4-4H5a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M23 21v-2a4 4 0 0 0-3-3.87"/><path d="M16 3.13a4 4 0 0 1 0 7.75"/></svg>',
  chat: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/></svg>',
  globe: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="10"/><line x1="2" y1="12" x2="22" y2="12"/><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/></svg>',
  zap: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"/></svg>',
  coffee: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M18 8h1a4 4 0 0 1 0 8h-1"/><path d="M2 8h16v9a4 4 0 0 1-4 4H6a4 4 0 0 1-4-4V8z"/><line x1="6" y1="1" x2="6" y2="4"/><line x1="10" y1="1" x2="10" y2="4"/><line x1="14" y1="1" x2="14" y2="4"/></svg>',
};
let selectedWorkspaceColor = WORKSPACE_COLORS[0];
let selectedWorkspaceIcon = null;

function workspaceBadgeText(ws) {
  if (ws.short_label && ws.short_label.trim()) {
    return ws.short_label.trim().slice(0, 2).toUpperCase();
  }
  const parts = (ws.name || "").trim().split(/\s+/).filter(Boolean);
  if (parts.length >= 2) {
    return (parts[0][0] + parts[1][0]).toUpperCase();
  }
  return (parts[0] || "W").slice(0, 2).toUpperCase();
}

function renderWorkspaceIconPicker() {
  const picker = document.getElementById("ws-icon-picker");
  if (!picker) return;
  picker.innerHTML = "";

  const textBtn = document.createElement("button");
  textBtn.type = "button";
  textBtn.className = "ws-icon-btn" + (selectedWorkspaceIcon === null ? " active" : "");
  textBtn.textContent = t("workspaceIconText");
  textBtn.title = t("workspaceIconTextTitle");
  textBtn.addEventListener("click", () => {
    selectedWorkspaceIcon = null;
    renderWorkspaceIconPicker();
  });
  picker.appendChild(textBtn);

  for (const [key, svg] of Object.entries(WORKSPACE_ICONS)) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "ws-icon-btn" + (selectedWorkspaceIcon === key ? " active" : "");
    btn.innerHTML = svg;
    btn.title = key;
    btn.addEventListener("click", () => {
      selectedWorkspaceIcon = key;
      renderWorkspaceIconPicker();
    });
    picker.appendChild(btn);
  }
}

function renderWorkspaceColorPicker() {
  const picker = document.getElementById("ws-color-picker");
  if (!picker) return;
  picker.innerHTML = "";
  for (const color of WORKSPACE_COLORS) {
    const swatch = document.createElement("button");
    swatch.type = "button";
    swatch.className = "ws-swatch" + (color === selectedWorkspaceColor ? " active" : "");
    swatch.style.background = color;
    swatch.title = color;
    swatch.addEventListener("click", () => {
      selectedWorkspaceColor = color;
      renderWorkspaceColorPicker();
    });
    picker.appendChild(swatch);
  }
}

async function switchWorkspace(nextWsId) {
  if (activeId) {
    lastActiveByWorkspace.set(activeWorkspaceId || "__all__", activeId);
  }
  activeWorkspaceId = await invoke("set_active_workspace", { workspaceId: nextWsId });
  const visible = activeWorkspaceId
    ? services.filter((s) => s.workspace === activeWorkspaceId)
    : services;

  if (visible.length > 0 && !visible.some((s) => s.id === activeId)) {
    const remembered = lastActiveByWorkspace.get(activeWorkspaceId || "__all__");
    const target = visible.find((s) => s.id === remembered) || visible[0];
    activeId = target.id;
    panelOpen = false;
    renderAll();
    await invoke("switch_service", { serviceId: target.id });
    return;
  }
  renderAll();
}

async function cycleWorkspace(delta) {
  if (workspaces.length === 0) return;
  const order = [null, ...workspaces.map((w) => w.id)];
  const idx = order.indexOf(activeWorkspaceId);
  const nextIdx = (idx + delta + order.length) % order.length;
  await switchWorkspace(order[nextIdx]);
}

function renderWorkspaceBar() {
  const bar = document.getElementById("workspace-bar");
  if (!bar) return;
  bar.innerHTML = "";
  bar.hidden = workspaces.length === 0;
  if (workspaces.length === 0) return;

  const allBtn = document.createElement("button");
  allBtn.type = "button";
  allBtn.className = "ws-pill" + (activeWorkspaceId === null ? " active" : "");
  allBtn.title = t("workspaceAll");
  if (currentLayout === "side") {
    allBtn.innerHTML =
      '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">' +
      '<rect x="3" y="3" width="7" height="7" rx="1.5"/>' +
      '<rect x="14" y="3" width="7" height="7" rx="1.5"/>' +
      '<rect x="3" y="14" width="7" height="7" rx="1.5"/>' +
      '<rect x="14" y="14" width="7" height="7" rx="1.5"/>' +
      "</svg>";
  } else {
    allBtn.textContent = t("workspaceAll");
  }
  allBtn.addEventListener("click", async () => {
    await switchWorkspace(null);
  });
  bar.appendChild(allBtn);

  for (const ws of workspaces) {
    const hasUnread = services.some(
      (s) => s.workspace === ws.id && (unreadCounts.get(s.id) || 0) > 0 && s.show_badge !== false
    );
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className =
      "ws-pill ws-colored" +
      (activeWorkspaceId === ws.id ? " active" : "") +
      (hasUnread && activeWorkspaceId !== ws.id ? " has-unread" : "");
    btn.style.setProperty("--ws-color", ws.color || "#4f8cff");
    btn.title = ws.name;

    if (currentLayout === "side") {
      if (ws.icon && WORKSPACE_ICONS[ws.icon]) {
        btn.innerHTML = WORKSPACE_ICONS[ws.icon];
      } else {
        btn.textContent = workspaceBadgeText(ws);
      }
    } else {
      if (ws.icon && WORKSPACE_ICONS[ws.icon]) {
        const iconSpan = document.createElement("span");
        iconSpan.style.color = ws.color || "#4f8cff";
        iconSpan.innerHTML = WORKSPACE_ICONS[ws.icon];
        btn.appendChild(iconSpan);
      } else {
        const dot = document.createElement("span");
        dot.className = "ws-dot";
        btn.appendChild(dot);
      }
      const label = document.createElement("span");
      label.textContent = ws.name;
      btn.appendChild(label);
    }

    btn.addEventListener("click", async () => {
      await switchWorkspace(ws.id);
    });
    bar.appendChild(btn);
  }
}

function renderWorkspaceOptions() {
  const field = document.getElementById("workspace-field");
  const select = document.getElementById("input-workspace");
  if (!field || !select) return;

  field.hidden = workspaces.length === 0;
  const previous = select.value;
  select.innerHTML = "";

  const noneOpt = document.createElement("option");
  noneOpt.value = "";
  noneOpt.textContent = t("workspaceNone");
  select.appendChild(noneOpt);

  for (const ws of workspaces) {
    const opt = document.createElement("option");
    opt.value = ws.id;
    opt.textContent = ws.name;
    select.appendChild(opt);
  }

  if (previous && workspaces.some((w) => w.id === previous)) {
    select.value = previous;
  }
}

function renderWorkspacesManager() {
  renderWorkspaceColorPicker();
  renderWorkspaceIconPicker();
  const list = document.getElementById("workspaces-list");
  if (!list) return;
  list.innerHTML = "";

  for (const ws of workspaces) {
    const row = document.createElement("div");
    row.className = "ws-item";
    row.style.setProperty("--ws-color", ws.color || "#4f8cff");

    const top = document.createElement("div");
    top.className = "ws-item-top";

    const meta = document.createElement("div");
    meta.className = "ws-item-meta";

    const badge = document.createElement("span");
    badge.className = "ws-item-badge";
    if (ws.icon && WORKSPACE_ICONS[ws.icon]) {
      badge.innerHTML = WORKSPACE_ICONS[ws.icon];
    } else {
      badge.textContent = workspaceBadgeText(ws);
    }

    const name = document.createElement("strong");
    name.textContent = ws.name;

    const count = services.filter((s) => s.workspace === ws.id).length;
    const countSpan = document.createElement("span");
    countSpan.className = "ws-item-count";
    countSpan.textContent = t("workspaceAppsCount").replace("{count}", String(count));

    meta.appendChild(badge);
    meta.appendChild(name);
    meta.appendChild(countSpan);

    const removeBtn = document.createElement("button");
    removeBtn.type = "button";
    removeBtn.className = "danger-btn";
    removeBtn.textContent = t("remove");
    removeBtn.addEventListener("click", async () => {
      workspaces = await invoke("remove_workspace", { workspaceId: ws.id });
      if (activeWorkspaceId === ws.id) activeWorkspaceId = null;
      renderAll();
    });

    top.appendChild(meta);
    top.appendChild(removeBtn);
    row.appendChild(top);

    if (services.length > 0) {
      const hint = document.createElement("div");
      hint.className = "ws-app-hint";
      hint.textContent = t("workspaceAssignHint");
      row.appendChild(hint);

      const chips = document.createElement("div");
      chips.className = "ws-app-chips";
      for (const svc of services) {
        const assigned = svc.workspace === ws.id;
        const chip = document.createElement("button");
        chip.type = "button";
        chip.className = "ws-app-chip" + (assigned ? " active" : "");
        chip.textContent = svc.name;
        chip.addEventListener("click", async () => {
          services = await invoke("set_service_workspace", {
            serviceId: svc.id,
            workspaceId: assigned ? null : ws.id,
          });
          renderAll();
        });
        chips.appendChild(chip);
      }
      row.appendChild(chips);
    }

    list.appendChild(row);
  }
}

function renderSidebar() {
  document.getElementById("layout").dataset.layout = currentLayout;
  renderWorkspaceBar();

  const container = document.getElementById("services");
  container.innerHTML = "";

  const visibleServices = activeWorkspaceId
    ? services.filter((s) => s.workspace === activeWorkspaceId)
    : services;

  for (const service of visibleServices) {
    const isHibernated = hibernatedIds.has(service.id);
    const isPrimary = !panelOpen && !paletteOpen && service.id === activeId;
    const isSecondary = !panelOpen && !paletteOpen && service.id === secondaryId;
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className =
      "service-btn" +
      (isPrimary ? " active" : "") +
      (isSecondary ? " split-secondary" : "") +
      (isHibernated ? " hibernated" : "");

    const flags = [];
    if (isSecondary) flags.push(t("flagSplit"));
    if (isHibernated) flags.push(t("flagHibernated"));
    if (service.muted) flags.push(t("flagMuted"));
    btn.title = flags.length > 0 ? `${service.name} (${flags.join(", ")})` : service.name;

    const icon = getIconMarkup(service);
    if (icon) {
      const iconSpan = document.createElement("span");
      iconSpan.innerHTML = icon;
      btn.appendChild(iconSpan.firstElementChild);
    } else {
      const fallback = document.createElement("span");
      fallback.textContent = service.short_label || getInitials(service.name);
      btn.appendChild(fallback);
    }

    const nameSpan = document.createElement("span");
    nameSpan.className = "service-name";
    nameSpan.textContent = service.name;
    btn.appendChild(nameSpan);

    const count = unreadCounts.get(service.id) || 0;
    if (count > 0 && service.show_badge !== false) {
      const badge = document.createElement("span");
      badge.className = "badge";
      badge.textContent = count > 99 ? "99+" : String(count);
      btn.appendChild(badge);
    }

    if (service.muted || dndEnabled) {
      const dot = document.createElement("span");
      dot.className = "mute-dot";
      btn.appendChild(dot);
    }

    btn.addEventListener("click", async () => {
      activeId = service.id;
      panelOpen = false;
      paletteOpen = false;
      renderAll();
      await invoke("switch_service", { serviceId: service.id });
    });

    btn.addEventListener("contextmenu", async (event) => {
      event.preventDefault();
      await invoke("show_service_menu", { serviceId: service.id });
    });

    container.appendChild(btn);
  }

  const splitOn = Boolean(secondaryId);
  document.getElementById("btn-split").hidden = services.length < 2;
  document.getElementById("btn-split").classList.toggle("active", splitOn);
  document.getElementById("btn-split-swap").hidden = !splitOn || panelOpen;
  document.getElementById("btn-split-shrink").hidden = !splitOn || panelOpen;
  document.getElementById("btn-split-grow").hidden = !splitOn || panelOpen;
  const actBtn = document.getElementById("btn-activity");
  actBtn.classList.toggle("active", panelOpen && panelMode === "activity");
  actBtn.classList.toggle("has-dot", notificationHistory.length > 0 && !(panelOpen && panelMode === "activity"));
  const dndQuick = document.getElementById("btn-dnd-quick");
  dndQuick.classList.toggle("dnd-active", dndEnabled);
  document.getElementById("btn-add").classList.toggle("active", panelOpen && panelMode === "add");
  document.getElementById("btn-settings").classList.toggle("active", panelOpen && panelMode === "settings");
  const reloadBtn = document.getElementById("btn-reload");
  reloadBtn.hidden = services.length === 0;
  reloadBtn.disabled = panelOpen || !activeId;
}

function renderPresets() {
  const filters = document.getElementById("preset-filters");
  if (filters) {
    filters.innerHTML = "";
    for (const cat of PRESET_CATEGORIES) {
      const chip = document.createElement("button");
      chip.type = "button";
      chip.className = "filter-chip" + (cat.key === presetCategory ? " active" : "");
      chip.textContent = t(cat.labelKey);
      chip.addEventListener("click", () => {
        presetCategory = cat.key;
        renderPresets();
      });
      filters.appendChild(chip);
    }
  }

  const container = document.getElementById("presets");
  container.innerHTML = "";

  const visible = PRESETS.filter(
    (p) => presetCategory === "all" || p.key === "custom" || p.category === presetCategory
  );

  for (const preset of visible) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "preset-btn" + (preset.key === selectedPresetKey ? " selected" : "");

    const iconWrap = document.createElement("span");
    iconWrap.className = "preset-icon";
    iconWrap.innerHTML = SERVICE_ICONS[preset.icon] || SERVICE_ICONS.custom;

    const name = document.createElement("span");
    name.className = "preset-name";
    name.textContent = preset.key === "custom" ? t("customPreset") : preset.name;

    btn.appendChild(iconWrap);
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

function startEdit(service) {
  editingServiceId = service.id;
  selectedPresetKey = null;
  document.getElementById("input-name").value = service.name;
  document.getElementById("input-label").value = service.short_label || "";
  document.getElementById("input-url").value = service.url;
  document.getElementById("input-ua").value = service.user_agent || "";
  document.getElementById("input-hibernate").value = service.hibernate_after_minutes || "";
  document.getElementById("input-muted").checked = Boolean(service.muted);
  document.getElementById("input-hide-preview").checked = Boolean(service.hide_message_preview);
  document.getElementById("input-audio-muted").checked = Boolean(service.audio_muted);
  document.getElementById("input-show-badge").checked = service.show_badge !== false;
  document.getElementById("input-open-links-inside").checked = Boolean(service.open_links_inside);
  document.getElementById("input-isolated-session").checked = Boolean(service.isolated_session);
  document.getElementById("input-notify-title").checked = Boolean(service.notify_on_title_change);
  renderWorkspaceOptions();
  document.getElementById("input-workspace").value = service.workspace || "";
  document.getElementById("btn-submit").textContent = t("saveSubmit");
  document.getElementById("btn-cancel-edit").hidden = false;
  panelMode = "add";
  panelOpen = true;
  returnToSettings = true;
  const details = document.querySelector(".advanced");
  if (details) details.open = true;
  hideError();
  renderAll();
  document.getElementById("input-name").focus();
}

function resetFormMode() {
  editingServiceId = null;
  selectedPresetKey = null;
  document.getElementById("add-form").reset();
  document.getElementById("input-show-badge").checked = true;
  document.getElementById("input-workspace").value = activeWorkspaceId || "";
  document.getElementById("btn-submit").textContent = t("addSubmit");
  document.getElementById("btn-cancel-edit").hidden = true;
}

function renderInstalledList() {
  const section = document.getElementById("installed-section");
  const list = document.getElementById("installed-list");
  list.innerHTML = "";

  section.hidden = services.length === 0;
  services.forEach((service, index) => {
    const row = document.createElement("div");
    row.className = "installed-item";

    const leading = document.createElement("div");
    leading.className = "installed-leading";

    const iconWrap = document.createElement("div");
    iconWrap.className = "installed-icon";
    const icon = getIconMarkup(service);
    if (icon) {
      iconWrap.innerHTML = icon;
    } else {
      iconWrap.textContent = service.short_label || getInitials(service.name);
    }

    const meta = document.createElement("div");
    meta.className = "installed-meta";

    const name = document.createElement("div");
    name.className = "installed-name";
    name.textContent = service.muted ? `${service.name} (${t("flagMuted")})` : service.name;

    const url = document.createElement("div");
    url.className = "installed-url";
    const hib = service.hibernate_after_minutes
      ? ` · ${service.hibernate_after_minutes} ${t("hibernateSuffix")}`
      : "";
    const zoomPct = Math.round((service.zoom || 1.0) * 100);
    const zoomLabel = zoomPct !== 100 ? ` · ${zoomPct}%` : "";
    const wsObj = service.workspace
      ? workspaces.find((w) => w.id === service.workspace)
      : null;
    const wsLabel = wsObj ? ` · ${wsObj.name}` : "";
    url.textContent = service.url + hib + zoomLabel + wsLabel;

    meta.appendChild(name);
    meta.appendChild(url);
    leading.appendChild(iconWrap);
    leading.appendChild(meta);

    const actions = document.createElement("div");
    actions.className = "installed-actions";

    const notifBtn = document.createElement("button");
    notifBtn.type = "button";
    notifBtn.className = "mini-btn" + (service.muted ? " toggle-off" : "");
    notifBtn.title = service.muted ? t("notifOffTitle") : t("notifOnTitle");
    notifBtn.textContent = service.muted ? "🔕" : "🔔";
    notifBtn.addEventListener("click", async () => {
      await invoke("toggle_mute_service", { serviceId: service.id });
    });

    const audioBtn = document.createElement("button");
    audioBtn.type = "button";
    audioBtn.className = "mini-btn" + (service.audio_muted ? " toggle-off" : "");
    audioBtn.title = service.audio_muted ? t("audioOffTitle") : t("audioOnTitle");
    audioBtn.textContent = service.audio_muted ? "🔇" : "🔊";
    audioBtn.addEventListener("click", async () => {
      await invoke("toggle_audio_mute_service", { serviceId: service.id });
    });

    const isHibernated = hibernatedIds.has(service.id);
    const hibBtn = document.createElement("button");
    hibBtn.type = "button";
    hibBtn.className = "mini-btn";
    hibBtn.textContent = isHibernated ? t("wake") : t("hibernate");
    hibBtn.addEventListener("click", async () => {
      if (isHibernated) {
        activeId = service.id;
        panelOpen = false;
        renderAll();
        await invoke("switch_service", { serviceId: service.id });
      } else {
        await invoke("hibernate_service", { serviceId: service.id });
        refreshMemoryStats();
      }
    });

    const upBtn = document.createElement("button");
    upBtn.type = "button";
    upBtn.className = "mini-btn";
    upBtn.title = t("moveUp");
    upBtn.textContent = "↑";
    upBtn.disabled = index === 0;
    upBtn.addEventListener("click", async () => {
      services = await invoke("move_service", { serviceId: service.id, direction: -1 });
      renderAll();
    });

    const downBtn = document.createElement("button");
    downBtn.type = "button";
    downBtn.className = "mini-btn";
    downBtn.title = t("moveDown");
    downBtn.textContent = "↓";
    downBtn.disabled = index === services.length - 1;
    downBtn.addEventListener("click", async () => {
      services = await invoke("move_service", { serviceId: service.id, direction: 1 });
      renderAll();
    });

    const editBtn = document.createElement("button");
    editBtn.type = "button";
    editBtn.className = "mini-btn";
    editBtn.textContent = t("edit");
    editBtn.addEventListener("click", () => startEdit(service));

    const removeBtn = document.createElement("button");
    removeBtn.type = "button";
    removeBtn.className = "danger-btn";
    removeBtn.textContent = t("remove");
    removeBtn.addEventListener("click", async () => {
      const nextId = await invoke("remove_service", { serviceId: service.id });
      services = services.filter((s) => s.id !== service.id);
      unreadCounts.delete(service.id);
      if (editingServiceId === service.id) {
        resetFormMode();
      }
      activeId = nextId ?? null;
      if (services.length === 0) {
        panelOpen = true;
      }
      renderAll();
    });

    actions.appendChild(notifBtn);
    actions.appendChild(audioBtn);
    actions.appendChild(hibBtn);
    actions.appendChild(upBtn);
    actions.appendChild(downBtn);
    actions.appendChild(editBtn);
    actions.appendChild(removeBtn);

    row.appendChild(leading);
    row.appendChild(actions);
    list.appendChild(row);
  });
}

function renderDndButton() {
  const btn = document.getElementById("btn-dnd");
  btn.classList.toggle("dnd-active", dndEnabled);
  btn.textContent = dndEnabled ? t("dndOn") : t("dndOff");
}

function renderLayoutButton() {
  document.getElementById("btn-layout-top").classList.toggle("active", currentLayout !== "side");
  document.getElementById("btn-layout-side").classList.toggle("active", currentLayout === "side");
}

function renderActivityList() {
  const list = document.getElementById("activity-list");
  list.innerHTML = "";

  if (notificationHistory.length === 0) {
    const empty = document.createElement("div");
    empty.className = "palette-empty";
    empty.textContent = t("activityEmpty");
    list.appendChild(empty);
    return;
  }

  for (const item of notificationHistory) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "activity-item";

    const top = document.createElement("div");
    top.className = "activity-top";

    const svc = document.createElement("span");
    svc.className = "activity-service";
    svc.textContent = item.service_name;

    const time = document.createElement("span");
    time.className = "activity-time";
    const dt = new Date(item.timestamp * 1000);
    time.textContent = dt.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });

    top.appendChild(svc);
    top.appendChild(time);

    const title = document.createElement("div");
    title.className = "activity-title";
    title.textContent = item.title;

    const body = document.createElement("div");
    body.className = "activity-body";
    body.textContent = item.body;

    btn.appendChild(top);
    btn.appendChild(title);
    if (item.body) btn.appendChild(body);

    btn.addEventListener("click", async () => {
      activeId = item.service_id;
      panelOpen = false;
      renderAll();
      await invoke("switch_service", { serviceId: item.service_id });
    });

    list.appendChild(btn);
  }
}

function renderPanel() {
  const panel = document.getElementById("panel");
  panel.hidden = !panelOpen;
  if (!panelOpen) return;

  const isEmpty = services.length === 0;
  if (isEmpty) panelMode = "add";

  const showTabs = !isEmpty && panelMode === "settings";
  document.getElementById("panel-tabs").hidden = !showTabs;

  const allPanes = ["add", "activity", "apps", "notifications", "general", "system"];
  for (const name of allPanes) {
    document.getElementById(`pane-${name}`).hidden = true;
  }

  for (const name of ["apps", "notifications", "general", "system"]) {
    document.getElementById(`tab-${name}`).classList.toggle("active", activeTab === name);
  }

  let title = t("addAppTitle");
  let subtitle = t("addAppSubtitle");

  if (panelMode === "add") {
    document.getElementById("pane-add").hidden = false;
    if (isEmpty) {
      title = t("welcomeTitle");
      subtitle = t("welcomeSubtitle");
    } else if (editingServiceId) {
      title = t("editAppTitle");
      subtitle = t("editAppSubtitle");
    }
  } else if (panelMode === "activity") {
    document.getElementById("pane-activity").hidden = false;
    title = t("settingsActivityTitle");
    subtitle = t("settingsActivitySubtitle");
  } else {
    document.getElementById(`pane-${activeTab}`).hidden = false;
    if (activeTab === "apps") {
      title = t("settingsAppsTitle");
      subtitle = t("settingsAppsSubtitle");
    } else if (activeTab === "notifications") {
      title = t("settingsNotifTitle");
      subtitle = t("settingsNotifSubtitle");
    } else if (activeTab === "general") {
      title = t("settingsGeneralTitle");
      subtitle = t("settingsGeneralSubtitle");
    } else if (activeTab === "system") {
      title = t("settingsSystemTitle");
      subtitle = t("settingsSystemSubtitle");
    }
  }

  document.getElementById("panel-title").textContent = title;
  document.getElementById("panel-subtitle").textContent = subtitle;
  document.getElementById("btn-close-panel").hidden = isEmpty;

  renderLayoutButton();
  renderDndButton();
  renderWorkspaceOptions();
  renderWorkspacesManager();
  renderPresets();
  renderInstalledList();
  renderActivityList();
}

function buildPaletteItems(query) {
  const q = query.trim().toLowerCase();
  const items = [];

  for (let i = 0; i < services.length; i += 1) {
    const svc = services[i];
    const hint = i < 9 ? `Ctrl+${i + 1}` : t("paletteOpenHint");
    items.push({
      label: svc.name,
      hint,
      action: async () => {
        activeId = svc.id;
        panelOpen = false;
        await closePalette(false);
        await invoke("switch_service", { serviceId: svc.id });
      },
    });
  }

  if (services.length >= 2) {
    items.push({
      label: secondaryId ? t("paletteSplitOff") : t("paletteSplitOn"),
      hint: "Ctrl+\\",
      action: async () => {
        await closePalette(false);
        secondaryId = await invoke("toggle_split");
        panelOpen = false;
        renderAll();
      },
    });
  }

  items.push({
    label: t("paletteAdd"),
    hint: t("paletteActionHint"),
    action: async () => {
      paletteOpen = false;
      await openPanel();
    },
  });

  items.push({
    label: dndEnabled ? t("paletteDndOff") : t("paletteDndOn"),
    hint: t("paletteNotifHint"),
    action: async () => {
      dndEnabled = await invoke("set_dnd", { enabled: !dndEnabled });
      await closePalette(true);
    },
  });

  items.push({
    label: currentLayout === "side" ? t("paletteLayoutTop") : t("paletteLayoutSide"),
    hint: t("paletteLayoutHint"),
    action: async () => {
      const next = currentLayout === "side" ? "top" : "side";
      currentLayout = await invoke("set_layout", { layout: next });
      await closePalette(true);
    },
  });

  if (activeId) {
    items.push({
      label: t("paletteReload"),
      hint: "Ctrl+R",
      action: async () => {
        await closePalette(true);
        await invoke("reload_service", { serviceId: activeId });
      },
    });
  }

  if (!q) return items;
  return items.filter(
    (item) =>
      item.label.toLowerCase().includes(q) || item.hint.toLowerCase().includes(q)
  );
}

function renderPalette() {
  const backdrop = document.getElementById("palette-backdrop");
  backdrop.hidden = !paletteOpen;
  if (!paletteOpen) return;

  const list = document.getElementById("palette-list");
  list.innerHTML = "";
  const query = document.getElementById("palette-input").value;
  paletteItems = buildPaletteItems(query);
  if (paletteIndex >= paletteItems.length) paletteIndex = 0;

  if (paletteItems.length === 0) {
    const empty = document.createElement("div");
    empty.className = "palette-empty";
    empty.textContent = t("paletteEmpty");
    list.appendChild(empty);
    return;
  }

  paletteItems.forEach((item, index) => {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "palette-item" + (index === paletteIndex ? " active" : "");

    const label = document.createElement("span");
    label.textContent = item.label;

    const hint = document.createElement("span");
    hint.className = "palette-item-hint";
    hint.textContent = item.hint;

    btn.appendChild(label);
    btn.appendChild(hint);
    btn.addEventListener("click", item.action);
    list.appendChild(btn);
  });
}

async function openPalette() {
  paletteOpen = true;
  paletteIndex = 0;
  document.getElementById("palette-input").value = "";
  renderAll();
  await invoke("set_panel_mode", { expanded: true });
  document.getElementById("palette-input").focus();
}

async function closePalette(restorePanelState = true) {
  paletteOpen = false;
  renderAll();
  if (restorePanelState && !panelOpen && services.length > 0) {
    await invoke("set_panel_mode", { expanded: false });
  }
}

function renderAll() {
  applyStaticTranslations();
  renderSidebar();
  renderPanel();
  renderPalette();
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

async function refreshMemoryStats() {
  const el = document.getElementById("memory-stats");
  el.textContent = t("memoryLoading");
  try {
    const stats = await invoke("get_memory_stats");
    el.textContent = t("memoryFormat")
      .replace("{total}", stats.total_mb.toFixed(1))
      .replace("{rust}", stats.rust_mb.toFixed(1))
      .replace("{count}", String(stats.process_count));
  } catch {
    el.textContent = "—";
  }
}

async function openPanel(mode = "settings", tab = activeTab) {
  panelMode = services.length === 0 ? "add" : mode;
  activeTab = tab;
  panelOpen = true;
  hideError();
  setStatus("");
  renderAll();
  await invoke("set_panel_mode", { expanded: true });
  if (panelMode === "settings" && activeTab === "system") refreshMemoryStats();
}

async function closePanel() {
  if (services.length === 0) return;
  if (panelMode === "add" && returnToSettings) {
    returnToSettings = false;
    resetFormMode();
    panelMode = "settings";
    activeTab = "apps";
    hideError();
    renderAll();
    return;
  }
  returnToSettings = false;
  panelOpen = false;
  hideError();
  renderAll();
  await invoke("set_panel_mode", { expanded: false });
}

async function init() {
  services = await invoke("get_services");
  workspaces = await invoke("get_workspaces").catch(() => []);
  activeWorkspaceId = await invoke("get_active_workspace").catch(() => null);
  dndEnabled = await invoke("get_dnd");
  currentLayout = await invoke("get_layout");
  currentLanguage = resolveLanguage(await invoke("get_language"));
  splitRatio = await invoke("get_split_ratio");
  autostartEnabled = await invoke("get_autostart").catch(() => false);
  const calSettings = await invoke("get_calendar_settings").catch(() => ({
    ics_url: "",
    auto_dnd: false,
  }));
  document.getElementById("input-calendar-url").value = calSettings.ics_url || "";
  document.getElementById("input-calendar-auto-dnd").checked = Boolean(calSettings.auto_dnd);
  const scSettings = await invoke("get_spellcheck_settings").catch(() => ({
    enabled: true,
    language: "",
  }));
  document.getElementById("input-spellcheck-enabled").checked = scSettings.enabled !== false;
  document.getElementById("input-spellcheck-lang").value = scSettings.language || "";
  const vipRules = await invoke("get_vip_rules").catch(() => []);
  document.getElementById("input-vip-rules").value = Array.isArray(vipRules)
    ? vipRules.join(", ")
    : "";
  notificationHistory = await invoke("get_notification_history").catch(() => []);
  secondaryId = await invoke("get_split_state");
  activeId = services[0]?.id ?? null;
  panelOpen = services.length === 0;
  panelMode = services.length === 0 ? "add" : "settings";
  renderAll();
  if (panelOpen) refreshMemoryStats();

  await listen("service-unread", (event) => {
    const { service_id, count } = event.payload;
    unreadCounts.set(service_id, count);
    renderSidebar();
  });

  await listen("dnd-changed", (event) => {
    dndEnabled = Boolean(event.payload);
    renderAll();
  });

  await listen("layout-changed", (event) => {
    currentLayout = event.payload === "side" ? "side" : "top";
    renderAll();
  });

  await listen("language-changed", (event) => {
    currentLanguage = resolveLanguage(event.payload);
    renderAll();
  });

  await listen("split-changed", (event) => {
    secondaryId = event.payload?.secondary_id ?? null;
    renderSidebar();
  });

  await listen("services-updated", (event) => {
    services = event.payload;
    renderAll();
  });

  await listen("workspaces-updated", (event) => {
    workspaces = Array.isArray(event.payload) ? event.payload : [];
    renderAll();
  });

  await listen("active-workspace-changed", (event) => {
    activeWorkspaceId = event.payload || null;
    renderAll();
  });

  await listen("cycle-workspace", async (event) => {
    await cycleWorkspace(Number(event.payload) || 1);
  });

  await listen("open-palette", () => {
    paletteOpen = true;
    paletteIndex = 0;
    document.getElementById("palette-input").value = "";
    renderAll();
    document.getElementById("palette-input").focus();
  });

  await listen("service-activated", (event) => {
    activeId = event.payload;
    panelOpen = false;
    paletteOpen = false;
    renderAll();
  });

  await listen("notification-history-updated", (event) => {
    notificationHistory = Array.isArray(event.payload) ? event.payload : [];
    renderActivityList();
  });

  await listen("service-hibernated", (event) => {
    const { service_id, hibernated } = event.payload;
    if (hibernated) {
      hibernatedIds.add(service_id);
    } else {
      hibernatedIds.delete(service_id);
    }
    renderSidebar();
  });

  await listen("service-removed", (event) => {
    const { service_id, next_id } = event.payload;
    services = services.filter((s) => s.id !== service_id);
    unreadCounts.delete(service_id);
    hibernatedIds.delete(service_id);
    activeId = next_id ?? null;
    if (services.length === 0) {
      panelOpen = true;
    }
    renderAll();
  });

  document.getElementById("btn-activity").addEventListener("click", async () => {
    if (panelOpen && panelMode === "activity") {
      await closePanel();
    } else {
      await openPanel("activity");
    }
  });

  document.getElementById("btn-dnd-quick").addEventListener("click", async () => {
    await invoke("show_dnd_menu");
  });

  document.getElementById("btn-add").addEventListener("click", async () => {
    if (panelOpen && panelMode === "add") {
      await closePanel();
    } else {
      returnToSettings = false;
      resetFormMode();
      await openPanel("add");
    }
  });

  document.getElementById("btn-settings").addEventListener("click", async () => {
    if (panelOpen && panelMode === "settings") {
      await closePanel();
    } else {
      returnToSettings = false;
      await openPanel("settings", activeTab);
    }
  });

  document.getElementById("btn-add-from-settings").addEventListener("click", async () => {
    returnToSettings = true;
    resetFormMode();
    await openPanel("add");
  });

  const handleAddWorkspace = async () => {
    const input = document.getElementById("input-new-workspace");
    const shortInput = document.getElementById("input-new-workspace-short");
    const name = input.value.trim();
    if (!name) return;
    hideError();
    try {
      const ws = await invoke("add_workspace", {
        name,
        color: selectedWorkspaceColor,
        shortLabel: shortInput.value.trim() || null,
        icon: selectedWorkspaceIcon,
      });
      if (!workspaces.some((w) => w.id === ws.id)) {
        workspaces.push(ws);
      }
      input.value = "";
      shortInput.value = "";
      selectedWorkspaceIcon = null;
      renderAll();
    } catch (err) {
      showError(typeof err === "string" ? err : t("errorSave"));
    }
  };
  document.getElementById("btn-add-workspace").addEventListener("click", handleAddWorkspace);
  document.getElementById("input-new-workspace").addEventListener("keydown", async (event) => {
    if (event.key === "Enter") {
      event.preventDefault();
      await handleAddWorkspace();
    }
  });

  document.getElementById("btn-close-panel").addEventListener("click", closePanel);

  document.getElementById("btn-cancel-edit").addEventListener("click", () => {
    resetFormMode();
    if (returnToSettings) {
      returnToSettings = false;
      panelMode = "settings";
      activeTab = "apps";
    }
    hideError();
    renderAll();
  });

  document.getElementById("btn-palette").addEventListener("click", openPalette);

  document.getElementById("btn-split").addEventListener("click", async () => {
    if (services.length < 2) return;
    secondaryId = await invoke("toggle_split");
    panelOpen = false;
    renderAll();
  });

  document.getElementById("btn-split-swap").addEventListener("click", async () => {
    secondaryId = await invoke("swap_split");
    renderAll();
  });

  document.getElementById("btn-split-shrink").addEventListener("click", async () => {
    splitRatio = await invoke("set_split_ratio", { ratio: splitRatio - 0.05 });
  });

  document.getElementById("btn-split-grow").addEventListener("click", async () => {
    splitRatio = await invoke("set_split_ratio", { ratio: splitRatio + 0.05 });
  });

  document.getElementById("btn-autostart").addEventListener("click", async () => {
    try {
      autostartEnabled = await invoke("set_autostart", { enabled: !autostartEnabled });
      renderAll();
    } catch (err) {
      showError(typeof err === "string" ? err : t("errorSave"));
    }
  });

  document.getElementById("btn-save-calendar").addEventListener("click", async () => {
    hideError();
    setStatus("");
    try {
      await invoke("set_calendar_settings", {
        icsUrl: document.getElementById("input-calendar-url").value.trim(),
        autoDnd: document.getElementById("input-calendar-auto-dnd").checked,
      });
      setStatus(t("calendarSaved"));
    } catch (err) {
      showError(typeof err === "string" ? err : t("errorSave"));
    }
  });

  document.getElementById("btn-save-spellcheck").addEventListener("click", async () => {
    hideError();
    setStatus("");
    try {
      await invoke("set_spellcheck_settings", {
        enabled: document.getElementById("input-spellcheck-enabled").checked,
        language: document.getElementById("input-spellcheck-lang").value.trim(),
      });
      setStatus(t("spellcheckSaved"));
    } catch (err) {
      showError(typeof err === "string" ? err : t("errorSave"));
    }
  });

  document.getElementById("btn-save-vip").addEventListener("click", async () => {
    hideError();
    setStatus("");
    const raw = document.getElementById("input-vip-rules").value;
    const rules = raw
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean);
    try {
      const saved = await invoke("set_vip_rules", { rules });
      document.getElementById("input-vip-rules").value = saved.join(", ");
      setStatus(t("vipSaved"));
    } catch (err) {
      showError(typeof err === "string" ? err : t("errorSave"));
    }
  });

  document.getElementById("btn-clear-activity").addEventListener("click", async () => {
    await invoke("clear_notification_history");
    notificationHistory = [];
    renderActivityList();
  });

  document.getElementById("btn-refresh-mem").addEventListener("click", refreshMemoryStats);

  document.getElementById("palette-backdrop").addEventListener("click", async (event) => {
    if (event.target.id === "palette-backdrop") {
      await closePalette(true);
    }
  });

  document.getElementById("palette-input").addEventListener("input", () => {
    paletteIndex = 0;
    renderPalette();
  });

  document.getElementById("btn-lang").addEventListener("click", async () => {
    const langs = availableLanguages();
    const idx = langs.indexOf(currentLanguage);
    const next = langs[(idx + 1) % langs.length] || "en";
    currentLanguage = resolveLanguage(await invoke("set_language", { language: next }));
    renderAll();
  });

  document.getElementById("btn-update").addEventListener("click", async () => {
    hideError();
    setStatus("");
    const btn = document.getElementById("btn-update");
    btn.disabled = true;
    btn.textContent = t("checkingUpdates");
    try {
      const result = await invoke("check_for_updates");
      if (result === "up_to_date") {
        setStatus(t("upToDate"));
      }
    } catch (err) {
      if (err === "updater_unconfigured") {
        setStatus(t("updaterUnconfigured"));
      } else {
        showError(typeof err === "string" ? err : t("errorSave"));
      }
    } finally {
      btn.disabled = false;
      btn.textContent = t("checkUpdates");
    }
  });

  document.querySelectorAll(".panel-tab").forEach((tabBtn) => {
    tabBtn.addEventListener("click", () => {
      activeTab = tabBtn.dataset.tab || "apps";
      hideError();
      setStatus("");
      renderPanel();
      if (activeTab === "system") refreshMemoryStats();
    });
  });

  document.getElementById("btn-layout-top").addEventListener("click", async () => {
    currentLayout = await invoke("set_layout", { layout: "top" });
    renderAll();
  });

  document.getElementById("btn-layout-side").addEventListener("click", async () => {
    currentLayout = await invoke("set_layout", { layout: "side" });
    renderAll();
  });

  document.getElementById("btn-dnd").addEventListener("click", async () => {
    dndEnabled = await invoke("set_dnd", { enabled: !dndEnabled });
    renderAll();
  });

  for (const minutes of [30, 60, 120]) {
    document.getElementById(`btn-snooze-${minutes}`).addEventListener("click", async () => {
      dndEnabled = await invoke("snooze_dnd_minutes", { minutes });
      setStatus(t("snoozeActive").replace("{min}", String(minutes)));
      renderAll();
    });
  }

  document.getElementById("btn-test-notif").addEventListener("click", async () => {
    hideError();
    try {
      await invoke("test_notification");
    } catch (err) {
      showError(typeof err === "string" ? err : t("errorTestNotif"));
    }
  });

  document.getElementById("btn-reload").addEventListener("click", async () => {
    if (!activeId) return;
    await invoke("reload_service", { serviceId: activeId });
  });

  document.addEventListener("keydown", async (event) => {
    const mod = event.ctrlKey || event.metaKey;

    if (mod && event.key.toLowerCase() === "k") {
      event.preventDefault();
      if (paletteOpen) {
        await closePalette(true);
      } else {
        await openPalette();
      }
      return;
    }

    if (paletteOpen) {
      if (event.key === "Escape") {
        event.preventDefault();
        await closePalette(true);
        return;
      }
      if (event.key === "ArrowDown" && paletteItems.length > 0) {
        event.preventDefault();
        paletteIndex = (paletteIndex + 1) % paletteItems.length;
        renderPalette();
        return;
      }
      if (event.key === "ArrowUp" && paletteItems.length > 0) {
        event.preventDefault();
        paletteIndex = (paletteIndex - 1 + paletteItems.length) % paletteItems.length;
        renderPalette();
        return;
      }
      if (event.key === "Enter" && paletteItems[paletteIndex]) {
        event.preventDefault();
        await paletteItems[paletteIndex].action();
        return;
      }
      return;
    }

    if (event.key === "Escape" && panelOpen && services.length > 0) {
      await closePanel();
      return;
    }

    if (!mod) return;

    if (event.key === "\\" && services.length >= 2) {
      event.preventDefault();
      secondaryId = await invoke("toggle_split");
      panelOpen = false;
      renderAll();
      return;
    }

    if (event.key === "Tab" && workspaces.length > 0) {
      event.preventDefault();
      await cycleWorkspace(event.shiftKey ? -1 : 1);
      return;
    }

    if (event.altKey && (event.key === "ArrowDown" || event.key === "ArrowRight") && workspaces.length > 0) {
      event.preventDefault();
      await cycleWorkspace(1);
      return;
    }

    if (event.altKey && (event.key === "ArrowUp" || event.key === "ArrowLeft") && workspaces.length > 0) {
      event.preventDefault();
      await cycleWorkspace(-1);
      return;
    }

    if ((event.key === "+" || event.key === "=") && activeId && !panelOpen) {
      event.preventDefault();
      const svc = services.find((s) => s.id === activeId);
      const nextZoom = (svc?.zoom || 1.0) + 0.1;
      await invoke("set_service_zoom", { serviceId: activeId, zoom: nextZoom });
      return;
    }

    if (event.key === "-" && activeId && !panelOpen) {
      event.preventDefault();
      const svc = services.find((s) => s.id === activeId);
      const nextZoom = (svc?.zoom || 1.0) - 0.1;
      await invoke("set_service_zoom", { serviceId: activeId, zoom: nextZoom });
      return;
    }

    if (event.key === "0" && activeId && !panelOpen) {
      event.preventDefault();
      await invoke("set_service_zoom", { serviceId: activeId, zoom: 1.0 });
      return;
    }

    if (event.key.toLowerCase() === "r" && activeId && !panelOpen) {
      event.preventDefault();
      await invoke("reload_service", { serviceId: activeId });
      return;
    }

    const num = Number.parseInt(event.key, 10);
    if (num >= 1 && num <= 9 && num <= services.length) {
      event.preventDefault();
      const target = services[num - 1];
      activeId = target.id;
      panelOpen = false;
      renderAll();
      await invoke("switch_service", { serviceId: target.id });
    }
  });

  document.getElementById("add-form").addEventListener("submit", async (event) => {
    event.preventDefault();
    hideError();

    const submitBtn = document.getElementById("btn-submit");
    submitBtn.disabled = true;

    const preset = getSelectedPreset();
    const url = document.getElementById("input-url").value.trim();
    const rawHibernate = document.getElementById("input-hibernate").value.trim();
    const parsedHibernate = rawHibernate ? Number.parseInt(rawHibernate, 10) : null;
    const input = {
      name: document.getElementById("input-name").value.trim(),
      short_label: document.getElementById("input-label").value.trim() || null,
      icon: preset?.icon || inferIconKey(url),
      url,
      allowed_hosts: preset?.allowed_hosts || null,
      user_agent: document.getElementById("input-ua").value.trim() || null,
      hibernate_after_minutes:
        parsedHibernate && parsedHibernate > 0 ? parsedHibernate : null,
      notify_on_title_change: document.getElementById("input-notify-title").checked,
      muted: document.getElementById("input-muted").checked,
      hide_message_preview: document.getElementById("input-hide-preview").checked,
      audio_muted: document.getElementById("input-audio-muted").checked,
      show_badge: document.getElementById("input-show-badge").checked,
      open_links_inside: document.getElementById("input-open-links-inside").checked,
      isolated_session: document.getElementById("input-isolated-session").checked,
      workspace: document.getElementById("input-workspace").value || "",
    };

    try {
      if (editingServiceId) {
        const updated = await invoke("update_service", {
          input: { id: editingServiceId, ...input },
        });
        services = services.map((s) => (s.id === updated.id ? updated : s));
        resetFormMode();
        if (returnToSettings) {
          returnToSettings = false;
          panelMode = "settings";
          activeTab = "apps";
        }
        renderAll();
      } else {
        const created = await invoke("add_service", { input });
        services.push(created);
        activeId = created.id;
        returnToSettings = false;
        panelOpen = false;
        resetFormMode();
        renderAll();
      }
    } catch (err) {
      showError(typeof err === "string" ? err : t("errorSave"));
    } finally {
      submitBtn.disabled = false;
    }
  });
}

init();
