# Not included

The example does not need these parts. Add one when your program needs it.

| Part | When you need it | Where it goes |
|---|---|---|
| Signed installers, and Apple's notarization | People do not get the installer directly from you. Without a signature, Windows and macOS warn about it or block it. Notarization needs a paid Apple account. | `bundle` in `tauri.conf.json`, and secrets in `installers.yml` |
| Automatic updates | You cannot ask all users to install a new version. | `tauri-plugin-updater` in `desktop`. If you lose the signing key, installed programs cannot be updated |
| End-to-end tests on Windows and macOS | Manual tests there take too long. | `xtask/src/e2e.rs` and `web/e2e`. `tauri-driver` runs on Windows, but not on macOS. For macOS, [Tauri's WebDriver page](https://v2.tauri.app/develop/tests/webdriver/) names WebdriverIO with `@wdio/tauri-service` |
| Tray icon | The program must continue to run without a window. | `desktop`, with the feature `tray-icon` of `tauri` |
| Window size and position | Users change them at each start. The example does not remember them. | `tauri-plugin-window-state` in `desktop` |
| Autostart | The program must run after login. | `tauri-plugin-autostart` in `desktop` |
| Settings | Users must change something, such as the currency. | A port in `application`. The currency is the constant `CURRENCY` in `crates/domain/src/money.rs` |
| Combobox and menu | A list needs a search. The example uses `<select>`. | `web/app`, for example with `@kobalte/core` 2 |
| Translations | The program needs languages other than English. | The texts in `presentation` and `web/app`, and the error messages in the crates |
| Phones | People need the program on a phone. | [hinagata-web](https://github.com/Tokahiro/hinagata-web), or Tauri's mobile support: `tauri android init`, `tauri ios init`, and a mobile entry point in `desktop` |
