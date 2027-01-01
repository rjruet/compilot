export {};

type WritingLanguage = "auto" | "english" | "bengali";
type BengaliInput = "phonetic" | "unibijoy" | "unibijoy_old";

interface DesktopSettings {
  theme: string;
  suggestionLanguage: WritingLanguage;
  bengaliInput: BengaliInput;
  autoLayout?: boolean;
}
interface StatusView {
  paused: boolean;
}
interface VoiceStateEvent {
  payload: {
    state: string;
    message?: string;
  };
}
interface AssistContext {
  appName: string;
  mode: string;
  support: string;
}
interface TauriBridge {
  core: {
    invoke<T>(command: string, args?: Record<string, unknown>): Promise<T>;
  };
  event?: {
    listen<T>(
      event: string,
      handler: (message: { payload: T }) => void,
    ): Promise<() => void>;
  };
}

const THEME_KEY = "lekhok-theme";
const KNOWN_THEMES = new Set([
  "dark",
  "light",
  "colorful",
  "midnight",
  "emerald",
  "sunrise",
]);
const bridge = (window as unknown as { __TAURI__?: TauriBridge }).__TAURI__;

function byId<T extends HTMLElement>(id: string): T {
  const found = document.getElementById(id);
  if (!found) throw new Error(`Missing element #${id}`);
  return found as T;
}

const barLanguage = byId<HTMLSelectElement>("barLanguage");
const barKeyboard = byId<HTMLButtonElement>("barKeyboard");
const barMic = byId<HTMLButtonElement>("barMic");
const barVoiceStatus = byId<HTMLSpanElement>("barVoiceStatus");
const barContext = byId<HTMLDivElement>("barContext");
const barPower = byId<HTMLButtonElement>("barPower");

let settings: DesktopSettings = {
  theme: "dark",
  suggestionLanguage: "auto",
  bengaliInput: "phonetic",
  autoLayout: false,
};
let voiceActive = false;
let voiceStatusTimer = 0;
let lastAssistContext: AssistContext | null = null;
let physicalPreview = "";

function applyTheme(theme: string): void {
  if (!KNOWN_THEMES.has(theme)) return;
  document.documentElement.dataset.theme = theme;
  settings.theme = theme;
  try {
    localStorage.setItem(THEME_KEY, theme);
  } catch {
    /* private mode */
  }
}

function readCachedTheme(): void {
  try {
    const stored = localStorage.getItem(THEME_KEY);
    if (stored && KNOWN_THEMES.has(stored)) {
      document.documentElement.dataset.theme = stored;
    }
  } catch {
    /* private mode */
  }
}

function barLanguageValue(value: DesktopSettings): string {
  if (value.autoLayout) return "auto-layout";
  if (value.suggestionLanguage !== "bengali") return value.suggestionLanguage;
  const scheme =
    value.bengaliInput === "unibijoy" || value.bengaliInput === "unibijoy_old"
      ? value.bengaliInput
      : "phonetic";
  return `bengali:${scheme}`;
}

function syncLanguagePicker(): void {
  barLanguage.value = barLanguageValue(settings);
}

function applyNormalizedLanguage(value: string): void {
  if (value === "auto-layout") {
    settings.autoLayout = true;
    settings.suggestionLanguage = "auto";
    syncLanguagePicker();
    return;
  }
  settings.autoLayout = false;
  if (value.startsWith("bengali:")) {
    const scheme = value.slice("bengali:".length);
    settings.suggestionLanguage = "bengali";
    if (
      scheme === "phonetic" ||
      scheme === "unibijoy" ||
      scheme === "unibijoy_old"
    ) {
      settings.bengaliInput = scheme;
    }
  } else {
    settings.suggestionLanguage =
      value === "english" ? "english" : "auto";
  }
  syncLanguagePicker();
}

async function call<T>(
  command: string,
  args?: Record<string, unknown>,
): Promise<T> {
  if (!bridge) throw new Error("Lekhok Floating Bar needs the desktop app.");
  return bridge.core.invoke<T>(command, args);
}

