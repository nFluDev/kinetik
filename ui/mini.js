const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const $ = (id) => document.getElementById(id);

function render(view) {
  $("value").textContent = view.value;
  $("value").className = `value ${view.tone}`;
  $("unit").textContent = `${view.label} ⇄`;
  $("pin").setAttribute("aria-pressed", view.pinned);
  if (view.theme === "system") delete document.documentElement.dataset.theme;
  else document.documentElement.dataset.theme = view.theme;
}

document.addEventListener("click", (event) => {
  const command = event.target.closest("button")?.dataset.command;
  if (command) invoke(command);
});
// Everything but the buttons drags the window.
document.addEventListener("mousedown", (event) => {
  if (event.button === 0 && !event.target.closest("button")) invoke("mini_drag");
});
document.addEventListener("contextmenu", (event) => event.preventDefault());

listen("view", (event) => render(event.payload)).then(async () => render(await invoke("mini_ready")));
