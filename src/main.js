const invoke = window.__TAURI__.core.invoke;
const listen = window.__TAURI__.event.listen;

const LINUX_CHROME_UA =
  "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

const SERVICE_ICONS = {
  whatsapp: `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <path d="M12 2a9.9 9.9 0 0 0-8.46 15.05L2.2 21.8l4.88-1.28A9.9 9.9 0 1 0 12 2Z" fill="#25D366"/>
    <path d="M9.6 7.9c-.22-.5-.46-.51-.67-.52h-.57c-.2 0-.52.08-.8.37-.27.3-1.05 1.03-1.05 2.5s1.08 2.9 1.23 3.1c.15.2 2.08 3.33 5.14 4.53 2.54 1 3.06.8 3.61.75.55-.05 1.78-.73 2.03-1.43.25-.7.25-1.3.18-1.43-.08-.12-.28-.2-.58-.35-.3-.15-1.78-.88-2.06-.98-.27-.1-.47-.15-.67.15-.2.3-.78.98-.95 1.18-.18.2-.35.22-.65.07-.3-.15-1.27-.47-2.42-1.5-.9-.8-1.5-1.78-1.67-2.08-.18-.3-.02-.46.13-.61.13-.13.3-.35.45-.52.15-.18.2-.3.3-.5.1-.2.05-.37-.02-.52-.08-.15-.66-1.63-.92-2.22Z" fill="#fff"/>
  </svg>`,
  telegram: `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <circle cx="12" cy="12" r="10" fill="#229ED9"/>
    <path d="M17.15 7.45 15.2 16.6c-.15.65-.53.81-1.07.5l-2.96-2.18-1.43 1.38c-.16.16-.29.29-.6.29l.21-3.02 5.49-4.96c.24-.21-.05-.33-.37-.12l-6.78 4.27-2.92-.91c-.64-.2-.65-.64.13-.95L16.2 6.53c.53-.2.99.13.95.92Z" fill="#fff"/>
  </svg>`,
  slack: `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <path d="M6.5 14.5a2 2 0 1 1-2-2h2v2Zm1 0a2 2 0 1 1 4 0v5a2 2 0 1 1-4 0v-5Z" fill="#E01E5A"/>
    <path d="M9.5 6.5a2 2 0 1 1 2-2v2h-2Zm0 1a2 2 0 1 1 0 4h-5a2 2 0 1 1 0-4h5Z" fill="#36C5F0"/>
    <path d="M17.5 9.5a2 2 0 1 1 2 2h-2v-2Zm-1 0a2 2 0 1 1-4 0v-5a2 2 0 1 1 4 0v5Z" fill="#2EB67D"/>
    <path d="M14.5 17.5a2 2 0 1 1-2 2v-2h2Zm0-1a2 2 0 1 1 0-4h5a2 2 0 1 1 0 4h-5Z" fill="#ECB22E"/>
  </svg>`,
  discord: `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <rect x="2" y="2" width="20" height="20" rx="5" fill="#5865F2"/>
    <path d="M16.93 8.15a12.3 12.3 0 0 0-3.04-.94l-.38.77a11.3 11.3 0 0 0-3.02 0l-.38-.77a12.3 12.3 0 0 0-3.04.94C5.15 11.02 4.62 13.82 4.88 16.58a12.4 12.4 0 0 0 3.72 1.88l.78-1.26a7.8 7.8 0 0 1-1.23-.6l.3-.23c2.33 1.07 4.86 1.07 7.16 0l.3.23c-.4.24-.81.44-1.23.6l.78 1.26a12.4 12.4 0 0 0 3.72-1.88c.31-3.2-.53-5.97-2.25-8.43ZM9.68 14.88c-.72 0-1.3-.66-1.3-1.47s.57-1.47 1.3-1.47c.72 0 1.31.66 1.3 1.47 0 .81-.58 1.47-1.3 1.47Zm4.64 0c-.72 0-1.3-.66-1.3-1.47s.57-1.47 1.3-1.47c.73 0 1.31.66 1.3 1.47 0 .81-.57 1.47-1.3 1.47Z" fill="#fff"/>
  </svg>`,
  teams: `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <rect x="2" y="2" width="20" height="20" rx="5" fill="#5059C9"/>
    <path d="M13 8.5h4.5c.55 0 1 .45 1 1v4a2.5 2.5 0 0 1-5 0v-5Z" fill="#fff" fill-opacity=".85"/>
    <circle cx="16.25" cy="6.5" r="1.5" fill="#fff" fill-opacity=".85"/>
    <rect x="5.5" y="8" width="8" height="8" rx="1.5" fill="#3B429F"/>
    <path d="M8.1 10.6h2.8v.9h-.95V14h-.9v-2.5H8.1v-.9Z" fill="#fff"/>
  </svg>`,
  "google-chat": `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <path d="M5 4h11a3 3 0 0 1 3 3v7a3 3 0 0 1-3 3H9l-4 3v-3a3 3 0 0 1-3-3V7a3 3 0 0 1 3-3Z" fill="#00AC47"/>
    <path d="M7.5 9.5h9M7.5 12.5h6" stroke="#fff" stroke-width="1.8" stroke-linecap="round"/>
  </svg>`,
  messenger: `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <path d="M12 2.5C6.75 2.5 2.5 6.4 2.5 11.2c0 2.74 1.38 5.18 3.53 6.78V21.5l3.22-1.77c.88.24 1.8.37 2.75.37 5.25 0 9.5-3.9 9.5-8.9S17.25 2.5 12 2.5Z" fill="#0084FF"/>
    <path d="m7 14 4.2-4.5 2.2 2.3L17 9l-4.2 4.5-2.2-2.3L7 14Z" fill="#fff"/>
  </svg>`,
  instagram: `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <rect x="3" y="3" width="18" height="18" rx="5" fill="#E1306C"/>
    <circle cx="12" cy="12" r="4" stroke="#fff" stroke-width="1.9"/>
    <circle cx="17.2" cy="6.8" r="1.2" fill="#fff"/>
  </svg>`,
  "google-messages": `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <path d="M4.5 5.5A2.5 2.5 0 0 1 7 3h10a2.5 2.5 0 0 1 2.5 2.5v9A2.5 2.5 0 0 1 17 17H9l-4.5 4V5.5Z" fill="#1A73E8"/>
    <path d="M8 8.5h8M8 12h5.5" stroke="#fff" stroke-width="1.8" stroke-linecap="round"/>
  </svg>`,
  linkedin: `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <rect x="2.5" y="2.5" width="19" height="19" rx="4" fill="#0A66C2"/>
    <circle cx="7.6" cy="7.8" r="1.35" fill="#fff"/>
    <path d="M6.5 10.5h2.2V17H6.5v-6.5Zm4.1 0h2.1v1c.4-.7 1.2-1.2 2.2-1.2 1.8 0 2.9 1.1 2.9 3.1V17h-2.2v-3.2c0-1-.4-1.6-1.3-1.6s-1.5.6-1.5 1.6V17h-2.2v-6.5Z" fill="#fff"/>
  </svg>`,
  "x-dm": `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <rect x="2.5" y="2.5" width="19" height="19" rx="4.5" fill="#27272A"/>
    <path d="M7.2 6.8h2.6l2.5 3.6 3-3.6h1.6l-3.9 4.7 4.2 5.7h-2.6l-2.7-3.8-3.3 3.8H7l4.2-4.9-4-5.5Z" fill="#fff"/>
  </svg>`,
  element: `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <circle cx="12" cy="12" r="9.5" fill="#0DBD8B"/>
    <path d="M9.5 7.5a3 3 0 0 1 3-3M16.5 9.5a3 3 0 0 1 3 3M14.5 16.5a3 3 0 0 1-3 3M7.5 14.5a3 3 0 0 1-3-3" stroke="#fff" stroke-width="2" stroke-linecap="round"/>
  </svg>`,
  gmail: `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <rect x="2.5" y="4.5" width="19" height="15" rx="3" fill="#EA4335"/>
    <path d="M4.5 7.5 12 13l7.5-5.5" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
  </svg>`,
  outlook: `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <rect x="3" y="4.5" width="18" height="15" rx="3" fill="#0F6CBD"/>
    <path d="M5 8l7 5 7-5" stroke="#fff" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>
  </svg>`,
  "proton-mail": `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <rect x="2.5" y="4.5" width="19" height="15" rx="3" fill="#6D4AFF"/>
    <path d="m4.5 8 7.5 5.5L19.5 8" stroke="#fff" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>
  </svg>`,
  "google-calendar": `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <rect x="3" y="3.5" width="18" height="17.5" rx="3" fill="#1A73E8"/>
    <rect x="3" y="3.5" width="18" height="5" rx="2" fill="#4285F4"/>
    <text x="12" y="17" text-anchor="middle" fill="#fff" font-size="9" font-weight="700" font-family="system-ui, sans-serif">31</text>
  </svg>`,
  "google-meet": `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <rect x="2.5" y="5.5" width="13.5" height="13" rx="2.5" fill="#00AC47"/>
    <path d="m16 10.5 5-3.2v9.4l-5-3.2v-3Z" fill="#00832D"/>
  </svg>`,
  notion: `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <rect x="3" y="3" width="18" height="18" rx="3.5" fill="#2F3437"/>
    <path d="M8 17V7h2.1l4.1 6.5V7H16v10h-2l-4.2-6.6V17H8Z" fill="#fff"/>
  </svg>`,
  trello: `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <rect x="2.5" y="2.5" width="19" height="19" rx="3.5" fill="#0079BF"/>
    <rect x="6" y="6" width="4.8" height="11" rx="1.2" fill="#fff"/>
    <rect x="13.2" y="6" width="4.8" height="6.8" rx="1.2" fill="#fff"/>
  </svg>`,
  chatgpt: `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <circle cx="12" cy="12" r="9.5" fill="#10A37F"/>
    <path d="M12 6.8c1.4 0 2.6.8 3.2 2a3.3 3.3 0 0 1 2.2 4.3 3.3 3.3 0 0 1-2.5 4.2 3.4 3.4 0 0 1-5.8 0 3.3 3.3 0 0 1-2.5-4.2 3.3 3.3 0 0 1 2.2-4.3 3.4 3.4 0 0 1 3.2-2Z" stroke="#fff" stroke-width="1.6"/>
  </svg>`,
  claude: `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <rect x="2.5" y="2.5" width="19" height="19" rx="5" fill="#D97757"/>
    <path d="M12 6.5v11M6.5 12h11M8.2 8.2l7.6 7.6M15.8 8.2l-7.6 7.6" stroke="#fff" stroke-width="1.8" stroke-linecap="round"/>
  </svg>`,
  gemini: `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <rect x="2.5" y="2.5" width="19" height="19" rx="5" fill="#4285F4"/>
    <path d="M12 5.2c.6 4.1 2.7 6.2 6.8 6.8-4.1.6-6.2 2.7-6.8 6.8-.6-4.1-2.7-6.2-6.8-6.8 4.1-.6 6.2-2.7 6.8-6.8Z" fill="#fff"/>
  </svg>`,
  custom: `<svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
    <circle cx="12" cy="12" r="9" stroke="#8b92a1" stroke-width="1.8"/>
    <path d="M3.5 12h17M12 3a13.5 13.5 0 0 1 0 18M12 3a13.5 13.5 0 0 0 0 18" stroke="#8b92a1" stroke-width="1.5"/>
  </svg>`,
};

