// A browser with no window, driven through its own protocol of debugging, and
// a device for passkeys made by software in it. No library: Node.js speaks
// the protocol by itself. The walk that uses it is `walk.mjs`.

import { spawn } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

export const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

/** Asks until it is so, ten seconds at most: a page is never waited for by a
 *  length of time guessed. */
export async function until(ask, what) {
  const end = Date.now() + 10_000;
  for (;;) {
    // Asked while one page gives way to the next: asked again.
    const found = await Promise.resolve().then(ask).catch((why) => {
      if (!/navigated or closed|context was destroyed|Cannot find context/.test(why.message)) throw why;
    });
    if (found) return found;
    if (Date.now() > end) throw new Error(typeof what === "function" ? await what() : what);
    await sleep(50);
  }
}

const KEYS = { Tab: 9, Enter: 13 };

export async function open(program, site) {
  const profile = mkdtempSync(join(tmpdir(), "uniti-browser-"));
  // Without its own sandbox, which a runner of CI does not let it make: it
  // opens this repository's pages alone.
  const flags = ["--headless", "--no-sandbox", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "--window-size=1280,860", "about:blank"];
  const child = spawn(program, flags, { stdio: ["ignore", "ignore", "pipe"] });
  let told = "";
  child.stderr.setEncoding("utf8").on("data", (d) => (told += d));
  const address = await until(() => /DevTools listening on (ws:\S+)/.exec(told)?.[1], () => `the browser did not start: ${told}`);
  const pages = await (await fetch(`http://${new URL(address).host}/json`)).json();
  const socket = new WebSocket(pages.find((p) => p.type === "page").webSocketDebuggerUrl);
  await new Promise((done, failed) => Object.assign(socket, { onopen: done, onerror: failed }));

  const waiting = new Map();
  // A browser that ends answers nothing more: said, and not waited for.
  let ended;
  socket.onclose = () => {
    ended = `the browser ended: ${told.slice(-500)}`;
    for (const done of waiting.values()) done({ error: { message: ended } });
  };
  /** What the pages broke on: none is expected. */
  const faults = [];
  let asked = 0;
  socket.onmessage = ({ data }) => {
    const of = JSON.parse(data);
    if (of.id) waiting.get(of.id)(of);
    // "Leave the page?", where a form is left half filled.
    else if (of.method === "Page.javascriptDialogOpening") void tell("Page.handleJavaScriptDialog", { accept: true });
    else if (of.method === "Runtime.exceptionThrown") faults.push(of.params.exceptionDetails.exception?.description ?? of.params.exceptionDetails.text);
    // Anything refused by the page's own policy; a refusal of a door, which
    // the browser notes too, is an answer the page shows.
    else if (of.method === "Log.entryAdded" && of.params.entry.level === "error" && of.params.entry.source !== "network") faults.push(of.params.entry.text);
  };
  const tell = async (method, params = {}) => {
    const id = ++asked;
    const of = await new Promise((done) => {
      if (ended) return done({ error: { message: ended } });
      waiting.set(id, done);
      socket.send(JSON.stringify({ id, method, params }));
    });
    waiting.delete(id);
    if (of.error) throw new Error(`${method}: ${of.error.message}`);
    return of.result;
  };
  for (const part of ["Page", "Runtime", "Log", "WebAuthn"]) await tell(`${part}.enable`);

  const js = async (expression) => {
    const { result, exceptionDetails: broken } = await tell("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
    if (broken) throw new Error(`${expression}: ${broken.exception?.description ?? broken.text}`);
    return result.value;
  };
  /** The page's words, as one sees them, on one line. */
  const text = async () => (await js("document.body?.innerText ?? ''")).replace(/\s*\n\s*/g, " / ");
  const see = (words) =>
    until(
      async () => {
        const all = await text();
        return all.includes(words) && all;
      },
      async () => `not seen: "${words}", at ${await js("location.href.split('#')[0]")}, which says: ${await text()}`,
    );
  const click = async (selector) => {
    await there(selector);
    await js(`void setTimeout(() => document.querySelector(${JSON.stringify(selector)}).click())`);
  };
  /** The one shown and not held back, whose words begin so. */
  const press = (words) =>
    until(
      () =>
        js(`(() => {
          const of = [...document.querySelectorAll("a, button, summary")];
          const it = of.find((e) => e.innerText.trim().startsWith(${JSON.stringify(words)}) && e.checkVisibility() && !e.disabled && e.ariaDisabled !== "true");
          // Once this has answered, for it may lead to another page.
          if (it) setTimeout(() => it.click());
          return it !== undefined;
        })()`),
      async () => `nothing to press: "${words}", in: ${await text()}`,
    );
  const key = async (name, times = 1) => {
    const of = { key: name, code: name, windowsVirtualKeyCode: KEYS[name], ...(name === "Enter" && { text: "\r" }) };
    for (let n = 0; n < times; n++) {
      await tell("Input.dispatchKeyEvent", { type: "keyDown", ...of });
      await tell("Input.dispatchKeyEvent", { type: "keyUp", ...of });
    }
  };
  const there = (selector) => until(() => js(`document.querySelector(${JSON.stringify(selector)}) !== null`), async () => `not there: ${selector}, in: ${await text()}`);

  return {
    faults,
    js,
    text,
    see,
    press,
    click,
    key,
    there,
    /** Always a page loaded anew, also where only what follows the `#` is
     *  another. */
    go: async (path) => {
      await tell("Page.navigate", { url: "about:blank" });
      await tell("Page.navigate", { url: new URL(path, site()).href });
    },
    /** Runs in every page before its own code, until it is let go. */
    before: async (script) => {
      const { identifier } = await tell("Page.addScriptToEvaluateOnNewDocument", { source: script });
      return () => tell("Page.removeScriptToEvaluateOnNewDocument", { identifier });
    },
    /** Types into a field, as a person does, in place of what stood there. */
    type: async (selector, words) => {
      await there(selector);
      await js(`((field) => (field.focus(), field.select()))(document.querySelector(${JSON.stringify(selector)}))`);
      await tell("Input.insertText", { text: words });
    },
    /** What is seen, as a PNG: to look at by eye, never compared. */
    picture: async () => Buffer.from((await tell("Page.captureScreenshot", { captureBeyondViewport: true })).data, "base64"),
    /** What has the focus, by its words. */
    focused: () => js("document.activeElement.innerText ?? ''"),
    /** The width of a phone and dark colours, or a desk again. */
    phone: async (on) => {
      await tell("Emulation.setEmulatedMedia", { features: on ? [{ name: "prefers-color-scheme", value: "dark" }] : [] });
      if (on) await tell("Emulation.setDeviceMetricsOverride", { width: 360, height: 740, deviceScaleFactor: 2, mobile: true });
      else await tell("Emulation.clearDeviceMetricsOverride");
    },
    /** A place that keeps passkeys: `usb`, `nfc`, `ble`, or `internal`. */
    device: async (transport) => {
      const options = { protocol: "ctap2", transport, hasResidentKey: true, hasUserVerification: true, isUserVerified: true, automaticPresenceSimulation: true };
      const { authenticatorId } = await tell("WebAuthn.addVirtualAuthenticator", { options });
      return {
        /** Whether it answers when the browser asks for a touch. */
        answers: (enabled) => tell("WebAuthn.setAutomaticPresenceSimulation", { authenticatorId, enabled }),
        keeps: async () => (await tell("WebAuthn.getCredentials", { authenticatorId })).credentials,
      };
    },
    close: async () => {
      const ended = new Promise((done) => child.once("exit", done));
      child.kill();
      await ended;
      rmSync(profile, { recursive: true, force: true, maxRetries: 5 });
    },
  };
}
