import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { spawn, spawnSync, type Subprocess } from "bun";

/** The key of an element reference in WebDriver. */
const ELEMENT = "element-6066-11e4-a52e-4f735466cecf";
const TIMEOUT_MS = 10_000;

const { PROGRAM: program = "" } = process.env;
if (!program) throw new Error("PROGRAM is not set. Run: cargo xtask e2e");

const settings = Bun.file(join(import.meta.dir, "../../crates/desktop/tauri.conf.json"));
export const { identifier } = (await settings.json()) as { identifier: string };

/** A user with an empty home folder. */
export class User implements AsyncDisposable {
  readonly home: string;
  readonly #environment: Record<string, string | undefined>;
  readonly #processes: Subprocess[] = [];

  private constructor(home: string) {
    this.home = home;
    this.#environment = {
      ...process.env,
      HOME: home,
      XDG_DATA_HOME: home,
      EXPENSES_DATA_DIR: "",
      // The WebKit process ends after the program, and Mesa would write its cache into the deleted
      // folder.
      MESA_SHADER_CACHE_DISABLE: "true",
    };
  }

  static async create(): Promise<User> {
    return new User(await mkdtemp(join(tmpdir(), "expenses-e2e-")));
  }

  /** Starts the program directly. */
  start(environment: Record<string, string> = {}): Subprocess<"ignore", "pipe", "inherit"> {
    const started = spawn([program], {
      env: { ...this.#environment, ...environment },
      stdout: "pipe",
    });
    this.#processes.push(started);
    return started;
  }

  /** Starts the program through tauri-driver, which inherits the environment. */
  async open(): Promise<Window> {
    const [port, native] = [freePort(), freePort()];
    const driver = spawn(["tauri-driver", "--port", `${port}`, "--native-port", `${native}`], {
      env: this.#environment,
      stdout: "inherit",
      stderr: "inherit",
    });
    this.#processes.push(driver);
    const address = `http://127.0.0.1:${port}`;
    await until(`tauri-driver listens at ${address}`, () => fetch(`${address}/status`));
    return Window.open(address);
  }

  async [Symbol.asyncDispose](): Promise<void> {
    for (const started of this.#processes) started.kill();
    await Promise.all(this.#processes.map(({ exited }) => exited));
    await rm(this.home, { recursive: true });
  }
}

/** A WebDriver session with the window. */
export class Window implements AsyncDisposable {
  readonly #session: string;

  private constructor(session: string) {
    this.#session = session;
  }

  static async open(address: string): Promise<Window> {
    const capabilities = { alwaysMatch: { "tauri:options": { application: program } } };
    const { sessionId } = await send("POST", `${address}/session`, { capabilities });
    await until("the program runs", async () => runs());
    return new Window(`${address}/session/${sessionId}`);
  }

  /** Runs `script` in the page and waits until it calls `done`. */
  run(script: string): Promise<any> {
    const text = `const done = arguments[0]; ${script}`;
    return send("POST", `${this.#session}/execute/async`, { script: text, args: [] });
  }

  async click(path: string): Promise<void> {
    await send("POST", `${await this.#find(path)}/click`, {});
  }

  /** Types into the field with this label. */
  async type(label: string, text: string): Promise<void> {
    const field = await this.#find(`//*[@id=//label[normalize-space()='${label}']/@for]`);
    await send("POST", `${field}/value`, { text });
  }

  async text(path: string): Promise<string> {
    return send("GET", `${await this.#find(path)}/text`);
  }

  async sees(path: string, text: string): Promise<void> {
    let seen = "";
    await until(
      () => `${path} says "${text}", not "${seen}"`,
      async () => {
        seen = await this.text(path);
        return seen.includes(text);
      },
    );
  }

  async [Symbol.asyncDispose](): Promise<void> {
    await send("DELETE", this.#session);
    // The driver responds before the program has exited. The next start would find the old
    // instance.
    await until("the program has ended", async () => !runs());
  }

  async #find(path: string): Promise<string> {
    const element = await send("POST", `${this.#session}/element`, { using: "xpath", value: path });
    return `${this.#session}/element/${element[ELEMENT]}`;
  }
}

export const button = (name: string) => `//button[normalize-space()='${name}']`;
export const section = (title: string) => `//section[h2[normalize-space()='${title}']]`;

/** Retries `condition` until it returns a truthy value without an error. */
export async function until(
  what: string | (() => string),
  condition: () => Promise<unknown>,
): Promise<void> {
  const end = Date.now() + TIMEOUT_MS;
  while (Date.now() < end) {
    if (await condition().catch(() => false)) return;
    await Bun.sleep(50);
  }
  throw new Error(`timed out: ${typeof what === "string" ? what : what()}`);
}

/** Whether an instance owns the D-Bus name of the single-instance plugin. */
function runs(): boolean {
  const query = ["org.freedesktop.DBus.NameHasOwner", `string:${identifier}.SingleInstance`];
  const { success, stdout } = spawnSync(
    ["dbus-send", "--print-reply=literal", "--dest=org.freedesktop.DBus", "/"].concat(query),
  );
  if (!success) throw new Error("the session bus does not respond");
  return stdout.toString().includes("true");
}

async function send(method: string, url: string, content?: object): Promise<any> {
  const body = content && JSON.stringify(content);
  const response = await fetch(url, { method, body });
  const { value } = (await response.json()) as { value: any };
  if (!response.ok) throw new Error(`${method} ${url}: ${JSON.stringify(value)}`);
  return value;
}

function freePort(): number {
  const listener = Bun.listen({ hostname: "127.0.0.1", port: 0, socket: { data() {} } });
  const { port } = listener;
  listener.stop();
  return port;
}
