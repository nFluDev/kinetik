const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const $ = (id) => document.getElementById(id);

// [title, detail, install button, close button]; null hides the button.
const SCREENS = {
  checking: () => ["Checking for updates…", "", null, "Close"],
  latest: ({ current }) => ["You're up to date", `Kinetik ${current} is the latest version.`, null, "Close"],
  available: ({ current, version }) => [
    `Kinetik ${version} is available`,
    `You have ${current}.`,
    "Install and Restart",
    "Later",
  ],
  downloading: ({ percent }) => ["Downloading…", percent == null ? "" : `${percent}%`, null, null],
  installing: () => ["Installing…", "Kinetik will reopen by itself.", null, null],
  checkfailed: () => ["Could not check for updates", "Check your internet connection and try again from the menu.", null, "Close"],
  installfailed: () => [
    "Could not install the update",
    "Check your connection and that Kinetik is in the Applications folder.",
    "Try Again",
    "Later",
  ],
};

function render(state) {
  const [title, detail, install, close] = SCREENS[state.state](state);
  $("title").textContent = title;
  $("detail").textContent = detail;
  for (const [id, text] of [["install", install], ["close", close]]) {
    $(id).hidden = !text;
    $(id).textContent = text ?? "";
  }
  const progress = $("progress");
  progress.hidden = state.state !== "downloading";
  if (state.percent == null) progress.removeAttribute("value");
  else progress.value = state.percent;
  $("page").hidden = false;
}

$("install").addEventListener("click", () => invoke("update_install"));
$("close").addEventListener("click", () => invoke("page_close"));
// No browser menu ("Reload") in a native-looking window.
document.addEventListener("contextmenu", (event) => event.preventDefault());
document.addEventListener("keydown", (event) => {
  if (event.key === "Escape") invoke("page_close");
});

listen("update", (event) => render(event.payload)).then(async () => render(await invoke("update_state")));
