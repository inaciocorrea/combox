const invoke = window.__TAURI__.core.invoke;
const listen = window.__TAURI__.event.listen;

let services = [];
let activeId = null;
const unreadCounts = new Map();

function getInitials(name) {
  return name
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((part) => part[0].toUpperCase())
    .join("");
}

function render() {
  const container = document.getElementById("services");
  container.innerHTML = "";

  for (const service of services) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "service-btn" + (service.id === activeId ? " active" : "");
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
      if (service.id === activeId) return;
      activeId = service.id;
      render();
      await invoke("switch_service", { serviceId: service.id });
    });

    container.appendChild(btn);
  }
}

async function init() {
  services = await invoke("get_services");
  activeId = services[0]?.id ?? null;
  render();

  await listen("service-unread", (event) => {
    const { service_id, count } = event.payload;
    unreadCounts.set(service_id, count);
    render();
  });

  document.getElementById("btn-reload").addEventListener("click", async () => {
    if (!activeId) return;
    await invoke("reload_service", { serviceId: activeId });
  });
}

init();