const PRESET_CATEGORIES = [
  { key: "all", labelKey: "presetCatAll" },
  { key: "messaging", labelKey: "presetCatMessaging" },
  { key: "email", labelKey: "presetCatEmail" },
  { key: "work", labelKey: "presetCatWork" },
  { key: "ai", labelKey: "presetCatAi" },
];

const PRESETS = [
  {
    key: "whatsapp",
    category: "messaging",
    icon: "whatsapp",
    name: "WhatsApp",
    short_label: "WA",
    url: "https://web.whatsapp.com",
    allowed_hosts: ["web.whatsapp.com", "whatsapp.com"],
    user_agent: navigator.userAgent.includes("Linux") ? LINUX_CHROME_UA : null,
  },
  {
    key: "telegram",
    category: "messaging",
    icon: "telegram",
    name: "Telegram",
    short_label: "TG",
    url: "https://web.telegram.org/k/",
    allowed_hosts: ["web.telegram.org", "telegram.org"],
    user_agent: null,
  },
  {
    key: "slack",
    category: "messaging",
    icon: "slack",
    name: "Slack",
    short_label: "SL",
    url: "https://app.slack.com/client",
    allowed_hosts: ["app.slack.com", "slack.com"],
    user_agent: null,
  },
  {
    key: "discord",
    category: "messaging",
    icon: "discord",
    name: "Discord",
    short_label: "DC",
    url: "https://discord.com/app",
    allowed_hosts: ["discord.com", "discordapp.com"],
    user_agent: null,
  },
  {
    key: "teams",
    category: "messaging",
    icon: "teams",
    name: "Teams",
    short_label: "TM",
    url: "https://teams.microsoft.com",
    allowed_hosts: ["teams.microsoft.com", "login.microsoftonline.com", "microsoftonline.com"],
    user_agent: null,
  },
  {
    key: "google-chat",
    category: "messaging",
    icon: "google-chat",
    name: "Google Chat",
    short_label: "GC",
    url: "https://mail.google.com/chat",
    allowed_hosts: ["mail.google.com", "chat.google.com", "accounts.google.com"],
    user_agent: null,
  },
  {
    key: "messenger",
    category: "messaging",
    icon: "messenger",
    name: "Messenger",
    short_label: "MS",
    url: "https://www.messenger.com",
    allowed_hosts: ["www.messenger.com", "messenger.com", "www.facebook.com"],
    user_agent: null,
  },
  {
    key: "instagram",
    category: "messaging",
    icon: "instagram",
    name: "Instagram DMs",
    short_label: "IG",
    url: "https://www.instagram.com/direct/inbox/",
    allowed_hosts: ["www.instagram.com", "instagram.com"],
    user_agent: null,
  },
  {
    key: "google-messages",
    category: "messaging",
    icon: "google-messages",
    name: "Google Messages",
    short_label: "GM",
    url: "https://messages.google.com/web",
    allowed_hosts: ["messages.google.com", "accounts.google.com"],
    user_agent: null,
  },
  {
    key: "linkedin",
    category: "messaging",
    icon: "linkedin",
    name: "LinkedIn",
    short_label: "IN",
    url: "https://www.linkedin.com/messaging/",
    allowed_hosts: ["www.linkedin.com", "linkedin.com"],
    user_agent: null,
  },
  {
    key: "x-dm",
    category: "messaging",
    icon: "x-dm",
    name: "X DMs",
    short_label: "X",
    url: "https://x.com/messages",
    allowed_hosts: ["x.com", "twitter.com"],
    user_agent: null,
  },
  {
    key: "element",
    category: "messaging",
    icon: "element",
    name: "Element",
    short_label: "EL",
    url: "https://app.element.io",
    allowed_hosts: ["app.element.io", "element.io"],
    user_agent: null,
  },
  {
    key: "gmail",
    category: "email",
    icon: "gmail",
    name: "Gmail",
    short_label: "ML",
    url: "https://mail.google.com",
    allowed_hosts: ["mail.google.com", "accounts.google.com"],
    user_agent: null,
  },
  {
    key: "outlook",
    category: "email",
    icon: "outlook",
    name: "Outlook",
    short_label: "OL",
    url: "https://outlook.live.com/mail/",
    allowed_hosts: ["outlook.live.com", "outlook.office.com", "login.microsoftonline.com"],
    user_agent: null,
  },
  {
    key: "proton-mail",
    category: "email",
    icon: "proton-mail",
    name: "Proton Mail",
    short_label: "PM",
    url: "https://mail.proton.me",
    allowed_hosts: ["mail.proton.me", "account.proton.me"],
    user_agent: null,
  },
  {
    key: "google-calendar",
    category: "email",
    icon: "google-calendar",
    name: "Google Calendar",
    short_label: "CA",
    url: "https://calendar.google.com",
    allowed_hosts: ["calendar.google.com", "accounts.google.com"],
    user_agent: null,
  },
  {
    key: "google-meet",
    category: "work",
    icon: "google-meet",
    name: "Google Meet",
    short_label: "MT",
    url: "https://meet.google.com",
    allowed_hosts: ["meet.google.com", "accounts.google.com"],
    user_agent: null,
  },
  {
    key: "notion",
    category: "work",
    icon: "notion",
    name: "Notion",
    short_label: "NO",
    url: "https://www.notion.so",
    allowed_hosts: ["www.notion.so", "notion.so"],
    user_agent: null,
  },
  {
    key: "trello",
    category: "work",
    icon: "trello",
    name: "Trello",
    short_label: "TR",
    url: "https://trello.com",
    allowed_hosts: ["trello.com", "id.atlassian.com"],
    user_agent: null,
  },
  {
    key: "chatgpt",
    category: "ai",
    icon: "chatgpt",
    name: "ChatGPT",
    short_label: "GP",
    url: "https://chatgpt.com",
    allowed_hosts: ["chatgpt.com", "auth.openai.com"],
    user_agent: null,
  },
  {
    key: "claude",
    category: "ai",
    icon: "claude",
    name: "Claude",
    short_label: "CL",
    url: "https://claude.ai",
    allowed_hosts: ["claude.ai"],
    user_agent: null,
  },
  {
    key: "gemini",
    category: "ai",
    icon: "gemini",
    name: "Gemini",
    short_label: "GM",
    url: "https://gemini.google.com",
    allowed_hosts: ["gemini.google.com", "accounts.google.com"],
    user_agent: null,
  },
  {
    key: "custom",
    category: "all",
    icon: "custom",
    name: "",
    short_label: "",
    url: "",
    allowed_hosts: null,
    user_agent: null,
    label: "Custom",
  },
];

