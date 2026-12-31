const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const $ = (id) => document.getElementById(id);
const controls = document.querySelectorAll("input, select");
let access = "granted";

function render(state) {
  for (const control of controls) {
    if (control.type === "checkbox") control.checked = state[control.id];
    else control.value = state[control.id];
  }
  access = state.access;
  $("permission").hidden = access === "granted";
  $("permission_text").textContent =
    access === "restart" ? "Reopen Kinetik to start counting" : "Input Monitoring is off";
  $("permission_button").textContent = access === "restart" ? "Quit and Reopen" : "Open System Settings";
  $("version").textContent = state.version;
  $("page").hidden = false;
}

for (const control of controls) {
  control.addEventListener("change", () => {
    const value = control.type === "checkbox" ? control.checked : control.value;
    invoke("page_change", { change: { key: control.id, value } });
  });
}
$("permission_button").addEventListener("click", () =>
  invoke(access === "restart" ? "reopen_app" : "open_input_monitoring"),
);
// No browser menu ("Reload") in a native-looking window.
document.addEventListener("contextmenu", (event) => event.preventDefault());
document.addEventListener("keydown", (event) => {
  if (event.key === "Escape") invoke("page_close");
});

listen("state", (event) => render(event.payload)).then(async () => render(await invoke("page_state")));
