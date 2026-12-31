const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const $ = (id) => document.getElementById(id);

const STATUS = {
  missing: ["● Waiting for permission…", "warning"],
  restart: ["● Permission given. Reopen Kinetik to start counting.", "warning"],
  granted: ["✓ Permission granted. Kinetik is counting.", "granted"],
};

function render({ access }) {
  const [text, tone] = STATUS[access];
  $("status").textContent = text;
  $("status").className = `status ${tone}`;
  const granted = access === "granted";
  $("open").hidden = access !== "missing";
  $("reopen").hidden = granted;
  $("reopen").classList.toggle("primary", access === "restart");
  $("done").hidden = !granted;
  $("help").hidden = granted;
  $("page").hidden = false;
  if (granted) $("done").focus();
}

$("open").addEventListener("click", () => invoke("open_input_monitoring"));
$("reopen").addEventListener("click", () => invoke("reopen_app"));
$("done").addEventListener("click", () => invoke("page_close"));
// No browser menu ("Reload") in a native-looking window.
document.addEventListener("contextmenu", (event) => event.preventDefault());
document.addEventListener("keydown", (event) => {
  if (event.key === "Escape") invoke("page_close");
});

listen("state", (event) => render(event.payload)).then(async () => render(await invoke("page_state")));
