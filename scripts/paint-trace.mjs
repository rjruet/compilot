// Capture a real keystroke→paint trace from the running Tauri app.
// Prerequisite: the app was launched with
//   WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222
// Usage: node scripts/paint-trace.mjs [phrase]
import os from "node:os";

const phrase = process.argv[2] ?? "I will get back to you shortly and send the report today.";

async function waitForTarget() {
  const deadline = Date.now() + 30_000;
  while (Date.now() < deadline) {
    try {
      const response = await fetch("http://127.0.0.1:9222/json");
      if (response.ok) {
        const targets = await response.json();
        const page = targets.find(
          (target) => target.type === "page" && target.title === "Lekhok",
        );
        if (page) return page;
      }
    } catch {
      // App not listening yet.
    }
    await new Promise((resolve) => setTimeout(resolve, 500));
  }
  throw new Error("No WebView2 debugging target on 127.0.0.1:9222");
}

const page = await waitForTarget();
const socket = new WebSocket(page.webSocketDebuggerUrl);
let sequence = 0;
const pending = new Map();

socket.addEventListener("message", (event) => {
  const message = JSON.parse(event.data);
  if (message.id && pending.has(message.id)) {
    const { resolve, reject } = pending.get(message.id);
    pending.delete(message.id);
    if (message.error) reject(new Error(JSON.stringify(message.error)));
    else resolve(message.result);
  }
});

await new Promise((resolve, reject) => {
  socket.addEventListener("open", resolve, { once: true });
  socket.addEventListener("error", reject, { once: true });
});

function send(method, params = {}) {
  const id = ++sequence;
  return new Promise((resolve, reject) => {
    pending.set(id, { resolve, reject });
    socket.send(JSON.stringify({ id, method, params }));
  });
}

async function evaluate(expression) {
  const result = await send("Runtime.evaluate", {
    expression,
    awaitPromise: true,
    returnByValue: true,
    userGesture: true,
  });
  if (result.exceptionDetails) {
    throw new Error(result.exceptionDetails.text ?? "Runtime.evaluate failed");
  }
  return result.result?.value;
}

await send("Runtime.enable");
await send("Page.enable");
await send("Page.reload", { ignoreCache: true });
await new Promise((resolve) => setTimeout(resolve, 1_500));

const focused = await evaluate(`(() => {
  const editor = document.getElementById("editor");
  if (!editor) return false;
  editor.value = "";
  editor.focus();
  editor.setSelectionRange(0, 0);
  editor.dispatchEvent(new Event("input", { bubbles: true }));
  return document.activeElement === editor;
})()`);
if (!focused) throw new Error("Editor did not take focus");

const keyCodeFor = (char) => {
  const upper = char.toUpperCase();
  if (upper >= "A" && upper <= "Z") return upper.charCodeAt(0);
  if (char === " ") return 32;
  if (char === ".") return 190;
  if (char === ",") return 188;
  if (char === "?") return 191;
  if (char === "!") return 49;
  return char.charCodeAt(0);
};

for (const char of phrase) {
  const key = char === " " ? " " : char;
  const code =
    char === " "
      ? "Space"
      : /[a-zA-Z]/.test(char)
        ? `Key${char.toUpperCase()}`
        : char === "."
          ? "Period"
          : char === ","
            ? "Comma"
            : "Unidentified";
  await send("Input.dispatchKeyEvent", {
    type: "keyDown",
    key,
    code,
    text: char,
    unmodifiedText: char,
    windowsVirtualKeyCode: keyCodeFor(char),
    nativeVirtualKeyCode: keyCodeFor(char),
  });
  await send("Input.dispatchKeyEvent", {
    type: "keyUp",
    key,
    code,
    windowsVirtualKeyCode: keyCodeFor(char),
    nativeVirtualKeyCode: keyCodeFor(char),
  });
  await new Promise((resolve) => setTimeout(resolve, 55));
}

// Let the 45 ms debounce and one animation frame complete.
await new Promise((resolve) => setTimeout(resolve, 500));
const metrics = await evaluate(`window.__TAURI__.core.invoke("paint_metrics")`);
console.log(
  JSON.stringify(
    {
      capturedAt: new Date().toISOString(),
      build: "tauri-dev-debug",
      surface: "editor-webview",
      host: {
        platform: os.platform(),
        release: os.release(),
        arch: os.arch(),
      },
      phrase,
      metrics,
    },
    null,
    2,
  ),
);
socket.close();
