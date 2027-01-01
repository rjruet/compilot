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
const boardEl = document.getElementById("keyboardBoard");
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
const AUTO_MAX_STROKES = 256;
let autoKeys = [];
let autoSession = null;
let autoBoard = "english";
let autoRowsScheme = "none";
let autoAcceptedBadge = "";
function setBoardBadge(text) {
    boardEl.textContent = text;
    boardEl.hidden = text.length === 0;
}
function autoIdleBadge() {
    return autoAcceptedBadge || "Auto layout";
}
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
        case "auto":
            return "Auto layout";
    }
}
function readyStatus() {
    const privacy = incognito ? " \u00b7 Incognito (nothing saved)" : "";
    if (layout === "auto") {
        return `Auto layout \u00b7 detected board and preview commit together${privacy}.`;
    }
    return `${layoutLabel(layout)} layout \u00b7 click a text app, then use these keys${privacy}.`;
}
function previewPlaceholder() {
    if (layout === "english")
        return "English keys type directly into the focused app";
    if (layout === "avro")
        return "Compose an Avro word\u2026";
    if (layout === "auto")
        return "Auto layout: type keys to detect the board\u2026";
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
    return (value === "english" ||
        value === "avro" ||
        value === "unibijoy" ||
        value === "unibijoy_old" ||
        value === "auto");
}
function isBengaliLayout() {
    return (layout === "unibijoy" ||
        layout === "unibijoy_old" ||
        (layout === "auto" &&
            (autoBoard === "unibijoy" || autoBoard === "unibijoy_old")));
}
function isOldLayout() {
    return (layout === "unibijoy_old" ||
        (layout === "auto" && autoBoard === "unibijoy_old"));
}
function canUseAltGr() {
    return layout === "unibijoy_old" || layout === "auto";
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
                button.hidden = !canUseAltGr();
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
    autoKeys = [];
    autoSession = null;
    autoAcceptedBadge = "";
    shift = false;
    altgr = false;
    if (layout === "auto") {
        autoBoard = "english";
        autoRowsScheme = "none";
        layoutRows.clear();
        setBoardBadge("Auto layout");
    }
    else {
        setBoardBadge("");
    }
    preview.textContent = "";
    preview.dataset.placeholder = previewPlaceholder();
    updateKeyLabels();
}
async function syncAutoRows() {
    const target = autoBoard === "unibijoy" || autoBoard === "unibijoy_old"
        ? autoBoard
        : "none";
    if (autoRowsScheme === target)
        return;
    autoRowsScheme = target;
    if (target === "none") {
        layoutRows.clear();
        updateKeyLabels();
        return;
    }
    try {
        const rows = await call("desktop_bengali_layout", { scheme: target });
        if (autoRowsScheme !== target)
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
        updateKeyLabels();
    }
    catch {
        /* keep raw US labels if the layout table is unavailable */
    }
}
async function autoSnapshot() {
    try {
        return await call("desktop_auto_layout", {
            keys: autoKeys,
            session: autoSession,
        });
    }
    catch (error) {
        setStatus(String(error), true);
        return null;
    }
}
async function updateAutoPreview() {
    const seq = ++previewSeq;
    if (autoKeys.length === 0) {
        preview.textContent = "";
        setBoardBadge(autoIdleBadge());
        setStatus(readyStatus());
        await syncAutoRows();
        return;
    }
    const result = await autoSnapshot();
    if (!result || seq !== previewSeq)
        return;
    preview.textContent = result.preview;
    autoBoard = result.board;
    setBoardBadge(result.badge || "Auto layout");
    setStatus(result.badge ? result.badge : readyStatus());
    await syncAutoRows();
}
async function commitAutoBuffer(delimiter = "") {
    if (autoKeys.length === 0) {
        if (delimiter)
            return await sendText(delimiter);
        return true;
    }
    const result = await autoSnapshot();
    if (!result)
        return false;
    const text = result.preview + delimiter;
    if (result.preview || delimiter) {
        if (!(await sendText(text)))
            return false;
    }
    autoKeys = [];
    autoSession = result.board;
    autoAcceptedBadge = result.badge;
    preview.textContent = "";
    preview.dataset.placeholder = previewPlaceholder();
    setBoardBadge(result.badge || "Auto layout");
    setStatus(result.badge ? result.badge : readyStatus());
    await syncAutoRows();
    return true;
}
async function updatePreview() {
    const seq = ++previewSeq;
    preview.dataset.placeholder = previewPlaceholder();
    if (layout === "english" || layout === "auto") {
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
        setStatus(layout === "auto"
            ? "Auto layout \u00b7 typing to focused app"
            : `${layoutLabel(layout)} layout \u00b7 typing to focused app`);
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
    if (layout === "auto") {
        if (autoKeys.length) {
            autoKeys.pop();
            await updateAutoPreview();
        }
        else {
            await sendKey("Backspace");
        }
        return;
    }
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
        if (!canUseAltGr())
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
        if (layout === "auto") {
            await commitAutoBuffer(" ");
        }
        else {
            await commitDelimiter(" ");
        }
        return;
    }
    if (key === "Enter" || key === "Tab") {
        resetModifiers();
        if (layout === "auto") {
            if (await commitAutoBuffer())
                await sendKey(key);
            return;
        }
        if (await commitBuffer())
            await sendKey(key);
        return;
    }
    if (layout === "auto") {
        const altgrActive = altgr;
        if (autoKeys.length >= AUTO_MAX_STROKES) {
            if (!(await commitAutoBuffer()))
                return;
        }
        autoKeys.push([key, shift, altgrActive]);
        resetModifiers();
        await updateAutoPreview();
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
    if (settings.autoLayout)
        return "auto";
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
        case "auto":
            return "auto-layout";
    }
}
async function applyLayout(next) {
    if (next === layout)
        return;
    layout = next;
    layoutRows.clear();
    clearBuffer();
    if (layout !== "auto")
        await loadLayoutRows();
    updateLayoutButtons();
    updateKeyLabels();
    setStatus(readyStatus());
    if (layout === "auto") {
        preview.textContent = "";
        preview.dataset.placeholder = previewPlaceholder();
        setBoardBadge("Auto layout");
    }
    else {
        setBoardBadge("");
        await updatePreview();
    }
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
    void bridge.event.listen("lekhok-auto-layout", resync);
    void bridge.event.listen("lekhok-keyboard-physical", (message) => {
        const payload = message.payload;
        if (!payload || typeof payload.preview !== "string")
            return;
        // `keyboard_physical_reset` emits an empty preview when an on-screen key
        // starts; do not let that reset clear the local buffer or cancel its
        // pending preview request.
        if (payload.preview === "" &&
            (latin.length > 0 || bijoyKeys.length > 0 || autoKeys.length > 0)) {
            return;
        }
        previewSeq += 1;
        latin = "";
        bijoyKeys = [];
        autoKeys = [];
        shift = false;
        altgr = false;
        preview.dataset.placeholder = previewPlaceholder();
        preview.textContent = payload.preview;
        if (layout === "auto") {
            setBoardBadge(typeof payload.board === "string" && payload.board
                ? payload.board
                : autoIdleBadge());
        }
        if (typeof payload.board === "string" && payload.board) {
            setStatus(payload.board, Boolean(payload.error));
        }
        else if (typeof payload.message === "string" && payload.message) {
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
