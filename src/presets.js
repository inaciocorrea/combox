(() => {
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
    allowed_hosts: ["app.slack.com", "slack.com", "slackb.com", "slack-edge.com"],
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

window.COMBOX_PRESETS = { SERVICE_ICONS, PRESET_CATEGORIES, PRESETS };
})();
