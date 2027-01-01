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
const barCard = byId("barCard");
const barLayoutName = byId("barLayoutName");
const barDragHandle = byId("barDragHandle");
const barLanguage = byId("barLanguage");
const barCaretMenu = byId("barCaretMenu");
const barMic = byId("barMic");
const barVoiceStatus = byId("barVoiceStatus");
const barContext = byId("barContext");
const barSettings = byId("barSettings");
const barPower = byId("barPower");
const BAR_EXPAND_DELAY = 100;
const BAR_COLLAPSE_DELAY = 220;
const BAR_CARD_ANIMATION_MS = 480;
let settings = {
    theme: "dark",
    suggestionLanguage: "auto",
    bengaliInput: "phonetic",
};
let voiceActive = false;
let voiceStatusTimer = 0;
let lastAssistContext = null;
let physicalPreview = "";
let barExpanded = false;
let pointerInside = false;
let selectOpen = false;
let draggingBar = false;
let userInteracted = false;
let expandTimer = 0;
let collapseTimer = 0;
let nativeCollapseTimer = 0;
let barNativeExpanded = false;
let lastBarStateToggleAt = 0;
let caretMenuVisible = false;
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
    if (value.suggestionLanguage !== "bengali")
        return value.suggestionLanguage;
    const scheme = value.bengaliInput === "unibijoy" || value.bengaliInput === "unibijoy_old"
        ? value.bengaliInput
        : "phonetic";
    return `bengali:${scheme}`;
}
function syncLayoutLabel() {
    const option = barLanguage.selectedOptions[0];
    const label = option?.textContent?.trim() || "Auto";
    barLayoutName.textContent = label;
    barCard.setAttribute("aria-label", `Lekhok floating bar — ${label}`);
}
function syncLanguagePicker() {
    barLanguage.value = barLanguageValue(settings);
    syncLayoutLabel();
}
function applyNormalizedLanguage(value) {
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
        syncLanguagePicker();
    }
    catch {
        /* keep cached defaults if settings are unavailable */
    }
}
function showVoiceStatus(message, error = false) {
    window.clearTimeout(voiceStatusTimer);
    barVoiceStatus.textContent = message;
    barVoiceStatus.title = message;
    barVoiceStatus.hidden = message.length === 0;
    barVoiceStatus.classList.toggle("error", error);
    barVoiceStatus.classList.toggle("listening", !error && message.length > 0);
    if (message && !error) {
        voiceStatusTimer = window.setTimeout(() => {
            if (!voiceActive) {
                barVoiceStatus.hidden = true;
                barVoiceStatus.textContent = "";
                barVoiceStatus.title = "";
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
        const [status, visible] = await Promise.all([
            call("status"),
            call("desktop_caret_menu_visible"),
        ]);
        barPower.classList.toggle("paused", Boolean(status.paused));
        barPower.title = status.paused
            ? "Lekhok is paused — click to hide, right-click to quit"
            : "Hide to tray; right-click to quit";
        updateCaretMenuState(Boolean(visible));
    }
    catch {
        /* keep the last state */
    }
}
function updateCaretMenuState(visible) {
    caretMenuVisible = visible;
    barCaretMenu.classList.toggle("active", visible);
    barCaretMenu.setAttribute("aria-pressed", visible ? "true" : "false");
    const label = visible
        ? "Close caret action panel"
        : "Toggle caret action panel";
    barCaretMenu.title = label;
    barCaretMenu.setAttribute("aria-label", label);
}
function invokeBarExpanded(expanded) {
    if (!bridge)
        return;
    void call("desktop_set_bar_expanded", { expanded }).catch(() => undefined);
}
function applyBarExpanded(expanded, notifyHost = true) {
    window.clearTimeout(expandTimer);
    expandTimer = 0;
    window.clearTimeout(collapseTimer);
    collapseTimer = 0;
    window.clearTimeout(nativeCollapseTimer);
    nativeCollapseTimer = 0;
    const hasClass = document.body.classList.contains("bar-expanded");
    if (barExpanded !== expanded || hasClass !== expanded) {
        barExpanded = expanded;
        lastBarStateToggleAt = performance.now();
        document.body.classList.toggle("bar-expanded", expanded);
        barCard.setAttribute("aria-expanded", expanded ? "true" : "false");
    }
    else {
        barExpanded = expanded;
    }
    if (!notifyHost) {
        document.body.classList.add("bar-resetting");
        barExpanded = false;
        barNativeExpanded = false;
        document.body.classList.remove("bar-expanded");
        barCard.setAttribute("aria-expanded", "false");
        window.requestAnimationFrame(() => {
            window.requestAnimationFrame(() => {
                document.body.classList.remove("bar-resetting");
            });
        });
        return;
    }
    if (expanded) {
        if (!barNativeExpanded) {
            barNativeExpanded = true;
            invokeBarExpanded(true);
        }
        return;
    }
    if (!barNativeExpanded)
        return;
    // Let the CSS card and its content finish shrinking together at the same
    // screen position; the transparent window only shrinks once nothing is
    // painted outside the pill, so the native resize is invisible.
    const reducedMotion = typeof window.matchMedia === "function" &&
        window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    nativeCollapseTimer = window.setTimeout(finishNativeCollapse, reducedMotion ? 0 : BAR_CARD_ANIMATION_MS);
}
function finishNativeCollapse() {
    if (barExpanded || !barNativeExpanded)
        return;
    window.clearTimeout(nativeCollapseTimer);
    nativeCollapseTimer = 0;
    barNativeExpanded = false;
    invokeBarExpanded(false);
}
function shouldKeepExpanded() {
    return pointerInside || draggingBar || selectOpen;
}
function scheduleExpand() {
    if (barExpanded || expandTimer)
        return;
    window.clearTimeout(collapseTimer);
    collapseTimer = 0;
    expandTimer = window.setTimeout(() => {
        expandTimer = 0;
        if (shouldKeepExpanded())
            applyBarExpanded(true);
    }, BAR_EXPAND_DELAY);
}
function scheduleCollapse() {
    window.clearTimeout(expandTimer);
    expandTimer = 0;
    if (!barExpanded)
        return;
    window.clearTimeout(collapseTimer);
    const attempt = () => {
        collapseTimer = 0;
        if (shouldKeepExpanded())
            return;
        const sinceToggle = performance.now() - lastBarStateToggleAt;
        if (sinceToggle < 320) {
            collapseTimer = window.setTimeout(attempt, 320 - sinceToggle);
            return;
        }
        applyBarExpanded(false);
    };
    collapseTimer = window.setTimeout(attempt, BAR_COLLAPSE_DELAY);
}
function pointerEntered() {
    userInteracted = true;
    pointerInside = true;
    window.clearTimeout(collapseTimer);
    collapseTimer = 0;
    scheduleExpand();
}
function pointerLeft() {
    pointerInside = false;
    scheduleCollapse();
}
function wireDragHandles() {
    document.querySelectorAll("[data-drag-handle]").forEach((handle) => {
        handle.addEventListener("pointerdown", (event) => {
            if (event.button !== 0)
                return;
            const target = event.target;
            const dragButton = Boolean(target.closest("#barDragHandle"));
            if (!dragButton &&
                target.closest("button, select, input, textarea, a")) {
                return;
            }
            if (!bridge)
                return;
            event.stopPropagation();
            if (dragButton)
                event.preventDefault();
            userInteracted = true;
            draggingBar = true;
            pointerInside = true;
            applyBarExpanded(true);
            void bridge.core
                .invoke("desktop_start_drag")
                .catch(() => undefined)
                .finally(() => {
                draggingBar = false;
                pointerInside = barCard.matches(":hover");
                if (!pointerInside)
                    scheduleCollapse();
            });
        });
    });
    barDragHandle.addEventListener("keydown", (event) => {
        if (event.key === "Escape") {
            barDragHandle.blur();
            applyBarExpanded(false);
        }
    });
}
function wireEvents() {
    wireDragHandles();
    document.documentElement.addEventListener("pointerenter", pointerEntered);
    document.documentElement.addEventListener("pointerleave", pointerLeft);
    document.addEventListener("pointermove", pointerEntered);
    barCard.addEventListener("pointerenter", pointerEntered);
    barCard.addEventListener("pointerleave", pointerLeft);
    barCard.addEventListener("transitionend", (event) => {
        if (event.target === barCard &&
            event.propertyName === "width" &&
            !barExpanded) {
            finishNativeCollapse();
        }
    });
    barCard.addEventListener("pointerdown", () => {
        userInteracted = true;
        if (!barExpanded) {
            pointerInside = true;
            applyBarExpanded(true);
        }
    });
    document.addEventListener("keydown", () => {
        userInteracted = true;
    }, { capture: true });
    barCard.addEventListener("focusin", () => {
        if (!userInteracted) {
            document.activeElement?.blur();
            return;
        }
        applyBarExpanded(true);
    });
    barCard.addEventListener("focusout", () => {
        window.setTimeout(() => {
            if (!barCard.contains(document.activeElement))
                scheduleCollapse();
        }, 0);
    });
    barCard.addEventListener("click", (event) => {
        const target = event.target;
        const button = target.closest("button");
        if (button && event instanceof MouseEvent && event.detail > 0) {
            window.setTimeout(() => button.blur(), 0);
        }
    });
    document.addEventListener("keydown", (event) => {
        if (event.key === "Escape" && barExpanded) {
            document.activeElement?.blur();
            applyBarExpanded(false);
        }
    });
    barCaretMenu.addEventListener("click", () => {
        if (!bridge)
            return;
        void call("desktop_toggle_caret_menu")
            .then((visible) => updateCaretMenuState(Boolean(visible)))
            .catch(() => updateCaretMenuState(caretMenuVisible));
    });
    barSettings.addEventListener("click", () => {
        if (!bridge)
            return;
        void call("desktop_open_settings", { section: "appearance" }).catch(() => undefined);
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
    barLanguage.addEventListener("pointerdown", () => {
        selectOpen = true;
        pointerInside = true;
        window.clearTimeout(collapseTimer);
        collapseTimer = 0;
        applyBarExpanded(true);
    });
    barLanguage.addEventListener("focus", () => {
        if (!userInteracted) {
            barLanguage.blur();
            return;
        }
        selectOpen = true;
        applyBarExpanded(true);
    });
    barLanguage.addEventListener("blur", () => {
        selectOpen = false;
        scheduleCollapse();
    });
    barLanguage.addEventListener("change", () => {
        if (!bridge)
            return;
        selectOpen = false;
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
            barLanguage.blur();
            scheduleCollapse();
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
        await event.listen("lekhok-bar-shown", () => {
            pointerInside = false;
            selectOpen = false;
            draggingBar = false;
            userInteracted = false;
            document.activeElement?.blur();
            applyBarExpanded(false, false);
            syncLayoutLabel();
        });
        await event.listen("lekhok-caret-menu-visibility", (message) => {
            if (typeof message.payload === "boolean") {
                updateCaretMenuState(message.payload);
            }
        });
    }
    catch {
        /* older shell without events */
    }
}
async function init() {
    readCachedTheme();
    document.body.classList.remove("bar-expanded");
    barCard.setAttribute("aria-expanded", "false");
    wireEvents();
    renderAssistContext(null);
    syncLayoutLabel();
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
