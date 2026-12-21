#!/usr/bin/env node
/**
 * Real headless Chrome (WebGPU) smoke test for `lumina-website` WASM apps.
 *
 * Serves the website root on loopback HTTP so `Trunk.toml`'s `public_url`
 * (`/demo/dist/`, `/widgets-app/dist/`, `/builder-app/dist/`) resolves identically
 * to production, boots headless Chrome with SwiftShader WebGPU on Linux CI (or
 * native WebGPU on macOS), and asserts:
 *   - `<canvas>` mounts with non-zero physical and CSS dimensions.
 *   - At least two `requestAnimationFrame` ticks complete without crashing.
 *   - Optional `--expect-aria`: `WebAccessibilityBridge` populates semantic `[role]` nodes.
 *   - Zero uncaught JS exceptions, zero WASM panics (`panicked at`), and zero console errors.
 *
 * Usage:
 *   node scripts/smoke_wasm.mjs /demo/dist/
 *   node scripts/smoke_wasm.mjs /widgets-app/dist/ --expect-aria
 *   node scripts/smoke_wasm.mjs /builder-app/dist/ --expect-aria
 */

import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";
import { spawn } from "node:child_process";

const TARGET_PATH = process.argv[2] || "/demo/dist/";
const EXPECT_ARIA = process.argv.includes("--expect-aria");
const SITE_ROOT = process.cwd();
const TIMEOUT_MS = Number(process.env.LUMINA_SMOKE_TIMEOUT_MS || 60_000);

const MIME_TYPES = {
  ".html": "text/html; charset=utf-8",
  ".js": "application/javascript; charset=utf-8",
  ".mjs": "application/javascript; charset=utf-8",
  ".wasm": "application/wasm",
  ".css": "text/css; charset=utf-8",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".json": "application/json; charset=utf-8",
  ".ico": "image/x-icon",
  ".woff2": "font/woff2",
};

function assert(cond, msg) {
  if (!cond) throw new Error(`Assertion failed: ${msg}`);
}