let services = [];
let activeId = null;
let secondaryId = null;
let panelOpen = false;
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
  document.getElementById("btn-reload").title = t("reloadTitle");
  document.getElementById("tab-apps").textContent = t("tabApps");
  document.getElementById("tab-general").textContent = t("tabGeneral");
  document.getElementById("tab-system").textContent = t("tabSystem");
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
  document.getElementById("card-updates-title").textContent = t("cardUpdatesTitle");
  document.getElementById("card-updates-desc").textContent = t("cardUpdatesDesc");
  document.getElementById("card-shortcuts-title").textContent = t("cardShortcutsTitle");
  document.getElementById("sc-palette").textContent = t("shortcutPalette");
  document.getElementById("sc-split").textContent = t("shortcutSplit");
  document.getElementById("sc-switch").textContent = t("shortcutSwitch");
  document.getElementById("sc-reload").textContent = t("shortcutReload");
  document.getElementById("sc-zoom").textContent = t("shortcutZoom");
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

function renderSidebar() {
  document.getElementById("layout").dataset.layout = currentLayout;

  const container = document.getElementById("services");
  container.innerHTML = "";

  for (const service of services) {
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
  document.getElementById("btn-add").classList.toggle("active", panelOpen);
  document.getElementById("btn-reload").hidden = services.length === 0 || panelOpen;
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
  document.getElementById("btn-submit").textContent = t("saveSubmit");
  document.getElementById("btn-cancel-edit").hidden = false;
  activeTab = "apps";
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
    url.textContent = service.url + hib + zoomLabel;

    meta.appendChild(name);
    meta.appendChild(url);
    leading.appendChild(iconWrap);
    leading.appendChild(meta);

    const actions = document.createElement("div");
    actions.className = "installed-actions";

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

function renderPanel() {
  const panel = document.getElementById("panel");
  panel.hidden = !panelOpen;
  if (!panelOpen) return;

  const isEmpty = services.length === 0;
  document.getElementById("panel-tabs").hidden = isEmpty;
  if (isEmpty) activeTab = "apps";

  for (const name of ["apps", "general", "system"]) {
    document.getElementById(`tab-${name}`).classList.toggle("active", activeTab === name);
    document.getElementById(`pane-${name}`).hidden = activeTab !== name;
  }

  let title = t("addAppTitle");
  let subtitle = t("addAppSubtitle");
  if (isEmpty) {
    title = t("welcomeTitle");
    subtitle = t("welcomeSubtitle");
  } else if (activeTab === "general") {
    title = t("settingsGeneralTitle");
    subtitle = t("settingsGeneralSubtitle");
  } else if (activeTab === "system") {
    title = t("settingsSystemTitle");
    subtitle = t("settingsSystemSubtitle");
  } else if (editingServiceId) {
    title = t("editAppTitle");
    subtitle = t("editAppSubtitle");
  }

  document.getElementById("panel-title").textContent = title;
  document.getElementById("panel-subtitle").textContent = subtitle;
  document.getElementById("btn-close-panel").hidden = isEmpty;

  renderLayoutButton();
  renderDndButton();
  renderPresets();
  renderInstalledList();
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

async function openPanel() {
  panelOpen = true;
  hideError();
  setStatus("");
  renderAll();
  await invoke("set_panel_mode", { expanded: true });
  if (activeTab === "system") refreshMemoryStats();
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
  dndEnabled = await invoke("get_dnd");
  currentLayout = await invoke("get_layout");
  currentLanguage = resolveLanguage(await invoke("get_language"));
  splitRatio = await invoke("get_split_ratio");
  autostartEnabled = await invoke("get_autostart").catch(() => false);
  secondaryId = await invoke("get_split_state");
  activeId = services[0]?.id ?? null;
  panelOpen = services.length === 0;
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

  document.getElementById("btn-add").addEventListener("click", async () => {
    if (panelOpen) {
      await closePanel();
    } else {
      await openPanel();
    }
  });

  document.getElementById("btn-close-panel").addEventListener("click", closePanel);

  document.getElementById("btn-cancel-edit").addEventListener("click", () => {
    resetFormMode();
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
    };

    try {
      if (editingServiceId) {
        const updated = await invoke("update_service", {
          input: { id: editingServiceId, ...input },
        });
        services = services.map((s) => (s.id === updated.id ? updated : s));
        resetFormMode();
        renderAll();
      } else {
        const created = await invoke("add_service", { input });
        services.push(created);
        activeId = created.id;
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
