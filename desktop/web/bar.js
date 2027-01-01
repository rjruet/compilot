const THEME_KEY = "lekhok-theme";
const KNOWN_THEMES = new Set([
    "dark",
    "light",
    "colorful",
    "midnight",
    "emerald",
    "sunrise",
]);
const bridge = window.__TAURI__;
function byId(id) {
    const found = document.getElementById(id);
    if (!found)
        throw new Error(`Missing element #${id}`);
    return found;
}
const barLanguage = byId("barLanguage");
const barKeyboard = byId("barKeyboard");
const barMic = byId("barMic");
const barVoiceStatus = byId("barVoiceStatus");
const barContext = byId("barContext");
const barPower = byId("barPower");
let settings = {
    theme: "dark",
    suggestionLanguage: "auto",
    bengaliInput: "phonetic",
    autoLayout: false,
};
let voiceActive = false;
let voiceStatusTimer = 0;
let lastAssistContext = null;
let physicalPreview = "";
function applyTheme(theme) {
    if (!KNOWN_THEMES.has(theme))
        return;
    document.documentElement.dataset.theme = theme;
    settings.theme = theme;
    try {
        localStorage.setItem(THEME_KEY, theme);
    }
    catch {
        /* private mode */
    }
}
function readCachedTheme() {
    try {
        const stored = localStorage.getItem(THEME_KEY);
        if (stored && KNOWN_THEMES.has(stored)) {
            document.documentElement.dataset.theme = stored;
        }
    }
    catch {
        /* private mode */
    }
}
function barLanguageValue(value) {
    if (value.autoLayout)
        return "auto-layout";
    if (value.suggestionLanguage !== "bengali")
        return value.suggestionLanguage;
    const scheme = value.bengaliInput === "unibijoy" || value.bengaliInput === "unibijoy_old"
        ? value.bengaliInput
        : "phonetic";
    return `bengali:${scheme}`;
}
function syncLanguagePicker() {
    barLanguage.value = barLanguageValue(settings);
}
function applyNormalizedLanguage(value) {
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
        if (scheme === "phonetic" ||
            scheme === "unibijoy" ||
            scheme === "unibijoy_old") {
            settings.bengaliInput = scheme;
        }
    }
    else {
        settings.suggestionLanguage =
            value === "english" ? "english" : "auto";
    }
    syncLanguagePicker();
}
async function call(command, args) {
    if (!bridge)
        throw new Error("Lekhok Floating Bar needs the desktop app.");
    return bridge.core.invoke(command, args);
}
async function loadSettings() {
    if (!bridge)
        return;
    try {
        const loaded = await call("desktop_get_settings");
        if (typeof loaded.theme === "string")
            applyTheme(loaded.theme);
        if (loaded.suggestionLanguage === "auto" ||
            loaded.suggestionLanguage === "english" ||
            loaded.suggestionLanguage === "bengali") {
            settings.suggestionLanguage = loaded.suggestionLanguage;
        }
        if (loaded.bengaliInput === "phonetic" ||
            loaded.bengaliInput === "unibijoy" ||
            loaded.bengaliInput === "unibijoy_old") {
            settings.bengaliInput = loaded.bengaliInput;
        }
        settings.autoLayout = Boolean(loaded.autoLayout);
        syncLanguagePicker();
    }
    catch {
        /* keep cached defaults if settings are unavailable */
    }
}
function showVoiceStatus(message, error = false) {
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
function setVoiceActive(active) {
    voiceActive = active;
    barMic.classList.toggle("recording", active);
    barMic.setAttribute("aria-pressed", active ? "true" : "false");
    barMic.title = active ? "Stop voice writing" : "Dictate in English or বাংলা";
}
function stopVoice() {
    if (!voiceActive)
        return;
    setVoiceActive(false);
    showVoiceStatus("", false);
    if (bridge) {
        void bridge.core.invoke("desktop_voice_stop").catch(() => undefined);
    }
}
function renderPhysicalPreview(preview, board = "") {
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
function renderAssistContext(context) {
    lastAssistContext = context ?? null;
    if (physicalPreview)
        return;
    const textValue = (value) => typeof value === "string" ? value.trim() : "";
    const appName = textValue(context?.appName);
    const mode = textValue(context?.mode);
    const support = textValue(context?.support);
    let text = "On-device · private";
    let state = "neutral";
    if (appName) {
        text = [appName, mode, support].filter(Boolean).join(" · ");
        state = /off|blocked|paused|unsupported/i.test(support) ? "off" : "active";
    }
    else if (support) {
        text = support;
        state = /off|blocked|paused|unsupported/i.test(support) ? "off" : "neutral";
    }
    barContext.textContent = text;
    barContext.dataset.state = state;
    barContext.title = text;
}
async function loadAssistContext() {
    if (!bridge) {
        renderAssistContext(null);
        return;
    }
    try {
        renderAssistContext(await call("assist_current_context"));
    }
    catch {
        renderAssistContext(null);
    }
}
async function updateStatus() {
    if (!bridge)
        return;
    try {
        const status = await call("status");
        barPower.classList.toggle("paused", Boolean(status.paused));
        barPower.title = status.paused
            ? "Lekhok is paused — click to hide, right-click to quit"
            : "Hide to tray; right-click to quit";
    }
    catch {
        /* keep the last state */
    }
}
function wireDragHandles() {
    document.querySelectorAll("[data-drag-handle]").forEach((handle) => {
        handle.addEventListener("pointerdown", (event) => {
            if (event.button !== 0)
                return;
            const target = event.target;
            if (target.closest("button, select, input, textarea, a"))
                return;
            if (!bridge)
                return;
            void bridge.core.invoke("desktop_start_drag").catch(() => undefined);
        });
    });
}
function wireEvents() {
    wireDragHandles();
    barKeyboard.addEventListener("click", () => {
        if (!bridge)
            return;
        void bridge.core.invoke("keyboard_open").catch(() => undefined);
    });
    barPower.addEventListener("click", () => {
        stopVoice();
        if (!bridge)
            return;
        void bridge.core
            .invoke("desktop_set_window_mode", { mode: "tray" })
            .catch(() => undefined);
    });
    barPower.addEventListener("contextmenu", (event) => {
        event.preventDefault();
        if (!bridge)
            return;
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
        void call("desktop_voice_start", {
            language: settings.suggestionLanguage,
        })
            .then(() => showVoiceStatus("Starting the microphone…", false))
            .catch((error) => showVoiceStatus(String(error), true));
    });
    barLanguage.addEventListener("change", () => {
        if (!bridge)
            return;
        const value = barLanguage.value;
        barLanguage.disabled = true;
        void call("desktop_set_bar_language", { value })
            .then((normalized) => {
            if (typeof normalized === "string") {
                applyNormalizedLanguage(normalized);
            }
            else {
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
async function wireTauriEvents() {
    const event = bridge?.event;
    if (!event)
        return;
    try {
        await event.listen("lekhok-theme", (message) => {
            if (typeof message.payload === "string")
                applyTheme(message.payload);
        });
        await event.listen("lekhok-language", (message) => {
            const next = message.payload === "english" || message.payload === "bengali"
                ? message.payload
                : "auto";
            settings.suggestionLanguage = next;
            syncLanguagePicker();
        });
        await event.listen("lekhok-bengali-layout", (message) => {
            if (message.payload !== "phonetic" &&
                message.payload !== "unibijoy" &&
                message.payload !== "unibijoy_old") {
                return;
            }
            settings.suggestionLanguage = "bengali";
            settings.bengaliInput = message.payload;
            syncLanguagePicker();
        });
        await event.listen("lekhok-auto-layout", (message) => {
            settings.autoLayout = Boolean(message.payload);
            syncLanguagePicker();
        });
        await event.listen("lekhok-assist-context", (message) => {
            renderAssistContext(message.payload);
        });
        await event.listen("lekhok-keyboard-physical", (message) => {
            if (typeof message.payload?.preview === "string") {
                renderPhysicalPreview(message.payload.preview, typeof message.payload.board === "string"
                    ? message.payload.board
                    : "");
            }
        });
        await event.listen("lekhok-voice-state", (message) => {
            const { state, message: text } = message.payload;
            if (state === "inserted")
                return;
            if (state === "error") {
                setVoiceActive(false);
                showVoiceStatus(text || "Voice writing stopped.", true);
                return;
            }
            const listening = state === "listening";
            setVoiceActive(listening);
            if (listening) {
                showVoiceStatus(text || "Listening…", false);
            }
            else {
                showVoiceStatus("", false);
            }
        });
        await event.listen("lekhok-refresh", () => {
            void updateStatus();
        });
    }
    catch {
        /* older shell without events */
    }
}
async function init() {
    readCachedTheme();
    wireEvents();
    renderAssistContext(null);
    if (!bridge)
        return;
    await loadSettings();
    void loadAssistContext();
    await updateStatus();
    await wireTauriEvents();
    window.setInterval(() => {
        void updateStatus();
    }, 2000);
}
void init();
export {};