async function loadSettings(): Promise<void> {
  if (!bridge) return;
  try {
    const loaded = await call<DesktopSettings>("desktop_get_settings");
    if (typeof loaded.theme === "string") applyTheme(loaded.theme);
    if (
      loaded.suggestionLanguage === "auto" ||
      loaded.suggestionLanguage === "english" ||
      loaded.suggestionLanguage === "bengali"
    ) {
      settings.suggestionLanguage = loaded.suggestionLanguage;
    }
    if (
      loaded.bengaliInput === "phonetic" ||
      loaded.bengaliInput === "unibijoy" ||
      loaded.bengaliInput === "unibijoy_old"
    ) {
      settings.bengaliInput = loaded.bengaliInput;
    }
    settings.autoLayout = Boolean(loaded.autoLayout);
    syncLanguagePicker();
  } catch {
    /* keep cached defaults if settings are unavailable */
  }
}

function showVoiceStatus(message: string, error = false): void {
  window.clearTimeout(voiceStatusTimer);
  barVoiceStatus.textContent = message;
  barVoiceStatus.hidden = message.length === 0;
  barVoiceStatus.classList.toggle("error", error);
  barVoiceStatus.classList.toggle("listening", !error && message.length > 0);
  if (message && !error) {
    voiceStatusTimer = window.setTimeout(() => {
      if (!voiceActive) {
        barVoiceStatus.hidden = true;
        barVoiceStatus.textContent = "";
      }
    }, 6000);
  }
}

function setVoiceActive(active: boolean): void {
  voiceActive = active;
  barMic.classList.toggle("recording", active);
  barMic.setAttribute("aria-pressed", active ? "true" : "false");
  barMic.title = active ? "Stop voice writing" : "Dictate in English or বাংলা";
}

function stopVoice(): void {
  if (!voiceActive) return;
  setVoiceActive(false);
  showVoiceStatus("", false);
  if (bridge) {
    void bridge.core.invoke("desktop_voice_stop").catch(() => undefined);
  }
}

function renderPhysicalPreview(preview: string, board = ""): void {
  physicalPreview = preview;
  if (preview) {
    const shown = board ? `${board} · ${preview}` : preview;
    barContext.textContent = shown;
    barContext.dataset.state = "active";
    barContext.title = `Physical typing: ${shown}`;
    return;
  }
  renderAssistContext(lastAssistContext);
}

function renderAssistContext(
  context: AssistContext | null | undefined,
): void {
  lastAssistContext = context ?? null;
  if (physicalPreview) return;
  const textValue = (value: unknown): string =>
    typeof value === "string" ? value.trim() : "";
  const appName = textValue(context?.appName);
  const mode = textValue(context?.mode);
  const support = textValue(context?.support);

  let text = "On-device · private";
  let state: "active" | "off" | "neutral" = "neutral";
  if (appName) {
    text = [appName, mode, support].filter(Boolean).join(" · ");
    state = /off|blocked|paused|unsupported/i.test(support) ? "off" : "active";
  } else if (support) {
    text = support;
    state = /off|blocked|paused|unsupported/i.test(support) ? "off" : "neutral";
  }
  barContext.textContent = text;
  barContext.dataset.state = state;
  barContext.title = text;
}

async function loadAssistContext(): Promise<void> {
  if (!bridge) {
    renderAssistContext(null);
    return;
  }
  try {
    renderAssistContext(
      await call<AssistContext | null>("assist_current_context"),
    );
  } catch {
    renderAssistContext(null);
  }
}

async function updateStatus(): Promise<void> {
  if (!bridge) return;
  try {
    const status = await call<StatusView>("status");
    barPower.classList.toggle("paused", Boolean(status.paused));
    barPower.title = status.paused
      ? "Lekhok is paused — click to hide, right-click to quit"
      : "Hide to tray; right-click to quit";
  } catch {
    /* keep the last state */
  }
}

function wireDragHandles(): void {
  document.querySelectorAll<HTMLElement>("[data-drag-handle]").forEach((handle) => {
    handle.addEventListener("pointerdown", (event) => {
      if (event.button !== 0) return;
      const target = event.target as HTMLElement;
      if (target.closest("button, select, input, textarea, a")) return;
      if (!bridge) return;
      void bridge.core.invoke("desktop_start_drag").catch(() => undefined);
    });
  });
}

