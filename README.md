# Kinetik

<p align="center">
  <img src="docs/images/social.png" alt="Kinetik: your typing speed, live, in the macOS menu bar">
</p>

<p align="center">
  <a href="https://github.com/nFluDev/kinetik/releases/latest"><img src="https://img.shields.io/github/v/release/nFluDev/kinetik?label=download&color=0a74ff" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/macOS-11%2B-black?logo=apple" alt="macOS 11 or newer">
  <img src="https://img.shields.io/badge/built%20with-Tauri%20%2B%20Rust-orange?logo=rust" alt="Built with Tauri and Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="MIT license"></a>
</p>

A tiny, free **typing speed meter for macOS**: see your WPM in the menu bar
while you work in any app. No typing tests, no account, and what you type is
never read or stored.

<p align="center">
  <b><a href="https://github.com/nFluDev/kinetik/releases/latest">Download for Mac</a></b>
  · <a href="#install">How to install</a>
  · <a href="#privacy">Privacy</a>
</p>

If Kinetik is useful to you, a ⭐ helps others find it.

<p>
  <img src="docs/images/mini.png" width="168" alt="The mini window: the value, its unit and the close, minimize and keep-on-top buttons">
</p>

- Words per minute, keys per second or keys per minute
- A mini window that can stay above everything, full-screen apps included,
  without ever taking the keyboard from the app you are typing in
- Light and dark, launch at login, built-in updates
- Free and open source (MIT). No account, no statistics, no tracking

Needs macOS 11 or newer. One app for Intel and Apple silicon Macs.

## Install

Kinetik is signed with a free certificate of its own, not by Apple, so macOS
asks you to confirm the first launch.

1. Download the `.dmg` from the
   [latest release](https://github.com/nFluDev/kinetik/releases/latest).
2. Open it and drag **Kinetik** to **Applications**.
3. Open Kinetik. macOS says it cannot verify the app; close that message.
4. Open **System Settings > Privacy & Security**, scroll down and click
   **Open Anyway**. On macOS 11 to 14 you can instead Control-click the app and
   choose **Open**.

### Allow Input Monitoring

Counting key presses needs one permission. Kinetik shows a screen for it on
first launch.

1. Click **Open System Settings**.
2. Turn **Kinetik** on under **Privacy & Security > Input Monitoring**. If it is
   not listed, click **+** and choose Kinetik.
3. If Kinetik does not start counting by itself, use **Quit and Reopen**.

It does not need Accessibility or any other permission. Updates keep the
permission.

## Use

The menu bar item shows a small symbol while you are not typing and the live
value while you are. Its menu chooses the unit, shows or hides the mini window,
pauses counting, and opens Settings.

In the mini window, the red button closes it (Kinetik keeps running), the yellow
one minimizes it, and the blue one keeps it on top. Click the unit to change it,
and drag anywhere else to move the window.

<p>
  <img src="docs/images/settings.png" width="360" alt="The settings window">
</p>

### What the numbers mean

| Unit | Meaning |
|---|---|
| `w/m` | Words per minute: typed characters divided by five. Delete, arrows, shortcuts and other keys that type no text do not count. |
| `k/s` | Keys per second: every key press, modifiers and delete included. |
| `k/m` | Keys per minute: the same presses, per minute. |

The value covers the last five seconds (less just after you start) and resets
after three seconds without a key. Holding a key down counts once.

## Privacy

- Kinetik **listens only**. It cannot change, block or delay what you type.
- It never reads the typed text. It keeps only *when* a key was pressed and
  whether that key types a character, in memory, for a few seconds.
- Nothing about your typing is written to disk or sent anywhere.
- It saves only your settings (and a login item, if you turn that on). The
  system's web view may keep its usual caches for the app's windows.
- The only network use is checking GitHub for a new version and downloading it.
  Updates are verified with a signature before they are installed. You can turn
  the automatic check off in Settings.

## Known limits

- **Apple silicon is untested.** The app is built for it, but nobody has run it
  on real hardware yet. If you do, please
  [say how it went](https://github.com/nFluDev/kinetik/issues).
- Password fields and other secure input are hidden from every app by macOS, so
  typing there is not counted.
- Volume, brightness and other media keys are not counted.
- If you move the app after turning on **Launch at login**, turn that setting off
  and on again.
- English only. Windows and Linux versions are planned.

## Uninstall

Turn off **Launch at login**, quit Kinetik and move it to the Trash. To remove
your settings and the permission as well:

```sh
rm -rf ~/Library/Application\ Support/io.github.nfludev.kinetik
rm -rf ~/Library/Caches/io.github.nfludev.kinetik
rm -rf ~/Library/WebKit/io.github.nfludev.kinetik
tccutil reset ListenEvent io.github.nfludev.kinetik
```

## Build from source

You need the Xcode Command Line Tools, a current stable
[Rust](https://rustup.rs) and [Node.js](https://nodejs.org).

```sh
git clone https://github.com/nFluDev/kinetik.git
cd kinetik
npm install
sh scripts/signing-cert.sh   # once: a local signing certificate
rustup target add aarch64-apple-darwin x86_64-apple-darwin
npm run build:universal
```

The app is in `src-tauri/target/universal-apple-darwin/release/bundle/`. Run the
built app, not `npm run dev`, to try key counting: macOS gives the permission of
a development run to the terminal instead.

Your build is signed with your certificate, so it needs its own permission.
Turn off the automatic update check if you do not want the official release to
replace it.

`npm test` runs the tests and Clippy. The app is Rust with [Tauri](https://tauri.app);
the windows are plain HTML, CSS and JavaScript.

## License

[MIT](LICENSE)