function sleep(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

function findChrome() {
  if (process.env.LUMINA_CHROME && fs.existsSync(process.env.LUMINA_CHROME)) {
    return process.env.LUMINA_CHROME;
  }
  const candidates = [
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    "/Applications/Chromium.app/Contents/MacOS/Chromium",
    "/usr/bin/google-chrome",
    "/usr/bin/google-chrome-stable",
    "/usr/bin/chromium",
    "/usr/bin/chromium-browser",
    "/snap/bin/chromium",
  ];
  for (const p of candidates) {
    if (fs.existsSync(p)) return p;
  }
  const pathDirs = (process.env.PATH || "").split(path.delimiter);
  for (const name of ["google-chrome", "google-chrome-stable", "chromium", "chromium-browser"]) {
    for (const dir of pathDirs) {
      const full = path.join(dir, name);
      if (fs.existsSync(full)) return full;
    }
  }
  throw new Error("Could not find Chrome/Chromium binary (set LUMINA_CHROME to override)");
}

function startStaticServer(rootDir) {
  return new Promise((resolve, reject) => {
    const server = http.createServer((req, res) => {
      const rawUrl = (req.url || "/").split("?")[0];
      let rel = rawUrl.replace(/^\/+/, "");
      if (rel === "" || rel.endsWith("/")) rel += "index.html";
      const filePath = path.resolve(rootDir, rel);
      if (!filePath.startsWith(rootDir)) {
        res.writeHead(403);
        res.end("Forbidden");
        return;
      }
      fs.readFile(filePath, (err, data) => {
        if (err) {
          res.writeHead(404);
          res.end("Not Found");
          return;
        }
        const ext = path.extname(filePath).toLowerCase();
        res.writeHead(200, {
          "Content-Type": MIME_TYPES[ext] || "application/octet-stream",
          "Cache-Control": "no-store",
        });
        res.end(data);
      });
    });
    server.on("error", reject);
    server.listen(0, "127.0.0.1", () => {
      const { port } = server.address();
      resolve({ server, port });
    });
  });
}

async function connectCdp(wsUrl) {
  const ws = new WebSocket(wsUrl);
  await new Promise((resolve, reject) => {
    ws.addEventListener("open", resolve, { once: true });
    ws.addEventListener("error", (e) => reject(new Error(`CDP WS error: ${e.message || e}`)), {
      once: true,
    });
  });

  let nextId = 1;
  const pending = new Map();
  const listeners = new Map();

  ws.addEventListener("message", (ev) => {
    const msg = JSON.parse(String(ev.data));
    if (msg.id !== undefined && pending.has(msg.id)) {
      const { resolve, reject } = pending.get(msg.id);
      pending.delete(msg.id);
      if (msg.error) {
        reject(new Error(`CDP ${msg.error.code}: ${msg.error.message}`));
      } else {
        resolve(msg.result);
      }
    } else if (msg.method) {
      const fns = listeners.get(msg.method);
      if (fns) for (const fn of fns) fn(msg.params);
    }
  });

  return {
    send(method, params = {}) {
      const id = nextId++;
      return new Promise((resolve, reject) => {
        pending.set(id, { resolve, reject });
        ws.send(JSON.stringify({ id, method, params }));
      });
    },
    on(method, fn) {
      if (!listeners.has(method)) listeners.set(method, []);
      listeners.get(method).push(fn);
    },
    async evaluate(expression) {
      const res = await this.send("Runtime.evaluate", {
        expression,
        awaitPromise: true,
        returnByValue: true,
      });
      if (res.exceptionDetails) {
        throw new Error(
          `JS eval exception: ${res.exceptionDetails.exception?.description || res.exceptionDetails.text}`,
        );
      }
      return res.result?.value;
    },
    close() {
      ws.close();
    },
  };
}

function launchChrome(chromePath, profileDir) {
  const args = [
    "--headless=new",
    "--remote-debugging-port=0",
    "--no-first-run",
    "--no-default-browser-check",
    "--disable-extensions",
    "--disable-background-networking",
    "--disable-background-timer-throttling",
    "--disable-renderer-backgrounding",
    "--disable-backgrounding-occluded-windows",
    "--disable-dev-shm-usage",
    "--window-size=1280,800",
    `--user-data-dir=${profileDir}`,
    "about:blank",
  ];
  if (process.platform === "linux") {
    args.splice(
      4,
      0,
      "--no-sandbox",
      "--disable-gpu-sandbox",
      "--use-angle=swiftshader",
      "--enable-unsafe-swiftshader",
      "--use-vulkan=swiftshader",
      "--enable-features=Vulkan",
      "--enable-unsafe-webgpu",
    );
  }
  return spawn(chromePath, args, { stdio: ["ignore", "pipe", "pipe"] });
}

async function waitForDevToolsPort(child, timeoutMs = 20_000) {
  let stderrBuf = "";
  return new Promise((resolve, reject) => {
    const timer = setTimeout(
      () => reject(new Error(`Chrome did not print DevTools port.\nStderr:\n${stderrBuf}`)),
      timeoutMs,
    );
    child.stderr.on("data", (chunk) => {
      stderrBuf += chunk.toString("utf8");
      const m = stderrBuf.match(/DevTools listening on (ws:\/\/[^\s]+)/);
      if (m) {
        clearTimeout(timer);
        resolve(m[1]);
      }
    });
    child.on("exit", (code) => {
      clearTimeout(timer);
      reject(new Error(`Chrome exited early (${code}).\nStderr:\n${stderrBuf}`));
    });
  });
}

async function main() {
  const indexRel = TARGET_PATH.replace(/^\/+/, "").replace(/\/?$/, "/index.html");
  assert(
    fs.existsSync(path.join(SITE_ROOT, indexRel)),
    `Missing ${indexRel} — run \`trunk build\` first`,
  );

  const chromePath = findChrome();
  const profileDir = fs.mkdtempSync(path.join(os.tmpdir(), "lumina-site-smoke-"));
  const { server: httpServer, port: httpPort } = await startStaticServer(SITE_ROOT);
  const chrome = launchChrome(chromePath, profileDir);

  let cdp = null;
  const pageErrors = [];
  const consoleErrors = [];

  try {
    const browserWsUrl = await waitForDevToolsPort(chrome);
    const cdpPort = new URL(browserWsUrl).port;
    const targetsResp = await fetch(`http://127.0.0.1:${cdpPort}/json/list`);
    const targets = await targetsResp.json();
    const pageTarget = targets.find((t) => t.type === "page");
    assert(pageTarget && pageTarget.webSocketDebuggerUrl, "No CDP page target found");

    cdp = await connectCdp(pageTarget.webSocketDebuggerUrl);
    await cdp.send("Page.enable");
    await cdp.send("Runtime.enable");
    await cdp.send("Log.enable");

    cdp.on("Runtime.exceptionThrown", (params) => {
      const desc =
        params.exceptionDetails?.exception?.description ||
        params.exceptionDetails?.text ||
        JSON.stringify(params);
      // winit intentionally throws this sentinel exception once when handing
      // control from `run_app()` to the browser's `requestAnimationFrame` loop.
      if (desc.includes("Using exceptions for control flow, don't mind me")) {
        return;
      }
      pageErrors.push(desc);
    });
    cdp.on("Runtime.consoleAPICalled", (params) => {
      const text = (params.args || []).map((a) => a.value ?? a.description ?? "").join(" ");
      if (params.type === "error" || text.includes("panicked at")) {
        consoleErrors.push(`[${params.type}] ${text}`);
      }
    });

    const url = `http://127.0.0.1:${httpPort}${TARGET_PATH}`;
    console.log(`[smoke] Booting ${url} in headless Chrome...`);
    await cdp.send("Page.navigate", { url });

    const deadline = Date.now() + TIMEOUT_MS;
    let state = null;
    while (Date.now() < deadline) {
      if (pageErrors.length > 0 || consoleErrors.length > 0) break;
      state = await cdp.evaluate(`(() => {
        const c = document.querySelector("canvas");
        if (!c) return null;
        const r = c.getBoundingClientRect();
        const roleCount = document.querySelectorAll("[role]").length;
        return { width: c.width, height: c.height, cssW: r.width, cssH: r.height, roleCount };
      })()`);
      const canvasReady = state && state.width > 0 && state.height > 0 && state.cssW > 0;
      const ariaReady = !EXPECT_ARIA || (state && state.roleCount >= 1);
      if (canvasReady && ariaReady) break;
      await sleep(150);
    }

    assert(pageErrors.length === 0, `Uncaught JS exceptions:\n${pageErrors.join("\n")}`);
    assert(consoleErrors.length === 0, `Console/WASM errors:\n${consoleErrors.join("\n")}`);
    assert(
      state && state.width > 0 && state.height > 0,
      `Canvas failed to mount with non-zero dimensions: ${JSON.stringify(state)}`,
    );
    if (EXPECT_ARIA) {
      assert(
        state.roleCount >= 1,
        `Expected WebAccessibilityBridge ARIA [role] nodes, found ${state.roleCount}`,
      );
    }

    // Let at least two animation frames tick cleanly after mount.
    await cdp.evaluate(
      `new Promise(r => requestAnimationFrame(() => requestAnimationFrame(() => r(true))))`,
    );
    await sleep(300);

    assert(pageErrors.length === 0, `Uncaught JS exceptions after paint:\n${pageErrors.join("\n")}`);
    assert(
      consoleErrors.length === 0,
      `Console/WASM errors after paint:\n${consoleErrors.join("\n")}`,
    );

    console.log(
      `[smoke] PASS ${TARGET_PATH}: canvas ${state.width}x${state.height} (${Math.round(state.cssW)}x${Math.round(state.cssH)} CSS), ariaRoles=${state.roleCount}, 0 errors`,
    );
  } finally {
    if (cdp) cdp.close();
    httpServer.close();
    chrome.kill("SIGKILL");
    await new Promise((r) => {
      if (chrome.exitCode !== null || chrome.killed) {
        chrome.once("exit", r);
        setTimeout(r, 1000);
      } else {
        r();
      }
    });
    try {
      fs.rmSync(profileDir, { recursive: true, force: true, maxRetries: 5, retryDelay: 100 });
    } catch {
      // Best-effort temp profile cleanup.
    }
  }
}

main().catch((err) => {
  console.error("[smoke] FAILED:", err);
  process.exit(1);
});