function wireEvents(): void {
  wireDragHandles();
  barKeyboard.addEventListener("click", () => {
    if (!bridge) return;
    void bridge.core.invoke("keyboard_open").catch(() => undefined);
  });
  barPower.addEventListener("click", () => {
    stopVoice();
    if (!bridge) return;
    void bridge.core
      .invoke("desktop_set_window_mode", { mode: "tray" })
      .catch(() => undefined);
  });
  barPower.addEventListener("contextmenu", (event) => {
    event.preventDefault();
    if (!bridge) return;
    void bridge.core.invoke("desktop_quit").catch(() => undefined);
  });
  barMic.addEventListener("click", () => {
    if (voiceActive) {
      stopVoice();
      return;
    }
    if (!bridge) {
      showVoiceStatus("Voice writing needs the desktop app.", true);
      return;
    }
    void call<string>("desktop_voice_start", {
      language: settings.suggestionLanguage,
    })
      .then(() => showVoiceStatus("Starting the microphone…", false))
      .catch((error) => showVoiceStatus(String(error), true));
  });
  barLanguage.addEventListener("change", () => {
    if (!bridge) return;
    const value = barLanguage.value;
    barLanguage.disabled = true;
    void call<string>("desktop_set_bar_language", { value })
      .then((normalized) => {
        if (typeof normalized === "string") {
          applyNormalizedLanguage(normalized);
        } else {
          void loadSettings();
        }
      })
      .catch(() => {
        void loadSettings();
      })
      .finally(() => {
        barLanguage.disabled = false;
      });
  });
}

async function wireTauriEvents(): Promise<void> {
  const event = bridge?.event;
  if (!event) return;
  try {
    await event.listen<string>("lekhok-theme", (message) => {
      if (typeof message.payload === "string") applyTheme(message.payload);
    });
    await event.listen<string>("lekhok-language", (message) => {
      const next =
        message.payload === "english" || message.payload === "bengali"
          ? message.payload
          : "auto";
      settings.suggestionLanguage = next;
      syncLanguagePicker();
    });
    await event.listen<string>("lekhok-bengali-layout", (message) => {
      if (
        message.payload !== "phonetic" &&
        message.payload !== "unibijoy" &&
        message.payload !== "unibijoy_old"
      ) {
        return;
      }
      settings.suggestionLanguage = "bengali";
      settings.bengaliInput = message.payload;
      syncLanguagePicker();
    });
    await event.listen<boolean>("lekhok-auto-layout", (message) => {
      settings.autoLayout = Boolean(message.payload);
      syncLanguagePicker();
    });
    await event.listen<AssistContext | null>(
      "lekhok-assist-context",
      (message) => {
        renderAssistContext(message.payload);
      },
    );
    await event.listen<{ preview?: string; board?: string }>(
      "lekhok-keyboard-physical",
      (message) => {
        if (typeof message.payload?.preview === "string") {
          renderPhysicalPreview(
            message.payload.preview,
            typeof message.payload.board === "string"
              ? message.payload.board
              : "",
          );
        }
      },
    );
    await event.listen<VoiceStateEvent["payload"]>(
      "lekhok-voice-state",
      (message) => {
        const { state, message: text } = message.payload;
        if (state === "inserted") return;
        if (state === "error") {
          setVoiceActive(false);
          showVoiceStatus(text || "Voice writing stopped.", true);
          return;
        }
        const listening = state === "listening";
        setVoiceActive(listening);
        if (listening) {
          showVoiceStatus(text || "Listening…", false);
        } else {
          showVoiceStatus("", false);
        }
      },
    );
    await event.listen("lekhok-refresh", () => {
      void updateStatus();
    });
  } catch {
    /* older shell without events */
  }
}

async function init(): Promise<void> {
  readCachedTheme();
  wireEvents();
  renderAssistContext(null);
  if (!bridge) return;
  await loadSettings();
  void loadAssistContext();
  await updateStatus();
  await wireTauriEvents();
  window.setInterval(() => {
    void updateStatus();
  }, 2000);
}

void init();
