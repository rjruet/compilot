"use strict";
const bridge = window.__TAURI__;
async function call(command, args) {
    if (!bridge) {
        throw new Error("Lekhok Keyboard needs the desktop app.");
    }
    return bridge.core.invoke(command, args);
}
const preview = document.getElementById("keyboardPreview");
const statusEl = document.getElementById("keyboardStatus");
const keysEl = document.getElementById("keyboardKeys");
const closeButton = document.getElementById("keyboardClose");
const layoutButtons = Array.from(document.querySelectorAll("[data-layout]"));
const ROWS = [
    ["`", "1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "="],
    ["q", "w", "e", "r", "t", "y", "u", "i", "o", "p", "[", "]", "\\"],
    ["a", "s", "d", "f", "g", "h", "j", "k", "l", ";", "'"],
    ["Shift", "z", "x", "c", "v", "b", "n", "m", ",", ".", "/", "Backspace"],
    ["AltGr", "Space", "Enter", "Tab"],
];
const SHIFT_MAP = {
    "`": "~", "1": "!", "2": "@", "3": "#", "4": "$", "5": "%", "6": "^",
    "7": "&", "8": "*", "9": "(", "0": ")", "-": "_", "=": "+", "[": "{",
    "]": "}", "\\": "|", ";": ":", "'": '"', ",": "<", ".": ">", "/": "?",
};
const SPECIAL_LABELS = {
    Shift: "Shift",
    AltGr: "AltGr",
    Space: "Space",
    Enter: "Enter",
    Tab: "Tab",
    Backspace: "\u232b",
};
let layout = "english";
let shift = false;
let altgr = false;
let latin = "";
let bijoyKeys = [];
let layoutRows = new Map();
let previewSeq = 0;
let incognito = false;
const keyButtons = new Map();
function layoutLabel(value) {
    switch (value) {
        case "english":
            return "English";
        case "avro":
            return "Avro";
        case "unibijoy":
            return "UniBijoy";
        case "unibijoy_old":
            return "UniBijoy Old";
    }
}
function readyStatus() {
    const privacy = incognito ? " \u00b7 Incognito (nothing saved)" : "";
    return `${layoutLabel(layout)} layout \u00b7 click a text app, then use these keys${privacy}.`;
}
function previewPlaceholder() {
    if (layout === "english")
        return "English keys type directly into the focused app";
    if (layout === "avro")
        return "Compose an Avro word\u2026";
    return "Compose a Bengali word\u2026";
}
function setStatus(message, error = false) {
    statusEl.textContent = message;
    statusEl.dataset.tone = error ? "error" : "";
}
function shiftedKey(key) {
    if (SHIFT_MAP[key])
        return SHIFT_MAP[key];
    return key.length === 1 ? key.toUpperCase() : key;
}
function isLayout(value) {
    return value === "english" || value === "avro" || value === "unibijoy" || value === "unibijoy_old";
}
function isBengaliLayout() {
    return layout === "unibijoy" || layout === "unibijoy_old";
}
function isOldLayout() {
    return layout === "unibijoy_old";
}
function updateLayoutButtons() {
    for (const button of layoutButtons) {
        button.setAttribute("aria-pressed", String(button.dataset.layout === layout));
    }
}
function updateKeyLabels() {
    for (const row of ROWS) {
        for (const key of row) {
            const button = keyButtons.get(key);
            if (!button)
                continue;
            const special = SPECIAL_LABELS[key];
            let label = special ?? key;
            if (!special) {
                const mapped = isBengaliLayout() ? layoutRows.get(key) : undefined;
                if (mapped) {
                    if (altgr && isOldLayout()) {
                        label = (shift ? mapped.altgrShift : mapped.altgr) || "\u2014";
                    }
                    else {
                        label = (shift ? mapped.shift : mapped.normal) || mapped.normal;
                    }
                }
                else {
                    label = shift ? shiftedKey(key) : key;
                }
            }
            button.textContent = label;
            const name = special ?? key;
            button.setAttribute("aria-label", label && label !== name ? `${name}, ${label}` : name);
            if (key === "Shift") {
                button.setAttribute("aria-pressed", String(shift));
            }
            if (key === "AltGr") {
                button.setAttribute("aria-pressed", String(altgr));
                button.hidden = !isOldLayout();
            }
        }
    }
}
function resetModifiers() {
    if (!shift && !altgr)
        return;
    shift = false;
    altgr = false;
    updateKeyLabels();
}
function clearBuffer() {
    previewSeq += 1;
    latin = "";
    bijoyKeys = [];
    shift = false;
    altgr = false;
    preview.textContent = "";
    preview.dataset.placeholder = previewPlaceholder();
    updateKeyLabels();
}
async function updatePreview() {
    const seq = ++previewSeq;
    preview.dataset.placeholder = previewPlaceholder();
    if (layout === "english") {
        preview.textContent = "";
        return;
    }
    try {
        if (layout === "avro") {
            const converted = latin
                ? await call("desktop_transliterate", { text: latin })
                : "";
            if (seq === previewSeq && layout === "avro")
                preview.textContent = converted;
            return;
        }
        const rendered = bijoyKeys.length
            ? await call("desktop_bengali_render", {
                keys: bijoyKeys,
                scheme: layout,
            })
            : "";
        if (seq === previewSeq) {
            preview.textContent = rendered;
        }
    }
    catch (error) {
        if (seq === previewSeq)
            setStatus(String(error), true);
    }
}
async function sendText(text) {
    if (!text)
        return true;
    try {
        await call("keyboard_insert_text", { text });
        setStatus(`${layoutLabel(layout)} layout \u00b7 typing to focused app`);
        return true;
    }
    catch (error) {
        setStatus(String(error), true);
        return false;
    }
}
async function sendKey(key) {
    try {
        await call("keyboard_insert_key", { key });
        return true;
    }
    catch (error) {
        setStatus(String(error), true);
        return false;
    }
}
async function commitDelimiter(delimiter) {
    if (layout === "english") {
        await sendText(delimiter);
        return;
    }
    if (layout === "avro") {
        if (!latin) {
            await sendText(delimiter);
            return;
        }
        try {
            const converted = await call("desktop_transliterate", { text: latin });
            if (await sendText(converted + delimiter)) {
                latin = "";
                await updatePreview();
            }
        }
        catch (error) {
            setStatus(String(error), true);
        }
        return;
    }
    if (!bijoyKeys.length) {
        await sendText(delimiter);
        return;
    }
    try {
        const rendered = await call("desktop_bengali_render", {
            keys: bijoyKeys,
            scheme: layout,
        });
        if (await sendText(rendered + delimiter)) {
            bijoyKeys = [];
            await updatePreview();
        }
    }
    catch (error) {
        setStatus(String(error), true);
    }
}
async function commitBuffer() {
    if (layout === "avro") {
        if (!latin)
            return true;
        try {
            const converted = await call("desktop_transliterate", { text: latin });
            if (!(await sendText(converted)))
                return false;
            latin = "";
            await updatePreview();
            return true;
        }
        catch (error) {
            setStatus(String(error), true);
            return false;
        }
    }
    if (isBengaliLayout()) {
        if (!bijoyKeys.length)
            return true;
        try {
            const rendered = await call("desktop_bengali_render", {
                keys: bijoyKeys,
                scheme: layout,
            });
            if (!(await sendText(rendered)))
                return false;
            bijoyKeys = [];
            await updatePreview();
            return true;
        }
        catch (error) {
            setStatus(String(error), true);
            return false;
        }
    }
    return true;
}
async function onBackspace() {
    if (layout === "english") {
        await sendKey("Backspace");
        return;
    }
    if (layout === "avro") {
        if (latin) {
            latin = latin.slice(0, -1);
            await updatePreview();
        }
        else {
            await sendKey("Backspace");
        }
        return;
    }
    if (bijoyKeys.length) {
        bijoyKeys.pop();
        await updatePreview();
    }
    else {
        await sendKey("Backspace");
    }
}
async function onKey(key) {
    void call("keyboard_physical_reset").catch(() => undefined);
    if (key === "Shift") {
        shift = !shift;
        updateKeyLabels();
        return;
    }
    if (key === "AltGr") {
        if (!isOldLayout())
            return;
        altgr = !altgr;
        updateKeyLabels();
        setStatus(altgr
            ? "AltGr on: independent vowels on a, s, d, f, x, c."
            : readyStatus());
        return;
    }
    if (key === "Backspace") {
        resetModifiers();
        await onBackspace();
        return;
    }
    if (key === "Space") {
        resetModifiers();
        await commitDelimiter(" ");
        return;
    }
    if (key === "Enter" || key === "Tab") {
        resetModifiers();
        if (await commitBuffer())
            await sendKey(key);
        return;
    }
    if (layout === "english") {
        const char = shift ? shiftedKey(key) : key;
        resetModifiers();
        await sendText(char);
        return;
    }
    if (layout === "avro") {
        const char = shift ? shiftedKey(key) : key;
        // Match the shared Avro word grammar: letters, digits, `+` hasant,
        // apostrophe, backtick controls, `:` visarga, `^` chandrabindu and `$`
        // taka stay in the word; other punctuation commits it.
        if (/^[A-Za-z0-9+'`:^$]$/.test(char)) {
            latin += char;
            resetModifiers();
            await updatePreview();
        }
        else {
            resetModifiers();
            await commitDelimiter(char);
        }
        return;
    }
    const mapped = layoutRows.get(key);
    const altgrActive = altgr && isOldLayout();
    const char = shift ? shiftedKey(key) : key;
    if (mapped) {
        const altgrLayer = shift ? mapped.altgrShift : mapped.altgr;
        if (altgrActive && !altgrLayer) {
            setStatus("AltGr layer is only on a, s, d, f, x and c (AltGr+Shift on s, d, f, x, c).", true);
            return;
        }
        bijoyKeys.push([key, shift, altgrActive]);
        resetModifiers();
        await updatePreview();
    }
    else {
        resetModifiers();
        await commitDelimiter(char);
    }
}
function buildKeys() {
    keysEl.replaceChildren();
    for (const row of ROWS) {
        const rowEl = document.createElement("div");
        rowEl.className = "keyboard-row";
        for (const key of row) {
            const button = document.createElement("button");
            button.type = "button";
            button.className = "keyboard-key";
            button.dataset.key = key;
            if (key === "Backspace" || key === "Shift" || key === "Enter" || key === "Tab" || key === "AltGr") {
                button.classList.add("wide");
            }
            if (key === "Space")
                button.classList.add("space");
            if (key === "Enter")
                button.classList.add("primary-key");
            button.addEventListener("click", () => {
                void onKey(key);
            });
            keyButtons.set(key, button);
            rowEl.append(button);
        }
        keysEl.append(rowEl);
    }
}
async function loadLayoutRows() {
    const target = layout;
    layoutRows.clear();
    if (!isBengaliLayout())
        return;
    try {
        const rows = await call("desktop_bengali_layout", { scheme: target });
        if (layout !== target)
            return;
        layoutRows = new Map(rows.map(([key, normal, shiftLabel, altgrLabel, altgrShiftLabel]) => [
            key,
            {
                normal,
                shift: shiftLabel,
                altgr: altgrLabel,
                altgrShift: altgrShiftLabel,
            },
        ]));
    }
    catch (error) {
        if (layout === target)
            setStatus(String(error), true);
    }
}
async function refreshSettings() {
    try {
        const settings = await call("desktop_get_settings");
        if (settings.theme) {
            document.documentElement.dataset.theme = settings.theme;
        }
        incognito = Boolean(settings.assistIncognito);
        return settings;
    }
    catch {
        return {};
    }
}
/** The app-wide writing language/Bengali board is the one keyboard layout. */
function layoutFromSettings(settings) {
    if (settings.suggestionLanguage === "bengali") {
        if (settings.bengaliInput === "unibijoy")
            return "unibijoy";
        if (settings.bengaliInput === "unibijoy_old")
            return "unibijoy_old";
        return "avro";
    }
    return "english";
}
function layoutSettingValue(value) {
    switch (value) {
        case "english":
            return "english";
        case "avro":
            return "bengali:phonetic";
        case "unibijoy":
            return "bengali:unibijoy";
        case "unibijoy_old":
            return "bengali:unibijoy_old";
    }
}
async function applyLayout(next) {
    if (next === layout)
        return;
    layout = next;
    layoutRows.clear();
    clearBuffer();
    await loadLayoutRows();
    updateLayoutButtons();
    updateKeyLabels();
    setStatus(readyStatus());
    await updatePreview();
}
async function syncLayoutFromSettings(settings) {
    if (!settings.suggestionLanguage)
        return;
    await applyLayout(layoutFromSettings(settings));
}
async function chooseLayout(next) {
    if (next === layout)
        return;
    const previous = layout;
    await applyLayout(next);
    if (!bridge)
        return;
    try {
        await call("desktop_set_bar_language", {
            value: layoutSettingValue(next),
        });
    }
    catch (error) {
        await applyLayout(previous);
        setStatus(String(error), true);
    }
}
function closeKeyboard() {
    clearBuffer();
    setStatus(readyStatus());
    void call("keyboard_close").catch(() => undefined);
}
function listenBridgeEvents() {
    if (!bridge?.event?.listen)
        return;
    let syncSeq = 0;
    const resync = () => {
        const seq = ++syncSeq;
        void refreshSettings().then(async (settings) => {
            if (seq !== syncSeq)
                return;
            await syncLayoutFromSettings(settings);
            if (seq === syncSeq)
                setStatus(readyStatus());
        });
    };
    void bridge.event.listen("lekhok-keyboard-show", resync);
    void bridge.event.listen("lekhok-language", resync);
    void bridge.event.listen("lekhok-bengali-layout", resync);
    void bridge.event.listen("lekhok-keyboard-physical", (message) => {
        const payload = message.payload;
        if (!payload || typeof payload.preview !== "string")
            return;
        previewSeq += 1;
        latin = "";
        bijoyKeys = [];
        shift = false;
        altgr = false;
        preview.dataset.placeholder = previewPlaceholder();
        preview.textContent = payload.preview;
        if (typeof payload.message === "string" && payload.message) {
            setStatus(payload.message, Boolean(payload.error));
        }
    });
    void bridge.event.listen("lekhok-keyboard-hide", () => {
        clearBuffer();
        setStatus(readyStatus());
    });
}
async function init() {
    buildKeys();
    updateLayoutButtons();
    updateKeyLabels();
    preview.dataset.placeholder = previewPlaceholder();
    listenBridgeEvents();
    for (const button of layoutButtons) {
        button.addEventListener("click", () => {
            const next = button.dataset.layout;
            if (next && isLayout(next))
                void chooseLayout(next);
        });
    }
    closeButton.addEventListener("click", closeKeyboard);
    document.addEventListener("keydown", (event) => {
        if (event.key === "Escape")
            closeKeyboard();
    });
    const settings = await refreshSettings();
    await applyLayout(layoutFromSettings(settings));
    setStatus(readyStatus());
    await updatePreview();
}
void init();
