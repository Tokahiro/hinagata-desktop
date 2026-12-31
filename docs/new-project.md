# New project

1. On GitHub, click **Use this template**, then **Create a new repository**. Leave **Include all
   branches** off. The new repository has no common history with this one, so you must copy later
   fixes by hand.
   Then rename `.github/dependabot.yml.example` to `dependabot.yml`, to get monthly pull requests
   with updates.
2. Change `identifier` in `crates/desktop/tauri.conf.json`. Do not change it after the first
   release: it is the name of the data folder, so the program would no longer find its data. No part
   of it can start with a digit, because Linux rejects that.
3. Replace the name of the example in these files. The packages have neutral names.
   - `crates/domain`: `Cargo.toml` and `src/lib.rs` (the description)
   - `crates/app/src/lib.rs`: `household.db`, also in `crates/desktop/tests/commands.rs` and
     `web/e2e/program.spec.ts`. Do not change it after the first release.
   - `crates/desktop`: `tauri.conf.json`, `Cargo.toml` (the `.deb` shows its description),
     `src/main.rs`
   - `web/app`: `index.html`, `src/app.tsx`; `web/e2e`: `program.spec.ts`, `window.ts`
   - `xtask/src/e2e.rs`, `AGENTS.md` and the README
4. Replace `crates/desktop/icons/icon.svg`, and generate the other icons from it:
   `bun run --cwd web tauri icon crates/desktop/icons/icon.svg`. Delete the generated files that are
   not in `tauri.conf.json`.
5. Replace the example, one feature at a time, from the domain outward. AGENTS.md has the order.
6. Keep the license, GPL-3.0-only, when code from here is in the project and you give the program or
   its code to others. Only the owner of this code can choose another one. The license is named in
   `LICENSE`, `Cargo.toml`, `web/package.json` and the README.
7. Update SECURITY.md, `running.md` and the ADRs to what is true for the project.
8. Write a README of your own, and delete this file, `not-included.md` and `images/`.
