import { expect, test } from "bun:test";
import { stat } from "node:fs/promises";
import { join } from "node:path";

import { button, identifier, section, until, User } from "./window.ts";

const people = section("People");
const payments = section("Who pays whom");
const expenses = section("All expenses");

test("add people and expenses, and keep them after a restart", async () => {
  await using user = await User.create();
  {
    await using window = await user.open();
    await window.run(`
      window.errors = [];
      addEventListener("error", (event) => errors.push(event.message));
      addEventListener("securitypolicyviolation", (event) => errors.push(event.blockedURI));
      done();
    `);
    await window.sees(section("Add an expense"), "Add a person first.");
    for (const name of ["Anna", "Bo"]) {
      await window.type("Name", name);
      await window.click(button("Add person"));
      await window.sees(`${people}//li[contains(., '${name}')]`, "is even");
    }
    await window.type("Name", "ANNA");
    await window.click(button("Add person"));
    await window.sees(people, "There is a person with this name.");

    await window.click(button("Add expense"));
    await window.sees(section("Add an expense"), "Choose who paid.");
    await window.type("What for", "Dinner");
    await window.type("Amount", "12,50");
    await window.click("//option[.='Anna']");
    await window.click(button("Add expense"));
    await window.sees(payments, "Bo pays Anna");
    await window.sees(payments, "6.25 EUR");
    await window.sees(expenses, "Anna paid for everyone");

    await window.click(`${expenses}${button("Remove")}`);
    await window.sees("//dialog[@open]", "12.50 EUR");
    await window.click(`//dialog${button("Remove")}`);
    await window.sees(expenses, "There are no expenses yet.");
    await window.sees(payments, "Nobody owes anything.");
    expect(await window.run("done(window.errors)")).toEqual([]);
  }
  // The app data folder is named after the identifier in tauri.conf.json.
  const data = join(user.home, identifier);
  expect(await Bun.file(join(data, "household.db")).exists()).toBe(true);
  // Other users cannot open it.
  expect((await stat(data)).mode & 0o777).toBe(0o700);

  await using window = await user.open();
  await window.sees(people, "Anna");
  await window.sees(people, "Bo");
});

test("the page can call only its own commands", async () => {
  await using user = await User.create();
  await using window = await user.open();
  await window.sees(people, "Nobody is here yet.");

  // No capability allows this command.
  const refused = await window.run(`
    window.__TAURI_INTERNALS__.invoke("plugin:app|version", {}).then(() => done(null), done);
  `);
  expect(refused).toContain("not allowed");

  // Tauri silently falls back to postMessage when the policy blocks this request.
  const requests = await window.run(`
    const { fetch } = window;
    const requests = [];
    window.fetch = async (...request) => {
      const response = await fetch(...request);
      requests.push([String(request[0]), response.ok]);
      return response;
    };
    window.__TAURI_INTERNALS__.invoke("get_household", {}).then(() => done(requests), done);
  `);
  expect(requests).toEqual([["ipc://localhost/get_household", true]]);

  const blocked = await window.run(`
    const blocked = [];
    addEventListener("securitypolicyviolation", (event) => {
      blocked.push(event.effectiveDirective);
      if (blocked.length === 3) done(blocked.toSorted());
    });
    const script = document.createElement("script");
    script.textContent = "window.injected = true";
    document.head.append(script);
    new Image().src = "https://example.com/x.png";
    fetch("https://example.com/").catch(() => {});
  `);
  expect(blocked).toEqual(["connect-src", "img-src", "script-src-elem"]);
  expect(await window.run("done('injected' in window)")).toBe(false);
});

test("a second instance exits and the first one keeps running", async () => {
  await using user = await User.create();
  await using window = await user.open();
  await window.sees(people, "Nobody is here yet.");
  expect(await user.start().exited).toBe(0);
  await window.sees(people, "Nobody is here yet.");
});

test("a failed load can be retried, and the focus is not lost", async () => {
  await using user = await User.create();
  await using window = await user.open();
  await window.sees(people, "Nobody is here yet.");
  const file = join(user.home, identifier, "household.db");
  const data = await Bun.file(file).bytes();
  await Bun.write(file, "damaged");
  await window.type("Name", "Anna");
  await window.click(button("Add person"));
  await window.sees("//*[@class='notice']", "The data cannot be read.");

  await Bun.write(file, data);
  await window.click(button("Try again"));
  await until("the heading has the focus", () =>
    window.run("done(document.activeElement?.id === 'title')"),
  );
});

test("a startup error is shown in a dialog", async () => {
  await using user = await User.create();
  // A file blocks the path of the data folder.
  const file = join(user.home, "file");
  await Bun.write(file, "");
  const program = user.start({ EXPENSES_DATA_DIR: file });
  const dialog = ["search", "--name", "^Expenses does not start$"];
  await until("the dialog is there and closes with Return", async () => {
    Bun.spawnSync(["xdotool", ...dialog, "windowfocus", "key", "Return"]);
    return program.exitCode !== null;
  });
  expect(await program.exited).toBe(1);
  expect(await new Response(program.stdout).text()).toContain(`cannot create the folder ${file}`);
});
