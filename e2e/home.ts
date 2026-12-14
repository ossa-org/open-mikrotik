import { execFileSync, spawn, type ChildProcess } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { join, resolve } from "node:path";
import { test as base } from "@playwright/test";

const ROOT = resolve(import.meta.dirname, "..");
const PORTAL = {
  program: process.env.OPEN_HOME_PROGRAM ?? join(ROOT, "../open-home/target/release/open-home-server"),
  web: process.env.OPEN_HOME_WEB ?? join(ROOT, "../open-home/web/dist"),
};
const BUILT = join(process.env.CARGO_TARGET_DIR ?? join(ROOT, "target"), "release");
const PORT = 8098;
const PATIENCE_MS = 60_000;

/** A program that was started, with everything it said. */
type Program = { process: ChildProcess; log: () => string; end: () => Promise<void> };

/** An empty home with a portal. */
export type Home = {
  address: string;
  package: string;
  router: string;
  portalLog: () => string;
  restartPortal: () => Promise<void>;
  memoryOf: (program: string) => number;
};

function run(program: string, ...words: string[]): string {
  return execFileSync(program, words, { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }).trim();
}

function launch(program: string, words: string[], cwd: string, env: Record<string, string>): Program {
  const process_ = spawn(program, words, { cwd, env: { PATH: process.env.PATH ?? "", ...env } });
  let said = "";
  const listen = (bytes: Buffer) => {
    said += bytes.toString();
  };
  process_.stdout.on("data", listen);
  process_.stderr.on("data", listen);
  const over = new Promise<void>((done) => {
    process_.on("exit", () => done());
    process_.on("error", (error) => {
      said += error.message;
      done();
    });
  });
  return {
    process: process_,
    log: () => said,
    end: () => {
      process_.kill("SIGTERM");
      return over;
    },
  };
}

/** Packs the plugin the way a release does, with the program that was just built. */
function pack(room: string): string {
  const folder = join(room, "package");
  mkdirSync(join(folder, "bin"), { recursive: true });
  cpSync(join(BUILT, "open-mikrotik-plugin"), join(folder, "bin/open-mikrotik-plugin"));
  cpSync(join(ROOT, "open-home.json"), join(folder, "open-home.json"));
  cpSync(join(ROOT, "web"), join(folder, "web"), { recursive: true });
  const file = join(room, "open-mikrotik.tar.gz");
  run("tar", "-czf", file, "-C", folder, ".");
  return file;
}

/** The memory of a program that only it holds, in MiB. Only Linux tells it apart from shared memory. */
function memoryOf(program: string): number {
  const all = run("ps", "-axo", "pid=,rss=,command=").split("\n");
  const [id, resident] = all.map((one) => one.trim().split(/\s+/)).find(([, , command]) => command?.endsWith(program)) ?? [];
  if (!id) {
    throw new Error(`${program} does not run`);
  }
  const status = process.platform === "linux" ? readFileSync(`/proc/${id}/status`, "utf8") : "";
  return Number(/^RssAnon:\s+(\d+)/m.exec(status)?.[1] ?? resident) / 1024;
}

/** Waits until the made-up router says its address. */
async function addressOf(router: Program): Promise<string> {
  const until = Date.now() + PATIENCE_MS;
  while (!router.log().includes("\n")) {
    if (Date.now() > until || router.process.exitCode !== null) {
      throw new Error(`the router did not start:\n${router.log()}`);
    }
    await new Promise((next) => setTimeout(next, 50));
  }
  return router.log().trim();
}

async function isReady(portal: Program): Promise<void> {
  const until = Date.now() + PATIENCE_MS;
  while (!(await fetch(`http://127.0.0.1:${PORT}/health`).catch(() => null))?.ok) {
    if (Date.now() > until || portal.process.exitCode !== null) {
      throw new Error(`the portal did not start:\n${portal.log()}`);
    }
    await new Promise((next) => setTimeout(next, 200));
  }
}

export const test = base.extend<object, { home: Home }>({
  home: [
    async ({}, use) => {
      const room = mkdtempSync("/tmp/open-mikrotik-");
      const startPortal = () =>
        launch(PORTAL.program, [], room, {
          OPEN_HOME_ADDRESS: `127.0.0.1:${PORT}`,
          OPEN_HOME_DATA: join(room, "data"),
          OPEN_HOME_WEB: PORTAL.web,
        });
      const router = launch(join(BUILT, "examples/pretend"), [], room, {});
      let portal = startPortal();
      let before = "";
      try {
        await isReady(portal);
        await use({
          address: `https://localhost:${PORT}`,
          package: pack(room),
          router: await addressOf(router),
          portalLog: () => before + portal.log(),
          restartPortal: async () => {
            await portal.end();
            before += portal.log();
            portal = startPortal();
            await isReady(portal);
          },
          memoryOf,
        });
      } finally {
        await portal.end();
        await router.end();
        rmSync(room, { recursive: true });
      }
    },
    { scope: "worker", timeout: 120_000 },
  ],
});

export { expect } from "@playwright/test";
