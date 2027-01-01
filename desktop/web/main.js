import { paintSample, shouldSample } from "./paint.js";
function element(id) {
    const found = document.getElementById(id);
    if (!found) {
        throw new Error(`Missing element #${id}`);
    }
    return found;
}
const editor = element("editor");
const suggestionBar = element("suggestionBar");
const suggestionKind = element("suggestionKind");
const suggestionText = element("suggestionText");
const alternatives = element("alternatives");
const blockedBanner = element("blockedBanner");
const engineState = element("engineState");
const engineStateText = element("engineStateText");
const wpmLabel = element("wpmLabel");
const fieldKindSelect = element("fieldKind");
const timingSelect = element("timing");
const maxWordsRange = element("maxWords");
const maxWordsValue = element("maxWordsValue");
const shownRange = element("shown");
const shownValue = element("shownValue");
const wordsSaved = element("wordsSaved");
const keystrokes = element("keystrokes");
const acceptRate = element("acceptRate");
const corrections = element("corrections");
const learnedList = element("learnedList");
const learnedCount = element("learnedCount");
const cleanLearned = element("cleanLearned");
const forgetInput = element("forgetInput");
const profilePath = element("profilePath");
const aboutProfilePath = element("aboutProfilePath");
const ghostContent = element("ghostContent");
const chipsLayer = element("chipsLayer");
const chipsMirror = element("chipsMirror");
const openKeyboard = element("openKeyboard");
const settingsSheet = element("settingsSheet");
const settingsStatus = element("settingsStatus");
const settingsNav = element("settingsNav");
const settingsSearch = element("settingsSearch");
const settingsSearchClear = element("settingsSearchClear");
const settingsSearchResults = element("settingsSearchResults");
const settingsPanelTitle = element("settingsPanelTitle");
const settingsPanelDescription = element("settingsPanelDescription");
const settingsBody = element("settingsBody");
const setupProgress = element("setupProgress");
const setupShowOnStartupRow = element("setupShowOnStartupRow");
const setupShowOnStartup = element("setupShowOnStartup");
const setupBasicJumps = document.querySelector("setupBasicJumps");
const setupBack = element("setupBack");
const setupNext = element("setupNext");
const setupFinish = element("setupFinish");
const setupSkip = element("setupSkip");
const settingsOpenSetupHelper = element("settingsOpenSetupHelper");
const settingsGettingStartedGroup = element("settingsGettingStartedGroup");
const settingsCancelButton = element("settingsCancel");
const settingsSaveButton = element("settingsSave");
const settingsSheetEl = document.querySelector(".settings-sheet");
const aboutVersion = element("aboutVersion");
const dictionaryStatus = element("dictionaryStatus");
const dictionaryLicense = element("dictionaryLicense");
const dictionaryInstall = element("dictionaryInstall");
const dictionaryReverify = element("dictionaryReverify");
const dictionaryRemove = element("dictionaryRemove");
const dictionaryRefresh = element("dictionaryRefresh");
const dictionaryMeanings = element("dictionaryMeanings");
const dictionaryTypos = element("dictionaryTypos");
const googleTranslateWebEnabled = element("googleTranslateWebEnabled");
const meaningAiSource = element("meaningAiSource");
const meaningAiSourceHint = element("meaningAiSourceHint");
const googleTranslateWebStatus = element("googleTranslateWebStatus");
const dictionaryHint = element("dictionaryHint");
const dictionaryCatalogList = element("dictionaryCatalogList");
const dictionaryDownloadProgress = element("dictionaryDownloadProgress");
const dictionaryDownloadBar = element("dictionaryDownloadBar");
const dictionaryDownloadText = element("dictionaryDownloadText");
const dictionaryCatalogStatus = element("dictionaryCatalogStatus");
const sharedDictionaryStatus = element("sharedDictionaryStatus");
const sharedDictionaryLicense = element("sharedDictionaryLicense");
const sharedDictionarySync = element("sharedDictionarySync");
const sharedDictionaryRelease = element("sharedDictionaryRelease");
const sharedDictionaryProgress = element("sharedDictionaryProgress");
const sharedDictionaryProgressBar = element("sharedDictionaryProgressBar");
const sharedDictionaryProgressText = element("sharedDictionaryProgressText");
const sharedDictionaryHint = element("sharedDictionaryHint");
const sharedSuggestionsCount = element("sharedSuggestionsCount");
const sharedSuggestionsList = element("sharedSuggestionsList");
const sharedSuggestionsExport = element("sharedSuggestionsExport");
const sharedSuggestionsClear = element("sharedSuggestionsClear");
const meaningSuggest = element("meaningSuggest");
const meaningSuggestForm = element("meaningSuggestForm");
const suggestWord = element("suggestWord");
const suggestLanguage = element("suggestLanguage");
const suggestPos = element("suggestPos");
const suggestMeanings = element("suggestMeanings");
const suggestTranslations = element("suggestTranslations");
const suggestSource = element("suggestSource");
const suggestLicense = element("suggestLicense");
const suggestAttribution = element("suggestAttribution");
const meaningSuggestSave = element("meaningSuggestSave");
const meaningSuggestCancel = element("meaningSuggestCancel");
const meaningSuggestStatus = element("meaningSuggestStatus");
const learnedDataSummary = element("learnedDataSummary");
const learnedDataProfilePath = element("learnedDataProfilePath");
const learnedDataSearch = element("learnedDataSearch");
const learnedDataSearchClear = element("learnedDataSearchClear");
const learnedDataRefresh = element("learnedDataRefresh");
const learnedDataList = element("learnedDataList");
const learnedDataStatus = element("learnedDataStatus");
const learnedTabWords = element("learnedTabWords");
const learnedTabPhrases = element("learnedTabPhrases");
const learnedTabCorrections = element("learnedTabCorrections");
const learnedDataClearWords = element("learnedDataClearWords");
const learnedDataClearPhrases = element("learnedDataClearPhrases");
const learnedDataClearCorrections = element("learnedDataClearCorrections");
const learnedDataClearAll = element("learnedDataClearAll");
const learnedDataSelectAll = element("learnedDataSelectAll");
const learnedDataRemoveSelected = element("learnedDataRemoveSelected");
const learnedDataCleanCorrect = element("learnedDataCleanCorrect");
const learnedRepairPanel = element("learnedRepairPanel");
const learnedRepairSummary = element("learnedRepairSummary");
const learnedRepairStatus = element("learnedRepairStatus");
const learnedRepairList = element("learnedRepairList");
const learnedRepairApply = element("learnedRepairApply");
const learnedRepairCancel = element("learnedRepairCancel");
const learnedRepairRestore = element("learnedRepairRestore");
const openDeveloperWebsite = element("openDeveloperWebsite");
const openDeveloperGithub = element("openDeveloperGithub");
const openDeveloperLinkedin = element("openDeveloperLinkedin");
const meaningShortcut = element("meaningShortcut");
const meaningShortcutReset = element("meaningShortcutReset");
const meaningShortcutHint = element("meaningShortcutHint");
const shortcutCategoryMenu = element("shortcutCategoryMenu");
const shortcutTableSearch = element("shortcutTableSearch");
const shortcutSearchClear = element("shortcutSearchClear");
const shortcutStatusFilter = element("shortcutStatusFilter");
const shortcutResetAll = element("shortcutResetAll");
const shortcutTableBody = element("shortcutTableBody");
const shortcutTableStatus = element("shortcutTableStatus");
const shortcutEditPanel = element("shortcutEditPanel");
const shortcutEditTitle = element("shortcutEditTitle");
const shortcutEditHint = element("shortcutEditHint");
const shortcutRecorderInput = element("shortcutRecorderInput");
const shortcutForceOverride = element("shortcutForceOverride");
const shortcutEditSave = element("shortcutEditSave");
const shortcutEditCancel = element("shortcutEditCancel");
const shortcutConflictWarning = element("shortcutConflictWarning");
const meaningPopup = element("meaningPopup");
const meaningWord = element("meaningWord");
const meaningSource = element("meaningSource");
const meaningStatus = element("meaningStatus");
const meaningBody = element("meaningBody");
const meaningClose = element("meaningClose");
const meaningCopy = element("meaningCopy");
const meaningAiExplain = element("meaningAiExplain");
const meaningAttribution = element("meaningAttribution");
const meaningLoading = element("meaningLoading");
const meaningLoadingText = element("meaningLoadingText");
const startWithWindows = element("startWithWindows");
const startMinimized = element("startMinimized");
const aiFindModels = element("aiFindModels");
const aiModelList = element("aiModelList");
const aiModelPick = element("aiModelPick");
const aiSummary = element("aiSummary");
const languageShortcut = element("languageShortcut");
const languageShortcutReset = element("languageShortcutReset");
const languageShortcutHint = element("languageShortcutHint");
const layoutShortcut = element("layoutShortcut");
const layoutShortcutReset = element("layoutShortcutReset");
const layoutShortcutHint = element("layoutShortcutHint");
const phoneticTyping = element("phoneticTyping");
const bengaliInput = element("bengaliInput");
const quickBengaliLayout = element("quickBengaliLayout");
const autoLayoutEnabled = element("autoLayoutEnabled");
const autoLayoutBadge = element("autoLayoutBadge");
const assistEnabled = element("assistEnabled");
const assistAi = element("assistAi");
const assistAiSource = element("assistAiSource");
const assistAiSourceHint = element("assistAiSourceHint");
const assistDelay = element("assistDelay");
const assistLength = element("assistLength");
const assistOpacity = element("assistOpacity");
const assistOpacityValue = element("assistOpacityValue");
const assistGhostColor = element("assistGhostColor");
const assistGhostColorButton = element("assistGhostColorButton");
const assistGhostColorDot = element("assistGhostColorDot");
const assistGhostColorLabel = element("assistGhostColorLabel");
const assistGhostColorList = element("assistGhostColorList");
const ghostColorSelect = element("ghostColorSelect");
const startupStatus = element("startupStatus");
const startupRepair = element("startupRepair");
const backupProfileStatus = element("backupProfileStatus");
const backupPassphrase = element("backupPassphrase");
const backupKeepPassphrase = element("backupKeepPassphrase");
const backupPassphraseStatus = element("backupPassphraseStatus");
const backupExport = element("backupExport");
const backupImport = element("backupImport");
const backupLock = element("backupLock");
const backupDriveStatus = element("backupDriveStatus");
const driveDisconnect = element("driveDisconnect");
const driveAutoSync = element("driveAutoSync");
const driveSyncInterval = element("driveSyncInterval");
const driveRememberPassphrase = element("driveRememberPassphrase");
const backupSyncStatus = element("backupSyncStatus");
const shortcutLiveState = element("shortcutLiveState");
const syncNow = element("syncNow");
const googleApiDisclosure = element("googleApiDisclosure");
const syncConfirmSection = element("syncConfirmSection");
const syncConfirmDetails = element("syncConfirmDetails");
const syncFolderConsent = element("syncFolderConsent");
const syncConfirmButton = element("syncConfirmButton");
const syncCheckFolder = element("syncCheckFolder");
const syncFolderIdentity = element("syncFolderIdentity");
const syncAdvanced = element("syncAdvanced");
const manualPassphrase = element("manualPassphrase");
const manualKeepPassphrase = element("manualKeepPassphrase");
const manualPassphraseStatus = element("manualPassphraseStatus");
const backupManualStatus = element("backupManualStatus");
const assistBold = element("assistBold");
const assistIncognito = element("assistIncognito");
const assistLearning = element("assistLearning");
const learningAiSpelling = element("learningAiSpelling");
const assistWindowContext = element("assistWindowContext");
const assistParallelProofread = element("assistParallelProofread");
const assistContextPreviewButton = element("assistContextPreviewButton");
const assistContextPreview = element("assistContextPreview");
const acceptKey = element("acceptKey");
const wordKey = element("wordKey");
const dismissKey = element("dismissKey");
const cycleKey = element("cycleKey");
const forceKey = element("forceKey");
const forceKeyReset = element("forceKeyReset");
const forceKeyHint = element("forceKeyHint");
const floatingAiEnabled = element("floatingAiEnabled");
const localModelList = element("localModelList");
const localPackRuntimeState = element("localPackRuntimeState");
const localPackInstall = element("localPackInstall");
const localPackRefresh = element("localPackRefresh");
const localPackUnload = element("localPackUnload");
const catalogProgressWrap = element("catalogProgressWrap");
const catalogProgressBar = element("catalogProgressBar");
const catalogProgressText = element("catalogProgressText");
const catalogStatus = element("catalogStatus");
const gpuOffload = element("gpuOffload");
const useProxy = element("useProxy");
const proxyHost = element("proxyHost");
const proxyPort = element("proxyPort");
const proxyTest = element("proxyTest");
const proxyStatus = element("proxyStatus");
const networkAiTest = element("networkAiTest");
const networkAiTestStatus = element("networkAiTestStatus");
const updateVersion = element("updateVersion");
const updateNow = element("updateNow");
const updateAuto = element("updateAuto");
const updateStatusText = element("updateStatus");
const issuesList = element("issuesList");
const issuesRefresh = element("issuesRefresh");
const issuesClear = element("issuesClear");
const issuesStatus = element("issuesStatus");
const githubTokenStatus = element("githubTokenStatus");
const githubTokenInput = element("githubTokenInput");
const githubTokenSave = element("githubTokenSave");
const githubTokenTest = element("githubTokenTest");
const githubTokenRemove = element("githubTokenRemove");
const githubConnectionMessage = element("githubConnectionMessage");
const githubIssuesList = element("githubIssuesList");
const githubIssuesStatus = element("githubIssuesStatus");
const githubIssuesRefresh = element("githubIssuesRefresh");
const ghostShown = element("ghostShown");
const ghostAccepted = element("ghostAccepted");
const ghostDismissed = element("ghostDismissed");
const ghostAcceptRate = element("ghostAcceptRate");
const ghostLatency = element("ghostLatency");
const ghostModelCounts = element("ghostModelCounts");
const ghostStatsRefresh = element("ghostStatsRefresh");
const ghostStatsReset = element("ghostStatsReset");
const ghostStatsStatus = element("ghostStatsStatus");
const assistDiagnosticsRefresh = element("assistDiagnosticsRefresh");
const assistDiagnostics = element("assistDiagnostics");
const assistDiagnosticsStatus = element("assistDiagnosticsStatus");
const appsStatus = element("appsStatus");
const appsList = element("appsList");
const appsRefresh = element("appsRefresh");
const suggestAllAppsToggle = element("suggestAllApps");
const aiPreset = element("aiPreset");
const aiFormat = element("aiFormat");
const aiFormatField = element("aiFormatField");
const aiBaseUrl = element("aiBaseUrl");
const aiBaseUrlField = element("aiBaseUrlField");
const aiModel = element("aiModel");
const aiModelField = element("aiModelField");
const aiOpenCodePanel = element("aiOpenCodePanel");
const aiLaneZen = element("aiLaneZen");
const aiLaneGo = element("aiLaneGo");
const aiZenBaseUrl = element("aiZenBaseUrl");
const aiZenModel = element("aiZenModel");
const aiZenModelList = element("aiZenModelList");
const aiZenModelPick = element("aiZenModelPick");
const aiGoBaseUrl = element("aiGoBaseUrl");
const aiGoModel = element("aiGoModel");
const aiGoModelList = element("aiGoModelList");
const aiGoModelPick = element("aiGoModelPick");
const aiFindZenModels = element("aiFindZenModels");
const aiFindGoModels = element("aiFindGoModels");
const aiOpenCodeSummary = element("aiOpenCodeSummary");
const aiSource = element("aiSource");
const aiLimit = element("aiLimit");
const aiKey = element("aiKey");
const aiEnabled = element("aiEnabled");
const aiSave = element("aiSave");
const aiTest = element("aiTest");
const aiRemoveKey = element("aiRemoveKey");
const aiKeyState = element("aiKeyState");
const aiStatus = element("aiStatus");
const aiAction = element("aiAction");
const aiInstruction = element("aiInstruction");
const aiRun = element("aiRun");
const aiNote = element("aiNote");
const aiOutputWrap = element("aiOutputWrap");
const aiOutput = element("aiOutput");
const aiMeta = element("aiMeta");
const aiReplace = element("aiReplace");
const aiCopy = element("aiCopy");
let preferences = null;
let currentSuggestion = null;
let visibleSuggestions = [];
let demoFieldKind = "normal";
let refreshTimer = 0;
let refreshSeq = 0;
let refreshInFlight = false;
let refreshQueued = false;
let lastInputAt = 0;
let keydownValue = "";
let compositionActive = false;
let ghostRenderKey = "";
let inlineChipsMounted = false;
let scrollRenderQueued = false;
// Inline bracket corrections. Local learned/deterministic results render
// immediately after a short typing pause; an opt-in AI pass runs only after a
// longer idle pause and only adds spans that local rules did not resolve.
let inlineLocal = [];
let inlineAi = [];
let inlineCorrections = [];
let inlineLocalTimer = null;
let inlineAiTimer = null;
let inlineLocalSeq = 0;
let inlineAiSeq = 0;
let inlineAiBusy = false;
let inlineAiPendingValue = null;
let lastInlineAiValue = "";
const INLINE_LOCAL_IDLE_MS = 80;
const INLINE_AI_IDLE_MS = 600;
const TYPING_QUIET_MS = 70;
// The last correction-aware AI answer for the focused tail. `prefix` is the
// text before the tail. Its continuation is only previewed once the editor
// matches `prefix + correctedTail` and no correction chips are pending, so the
// preview can never disagree with what Tab inserts.
let inlineAiAssistCache = null;
let inlineAiGhost = null;
// Phase 0 paint telemetry. Only keystroke-driven paints are sampled; an
// occasional sample keeps the invoke overhead off the normal typing path.
let keystrokeAt = null;
let paintSamples = 0;
const blockedMessages = {
    paused: "Lekhok is paused. Resume above to bring suggestions back.",
    disabled: "Prediction is turned off in preferences.",
    sensitive_field: "Prediction is always off in password, email, URL and number fields.",
    sensitive_app: "This app is on Lekhok's privacy block list — password managers, finance and crypto apps stay silent.",
    sensitive_content: "This looks like a card number or a secret token, so Lekhok stays quiet. It is never learned.",
};
async function invoke(command, args) {
    const bridge = window.__TAURI__;
    if (!bridge) {
        throw new Error("Tauri bridge unavailable");
    }
    return bridge.core.invoke(command, args);
}
// --- Desktop settings, theme and window modes -----------------------------
const THEME_KEY = "lekhok-theme";
const DEFAULT_LANGUAGE_SHORTCUT = "Ctrl+Alt+L";
const DEFAULT_LAYOUT_SHORTCUT = "Ctrl+Alt+B";
const DEFAULT_FORCE_SHORTCUT = "Ctrl+Space";
const DEFAULT_MEANING_SHORTCUT = "Ctrl+Shift+`";
const SHORTCUT_PROMPT = "Press keys…";
let desktopSettings = {
    startWithWindows: false,
    startMinimized: false,
    theme: "dark",
    uiLanguage: "en",
    suggestionLanguage: "auto",
    languageShortcut: DEFAULT_LANGUAGE_SHORTCUT,
    layoutShortcut: DEFAULT_LAYOUT_SHORTCUT,
    phoneticTyping: true,
    bengaliInput: "phonetic",
    autoLayout: false,
    assistEnabled: false,
    assistAi: false,
    assistAiSource: "remote",
    assistDelay: "balanced",
    assistLength: "medium",
    assistOpacity: 1,
    assistGhostColor: "auto",
    assistBold: false,
    assistIncognito: false,
    assistLearning: false,
    learningAiSpelling: false,
    assistWindowContext: false,
    assistParallelProofread: false,
    gpuOffload: false,
    useProxy: false,
    proxyHost: "",
    proxyPort: 0,
    assistStyles: {},
    acceptKey: "tab",
    wordKey: "right",
    dismissKey: "esc",
    cycleKey: "alt+right",
    forceKey: DEFAULT_FORCE_SHORTCUT,
    meaningShortcut: DEFAULT_MEANING_SHORTCUT,
    enabledApps: [],
    settingsVersion: 4,
    suggestAllApps: true,
    disabledApps: [],
    floatingAiEnabled: false,
    dictionaryMeanings: false,
    dictionaryTypos: false,
    googleTranslateWebEnabled: false,
    meaningAiSource: "off",
    autoUpdate: false,
    driveClientId: "",
    driveAutoSync: false,
    driveSyncIntervalSecs: 300,
    driveRememberPassphrase: false,
    // Browser preview / failed load must not pop the first-run helper.
    setupHelperCompleted: true,
    showSetupOnStartup: false,
};
let recordingShortcut = false;
let recordingLayoutShortcut = false;
let recordingForceShortcut = false;
let recordingMeaningShortcut = false;
const BASIC_SETUP_PANEL_KEYS = [
    "appearance",
    "ghost-appearance",
    "writing-language",
    "dictionary",
    "shortcuts",
    "startup",
    "google-translate",
    "network",
    "apps",
];
let setupHelperActive = false;
let setupHelperMode = null;
let setupAiChoice = "off";
let setupStep = "choose";
let localPackInstalling = false;
function radioValue(name) {
    return (document.querySelector(`input[name="${name}"]:checked`)?.value ?? null);
}
function applyTheme(theme) {
    document.documentElement.dataset.theme = theme;
    try {
        localStorage.setItem(THEME_KEY, theme);
    }
    catch {
        /* private mode */
    }
    document
        .querySelectorAll('input[name="theme"]')
        .forEach((input) => {
        input.checked = input.value === theme;
    });
    applyGhostPreviewAppearance();
}
function setShortcutField(value) {
    const next = value.trim() || DEFAULT_LANGUAGE_SHORTCUT;
    languageShortcut.value = next;
    languageShortcut.dataset.value = next;
}
function setLayoutShortcutField(value) {
    const next = value.trim() || DEFAULT_LAYOUT_SHORTCUT;
    layoutShortcut.value = next;
    layoutShortcut.dataset.value = next;
}
function setForceShortcutField(value) {
    const next = value.trim() || DEFAULT_FORCE_SHORTCUT;
    forceKey.value = next;
    forceKey.dataset.value = next;
}
function setMeaningShortcutField(value) {
    const next = value.trim() || DEFAULT_MEANING_SHORTCUT;
    meaningShortcut.value = next;
    meaningShortcut.dataset.value = next;
}
const DRIVE_SYNC_INTERVAL_CHOICES = [60, 300, 900, 1800];
function normalizeDriveSyncInterval(value) {
    return DRIVE_SYNC_INTERVAL_CHOICES.includes(value)
        ? value
        : 300;
}
function formatSyncInterval(seconds) {
    switch (normalizeDriveSyncInterval(seconds)) {
        case 60:
            return "1 minute";
        case 900:
            return "15 minutes";
        case 1800:
            return "30 minutes";
        default:
            return "5 minutes";
    }
}
const SHORTCUT_STATE_LABELS = [
    ["language", "Change language"],
    ["layout", "Bengali layout"],
    ["meaning", "Meaning lookup"],
    ["force", "Suggest now"],
    ["toggle", "Floating bar"],
    ["pause", "Pause/resume ghost"],
    ["review", "Review line"],
    ["assist", "AI Assist"],
    ["caret", "Caret actions"],
    ["grammar", "Grammar check"],
    ["typo", "Typo check"],
];
/// Live registered accelerators, including fallback values when a saved
/// shortcut could not be registered at startup or save time.
async function refreshShortcutLiveState() {
    if (!window.__TAURI__)
        return;
    try {
        const raw = await invoke("desktop_shortcut_state");
        const values = new Map();
        for (const item of raw) {
            const at = item.indexOf("=");
            if (at > 0)
                values.set(item.slice(0, at), item.slice(at + 1));
        }
        const parts = SHORTCUT_STATE_LABELS.map(([key, label]) => {
            const value = values.get(key) ?? "none";
            return `${label}: ${value === "none" ? "inactive" : value}`;
        });
        shortcutLiveState.textContent = `Active now — ${parts.join(" · ")}.`;
    }
    catch {
        shortcutLiveState.textContent = "Active shortcut state is unavailable.";
    }
}
const SHORTCUT_DEFAULT_BINDINGS = {
    "global.language": "ctrl+alt+l",
    "global.layout": "ctrl+alt+b",
    "global.meaning": "ctrl+shift+backtick",
    "global.force": "ctrl+space",
    "global.toggle_bar": "ctrl+alt+k",
    "global.pause_ghost": "ctrl+alt+p",
    "global.review_line": "ctrl+alt+f",
    "global.ai_assist": "ctrl+alt+a",
    "global.caret_menu": "ctrl+shift+space",
    "global.grammar_check": "ctrl+shift+g",
    "global.typo_check": "ctrl+shift+t",
    "ghost.accept": "tab",
    "ghost.word": "right",
    "ghost.dismiss": "esc",
    "ghost.cycle": "alt+right",
    "editor.accept": "tab",
    "editor.next_word": "right",
    "editor.dismiss": "esc",
    "editor.commit": "enter",
    "settings.search": "ctrl+f",
};
const SOFT_APP_SHORTCUTS = new Set([
    "ctrl+c", "ctrl+v", "ctrl+x", "ctrl+z", "ctrl+a", "ctrl+s", "ctrl+p",
    "ctrl+o", "ctrl+n", "ctrl+w", "ctrl+t", "ctrl+y", "ctrl+shift+z",
]);
const HARD_RESERVED_SHORTCUTS = new Set([
    "alt+f4", "win+l", "win+d", "alt+tab", "ctrl+alt+delete",
    "ctrl+shift+esc", "ctrl+esc", "alt+esc",
]);
let shortcutCatalogView = {
    rows: [],
    categories: [],
    activeCount: 0,
    forcedCount: 0,
};
let shortcutCategory = "all";
let shortcutEditingRow = null;
let shortcutCandidate = "";
let shortcutForceCandidate = false;
function shortcutBindingFor(id) {
    return desktopSettings.shortcutBindings?.[id] ?? SHORTCUT_DEFAULT_BINDINGS[id] ?? "";
}
function canonicalShortcutFromEvent(event) {
    const keyRaw = event.key;
    if (["Control", "Alt", "Shift", "Meta", "OS"].includes(keyRaw))
        return null;
    const keyMap = {
        " ": "space",
        Spacebar: "space",
        Tab: "tab",
        Enter: "enter",
        Escape: "esc",
        ArrowRight: "right",
        ArrowLeft: "left",
        ArrowUp: "up",
        ArrowDown: "down",
        Backspace: "backspace",
        Delete: "delete",
        Home: "home",
        End: "end",
        PageUp: "pageup",
        PageDown: "pagedown",
        Insert: "insert",
        "`": "backtick",
        "-": "minus",
        "=": "equal",
        ",": "comma",
        ".": "period",
        "/": "slash",
        ";": "semicolon",
        "'": "quote",
        "[": "bracketleft",
        "]": "bracketright",
        "\\": "backslash",
    };
    let key = keyMap[keyRaw];
    if (!key && /^[a-zA-Z0-9]$/.test(keyRaw))
        key = keyRaw.toLowerCase();
    if (!key && /^F([1-9]|1[0-2])$/.test(keyRaw))
        key = keyRaw.toLowerCase();
    if (!key)
        return null;
    const parts = [];
    if (event.ctrlKey)
        parts.push("ctrl");
    if (event.altKey)
        parts.push("alt");
    if (event.shiftKey)
        parts.push("shift");
    if (event.metaKey)
        parts.push("win");
    parts.push(key);
    return parts.join("+");
}
function displayShortcutBinding(canonical) {
    if (!canonical || canonical === "none")
        return "None";
    const labels = {
        ctrl: "Ctrl", alt: "Alt", shift: "Shift", win: "Win",
        space: "Space", tab: "Tab", enter: "Enter", esc: "Esc",
        right: "→", left: "←", up: "↑", down: "↓",
        backtick: "`", backspace: "Backspace", delete: "Delete",
        home: "Home", end: "End", pageup: "PageUp", pagedown: "PageDown",
        insert: "Insert", minus: "-", equal: "=", comma: ",", period: ".",
        slash: "/", semicolon: ";", quote: "'", bracketleft: "[",
        bracketright: "]", backslash: "\\",
    };
    return canonical
        .split("+")
        .filter(Boolean)
        .map((part) => labels[part] ?? part.toUpperCase())
        .join("+");
}
function matchesShortcutAction(actionId, event) {
    const chord = canonicalShortcutFromEvent(event);
    const binding = shortcutBindingFor(actionId);
    return chord !== null && binding !== "" && binding !== "none" && chord === binding;
}
function shortcutScopesOverlap(left, right) {
    return left === right || left === "global" || right === "global";
}
function validateShortcutCandidate(row, chord) {
    if (!chord || chord === "none") {
        if (!row.allowNone) {
            return { kind: "blocked", message: "This action needs a key combination.", conflictIds: [], forceKind: "" };
        }
        return { kind: "ok", message: "", conflictIds: [], forceKind: "" };
    }
    const parts = chord.split("+");
    const key = parts[parts.length - 1];
    const hasModifier = parts.some((part) => ["ctrl", "alt", "shift", "win"].includes(part));
    if (row.scope === "global" && !hasModifier) {
        return { kind: "blocked", message: "Global shortcuts need Ctrl, Alt, Shift or Win so normal typing is not captured.", conflictIds: [], forceKind: "" };
    }
    if (row.scope !== "global" && !hasModifier && /^[a-z0-9]$/.test(key)) {
        return { kind: "blocked", message: "Use a navigation key or a modifier; a plain letter would be swallowed while typing.", conflictIds: [], forceKind: "" };
    }
    if (HARD_RESERVED_SHORTCUTS.has(chord)) {
        return { kind: "blocked", message: `${displayShortcutBinding(chord)} is reserved by Windows and cannot be overridden.`, conflictIds: [], forceKind: "" };
    }
    const conflicts = shortcutCatalogView.rows.filter((other) => other.id !== row.id &&
        other.binding === chord &&
        other.binding !== "none" &&
        shortcutScopesOverlap(row.scope, other.scope));
    if (conflicts.length > 0) {
        const names = conflicts.map((other) => other.label).join(", ");
        if (conflicts.some((other) => other.forced)) {
            return {
                kind: "blocked",
                message: `${displayShortcutBinding(chord)} is already forced by ${names}. Reset that row first.`,
                conflictIds: conflicts.map((other) => other.id),
                forceKind: "",
            };
        }
        return {
            kind: "warn",
            message: `${displayShortcutBinding(chord)} is already used by ${names}. Choose another key or enable Force override to take the chord and disable the previous action.`,
            conflictIds: conflicts.map((other) => other.id),
            forceKind: "override",
        };
    }
    if (SOFT_APP_SHORTCUTS.has(chord) && chord !== row.defaultBinding) {
        return {
            kind: "warn",
            message: `${displayShortcutBinding(chord)} is commonly used by other applications. Enable Force override to use it anyway.`,
            conflictIds: [],
            forceKind: "soft",
        };
    }
    return { kind: "ok", message: "", conflictIds: [], forceKind: "" };
}
function updateShortcutEditorState() {
    if (!shortcutEditingRow)
        return;
    const chord = shortcutCandidate || "none";
    const result = validateShortcutCandidate(shortcutEditingRow, chord);
    shortcutRecorderInput.value = shortcutCandidate
        ? displayShortcutBinding(shortcutCandidate)
        : "Press keys...";
    shortcutForceOverride.disabled = result.kind === "blocked";
    if (result.kind === "blocked") {
        shortcutForceOverride.checked = false;
        shortcutForceCandidate = false;
    }
    shortcutConflictWarning.textContent = result.message;
    shortcutConflictWarning.dataset.tone = result.kind === "blocked" ? "error" : result.kind === "warn" ? "warn" : "";
    const canSave = result.kind === "ok" ||
        (result.kind === "warn" &&
            (shortcutForceOverride.checked || shortcutForceCandidate));
    shortcutEditSave.disabled = !canSave;
}
function closeShortcutEditor() {
    shortcutEditingRow = null;
    shortcutCandidate = "";
    shortcutForceCandidate = false;
    shortcutEditPanel.hidden = true;
    shortcutConflictWarning.textContent = "";
    shortcutRecorderInput.value = "";
}
function openShortcutEditor(row) {
    shortcutEditingRow = row;
    shortcutCandidate = row.binding;
    shortcutForceCandidate = Boolean(row.forced);
    shortcutEditPanel.hidden = false;
    shortcutEditTitle.textContent = `Edit ${row.label}`;
    shortcutEditHint.textContent = "Press the keys you want. Esc cancels; Backspace/Delete clears if allowed.";
    shortcutForceOverride.checked = Boolean(row.forced);
    updateShortcutEditorState();
    shortcutRecorderInput.focus();
}
function renderShortcutWorkspace() {
    const categoryMenu = shortcutCategoryMenu;
    categoryMenu.replaceChildren();
    const allButton = document.createElement("button");
    allButton.type = "button";
    allButton.className = "shortcut-category" + (shortcutCategory === "all" ? " active" : "");
    allButton.dataset.category = "all";
    allButton.textContent = `All shortcuts ${shortcutCatalogView.rows.length}`;
    categoryMenu.append(allButton);
    for (const category of shortcutCatalogView.categories) {
        const button = document.createElement("button");
        button.type = "button";
        button.className = "shortcut-category" + (shortcutCategory === category.id ? " active" : "");
        button.dataset.category = category.id;
        button.textContent = `${category.label} ${category.count}`;
        categoryMenu.append(button);
    }
    const query = shortcutTableSearch.value.trim().toLowerCase();
    const statusFilter = shortcutStatusFilter.value;
    const rows = shortcutCatalogView.rows.filter((row) => {
        if (shortcutCategory !== "all" && row.category !== shortcutCategory)
            return false;
        if (statusFilter !== "all") {
            const forced = row.forced === "local-only" ? "forced" : row.forced ? "forced" : row.status;
            if (statusFilter === "forced" && !row.forced)
                return false;
            if (statusFilter !== "forced" && statusFilter !== "disabled") {
                if (row.status === "disabled" || row.status === "unavailable")
                    return false;
            }
            if (statusFilter === "disabled" && row.status !== "disabled" && row.status !== "unavailable")
                return false;
            if (statusFilter === "active" && !["active", "fallback", "local-only", "forced"].includes(forced) && !["active", "fallback", "local-only", "forced"].includes(row.status))
                return false;
        }
        if (query &&
            !`${row.label} ${row.description} ${row.id} ${row.displayBinding} ${row.defaultDisplay} ${row.scope}`.toLowerCase().includes(query))
            return false;
        return true;
    });
    shortcutTableBody.replaceChildren();
    for (const row of rows) {
        const tr = document.createElement("tr");
        const action = document.createElement("td");
        const strong = document.createElement("strong");
        strong.textContent = row.label;
        const small = document.createElement("small");
        small.textContent = row.description;
        action.append(strong, small);
        const scope = document.createElement("td");
        scope.textContent = row.scope;
        const binding = document.createElement("td");
        binding.textContent = row.displayBinding;
        const def = document.createElement("td");
        def.textContent = row.defaultDisplay;
        const status = document.createElement("td");
        status.textContent = row.forced
            ? row.forced === "local-only" ? "Forced — local only" : `Forced (${row.forced})`
            : row.status;
        status.className = `shortcut-status shortcut-status-${row.status}`;
        const edit = document.createElement("td");
        const button = document.createElement("button");
        button.type = "button";
        button.className = "ghost shortcut-edit-btn";
        button.dataset.actionId = row.id;
        button.textContent = "Edit";
        button.disabled = !row.editable;
        edit.append(button);
        tr.append(action, scope, binding, def, status, edit);
        shortcutTableBody.append(tr);
    }
    shortcutTableStatus.textContent = `Active ${shortcutCatalogView.activeCount} · Forced ${shortcutCatalogView.forcedCount} · Showing ${rows.length} of ${shortcutCatalogView.rows.length} shortcuts.`;
}
async function loadShortcutCatalog() {
    if (!window.__TAURI__)
        return;
    try {
        shortcutCatalogView = await invoke("desktop_shortcut_catalog");
        renderShortcutWorkspace();
    }
    catch (error) {
        shortcutTableStatus.textContent = `Shortcut catalog unavailable: ${String(error)}`;
    }
}
async function saveShortcutBinding() {
    const row = shortcutEditingRow;
    if (!row)
        return;
    const chord = shortcutCandidate || "none";
    const force = shortcutForceOverride.checked;
    const validation = validateShortcutCandidate(row, chord);
    if (validation.kind === "blocked" || (validation.kind === "warn" && !force)) {
        shortcutConflictWarning.textContent = validation.message || "Enable Force override to save this combination.";
        return;
    }
    const bindings = {};
    const forced = {};
    for (const entry of shortcutCatalogView.rows) {
        bindings[entry.id] = entry.binding;
        if (entry.forced)
            forced[entry.id] = entry.forced;
    }
    bindings[row.id] = chord;
    if (force && validation.forceKind)
        forced[row.id] = validation.forceKind;
    else
        delete forced[row.id];
    if (force && validation.conflictIds.length > 0) {
        for (const conflictId of validation.conflictIds) {
            bindings[conflictId] = "none";
            delete forced[conflictId];
        }
    }
    const previousBindings = { ...(desktopSettings.shortcutBindings ?? {}) };
    const previousForced = { ...(desktopSettings.shortcutForced ?? {}) };
    desktopSettings.shortcutBindings = bindings;
    desktopSettings.shortcutForced = forced;
    desktopSettings.shortcutCatalogVersion = 1;
    try {
        await saveDesktopSettings(true);
        closeShortcutEditor();
        await loadShortcutCatalog();
    }
    catch (error) {
        desktopSettings.shortcutBindings = previousBindings;
        desktopSettings.shortcutForced = previousForced;
        shortcutConflictWarning.textContent = String(error);
        shortcutConflictWarning.dataset.tone = "error";
    }
}
async function resetAllShortcuts() {
    const bindings = {};
    for (const row of shortcutCatalogView.rows)
        bindings[row.id] = row.defaultBinding;
    desktopSettings.shortcutBindings = bindings;
    desktopSettings.shortcutForced = {};
    desktopSettings.shortcutCatalogVersion = 1;
    try {
        await saveDesktopSettings(true);
        closeShortcutEditor();
        await loadShortcutCatalog();
    }
    catch (error) {
        shortcutTableStatus.textContent = String(error);
    }
}
function wireShortcutWorkspace() {
    shortcutCategoryMenu.addEventListener("click", (event) => {
        const button = event.target.closest(".shortcut-category");
        if (!button?.dataset.category)
            return;
        shortcutCategory = button.dataset.category;
        renderShortcutWorkspace();
    });
    shortcutTableSearch.addEventListener("input", () => {
        shortcutSearchClear.hidden = shortcutTableSearch.value.length === 0;
        renderShortcutWorkspace();
    });
    shortcutSearchClear.addEventListener("click", () => {
        shortcutTableSearch.value = "";
        shortcutSearchClear.hidden = true;
        shortcutTableSearch.focus();
        renderShortcutWorkspace();
    });
    shortcutStatusFilter.addEventListener("change", () => renderShortcutWorkspace());
    shortcutResetAll.addEventListener("click", () => void resetAllShortcuts());
    shortcutTableBody.addEventListener("click", (event) => {
        const button = event.target.closest(".shortcut-edit-btn");
        const id = button?.dataset.actionId;
        if (!id)
            return;
        const row = shortcutCatalogView.rows.find((entry) => entry.id === id);
        if (row?.editable)
            openShortcutEditor(row);
    });
    shortcutRecorderInput.addEventListener("keydown", (event) => {
        if (!shortcutEditingRow)
            return;
        event.preventDefault();
        event.stopPropagation();
        if (event.key === "Escape") {
            closeShortcutEditor();
            return;
        }
        if (event.key === "Backspace" || event.key === "Delete") {
            if (!event.ctrlKey && !event.altKey && !event.shiftKey && !event.metaKey) {
                if (shortcutEditingRow.allowNone) {
                    shortcutCandidate = "none";
                    shortcutForceCandidate = false;
                    shortcutForceOverride.checked = false;
                    updateShortcutEditorState();
                }
                return;
            }
        }
        const chord = canonicalShortcutFromEvent(event);
        if (!chord)
            return;
        shortcutCandidate = chord;
        shortcutForceCandidate = false;
        shortcutForceOverride.checked = false;
        updateShortcutEditorState();
    });
    shortcutForceOverride.addEventListener("change", () => {
        shortcutForceCandidate = shortcutForceOverride.checked;
        updateShortcutEditorState();
    });
    shortcutEditSave.addEventListener("click", () => void saveShortcutBinding());
    shortcutEditCancel.addEventListener("click", closeShortcutEditor);
}
/**
 * Write anywhere settings stay visible but inert until the ghost line is on,
 * and the model source only matters once the AI pass is on as well.
 */
function refreshAssistTuning() {
    const assistOn = assistEnabled.checked;
    // AI stays a separate opt-in; enabling Write anywhere must not turn it on.
    assistAi.disabled = !assistOn;
    assistAiSource.disabled = !assistOn || !assistAi.checked;
    assistParallelProofread.disabled = !assistOn || !assistAi.checked;
    [
        assistLength,
        assistOpacity,
        assistGhostColor,
        assistGhostColorButton,
        assistBold,
        assistIncognito,
        assistLearning,
        assistWindowContext,
        acceptKey,
        wordKey,
        dismissKey,
        cycleKey,
        forceKey,
    ].forEach((control) => {
        control.disabled = !assistOn;
    });
    forceKeyReset.disabled = !assistOn;
}
function renderAiSourceNote() {
    aiNote.textContent =
        aiSource.value === "lekhokmodel"
            ? "Runs only with the active verified .lekhokmodel pack. No network request is made."
            : "Runs on the selected text, or the whole playground when nothing is selected. Requests go only to the endpoint you configure — the typing model stays offline.";
}
const GHOST_COLOR_LABELS = {
    auto: "Auto",
    slate: "Slate",
    blue: "Blue",
    teal: "Teal",
    green: "Green",
    amber: "Amber",
    violet: "Violet",
    rose: "Rose",
};
// Faint theme-tinted tones shared with assist.html. Auto keeps each theme's
// existing --ghost value; every other palette is drawn at playground-like low
// opacity in the current light/dark family.
const GHOST_COLOR_TONES = {
    slate: {
        light: "rgba(71, 85, 105, 0.40)",
        dark: "rgba(148, 163, 184, 0.36)",
    },
    blue: {
        light: "rgba(37, 99, 235, 0.36)",
        dark: "rgba(96, 165, 250, 0.36)",
    },
    teal: {
        light: "rgba(13, 148, 136, 0.40)",
        dark: "rgba(45, 212, 191, 0.36)",
    },
    green: {
        light: "rgba(22, 163, 74, 0.40)",
        dark: "rgba(74, 222, 128, 0.36)",
    },
    amber: {
        light: "rgba(180, 83, 9, 0.38)",
        dark: "rgba(251, 191, 36, 0.36)",
    },
    violet: {
        light: "rgba(124, 58, 237, 0.36)",
        dark: "rgba(167, 139, 250, 0.38)",
    },
    rose: {
        light: "rgba(225, 29, 72, 0.36)",
        dark: "rgba(251, 113, 133, 0.38)",
    },
};
const DARK_GHOST_THEMES = new Set(["dark"]);
let ghostPreviewReady = false;
function applyGhostPreviewAppearance() {
    const root = document.documentElement;
    const color = ghostPreviewReady
        ? assistGhostColor.value || "auto"
        : desktopSettings.assistGhostColor || "auto";
    const percent = ghostPreviewReady
        ? Number(assistOpacity.value)
        : (desktopSettings.assistOpacity ?? 1) * 100;
    const strength = Math.max(0.35, Math.min(1, Number.isFinite(percent) ? percent / 100 : 1));
    const tone = GHOST_COLOR_TONES[color];
    const theme = root.dataset.theme ?? desktopSettings.theme;
    if (tone) {
        root.style.setProperty("--ghost-color", DARK_GHOST_THEMES.has(theme) ? tone.dark : tone.light);
    }
    else {
        root.style.removeProperty("--ghost-color");
    }
    root.style.setProperty("--ghost-strength", String(strength));
}
// Paint the cached theme before the Rust round-trip, so light-theme users do
// not see a dark flash on every launch.
(() => {
    const knownThemes = [
        "dark",
        "light",
        "colorful",
        "midnight",
        "emerald",
        "sunrise",
    ];
    let cached = "dark";
    try {
        const stored = localStorage.getItem(THEME_KEY);
        if (stored && knownThemes.includes(stored)) {
            cached = stored;
        }
    }
    catch {
        /* private mode */
    }
    applyTheme(cached);
})();
function renderGhostColorPicker(value) {
    const normalized = value in GHOST_COLOR_LABELS ? value : "auto";
    assistGhostColor.value = normalized;
    assistGhostColorDot.dataset.color = normalized;
    assistGhostColorLabel.textContent = GHOST_COLOR_LABELS[normalized];
    assistGhostColorList
        .querySelectorAll(".color-option")
        .forEach((option) => {
        option.setAttribute("aria-selected", option.dataset.value === normalized ? "true" : "false");
    });
}
function closeGhostColorMenu(focusTrigger = false) {
    assistGhostColorList.hidden = true;
    assistGhostColorButton.setAttribute("aria-expanded", "false");
    if (focusTrigger)
        assistGhostColorButton.focus();
}
function openGhostColorMenu() {
    assistGhostColorList.hidden = false;
    assistGhostColorButton.setAttribute("aria-expanded", "true");
    const selected = assistGhostColorList.querySelector('.color-option[aria-selected="true"]') ??
        assistGhostColorList.querySelector(".color-option");
    selected?.focus();
}
function wireGhostColorPicker() {
    assistGhostColorButton.addEventListener("click", () => {
        if (assistGhostColorList.hidden)
            openGhostColorMenu();
        else
            closeGhostColorMenu(true);
    });
    assistGhostColorList
        .querySelectorAll(".color-option")
        .forEach((option) => {
        option.addEventListener("click", () => {
            const value = option.dataset.value ?? "auto";
            assistGhostColor.value = value;
            renderGhostColorPicker(value);
            applyGhostPreviewAppearance();
            closeGhostColorMenu(true);
        });
    });
    assistGhostColorButton.addEventListener("keydown", (event) => {
        if (["ArrowDown", "ArrowUp", "Enter", " "].includes(event.key)) {
            event.preventDefault();
            openGhostColorMenu();
        }
    });
    assistGhostColorList.addEventListener("keydown", (event) => {
        const options = Array.from(assistGhostColorList.querySelectorAll(".color-option"));
        const index = options.indexOf(document.activeElement);
        if (event.key === "Escape") {
            event.preventDefault();
            closeGhostColorMenu(true);
        }
        else if (event.key === "ArrowDown") {
            event.preventDefault();
            options[Math.min(options.length - 1, index + 1)]?.focus();
        }
        else if (event.key === "ArrowUp") {
            event.preventDefault();
            options[Math.max(0, index - 1)]?.focus();
        }
        else if (event.key === "Home") {
            event.preventDefault();
            options[0]?.focus();
        }
        else if (event.key === "End") {
            event.preventDefault();
            options[options.length - 1]?.focus();
        }
    });
    document.addEventListener("click", (event) => {
        if (!assistGhostColorList.hidden && !ghostColorSelect.contains(event.target)) {
            closeGhostColorMenu(false);
        }
    });
}
function renderUpdateAuto() {
    const on = Boolean(desktopSettings.autoUpdate);
    updateAuto.textContent = on ? "Auto-update: On" : "Auto-update: Off";
    updateAuto.setAttribute("aria-pressed", on ? "true" : "false");
    updateAuto.classList.toggle("primary", on);
}
function renderGoogleTranslateWebState() {
    const enabled = googleTranslateWebEnabled.checked;
    googleTranslateWebStatus.textContent = enabled
        ? "Google Translate web dictionary is on (experimental). After a local dictionary miss, the selected word or phrase is sent to Google's consumer web endpoint; failures fall through to AI."
        : "Google Translate web dictionary is off. Local dictionaries and configured AI fallback still work on the meaning shortcut.";
}
function renderMeaningAiSourceState() {
    const source = meaningAiSource.value || "off";
    if (source === "local") {
        meaningAiSourceHint.textContent =
            "Uses the currently active verified local model pack on-device after dictionary and Google misses. Independent of the ghost/autocomplete AI; no network.";
    }
    else if (source === "cloud") {
        meaningAiSourceHint.textContent =
            "Uses the Cloud AI Model and BYOK endpoint after dictionary and Google misses. Sends only the selected word or short phrase on the explicit meaning action; independent of the ghost AI source.";
    }
    else {
        meaningAiSourceHint.textContent =
            "AI fallback is off; local pack, shared dictionary and Google Translate stages still run on an explicit meaning lookup.";
    }
}
function renderDesktopSettings(settings) {
    desktopSettings = settings;
    applyTheme(settings.theme);
    desktopSettings.autoUpdate = Boolean(settings.autoUpdate);
    renderUpdateAuto();
    startWithWindows.checked = settings.startWithWindows;
    startMinimized.checked = settings.startMinimized;
    phoneticTyping.checked = settings.phoneticTyping;
    const scheme = settings.bengaliInput === "unibijoy" ||
        settings.bengaliInput === "unibijoy_old"
        ? settings.bengaliInput
        : "phonetic";
    bengaliInput.value = scheme;
    quickBengaliLayout.value = scheme;
    autoLayoutEnabled.checked = Boolean(settings.autoLayout);
    if (!settings.autoLayout) {
        autoSession = null;
        autoLastBoard = null;
        autoPendingVersion = 0;
        autoAppliedVersion = 0;
        resetAltGrState();
        clearAutoBadge();
    }
    else if (!autoSession) {
        resetAltGrState();
        showAutoIdleBadge();
    }
    assistEnabled.checked = settings.assistEnabled;
    assistAi.checked = settings.assistAi;
    assistAiSource.value = settings.assistAiSource || "remote";
    aiSource.value =
        settings.assistAiSource === "local" ? "lekhokmodel" : "configured";
    renderAiSourceNote();
    assistDelay.value = settings.assistDelay || "balanced";
    assistLength.value = settings.assistLength || "medium";
    const opacity = Math.round((settings.assistOpacity ?? 1) * 100);
    assistOpacity.value = String(opacity);
    assistOpacityValue.textContent = `${opacity}%`;
    assistGhostColor.value = settings.assistGhostColor || "auto";
    renderGhostColorPicker(settings.assistGhostColor || "auto");
    assistBold.checked = Boolean(settings.assistBold);
    ghostPreviewReady = true;
    applyGhostPreviewAppearance();
    assistIncognito.checked = Boolean(settings.assistIncognito);
    assistLearning.checked = Boolean(settings.assistLearning);
    learningAiSpelling.checked = Boolean(settings.learningAiSpelling);
    assistWindowContext.checked = Boolean(settings.assistWindowContext);
    assistParallelProofread.checked = Boolean(settings.assistParallelProofread);
    gpuOffload.checked = Boolean(settings.gpuOffload);
    useProxy.checked = Boolean(settings.useProxy);
    proxyHost.value = settings.proxyHost ?? "";
    proxyPort.value = settings.proxyPort ? String(settings.proxyPort) : "";
    updateProxyFields();
    assistStyles = { ...(settings.assistStyles ?? {}) };
    enabledApps = new Set((settings.enabledApps ?? []).map(normalizeAppId).filter(Boolean));
    renderApps();
    acceptKey.value = settings.acceptKey || "tab";
    wordKey.value = settings.wordKey || "right";
    dismissKey.value = settings.dismissKey || "esc";
    cycleKey.value = settings.cycleKey || "alt+right";
    setForceShortcutField(settings.forceKey || DEFAULT_FORCE_SHORTCUT);
    if (!recordingMeaningShortcut) {
        setMeaningShortcutField(settings.meaningShortcut || DEFAULT_MEANING_SHORTCUT);
    }
    refreshAssistTuning();
    floatingAiEnabled.checked = settings.floatingAiEnabled;
    dictionaryMeanings.checked = Boolean(settings.dictionaryMeanings);
    dictionaryTypos.checked = Boolean(settings.dictionaryTypos);
    googleTranslateWebEnabled.checked = Boolean(settings.googleTranslateWebEnabled);
    renderGoogleTranslateWebState();
    meaningAiSource.value =
        settings.meaningAiSource === "local" || settings.meaningAiSource === "cloud"
            ? settings.meaningAiSource
            : "off";
    renderMeaningAiSourceState();
    driveAutoSync.checked = Boolean(settings.driveAutoSync);
    driveSyncInterval.value = String(normalizeDriveSyncInterval(Number(settings.driveSyncIntervalSecs)));
    driveRememberPassphrase.checked = Boolean(settings.driveRememberPassphrase);
    setupShowOnStartup.checked = Boolean(settings.showSetupOnStartup);
    if (!recordingShortcut) {
        setShortcutField(settings.languageShortcut);
    }
    if (!recordingLayoutShortcut) {
        setLayoutShortcutField(settings.layoutShortcut);
    }
    const language = document.querySelector(`input[name="language"][value="${settings.suggestionLanguage}"]`);
    if (language)
        language.checked = true;
    void loadShortcutCatalog();
}
let phoneticSession = null;
function phoneticTypingActive() {
    return (desktopSettings.suggestionLanguage === "bengali" &&
        desktopSettings.phoneticTyping &&
        desktopSettings.bengaliInput === "phonetic");
}
async function applyPhoneticSession(session, version) {
    if (!session.latin)
        return;
    let converted;
    try {
        converted = await invoke("desktop_transliterate", {
            text: session.latin,
        });
    }
    catch {
        return;
    }
    if (phoneticSession !== session || session.version !== version)
        return;
    editor.setRangeText(converted, session.start, session.end, "end");
    session.end = session.start + converted.length;
    renderGhost();
    scheduleRefresh(true);
}
function handleLivePhoneticInput(data) {
    const caret = editor.selectionStart;
    if (!phoneticSession || caret !== phoneticSession.end + data.length) {
        phoneticSession = {
            start: Math.max(0, caret - data.length),
            end: caret,
            latin: "",
            version: 0,
        };
    }
    const session = phoneticSession;
    session.latin += data;
    session.end = caret;
    session.version += 1;
    void applyPhoneticSession(session, session.version);
}
/** Commit the session's Latin buffer and leave the typed delimiter in place. */
async function finishLivePhoneticWord() {
    const session = phoneticSession;
    if (!session)
        return;
    phoneticSession = null;
    let converted;
    try {
        converted = await invoke("desktop_transliterate", {
            text: session.latin,
        });
    }
    catch {
        return;
    }
    const caret = editor.selectionStart;
    const end = Math.max(session.start, caret - 1);
    editor.setRangeText(converted, session.start, end, "end");
    editor.setSelectionRange(Math.min(editor.value.length, session.start + converted.length + 1), Math.min(editor.value.length, session.start + converted.length + 1));
    renderGhost();
    scheduleRefresh(true);
}
function collectDesktopSettings(commitSetup = false) {
    const theme = (radioValue("theme") ?? desktopSettings.theme);
    const suggestionLanguage = (radioValue("language") ??
        desktopSettings.suggestionLanguage);
    return {
        ...desktopSettings,
        theme,
        suggestionLanguage,
        languageShortcut: languageShortcut.dataset.value || DEFAULT_LANGUAGE_SHORTCUT,
        layoutShortcut: layoutShortcut.dataset.value || DEFAULT_LAYOUT_SHORTCUT,
        startWithWindows: startWithWindows.checked,
        startMinimized: startMinimized.checked,
        phoneticTyping: phoneticTyping.checked,
        bengaliInput: bengaliInput.value,
        autoLayout: autoLayoutEnabled.checked,
        assistEnabled: assistEnabled.checked,
        assistAi: assistAi.checked,
        assistAiSource: assistAiSource.value,
        assistDelay: assistDelay.value,
        assistLength: assistLength.value,
        assistOpacity: Number(assistOpacity.value) / 100,
        assistGhostColor: assistGhostColor.value,
        assistBold: assistBold.checked,
        assistIncognito: assistIncognito.checked,
        assistLearning: assistLearning.checked,
        learningAiSpelling: learningAiSpelling.checked,
        assistWindowContext: assistWindowContext.checked,
        assistParallelProofread: assistParallelProofread.checked,
        gpuOffload: gpuOffload.checked,
        useProxy: useProxy.checked,
        proxyHost: proxyHost.value.trim(),
        proxyPort: Number(proxyPort.value) || 0,
        assistStyles: { ...assistStyles },
        acceptKey: acceptKey.value,
        wordKey: wordKey.value,
        dismissKey: dismissKey.value,
        cycleKey: cycleKey.value,
        forceKey: forceKey.dataset.value || DEFAULT_FORCE_SHORTCUT,
        meaningShortcut: meaningShortcut.dataset.value || DEFAULT_MEANING_SHORTCUT,
        // The app toggles update the live set; do not let a later Save sheet
        // round-trip an older allow-list back over them.
        shortcutBindings: { ...(desktopSettings.shortcutBindings ?? {}) },
        shortcutForced: { ...(desktopSettings.shortcutForced ?? {}) },
        shortcutCatalogVersion: desktopSettings.shortcutCatalogVersion ?? 1,
        enabledApps: [...enabledApps],
        settingsVersion: 4,
        suggestAllApps,
        // In explicit mode the engine's blocklist is derived from the allow-list;
        // only persist opt-outs while all-apps mode is on.
        disabledApps: suggestAllApps ? [...disabledApps] : [],
        floatingAiEnabled: floatingAiEnabled.checked,
        dictionaryMeanings: dictionaryMeanings.checked,
        dictionaryTypos: dictionaryTypos.checked,
        googleTranslateWebEnabled: googleTranslateWebEnabled.checked,
        meaningAiSource: meaningAiSource.value,
        autoUpdate: Boolean(desktopSettings.autoUpdate),
        driveAutoSync: driveAutoSync.checked,
        driveSyncIntervalSecs: normalizeDriveSyncInterval(Number(driveSyncInterval.value)),
        driveRememberPassphrase: driveRememberPassphrase.checked,
        setupHelperCompleted: setupHelperActive && commitSetup
            ? true
            : Boolean(desktopSettings.setupHelperCompleted),
        showSetupOnStartup: setupHelperActive && commitSetup
            ? setupShowOnStartup.checked
            : Boolean(desktopSettings.showSetupOnStartup),
    };
}
const APP_NAMES = {
    notepad: "Notepad",
    winword: "Microsoft Word",
    chrome: "Google Chrome",
    msedge: "Microsoft Edge",
    code: "VS Code",
    slack: "Slack",
    "ms-teams": "Microsoft Teams",
    whatsapp: "WhatsApp",
};
const KNOWN_APP_NOTES = {
    notepad: "Launch workflow · unverified",
    winword: "Launch workflow · unverified",
    chrome: "Launch workflow · site unverified",
};
let detectedApps = [];
let enabledApps = new Set();
let disabledApps = new Set();
let suggestAllApps = true;
let assistStyles = {};
const APP_STYLE_OPTIONS = [
    ["neutral", "Neutral"],
    ["professional", "Professional"],
    ["friendly", "Friendly"],
    ["concise", "Concise"],
    ["warm", "Warm"],
    ["direct", "Direct"],
];
function normalizeAppId(appId) {
    return appId.trim().toLowerCase();
}
function setAppsStatus(message, tone = "idle") {
    appsStatus.textContent = message;
    appsStatus.dataset.tone = tone;
}
function appNote(appId) {
    const known = KNOWN_APP_NOTES[appId];
    if (known)
        return known;
    return suggestAllApps
        ? "Seen on this PC · on; switch off to exclude"
        : "Seen on this PC · off until you enable it";
}
function renderApps() {
    const rows = new Map();
    for (const [appId, name] of Object.entries(APP_NAMES)) {
        rows.set(appId, name);
    }
    for (const app of detectedApps) {
        const appId = normalizeAppId(app.appId);
        if (appId) {
            rows.set(appId, APP_NAMES[appId] ?? app.appName ?? appId);
        }
    }
    for (const appId of [...enabledApps, ...disabledApps]) {
        if (appId)
            rows.set(appId, APP_NAMES[appId] ?? appId);
    }
    const sorted = [...rows.entries()].sort((left, right) => left[1].localeCompare(right[1]));
    appsList.replaceChildren();
    for (const [appId, name] of sorted) {
        const row = document.createElement("div");
        row.className = "app-toggle";
        const input = document.createElement("input");
        input.type = "checkbox";
        input.dataset.appId = appId;
        input.setAttribute("aria-label", `${name} suggestions`);
        // All-apps mode is opt-out; explicit mode is opt-in.
        input.checked = suggestAllApps
            ? !disabledApps.has(appId)
            : enabledApps.has(appId) && !disabledApps.has(appId);
        const text = document.createElement("span");
        text.className = "app-toggle-text";
        const strong = document.createElement("strong");
        strong.textContent = name;
        const small = document.createElement("small");
        small.textContent = appNote(appId);
        text.append(strong, small);
        const style = document.createElement("select");
        style.className = "app-style-select";
        style.setAttribute("aria-label", `${name} ghost tone`);
        for (const [value, label] of APP_STYLE_OPTIONS) {
            const option = document.createElement("option");
            option.value = value;
            option.textContent = label;
            style.append(option);
        }
        style.value = assistStyles[appId] ?? "neutral";
        style.addEventListener("change", () => {
            if (style.value === "neutral") {
                delete assistStyles[appId];
            }
            else {
                assistStyles[appId] = style.value;
            }
            void saveDesktopSettings(false);
        });
        row.append(input, text, style);
        appsList.append(row);
    }
}
async function loadDisabledApps() {
    if (!window.__TAURI__) {
        setAppsStatus("App controls need the desktop app.", "warn");
        renderApps();
        return;
    }
    try {
        const [detected, enabled, disabled, all] = await Promise.all([
            invoke("assist_detected_apps").catch(() => []),
            invoke("enabled_apps"),
            invoke("disabled_apps"),
            invoke("suggest_all_apps").catch(() => true),
        ]);
        detectedApps = detected;
        enabledApps = new Set(enabled.map(normalizeAppId).filter(Boolean));
        disabledApps = new Set(disabled.map(normalizeAppId).filter(Boolean));
        suggestAllApps = Boolean(all);
        suggestAllAppsToggle.checked = suggestAllApps;
        renderApps();
        const mode = suggestAllApps
            ? "All eligible apps are on. Switch one off to exclude it."
            : "Only the apps you enable will suggest.";
        setAppsStatus(detectedApps.length > 0
            ? `${mode} Changes apply right away.`
            : `${mode} Focus a text field with Write anywhere on to discover more apps.`, "idle");
    }
    catch {
        setAppsStatus("App controls are not available in this build.", "warn");
        renderApps();
    }
}
async function changeAppEnabled(appId, enabled) {
    const id = normalizeAppId(appId);
    const label = APP_NAMES[id] ?? id;
    if (!id)
        return;
    if (!window.__TAURI__) {
        setAppsStatus("App controls need the desktop app.", "warn");
        return;
    }
    setAppsStatus(`Saving ${label}…`);
    try {
        const disabled = await invoke("set_app_enabled", {
            appId: id,
            enabled,
        });
        if (suggestAllApps) {
            if (enabled)
                disabledApps.delete(id);
            else
                disabledApps.add(id);
        }
        else if (enabled) {
            enabledApps.add(id);
            disabledApps.delete(id);
        }
        else {
            enabledApps.delete(id);
            disabledApps.add(id);
        }
        disabledApps = new Set(disabled.map(normalizeAppId).filter(Boolean));
        renderApps();
        setAppsStatus(enabled ? `${label}: suggestions on.` : `${label}: suggestions off.`, "ok");
    }
    catch {
        setAppsStatus(`Could not save ${label}. Try again.`, "warn");
        void loadDisabledApps();
    }
}
async function changeSuggestAllApps(enabled) {
    if (!window.__TAURI__) {
        setAppsStatus("App controls need the desktop app.", "warn");
        return;
    }
    setAppsStatus(enabled
        ? "Enabling suggestions in all eligible apps…"
        : "Switching to the explicit app list…");
    try {
        suggestAllApps = await invoke("set_suggest_all_apps", { enabled });
        await loadDisabledApps();
        setAppsStatus(suggestAllApps
            ? "All eligible apps: suggestions on."
            : "Only the apps you enable will suggest.", "ok");
    }
    catch {
        setAppsStatus("Could not change the app mode. Try again.", "warn");
        suggestAllAppsToggle.checked = suggestAllApps;
    }
}
function updateProxyFields() {
    const on = useProxy.checked;
    proxyHost.disabled = !on;
    proxyPort.disabled = !on;
    proxyTest.disabled = !on;
}
async function testProxy() {
    if (!window.__TAURI__) {
        proxyStatus.textContent = "Proxy testing needs the desktop app.";
        proxyStatus.dataset.tone = "warn";
        return;
    }
    const host = proxyHost.value.trim();
    const port = Number(proxyPort.value);
    if (!host || !Number.isInteger(port) || port < 1 || port > 65535) {
        proxyStatus.textContent = "Enter a valid host and a port from 1 to 65535.";
        proxyStatus.dataset.tone = "warn";
        return;
    }
    proxyStatus.textContent = "Testing proxy…";
    proxyStatus.dataset.tone = "idle";
    try {
        const result = await invoke("desktop_test_proxy", {
            proxyHost: host,
            proxyPort: port,
        });
        proxyStatus.textContent = result;
        proxyStatus.dataset.tone = "ok";
    }
    catch (error) {
        proxyStatus.textContent = String(error).slice(0, 300);
        proxyStatus.dataset.tone = "warn";
    }
}
async function testAiEndpoint() {
    if (!window.__TAURI__) {
        networkAiTestStatus.textContent = "The AI test needs the desktop app.";
        networkAiTestStatus.dataset.tone = "warn";
        return;
    }
    networkAiTestStatus.textContent = "Testing cloud endpoint…";
    networkAiTestStatus.dataset.tone = "idle";
    try {
        const result = await invoke("desktop_test_ai");
        networkAiTestStatus.textContent = result;
        networkAiTestStatus.dataset.tone = "ok";
    }
    catch (error) {
        networkAiTestStatus.textContent = String(error).slice(0, 300);
        networkAiTestStatus.dataset.tone = "warn";
    }
}
function wireNetworkEvents() {
    useProxy.addEventListener("change", updateProxyFields);
    proxyTest.addEventListener("click", () => {
        void testProxy();
    });
    networkAiTest.addEventListener("click", () => {
        void testAiEndpoint();
    });
    updateProxyFields();
}
let updateDevBuild = false;
function setUpdateStatus(message, tone = "idle") {
    updateStatusText.textContent = message;
    updateStatusText.dataset.tone = tone;
}
function applyUpdateState(state) {
    updateDevBuild = Boolean(state.devBuild);
    updateVersion.textContent = `Version ${state.currentVersion}`;
    aboutVersion.textContent = `Version ${state.currentVersion}`;
    desktopSettings.autoUpdate = Boolean(state.autoUpdate);
    renderUpdateAuto();
    updateAuto.disabled = updateDevBuild;
    updateNow.disabled = Boolean(state.busy) || updateDevBuild;
    if (updateDevBuild) {
        setUpdateStatus("Development build: updates are off.", "idle");
    }
    else if (state.message) {
        const tone = state.message.toLowerCase().includes("failed") ? "warn" : "ok";
        setUpdateStatus(state.message, tone);
    }
}
async function loadUpdateState() {
    if (!window.__TAURI__)
        return;
    try {
        applyUpdateState(await invoke("desktop_update_state"));
    }
    catch {
        /* update status is best-effort */
    }
}
async function runUpdateNow() {
    if (!window.__TAURI__)
        return;
    updateNow.disabled = true;
    setUpdateStatus("Checking for updates…", "idle");
    try {
        await invoke("desktop_update_now");
    }
    catch (error) {
        updateNow.disabled = updateDevBuild;
        setUpdateStatus(String(error).slice(0, 300), "warn");
    }
}
async function toggleAutoUpdate() {
    if (!window.__TAURI__)
        return;
    const enabled = !desktopSettings.autoUpdate;
    updateAuto.disabled = true;
    try {
        const state = await invoke("desktop_update_auto", { enabled });
        applyUpdateState(state);
        if (state.devBuild)
            return;
        if (state.autoUpdate) {
            setUpdateStatus("Automatic updates enabled. Checking now…", "ok");
        }
        else {
            setUpdateStatus("Automatic updates off. You will still be notified when an update is available.", "idle");
        }
    }
    catch (error) {
        updateAuto.disabled = updateDevBuild;
        setUpdateStatus(String(error).slice(0, 300), "warn");
    }
}
function wireUpdateEvents() {
    updateNow.addEventListener("click", () => {
        void runUpdateNow();
    });
    updateAuto.addEventListener("click", () => {
        void toggleAutoUpdate();
    });
    window.__TAURI__?.event?.listen("lekhok-update-status", (event) => {
        const payload = event.payload;
        if (!payload)
            return;
        let text = payload.message || "";
        if (payload.state === "downloading" && typeof payload.percent === "number") {
            text += ` ${payload.percent}%`;
        }
        const running = ["checking", "downloading", "verifying", "ready"].includes(payload.state);
        updateNow.disabled = running || updateDevBuild;
        updateAuto.disabled = updateDevBuild;
        const tone = payload.state === "error"
            ? "warn"
            : payload.state === "up-to-date" || payload.state === "ready"
                ? "ok"
                : "idle";
        setUpdateStatus(text, tone);
    });
}
function setIssuesStatus(target, message, tone = "idle") {
    target.textContent = message;
    target.dataset.tone = tone;
}
function renderIssues(issues) {
    issuesList.replaceChildren();
    if (issues.length === 0) {
        const empty = document.createElement("p");
        empty.className = "muted";
        empty.textContent = "No issues recorded.";
        issuesList.append(empty);
        return;
    }
    for (const issue of issues) {
        const row = document.createElement("div");
        row.className = "issue-row";
        const head = document.createElement("div");
        head.className = "issue-head";
        const code = document.createElement("strong");
        code.textContent = issue.code;
        const time = document.createElement("span");
        time.className = "muted";
        time.textContent = new Date(issue.atUnix * 1000).toLocaleString();
        head.append(code, time);
        const meta = document.createElement("div");
        meta.className = "issue-meta";
        if (issue.sent && issue.githubNumber !== null) {
            const badge = document.createElement("span");
            badge.className = "issue-status issue-status-sent";
            badge.textContent = `Sent #${issue.githubNumber}`;
            meta.append(badge);
            if (issue.githubUrl) {
                const link = document.createElement("button");
                link.type = "button";
                link.className = "link-button issue-link";
                link.textContent = "Open on GitHub";
                link.addEventListener("click", () => {
                    if (issue.githubNumber === null)
                        return;
                    void invoke("github_issue_open", { number: issue.githubNumber }).catch((error) => {
                        setIssuesStatus(issuesStatus, String(error).slice(0, 260), "warn");
                    });
                });
                meta.append(link);
            }
        }
        else {
            const badge = document.createElement("span");
            badge.className = "issue-status";
            badge.textContent = "Not sent";
            const report = document.createElement("button");
            report.type = "button";
            report.className = "ghost issue-report-button";
            report.textContent = "Report Now";
            report.addEventListener("click", () => {
                void reportIssueNow(issue, report);
            });
            meta.append(badge, report);
        }
        const message = document.createElement("p");
        message.textContent = issue.message;
        row.append(head, meta, message);
        issuesList.append(row);
    }
}
async function loadIssues(announce = false) {
    if (!window.__TAURI__)
        return;
    try {
        const issues = await invoke("issues_local_list");
        renderIssues(issues);
        if (announce) {
            setIssuesStatus(issuesStatus, `Refreshed ${issues.length} local ${issues.length === 1 ? "issue" : "issues"}.`, "ok");
        }
    }
    catch (error) {
        setIssuesStatus(issuesStatus, String(error).slice(0, 260), "warn");
    }
}
async function reportIssueNow(issue, button) {
    if (!window.__TAURI__)
        return;
    if (button) {
        button.disabled = true;
        button.textContent = "Reporting…";
    }
    setIssuesStatus(issuesStatus, `Reporting ${issue.code} to GitHub…`, "idle");
    try {
        const updated = await invoke("issue_report_now", {
            issueId: issue.id,
        });
        await loadIssues();
        setIssuesStatus(issuesStatus, updated.githubNumber !== null
            ? `Reported as GitHub issue #${updated.githubNumber}.`
            : "Issue reported to GitHub.", "ok");
    }
    catch (error) {
        if (button) {
            button.disabled = false;
            button.textContent = "Report Now";
        }
        setIssuesStatus(issuesStatus, String(error).slice(0, 280), "warn");
    }
}
async function clearIssues() {
    if (!window.__TAURI__)
        return;
    try {
        await invoke("desktop_clear_issues");
        renderIssues([]);
        setIssuesStatus(issuesStatus, "Local issues and report status cleared.", "ok");
    }
    catch (error) {
        setIssuesStatus(issuesStatus, String(error).slice(0, 260), "warn");
    }
}
function renderGitHubTokenStatus(status) {
    githubTokenStatus.textContent = status.message;
    githubTokenStatus.dataset.tone = status.hasToken ? "ok" : "idle";
    githubTokenRemove.disabled = !status.hasToken || !window.__TAURI__;
}
async function loadGitHubTokenStatus() {
    if (!window.__TAURI__)
        return;
    try {
        renderGitHubTokenStatus(await invoke("github_token_status"));
    }
    catch (error) {
        setIssuesStatus(githubConnectionMessage, String(error).slice(0, 260), "warn");
    }
}
async function saveGitHubToken() {
    if (!window.__TAURI__)
        return;
    const token = githubTokenInput.value.trim();
    if (!token) {
        setIssuesStatus(githubConnectionMessage, "Enter a GitHub token first.", "warn");
        return;
    }
    githubTokenSave.disabled = true;
    setIssuesStatus(githubConnectionMessage, "Saving token in Windows Credential Manager…", "idle");
    try {
        const status = await invoke("github_token_save", {
            token,
        });
        githubTokenInput.value = "";
        renderGitHubTokenStatus(status);
        setIssuesStatus(githubConnectionMessage, "GitHub token saved in Windows Credential Manager.", "ok");
    }
    catch (error) {
        setIssuesStatus(githubConnectionMessage, String(error).slice(0, 260), "warn");
    }
    finally {
        githubTokenSave.disabled = false;
    }
}
async function testGitHubConnection() {
    if (!window.__TAURI__)
        return;
    githubTokenTest.disabled = true;
    setIssuesStatus(githubConnectionMessage, "Testing GitHub connection…", "idle");
    try {
        const result = await invoke("github_token_test");
        setIssuesStatus(githubConnectionMessage, result.message, result.connected && result.issuesEnabled ? "ok" : "warn");
    }
    catch (error) {
        setIssuesStatus(githubConnectionMessage, String(error).slice(0, 280), "warn");
    }
    finally {
        githubTokenTest.disabled = false;
    }
}
async function removeGitHubToken() {
    if (!window.__TAURI__)
        return;
    githubTokenRemove.disabled = true;
    try {
        const status = await invoke("github_token_remove");
        githubTokenInput.value = "";
        renderGitHubTokenStatus(status);
        setIssuesStatus(githubConnectionMessage, "GitHub token removed from Windows Credential Manager.", "ok");
    }
    catch (error) {
        setIssuesStatus(githubConnectionMessage, String(error).slice(0, 260), "warn");
    }
}
function renderGitHubIssues(issues) {
    githubIssuesList.replaceChildren();
    if (issues.length === 0) {
        const empty = document.createElement("p");
        empty.className = "muted";
        empty.textContent = "No open GitHub issues found.";
        githubIssuesList.append(empty);
        return;
    }
    for (const issue of issues) {
        const row = document.createElement("div");
        row.className = "issue-row";
        const head = document.createElement("div");
        head.className = "issue-head";
        const title = document.createElement("strong");
        title.textContent = `#${issue.number} · ${issue.title}`;
        const state = document.createElement("span");
        state.className = "issue-status issue-state-open";
        state.textContent = "Open";
        head.append(title, state);
        const meta = document.createElement("div");
        meta.className = "issue-meta";
        const updated = document.createElement("span");
        updated.className = "muted";
        const parsed = new Date(issue.updatedAt);
        updated.textContent = Number.isNaN(parsed.getTime())
            ? `Updated ${issue.updatedAt}`
            : `Updated ${parsed.toLocaleString()}`;
        const link = document.createElement("button");
        link.type = "button";
        link.className = "link-button issue-link";
        link.textContent = "Open on GitHub";
        link.addEventListener("click", () => {
            void invoke("github_issue_open", { number: issue.number }).catch((error) => {
                setIssuesStatus(githubIssuesStatus, String(error).slice(0, 260), "warn");
            });
        });
        meta.append(updated, link);
        row.append(head, meta);
        githubIssuesList.append(row);
    }
}
async function loadGitHubIssues(announce = true) {
    if (!window.__TAURI__)
        return;
    githubIssuesRefresh.disabled = true;
    if (announce) {
        setIssuesStatus(githubIssuesStatus, "Fetching open GitHub issues…", "idle");
    }
    try {
        const issues = await invoke("github_issues_list");
        renderGitHubIssues(issues);
        setIssuesStatus(githubIssuesStatus, issues.length === 0
            ? "No open GitHub issues found."
            : `Fetched ${issues.length} open GitHub ${issues.length === 1 ? "issue" : "issues"}.`, "ok");
    }
    catch (error) {
        setIssuesStatus(githubIssuesStatus, String(error).slice(0, 280), "warn");
    }
    finally {
        githubIssuesRefresh.disabled = false;
    }
}
const SETTINGS_PANELS = {
    appearance: {
        title: "Appearance",
        description: "Choose the theme you write in.",
    },
    "ghost-appearance": {
        title: "Ghost appearance",
        description: "Adjust the inline ghost line opacity, color and weight.",
    },
    "writing-language": {
        title: "Writing language",
        description: "Autocomplete follows the script and keyboard you choose.",
    },
    dictionary: {
        title: "Offline Dictionary",
        description: "Download or install an open-license dictionary pack for local meanings and typo fixes.",
    },
    "learned-data": {
        title: "Learned Data",
        description: "Review, edit and remove words, phrases and corrections learned on this computer.",
    },
    shortcuts: {
        title: "Keyboard shortcuts",
        description: "Rebind global shortcuts and ghost-line keys.",
    },
    startup: {
        title: "Startup & window",
        description: "Control how Lekhok starts, hides to the tray and opens the floating bar.",
    },
    "lekhok-ai": {
        title: "Lekhok AI settings",
        description: "Control when Lekhok asks a model for continuations, grammar and typos.",
    },
    "local-ai": {
        title: "Local AI Model",
        description: "On-device models, verified local packs and offline runtime options.",
    },
    "cloud-ai": {
        title: "Cloud AI Model and BYOK",
        description: "Choose a provider, endpoint and API key. Keys stay in Windows Credential Manager.",
    },
    "google-translate": {
        title: "Google Translate dictionary",
        description: "Optional experimental Google Translate web dictionary on an explicit meaning shortcut after local dictionaries miss.",
    },
    network: {
        title: "Network & Proxy",
        description: "Manual proxy settings and endpoint tests for cloud AI and model downloads.",
    },
    apps: {
        title: "Apps accession permission",
        description: "Choose where Write anywhere may read the focused field and what stays private.",
    },
    sync: {
        title: "Sync",
        description: "Sync encrypted settings, permissions and learned data through one shared app.lekhok.desktop folder in Google Drive.",
    },
    backup: {
        title: "Backup",
        description: "Manual encrypted .lekbackup backup and restore on this computer.",
    },
    update: {
        title: "Update",
        description: "Check for a newer build and choose whether preview updates install automatically.",
    },
    diagnostics: {
        title: "Ghost activity & diagnostics",
        description: "Session-only ghost metrics and metadata-only Write-anywhere diagnostics.",
    },
    issues: {
        title: "Issues",
        description: "Manage local error metadata and report issues directly to GitHub.",
    },
    about: {
        title: "About",
        description: "Lekhok — a private, on-device Bengali + English predictive writer.",
    },
    help: {
        title: "Help",
        description: "Quick reference for search, shortcuts, privacy rules and troubleshooting.",
    },
};
const SETTINGS_DEEP_LINKS = {
    appearance: "appearance",
    "ghost-appearance": "ghost-appearance",
    "writing-language": "writing-language",
    dictionary: "dictionary",
    "learned-data": "learned-data",
    learned: "learned-data",
    shortcuts: "shortcuts",
    shortcut: "shortcuts",
    start: "startup",
    startup: "startup",
    "lekhok-ai": "lekhok-ai",
    "local-ai": "local-ai",
    local: "local-ai",
    "cloud-ai": "cloud-ai",
    ai: "cloud-ai",
    "google-translate": "google-translate",
    translate: "google-translate",
    translation: "google-translate",
    network: "network",
    apps: "apps",
    backup: "backup",
    "backup-sync": "sync",
    drive: "sync",
    sync: "sync",
    "manual-backup": "backup",
    "data-backup": "backup",
    update: "update",
    updates: "update",
    diagnostics: "diagnostics",
    issues: "issues",
    details: "issues",
    about: "about",
    developer: "about",
    help: "help",
};
let activeSettingsPanel = "appearance";
let settingsSearchEntries = [];
const SETTINGS_SEARCH_SELECTOR = [
    ".toggle-row",
    ".shortcut-row",
    ".theme-option",
    ".choice",
    ".field",
    ".preset-group",
    ".app-master",
    ".app-toggle",
    ".local-model",
    ".local-runtime",
    ".stat-grid",
    ".settings-about-card",
    ".settings-help-card",
    ".sheet-section-head",
    ".row",
].join(",");
function normalizeSettingsText(text) {
    return text.replace(/\s+/g, " ").trim();
}
function settingsEntryLabel(element) {
    const primary = element.querySelector(":scope > span > strong, :scope > .shortcut-label > strong, :scope > .app-toggle-text > strong, :scope > strong, :scope > .sheet-section-head > h3, :scope > .preset-label");
    if (primary?.textContent?.trim()) {
        return normalizeSettingsText(primary.textContent);
    }
    if (element.matches(".field")) {
        const span = element.querySelector(":scope > span");
        if (span?.textContent?.trim()) {
            return normalizeSettingsText(span.textContent).slice(0, 72);
        }
    }
    if (element.matches(".stat-grid"))
        return "Ghost activity statistics";
    if (element.matches(".local-runtime"))
        return "Local runtime status";
    if (element.matches(".row")) {
        const button = element.querySelector("button");
        if (button?.textContent?.trim()) {
            return normalizeSettingsText(button.textContent);
        }
    }
    const fallback = element.querySelector("strong, h3, .preset-label");
    if (fallback?.textContent?.trim()) {
        return normalizeSettingsText(fallback.textContent);
    }
    return normalizeSettingsText(element.textContent ?? "").slice(0, 64);
}
function buildSettingsSearchIndex() {
    const entries = [];
    settingsBody
        .querySelectorAll(".settings-panel")
        .forEach((panel) => {
        const key = panel.dataset.settingsPanel;
        if (!key || !SETTINGS_PANELS[key])
            return;
        const info = SETTINGS_PANELS[key];
        panel
            .querySelectorAll(SETTINGS_SEARCH_SELECTOR)
            .forEach((element) => {
            if (element.closest(".settings-panel") !== panel)
                return;
            const hiddenAncestor = element.closest("[hidden]");
            if (hiddenAncestor &&
                !hiddenAncestor.classList.contains("settings-panel")) {
                return;
            }
            const label = settingsEntryLabel(element);
            if (!label)
                return;
            const attributeText = Array.from(element.querySelectorAll("input, select, textarea, button"))
                .map((node) => `${node.getAttribute("aria-label") ?? ""} ${node.getAttribute("placeholder") ?? ""} ${node.getAttribute("title") ?? ""}`)
                .join(" ");
            const haystack = normalizeSettingsText(`${info.title} ${info.description} ${label} ${element.textContent ?? ""} ${attributeText}`).toLowerCase();
            const context = normalizeSettingsText(element.closest(".sheet-section")?.querySelector(".sheet-section-head .muted")?.textContent ??
                info.description);
            entries.push({
                panel: key,
                label,
                context,
                haystack,
                element,
            });
        });
    });
    settingsSearchEntries = entries;
}
function escapeSettingsSearchTerm(value) {
    return value.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}
function appendHighlightedSettingsText(parent, text, query) {
    const terms = query
        .trim()
        .split(/\s+/)
        .filter(Boolean)
        .map(escapeSettingsSearchTerm);
    if (terms.length === 0) {
        parent.textContent = text;
        return;
    }
    const regex = new RegExp(`(${terms.join("|")})`, "gi");
    let last = 0;
    let match;
    while ((match = regex.exec(text)) !== null) {
        if (match.index > last) {
            parent.append(document.createTextNode(text.slice(last, match.index)));
        }
        const mark = document.createElement("mark");
        mark.textContent = match[0];
        parent.append(mark);
        last = match.index + match[0].length;
        if (match[0].length === 0)
            regex.lastIndex += 1;
    }
    if (last < text.length) {
        parent.append(document.createTextNode(text.slice(last)));
    }
}
function clearSettingsSearch(focusInput) {
    settingsSearch.value = "";
    settingsSearchClear.hidden = true;
    settingsNav.hidden = false;
    settingsSearchResults.hidden = true;
    settingsSearchResults.replaceChildren();
    if (focusInput)
        settingsSearch.focus();
}
function renderSettingsSearch() {
    const query = settingsSearch.value.trim();
    const terms = query.toLowerCase().split(/\s+/).filter(Boolean);
    settingsSearchClear.hidden = query.length === 0;
    if (terms.length === 0) {
        clearSettingsSearch(false);
        return;
    }
    if (settingsSearchEntries.length === 0)
        buildSettingsSearchIndex();
    settingsNav.hidden = true;
    settingsSearchResults.hidden = false;
    settingsSearchResults.replaceChildren();
    const matches = settingsSearchEntries
        .filter((entry) => terms.every((term) => entry.haystack.includes(term)))
        .slice(0, 48);
    if (matches.length === 0) {
        const empty = document.createElement("p");
        empty.className = "settings-result-empty";
        empty.textContent = `No settings match “${query}”.`;
        settingsSearchResults.append(empty);
        return;
    }
    const groupCounts = new Map();
    for (const entry of matches) {
        const count = groupCounts.get(entry.panel) ?? 0;
        if (count >= 8)
            continue;
        if (count === 0) {
            const heading = document.createElement("p");
            heading.className = "settings-result-group";
            heading.textContent = SETTINGS_PANELS[entry.panel].title;
            settingsSearchResults.append(heading);
        }
        const button = document.createElement("button");
        button.type = "button";
        button.className = "settings-result";
        const label = document.createElement("strong");
        appendHighlightedSettingsText(label, entry.label, query);
        const context = document.createElement("small");
        appendHighlightedSettingsText(context, entry.context.slice(0, 110), query);
        button.append(label, context);
        button.addEventListener("click", () => {
            clearSettingsSearch(false);
            activateSettingsPanel(entry.panel, entry.element);
        });
        settingsSearchResults.append(button);
        groupCounts.set(entry.panel, count + 1);
    }
}
function activateSettingsPanel(key, scrollTarget) {
    const panelKey = SETTINGS_PANELS[key]
        ? key
        : "appearance";
    activeSettingsPanel = panelKey;
    settingsNav
        .querySelectorAll(".settings-nav-item")
        .forEach((button) => {
        if (button.dataset.settingsTarget === panelKey) {
            button.setAttribute("aria-current", "true");
        }
        else {
            button.removeAttribute("aria-current");
        }
    });
    settingsBody
        .querySelectorAll(".settings-panel")
        .forEach((panel) => {
        panel.hidden = panel.dataset.settingsPanel !== panelKey;
    });
    const info = SETTINGS_PANELS[panelKey];
    settingsPanelTitle.textContent = info.title;
    settingsPanelDescription.textContent = info.description;
    if (panelKey === "learned-data") {
        void loadLearnedData();
    }
    if (panelKey === "sync" || panelKey === "backup") {
        void refreshBackupStatus();
    }
    if (panelKey === "shortcuts") {
        void refreshShortcutLiveState();
    }
    if (panelKey === "issues") {
        void loadIssues();
        void loadGitHubTokenStatus();
        void loadGitHubIssues(false);
    }
    if (!scrollTarget) {
        settingsBody.scrollTop = 0;
        return;
    }
    window.requestAnimationFrame(() => {
        const reducedMotion = window.matchMedia?.("(prefers-reduced-motion: reduce)")?.matches ??
            false;
        scrollTarget.scrollIntoView({
            behavior: reducedMotion ? "auto" : "smooth",
            block: "center",
        });
        scrollTarget.classList.remove("settings-highlight");
        void scrollTarget.offsetWidth;
        scrollTarget.classList.add("settings-highlight");
        window.setTimeout(() => scrollTarget.classList.remove("settings-highlight"), 1400);
    });
}
function wireSettingsNavigation() {
    settingsNav.addEventListener("click", (event) => {
        const button = event.target.closest(".settings-nav-item");
        const key = button?.dataset.settingsTarget;
        if (!key || !SETTINGS_PANELS[key])
            return;
        clearSettingsSearch(false);
        activateSettingsPanel(key);
    });
    settingsSearch.addEventListener("focus", () => {
        buildSettingsSearchIndex();
    });
    settingsSearch.addEventListener("input", () => {
        renderSettingsSearch();
    });
    settingsSearchClear.addEventListener("click", () => {
        clearSettingsSearch(true);
    });
    settingsSearch.addEventListener("keydown", (event) => {
        if (event.key === "Enter") {
            const first = settingsSearchResults.querySelector(".settings-result");
            if (first) {
                event.preventDefault();
                first.click();
            }
        }
        else if (event.key === "ArrowDown") {
            const first = settingsSearchResults.querySelector(".settings-result");
            if (first) {
                event.preventDefault();
                first.focus();
            }
        }
    });
    settingsSearchResults.addEventListener("keydown", (event) => {
        if (event.key !== "ArrowDown" && event.key !== "ArrowUp")
            return;
        const buttons = Array.from(settingsSearchResults.querySelectorAll(".settings-result"));
        const index = buttons.indexOf(document.activeElement);
        if (index < 0)
            return;
        if (event.key === "ArrowUp" && index === 0) {
            event.preventDefault();
            settingsSearch.focus();
            return;
        }
        event.preventDefault();
        const next = event.key === "ArrowDown"
            ? Math.min(buttons.length - 1, index + 1)
            : Math.max(0, index - 1);
        buttons[next]?.focus();
    });
}
let dictionaryCatalog = [];
let dictionaryDownloading = "";
let dictionaryInstalling = false;
function renderDictionaryStatus(status) {
    if (status.installed) {
        const entryLabel = `${status.entryCount} ${status.entryCount === 1 ? "entry" : "entries"}`;
        const formsLabel = `${status.validWordCount} valid forms`;
        const sha = status.sha256 ? `SHA-256 ${status.sha256.slice(0, 16)}…` : "";
        dictionaryStatus.textContent = `${status.id} ${status.version}`.trim();
        dictionaryLicense.textContent = [entryLabel, formsLabel, status.license, status.attribution, status.source, sha]
            .filter(Boolean)
            .join(" · ");
        dictionaryReverify.disabled = false;
        dictionaryRemove.disabled = false;
    }
    else {
        dictionaryStatus.textContent = "No pack installed";
        dictionaryLicense.textContent =
            "No dictionary pack installed. Install a .lekhokdict file with license, attribution and source metadata.";
        dictionaryReverify.disabled = true;
        dictionaryRemove.disabled = true;
    }
}
function renderDictionaryCatalog() {
    dictionaryCatalogList.replaceChildren();
    for (const entry of dictionaryCatalog) {
        const row = document.createElement("div");
        row.className = "local-model dictionary-pack";
        const text = document.createElement("div");
        text.className = "local-model-text";
        const title = document.createElement("strong");
        title.textContent = `${entry.name} · v${entry.version}`;
        const description = document.createElement("small");
        description.textContent = entry.description;
        const stats = document.createElement("small");
        stats.textContent = `${entry.languages} · ${entry.entryCount} entries · ${entry.validWordCount} valid forms · ${formatBytes(entry.bytes)}`;
        const license = document.createElement("small");
        license.textContent = `License: ${entry.license}`;
        const attribution = document.createElement("small");
        attribution.textContent = `Attribution: ${entry.attribution}`;
        const sha = document.createElement("small");
        sha.textContent = `SHA-256: ${entry.sha256}`;
        text.append(title, description, stats, license, attribution, sha);
        const actions = document.createElement("div");
        actions.className = "pause-group";
        const upToDate = entry.installed && entry.installedVersion === entry.version;
        if (upToDate) {
            const badge = document.createElement("span");
            badge.className = "muted";
            badge.textContent = "Installed";
            actions.append(badge);
        }
        else {
            if (entry.installed && entry.installedVersion) {
                const badge = document.createElement("span");
                badge.className = "muted";
                badge.textContent = `Update from ${entry.installedVersion}`;
                actions.append(badge);
            }
            const install = document.createElement("button");
            install.type = "button";
            install.className = "ghost";
            install.textContent =
                dictionaryDownloading === entry.id
                    ? "Downloading…"
                    : entry.installed
                        ? "Download update"
                        : "Download & install";
            install.disabled = dictionaryDownloading !== "";
            install.addEventListener("click", () => {
                void downloadDictionaryFromCatalog(entry.id);
            });
            actions.append(install);
        }
        const release = document.createElement("button");
        release.type = "button";
        release.className = "ghost";
        release.textContent = "Release page";
        release.addEventListener("click", () => {
            void openDictionaryRelease(entry.id);
        });
        actions.append(release);
        row.append(text, actions);
        dictionaryCatalogList.append(row);
    }
}
async function loadDictionaryCatalog() {
    if (!window.__TAURI__) {
        dictionaryCatalogStatus.textContent = "The download list needs the desktop app.";
        return;
    }
    try {
        dictionaryCatalog = await invoke("dictionary_catalog");
        renderDictionaryCatalog();
        const count = dictionaryCatalog.length;
        dictionaryCatalogStatus.textContent =
            count > 0
                ? `${count} open-license pack${count === 1 ? "" : "s"} available. Nothing is downloaded until you click a button; each file is checked against its pinned SHA-256 before install.`
                : "No downloadable dictionary packs are configured.";
    }
    catch (error) {
        dictionaryCatalogStatus.textContent = String(error);
    }
}
async function downloadDictionaryFromCatalog(id) {
    if (!window.__TAURI__ || dictionaryDownloading)
        return;
    dictionaryDownloading = id;
    renderDictionaryCatalog();
    refreshSetupNav();
    dictionaryDownloadProgress.hidden = false;
    dictionaryDownloadBar.style.width = "0%";
    dictionaryDownloadText.textContent = "Starting download…";
    dictionaryCatalogStatus.textContent =
        "Downloading and verifying. Nothing is installed until the pinned SHA-256 matches.";
    try {
        const status = await invoke("dictionary_download_install", { id });
        dictionaryDownloading = "";
        dictionaryDownloadProgress.hidden = true;
        renderDictionaryStatus(status);
        dictionaryHint.textContent = `Downloaded and installed ${status.id} ${status.version}.`;
        await loadDictionaryCatalog();
        dictionaryCatalogStatus.textContent = `Installed ${status.id} ${status.version}. Offline dictionary meanings and dictionary typo suggestions are now on; you can turn either off in Settings.`;
        if (setupHelperActive) {
            dictionaryMeanings.checked = true;
            dictionaryTypos.checked = true;
            desktopSettings.dictionaryMeanings = true;
            desktopSettings.dictionaryTypos = true;
        }
        else {
            await loadDesktopSettings();
        }
        refreshSetupNav();
    }
    catch (error) {
        dictionaryDownloading = "";
        dictionaryDownloadProgress.hidden = true;
        dictionaryCatalogStatus.textContent = String(error);
        renderDictionaryCatalog();
        refreshSetupNav();
    }
}
function handleDictionaryDownload(event) {
    if (event.id !== dictionaryDownloading)
        return;
    if (event.phase === "downloading" || event.phase === "verified") {
        const received = event.downloaded ?? 0;
        const total = event.total ?? 0;
        const percent = total > 0 ? Math.min(100, (received / total) * 100) : 0;
        dictionaryDownloadBar.style.width = `${percent.toFixed(1)}%`;
        dictionaryDownloadText.textContent =
            event.phase === "verified"
                ? "SHA-256 verified. Installing…"
                : `${formatBytes(received)} of ${formatBytes(total)}`;
        return;
    }
    if (event.phase === "error") {
        dictionaryDownloading = "";
        dictionaryDownloadProgress.hidden = true;
        dictionaryCatalogStatus.textContent = event.message ?? "Dictionary download failed.";
        renderDictionaryCatalog();
        refreshSetupNav();
    }
}
async function openDictionaryRelease(id) {
    if (!window.__TAURI__)
        return;
    try {
        await invoke("dictionary_open_release", { id });
    }
    catch (error) {
        dictionaryCatalogStatus.textContent = String(error);
    }
}
async function loadDictionaryStatus(announce = false) {
    if (!window.__TAURI__)
        return;
    try {
        const status = await invoke("dictionary_status");
        renderDictionaryStatus(status);
        if (announce) {
            dictionaryHint.textContent = status.installed
                ? "Dictionary pack verified."
                : "No dictionary pack installed.";
        }
    }
    catch (error) {
        dictionaryLicense.textContent = String(error);
    }
}
async function installDictionaryPack() {
    if (!window.__TAURI__)
        return;
    dictionaryInstalling = true;
    refreshSetupNav();
    try {
        const path = await invoke("dictionary_pick");
        if (!path)
            return;
        dictionaryHint.textContent = "Installing and verifying dictionary pack…";
        const status = await invoke("dictionary_install", { path });
        renderDictionaryStatus(status);
        dictionaryHint.textContent = `Installed ${status.id} ${status.version}. Offline dictionary meanings and dictionary typo suggestions are now on; you can turn either off in Settings.`;
        void loadDictionaryCatalog();
        if (setupHelperActive) {
            dictionaryMeanings.checked = true;
            dictionaryTypos.checked = true;
            desktopSettings.dictionaryMeanings = true;
            desktopSettings.dictionaryTypos = true;
        }
        else {
            void loadDesktopSettings();
        }
    }
    catch (error) {
        dictionaryHint.textContent = String(error);
    }
    finally {
        dictionaryInstalling = false;
        refreshSetupNav();
    }
}
async function reverifyDictionaryPack() {
    if (!window.__TAURI__)
        return;
    try {
        const status = await invoke("dictionary_reverify");
        renderDictionaryStatus(status);
        dictionaryHint.textContent = status.installed
            ? "Dictionary pack verified."
            : "No dictionary pack installed.";
        void loadDictionaryCatalog();
    }
    catch (error) {
        dictionaryHint.textContent = String(error);
    }
}
async function removeDictionaryPack() {
    if (!window.__TAURI__)
        return;
    try {
        const status = await invoke("dictionary_remove");
        renderDictionaryStatus(status);
        dictionaryHint.textContent = "Dictionary pack removed.";
        void loadDictionaryCatalog();
    }
    catch (error) {
        dictionaryHint.textContent = String(error);
    }
}
let sharedDictionaryInfo = null;
let sharedDictionarySyncing = false;
let sharedSuggestions = [];
function renderSharedDictionary(info) {
    sharedDictionaryInfo = info;
    sharedDictionaryStatus.textContent = info.installed
        ? `${info.id} ${info.version}`
        : `Not synced (available ${info.availableVersion})`;
    const details = info.installed
        ? [
            `${info.entryCount} entries`,
            `${info.validWordCount} valid forms`,
            info.license,
            info.sha256 ? `SHA-256 ${info.sha256.slice(0, 16)}…` : "",
        ]
        : [`Available ${info.availableVersion}`, `${formatBytes(info.bytes)}`];
    sharedDictionaryLicense.textContent = details.filter(Boolean).join(" · ");
    sharedDictionarySync.disabled = sharedDictionarySyncing;
    sharedDictionarySync.textContent = sharedDictionarySyncing
        ? "Syncing…"
        : info.installed
            ? "Sync shared dictionary"
            : "Sync shared dictionary";
}
async function loadSharedDictionaryStatus() {
    if (!window.__TAURI__)
        return;
    try {
        renderSharedDictionary(await invoke("shared_dictionary_status"));
    }
    catch (error) {
        sharedDictionaryHint.textContent = String(error);
    }
}
async function syncSharedDictionary() {
    if (!window.__TAURI__ || sharedDictionarySyncing)
        return;
    sharedDictionarySyncing = true;
    sharedDictionaryProgress.hidden = false;
    sharedDictionaryProgressBar.style.width = "0%";
    sharedDictionaryProgressText.textContent = "Syncing shared dictionary…";
    sharedDictionaryHint.textContent =
        "Downloading and verifying the shared side dictionary; nothing is uploaded.";
    if (sharedDictionaryInfo)
        renderSharedDictionary(sharedDictionaryInfo);
    try {
        const info = await invoke("shared_dictionary_sync");
        sharedDictionarySyncing = false;
        sharedDictionaryProgress.hidden = true;
        renderSharedDictionary(info);
        sharedDictionaryHint.textContent = `Synced ${info.id} ${info.version}. Lookups now check the installed pack, then this shared dictionary, then optional AI.`;
        if (!setupHelperActive) {
            await loadDesktopSettings();
        }
        await loadSharedSuggestions();
    }
    catch (error) {
        sharedDictionarySyncing = false;
        sharedDictionaryProgress.hidden = true;
        sharedDictionaryHint.textContent = String(error);
        if (sharedDictionaryInfo)
            renderSharedDictionary(sharedDictionaryInfo);
    }
}
function renderSharedSuggestions() {
    sharedSuggestionsList.replaceChildren();
    const count = sharedSuggestions.length;
    sharedSuggestionsCount.textContent = `${count} pending`;
    sharedSuggestionsExport.disabled = count === 0;
    sharedSuggestionsClear.disabled = count === 0;
    for (const item of sharedSuggestions) {
        const row = document.createElement("div");
        row.className = "local-model";
        const text = document.createElement("div");
        text.className = "local-model-text";
        const title = document.createElement("strong");
        title.textContent = `${item.query} · ${item.language}${item.pos ? ` · ${item.pos}` : ""}`;
        const meanings = document.createElement("small");
        meanings.textContent = `Meanings: ${[...item.meanings, ...item.translations].join(" · ") || "(none)"}`;
        const license = document.createElement("small");
        license.textContent = [item.source, item.license, item.attribution]
            .filter(Boolean)
            .join(" · ");
        text.append(title, meanings, license);
        row.append(text);
        sharedSuggestionsList.append(row);
    }
}
async function loadSharedSuggestions() {
    if (!window.__TAURI__)
        return;
    try {
        sharedSuggestions = await invoke("shared_dictionary_suggestions");
        renderSharedSuggestions();
    }
    catch (error) {
        sharedDictionaryHint.textContent = String(error);
    }
}
async function exportSharedSuggestions() {
    if (!window.__TAURI__ || sharedSuggestions.length === 0)
        return;
    try {
        const path = await invoke("shared_dictionary_suggestions_export");
        if (path) {
            sharedDictionaryHint.textContent = `Exported pending suggestions to ${path}. Nothing was uploaded.`;
        }
    }
    catch (error) {
        sharedDictionaryHint.textContent = String(error);
    }
}
async function clearSharedSuggestions() {
    if (!window.__TAURI__ || sharedSuggestions.length === 0)
        return;
    if (!window.confirm(`Clear ${sharedSuggestions.length} pending shared-dictionary suggestion(s)?`)) {
        return;
    }
    try {
        await invoke("shared_dictionary_suggestions_clear");
        sharedSuggestions = [];
        renderSharedSuggestions();
        sharedDictionaryHint.textContent = "Pending shared-dictionary suggestions cleared.";
    }
    catch (error) {
        sharedDictionaryHint.textContent = String(error);
    }
}
function handleSharedDictionarySync(event) {
    if (event.phase === "downloading" || event.phase === "verified") {
        const received = event.downloaded ?? 0;
        const total = event.total ?? 0;
        const percent = total > 0 ? Math.min(100, (received / total) * 100) : 0;
        sharedDictionaryProgress.hidden = false;
        sharedDictionaryProgressBar.style.width = `${percent.toFixed(1)}%`;
        sharedDictionaryProgressText.textContent =
            event.phase === "verified"
                ? "SHA-256 verified. Caching…"
                : `${formatBytes(received)} of ${formatBytes(total)}`;
        return;
    }
    if (event.phase === "error") {
        sharedDictionaryProgress.hidden = true;
        sharedDictionaryHint.textContent = event.message ?? "Shared dictionary sync failed.";
    }
}
let learnedData = {
    summary: { words: 0, phrases: 0, bigrams: 0, trigrams: 0, corrections: 0, forgotten: 0, profileBytes: 0 },
    words: [],
    phrases: [],
    corrections: [],
    profilePath: "",
    truncated: false,
};
let learnedKind = "words";
let learnedQuery = "";
let learnedSearchTimer = null;
let editingLearned = null;
let learnedVisibleKeys = [];
let learnedRepairBusy = false;
let learnedRepairHasBackup = false;
const selectedLearned = new Set();
async function loadLearnedData() {
    if (!window.__TAURI__)
        return;
    try {
        learnedData = await invoke("learned_data_snapshot", {
            query: learnedQuery,
            limit: 200,
        });
        renderLearnedData();
    }
    catch (error) {
        learnedDataStatus.textContent = String(error);
    }
}
function learnedEmptyText() {
    return learnedQuery.trim()
        ? "No learned entries match that search."
        : "No learned entries in this category yet.";
}
function makeLearnedButton(label, onClick) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "ghost";
    button.textContent = label;
    button.addEventListener("click", onClick);
    return button;
}
function learnedItemKey(kind, value) {
    return `${kind}:${value}`;
}
function learnedSelectionBox(kind, value, label) {
    const box = document.createElement("input");
    box.type = "checkbox";
    box.className = "learned-select";
    const key = learnedItemKey(kind, value);
    box.checked = selectedLearned.has(key);
    box.setAttribute("aria-label", `Select ${label}`);
    box.addEventListener("change", () => {
        if (box.checked)
            selectedLearned.add(key);
        else
            selectedLearned.delete(key);
        updateLearnedBulkControls();
    });
    return box;
}
function updateLearnedBulkControls() {
    const selectedVisible = learnedVisibleKeys.filter((key) => selectedLearned.has(key));
    const allSelected = learnedVisibleKeys.length > 0 &&
        selectedVisible.length === learnedVisibleKeys.length;
    learnedDataSelectAll.disabled = learnedVisibleKeys.length === 0;
    learnedDataSelectAll.textContent = allSelected
        ? "Clear selection"
        : "Select all shown";
    learnedDataRemoveSelected.disabled = selectedVisible.length === 0;
    learnedDataRemoveSelected.textContent = `Remove selected (${selectedVisible.length})`;
}
function renderLearnedData() {
    learnedDataSummary.textContent = `${learnedData.summary.words} words · ${learnedData.summary.phrases} phrases · ${learnedData.summary.corrections} corrections`;
    learnedDataProfilePath.textContent = learnedData.profilePath
        ? `${learnedData.profilePath}${learnedData.summary.profileBytes > 0 ? ` · ${formatBytes(learnedData.summary.profileBytes)}` : ""}`
        : "profile not configured";
    learnedTabWords.classList.toggle("active", learnedKind === "words");
    learnedTabPhrases.classList.toggle("active", learnedKind === "phrases");
    learnedTabCorrections.classList.toggle("active", learnedKind === "corrections");
    learnedDataList.replaceChildren();
    learnedVisibleKeys = [];
    const addRow = (build) => {
        const row = document.createElement("div");
        row.className = "learned-data-row";
        build(row);
        learnedDataList.append(row);
    };
    const addEditActions = (row, valueInputs, countInput, save) => {
        const actions = document.createElement("div");
        actions.className = "pause-group";
        const saveBtn = makeLearnedButton("Save", () => {
            void (async () => {
                try {
                    await save();
                    editingLearned = null;
                    await loadLearnedData();
                    await updateStatus();
                    learnedDataStatus.textContent = "Learned entry updated.";
                }
                catch (error) {
                    learnedDataStatus.textContent = String(error);
                }
            })();
        });
        const cancelBtn = makeLearnedButton("Cancel", () => {
            editingLearned = null;
            renderLearnedData();
        });
        for (const input of valueInputs)
            input.addEventListener("keydown", (event) => {
                if (event.key === "Enter")
                    saveBtn.click();
                if (event.key === "Escape")
                    cancelBtn.click();
            });
        if (countInput)
            countInput.addEventListener("keydown", (event) => {
                if (event.key === "Enter")
                    saveBtn.click();
                if (event.key === "Escape")
                    cancelBtn.click();
            });
        actions.append(saveBtn, cancelBtn);
        row.append(actions);
    };
    if (learnedKind === "words") {
        if (learnedData.words.length === 0) {
            learnedDataList.textContent = learnedEmptyText();
        }
        for (const item of learnedData.words) {
            const key = learnedItemKey("words", item.word);
            learnedVisibleKeys.push(key);
            const editing = editingLearned?.kind === "words" && editingLearned.original === item.word;
            addRow((row) => {
                if (editing) {
                    const input = document.createElement("input");
                    input.className = "learned-edit-input";
                    input.value = item.word;
                    input.setAttribute("aria-label", "Learned word");
                    const count = document.createElement("input");
                    count.className = "learned-count-input";
                    count.type = "number";
                    count.min = "1";
                    count.max = "1000000000";
                    count.value = String(item.count);
                    count.setAttribute("aria-label", "Word count");
                    row.append(input, count);
                    addEditActions(row, [input], count, async () => {
                        await invoke("learned_word_update", {
                            original: item.word,
                            word: input.value,
                            count: Number(count.value),
                        });
                    });
                    return;
                }
                const value = document.createElement("span");
                value.className = "learned-value";
                value.textContent = item.word;
                const meta = document.createElement("span");
                meta.className = "learned-meta";
                meta.textContent = `${item.count}\u00d7`;
                row.append(learnedSelectionBox("words", item.word, item.word), value, meta, makeLearnedButton("Edit", () => {
                    editingLearned = { kind: "words", original: item.word };
                    renderLearnedData();
                }), makeLearnedButton("Remove", () => {
                    void (async () => {
                        try {
                            await invoke("learned_word_remove", {
                                word: item.word,
                                forgetPermanently: false,
                            });
                            await loadLearnedData();
                            await updateStatus();
                            learnedDataStatus.textContent = "Learned word removed.";
                        }
                        catch (error) {
                            learnedDataStatus.textContent = String(error);
                        }
                    })();
                }), makeLearnedButton("Forget", () => {
                    void (async () => {
                        try {
                            await invoke("learned_word_remove", {
                                word: item.word,
                                forgetPermanently: true,
                            });
                            await loadLearnedData();
                            await updateStatus();
                            learnedDataStatus.textContent = "Word removed and marked never to relearn.";
                        }
                        catch (error) {
                            learnedDataStatus.textContent = String(error);
                        }
                    })();
                }));
            });
        }
    }
    else if (learnedKind === "phrases") {
        if (learnedData.phrases.length === 0) {
            learnedDataList.textContent = learnedEmptyText();
        }
        for (const item of learnedData.phrases) {
            const key = learnedItemKey("phrases", item.phrase);
            learnedVisibleKeys.push(key);
            const editing = editingLearned?.kind === "phrases" && editingLearned.original === item.phrase;
            addRow((row) => {
                if (editing) {
                    const input = document.createElement("input");
                    input.className = "learned-edit-input";
                    input.value = item.phrase;
                    input.setAttribute("aria-label", "Learned phrase");
                    const count = document.createElement("input");
                    count.className = "learned-count-input";
                    count.type = "number";
                    count.min = "1";
                    count.max = "1000000000";
                    count.value = String(item.count);
                    count.setAttribute("aria-label", "Phrase count");
                    row.append(input, count);
                    addEditActions(row, [input], count, async () => {
                        await invoke("learned_phrase_update", {
                            original: item.phrase,
                            phrase: input.value,
                            count: Number(count.value),
                        });
                    });
                    return;
                }
                const value = document.createElement("span");
                value.className = "learned-value";
                value.textContent = item.phrase;
                const meta = document.createElement("span");
                meta.className = "learned-meta";
                meta.textContent = `${item.count}\u00d7 \u00b7 ${item.wordCount} words`;
                row.append(learnedSelectionBox("phrases", item.phrase, item.phrase), value, meta, makeLearnedButton("Edit", () => {
                    editingLearned = { kind: "phrases", original: item.phrase };
                    renderLearnedData();
                }), makeLearnedButton("Remove", () => {
                    void (async () => {
                        try {
                            await invoke("learned_phrase_remove", { phrase: item.phrase });
                            await loadLearnedData();
                            await updateStatus();
                            learnedDataStatus.textContent = "Learned phrase removed.";
                        }
                        catch (error) {
                            learnedDataStatus.textContent = String(error);
                        }
                    })();
                }));
            });
        }
    }
    else {
        if (learnedData.corrections.length === 0) {
            learnedDataList.textContent = learnedEmptyText();
        }
        for (const item of learnedData.corrections) {
            const key = learnedItemKey("corrections", item.typed);
            learnedVisibleKeys.push(key);
            const editing = editingLearned?.kind === "corrections" && editingLearned.original === item.typed;
            addRow((row) => {
                if (editing) {
                    const typed = document.createElement("input");
                    typed.className = "learned-edit-input";
                    typed.value = item.typed;
                    typed.setAttribute("aria-label", "Typed word");
                    const replacement = document.createElement("input");
                    replacement.className = "learned-edit-input";
                    replacement.value = item.replacement;
                    replacement.setAttribute("aria-label", "Replacement word");
                    row.append(typed, replacement);
                    addEditActions(row, [typed, replacement], null, async () => {
                        await invoke("learned_correction_update", {
                            original: item.typed,
                            typed: typed.value,
                            replacement: replacement.value,
                        });
                    });
                    return;
                }
                const value = document.createElement("span");
                value.className = "learned-value";
                value.textContent = `${item.typed} \u2192 ${item.replacement}`;
                row.append(learnedSelectionBox("corrections", item.typed, `${item.typed} to ${item.replacement}`), value, makeLearnedButton("Edit", () => {
                    editingLearned = { kind: "corrections", original: item.typed };
                    renderLearnedData();
                }), makeLearnedButton("Remove", () => {
                    void (async () => {
                        try {
                            await invoke("learned_correction_remove", { typed: item.typed });
                            await loadLearnedData();
                            await updateStatus();
                            learnedDataStatus.textContent = "Learned correction removed.";
                        }
                        catch (error) {
                            learnedDataStatus.textContent = String(error);
                        }
                    })();
                }));
            });
        }
    }
    updateLearnedBulkControls();
    learnedDataStatus.textContent = learnedData.truncated
        ? "Showing the first 200 matching entries per category. Search to narrow the list."
        : `${learnedData.summary.words} words \u00b7 ${learnedData.summary.bigrams} bigrams \u00b7 ${learnedData.summary.trigrams} trigrams \u00b7 ${learnedData.summary.phrases} phrases \u00b7 ${learnedData.summary.corrections} corrections \u00b7 ${learnedData.summary.forgotten} forgotten`;
}
async function clearLearnedCategory(kind) {
    const labels = {
        words: "all learned words and related n-grams/phrases",
        phrases: "all learned phrases",
        corrections: "all learned corrections",
        all: "all learned words, phrases, n-grams, corrections and forgotten list",
    };
    if (!window.confirm(`Clear ${labels[kind]}? Settings, enabled apps, dictionary packs and the AI key stay.`)) {
        return;
    }
    try {
        await invoke("learned_data_clear", { kind });
        editingLearned = null;
        if (kind === "all")
            selectedLearned.clear();
        else {
            for (const key of [...selectedLearned]) {
                if (key.startsWith(`${kind === "words" ? "words" : kind}:`)) {
                    selectedLearned.delete(key);
                }
            }
        }
        await loadLearnedData();
        await updateStatus();
        learnedDataStatus.textContent = "Learned data cleared.";
    }
    catch (error) {
        learnedDataStatus.textContent = String(error);
    }
}
function toggleLearnedSelectAll() {
    const selectedVisible = learnedVisibleKeys.filter((key) => selectedLearned.has(key));
    const allSelected = learnedVisibleKeys.length > 0 &&
        selectedVisible.length === learnedVisibleKeys.length;
    for (const key of learnedVisibleKeys) {
        if (allSelected)
            selectedLearned.delete(key);
        else
            selectedLearned.add(key);
    }
    renderLearnedData();
}
async function removeSelectedLearned() {
    const selectedVisible = learnedVisibleKeys.filter((key) => selectedLearned.has(key));
    if (selectedVisible.length === 0)
        return;
    const kind = learnedKind;
    const label = kind === "words" ? "words" : kind === "phrases" ? "phrases" : "corrections";
    const forgetNote = kind === "words"
        ? " Use Forget on a single word when you never want it learned again."
        : "";
    if (!window.confirm(`Remove ${selectedVisible.length} selected learned ${label}? Settings, enabled apps, dictionary packs and the AI key stay.${forgetNote}`)) {
        return;
    }
    try {
        for (const key of selectedVisible) {
            const value = key.slice(kind.length + 1);
            if (kind === "words") {
                await invoke("learned_word_remove", {
                    word: value,
                    forgetPermanently: false,
                });
            }
            else if (kind === "phrases") {
                await invoke("learned_phrase_remove", { phrase: value });
            }
            else {
                await invoke("learned_correction_remove", { typed: value });
            }
            selectedLearned.delete(key);
        }
        editingLearned = null;
        await loadLearnedData();
        await updateStatus();
        learnedDataStatus.textContent = `Removed ${selectedVisible.length} selected learned ${label}.`;
    }
    catch (error) {
        learnedDataStatus.textContent = String(error);
        await loadLearnedData();
        await updateStatus();
    }
}
function learnedRepairHasChanges(plan) {
    return (plan.changes.length > 0 ||
        plan.prunedRecency > 0 ||
        plan.removeWords.length > 0 ||
        plan.removePhrases.length > 0 ||
        plan.fixPhrases.length > 0 ||
        plan.removeCorrections.length > 0 ||
        plan.fixCorrections.length > 0 ||
        plan.removeForgotten.length > 0);
}
function renderLearnedRepair(plan) {
    learnedRepairPanel.hidden = false;
    learnedRepairRestore.hidden = !learnedRepairHasBackup;
    learnedRepairList.replaceChildren();
    const hasChanges = learnedRepairHasChanges(plan);
    learnedRepairSummary.textContent = hasChanges
        ? `${plan.changes.length} change${plan.changes.length === 1 ? "" : "s"}${plan.prunedRecency > 0 ? ` · ${plan.prunedRecency} stale recency` : ""}`
        : "Already clean";
    learnedRepairApply.disabled = learnedRepairBusy || !hasChanges;
    learnedRepairStatus.textContent = hasChanges
        ? "Nothing has been changed yet. Review these changes, then Apply or Cancel."
        : "No garbage or grammar issues found. Nothing to apply.";
    if (!hasChanges) {
        const empty = document.createElement("p");
        empty.className = "ai-note";
        empty.textContent = "Learned data is already clean.";
        learnedRepairList.append(empty);
        return;
    }
    for (const change of plan.changes) {
        const row = document.createElement("div");
        row.className = "learned-data-row";
        const value = document.createElement("span");
        value.className = "learned-value";
        value.textContent =
            change.action === "fix" && change.after
                ? `${change.before} → ${change.after}`
                : change.before;
        const detail = document.createElement("span");
        detail.className = "learned-repair-detail";
        detail.textContent = `${change.category}: ${change.reason}`;
        row.append(value, detail);
        learnedRepairList.append(row);
    }
}
function setLearnedRepairBusy(busy) {
    learnedRepairBusy = busy;
    learnedDataCleanCorrect.disabled = busy;
    learnedRepairCancel.disabled = busy;
    learnedRepairRestore.disabled = busy;
    if (busy)
        learnedRepairApply.disabled = true;
}
async function previewLearnedRepair() {
    if (learnedRepairBusy || !window.__TAURI__)
        return;
    setLearnedRepairBusy(true);
    learnedRepairPanel.hidden = false;
    learnedRepairRestore.hidden = !learnedRepairHasBackup;
    learnedRepairStatus.textContent = "Checking learned data locally…";
    try {
        const plan = await invoke("learned_data_repair_preview");
        learnedRepairBusy = false;
        learnedDataCleanCorrect.disabled = false;
        learnedRepairCancel.disabled = false;
        learnedRepairRestore.disabled = false;
        renderLearnedRepair(plan);
    }
    catch (error) {
        learnedRepairSummary.textContent = "Preview failed";
        learnedRepairStatus.textContent = String(error);
        learnedRepairApply.disabled = true;
    }
    finally {
        setLearnedRepairBusy(false);
    }
}
function closeLearnedRepair() {
    learnedRepairPanel.hidden = true;
    learnedRepairList.replaceChildren();
    learnedRepairApply.disabled = true;
}
async function applyLearnedRepair() {
    if (learnedRepairBusy || !window.__TAURI__)
        return;
    setLearnedRepairBusy(true);
    learnedRepairApply.disabled = true;
    learnedRepairStatus.textContent = "Cleaning and correcting learned data…";
    try {
        const view = await invoke("learned_data_repair_apply");
        learnedRepairHasBackup = view.restoreAvailable;
        learnedRepairRestore.hidden = !learnedRepairHasBackup;
        await loadLearnedData();
        await updateStatus();
        const r = view.result;
        learnedRepairSummary.textContent = r.changed
            ? `Removed ${r.removedWords} words, ${r.removedPhrases} phrases, ${r.removedCorrections} corrections; fixed ${r.fixedPhrases} phrases, ${r.fixedCorrections} corrections`
            : "Already clean";
        learnedRepairStatus.textContent = r.changed
            ? "Applied. Run Clean & correct again to verify; Restore puts the pre-repair profile back."
            : "No changes were needed.";
        learnedRepairList.replaceChildren();
        learnedDataStatus.textContent = r.changed
            ? "Learned data cleaned and corrected."
            : "Learned data was already clean.";
    }
    catch (error) {
        learnedRepairSummary.textContent = "Apply failed";
        learnedRepairStatus.textContent = String(error);
    }
    finally {
        learnedRepairBusy = false;
        learnedDataCleanCorrect.disabled = false;
        learnedRepairApply.disabled = true;
        learnedRepairCancel.disabled = false;
        learnedRepairRestore.disabled = false;
    }
}
async function restoreLearnedRepair() {
    if (learnedRepairBusy || !window.__TAURI__)
        return;
    if (!window.confirm("Restore learned data from before the last clean & correct run?")) {
        return;
    }
    setLearnedRepairBusy(true);
    try {
        const message = await invoke("learned_data_repair_restore");
        learnedRepairHasBackup = false;
        learnedRepairRestore.hidden = true;
        closeLearnedRepair();
        await loadLearnedData();
        await updateStatus();
        learnedDataStatus.textContent = message;
    }
    catch (error) {
        learnedRepairStatus.textContent = String(error);
    }
    finally {
        setLearnedRepairBusy(false);
    }
}
async function openDeveloperLink(kind) {
    if (!window.__TAURI__)
        return;
    try {
        await invoke("open_developer_link", { kind });
    }
    catch (error) {
        showSettingsStatus(String(error), true);
    }
}
let meaningSeq = 0;
let lastMeaningText = "";
let meaningOpenedAt = 0;
let meaningShortcutGuardUntil = 0;
let meaningExplainQuery = "";
let currentMeaningResult = null;
let meaningLookupActive = false;
function cancelMeaningLookup() {
    if (!meaningLookupActive)
        return;
    meaningLookupActive = false;
    if (window.__TAURI__) {
        void invoke("meaning_lookup_cancel").catch(() => undefined);
    }
}
function hideMeaningSuggestForm() {
    meaningSuggestForm.hidden = true;
    meaningSuggestStatus.textContent = "";
    meaningSuggestSave.disabled = false;
    meaningSuggestSave.textContent = "Save suggestion";
    if (currentMeaningResult)
        meaningSuggest.hidden = false;
}
function hideMeaningPopup() {
    meaningSeq += 1;
    cancelMeaningLookup();
    meaningPopup.hidden = true;
    meaningLoading.hidden = true;
    meaningBody.replaceChildren();
    meaningStatus.textContent = "";
    meaningAttribution.textContent = "";
    meaningSource.hidden = true;
    meaningAiExplain.hidden = true;
    meaningSuggest.hidden = true;
    meaningSuggestForm.hidden = true;
    meaningExplainQuery = "";
    currentMeaningResult = null;
    lastMeaningText = "";
    meaningCopy.disabled = true;
}
function showMeaningLoading(query, message) {
    currentMeaningResult = null;
    meaningExplainQuery = "";
    lastMeaningText = "";
    meaningPopup.hidden = false;
    meaningWord.textContent = query || "Word meaning";
    meaningSource.hidden = true;
    meaningStatus.textContent = "";
    meaningAttribution.textContent = "";
    meaningBody.replaceChildren();
    meaningAiExplain.hidden = true;
    meaningSuggest.hidden = true;
    meaningSuggestForm.hidden = true;
    meaningCopy.disabled = true;
    meaningLoadingText.textContent = message;
    meaningLoading.hidden = false;
}
function meaningIsBengali(line) {
    return /[\u0980-\u09FF]/.test(line);
}
function meaningWordChar(ch) {
    return /[\p{L}\p{N}\u0980-\u09FF'’]/u.test(ch);
}
function currentMeaningQuery() {
    const value = editor.value;
    const start = editor.selectionStart;
    const end = editor.selectionEnd;
    if (end > start)
        return value.slice(start, end).trim();
    if (!value)
        return "";
    let left = start;
    let right = start;
    while (left > 0 && meaningWordChar(value[left - 1]))
        left -= 1;
    while (right < value.length && meaningWordChar(value[right]))
        right += 1;
    return value.slice(left, right).trim();
}
function meaningLanguageLabel(code) {
    const normalized = (code || "").trim().toLowerCase();
    if (normalized === "bn" || normalized.startsWith("bn-"))
        return "Bengali";
    if (normalized === "en" || normalized.startsWith("en-"))
        return "English";
    return normalized ? normalized.toUpperCase() : "";
}
function renderGoogleDictionaryCard(result, fallbackQuery) {
    const groups = Array.isArray(result.dictionaryGroups)
        ? result.dictionaryGroups
        : [];
    const sourceWord = (result.query || fallbackQuery || "").trim();
    const card = document.createElement("section");
    card.className = "meaning-dict-card";
    card.setAttribute("aria-label", "Google Translate dictionary result");
    const meta = document.createElement("div");
    meta.className = "meaning-dict-meta";
    const sourceLanguage = meaningLanguageLabel(result.sourceLanguage || "");
    if (sourceLanguage) {
        const label = document.createElement("span");
        label.className = "meaning-dict-source-lang";
        label.textContent = sourceLanguage;
        meta.append(label);
    }
    const phonetic = (result.phonetic || "").trim();
    if (phonetic) {
        const pronunciation = document.createElement("span");
        pronunciation.className = "meaning-dict-phonetic";
        pronunciation.textContent = phonetic;
        meta.append(pronunciation);
    }
    if (meta.childElementCount > 0)
        card.append(meta);
    const targetLanguage = meaningLanguageLabel(result.targetLanguage || "");
    if (targetLanguage) {
        const label = document.createElement("p");
        label.className = "meaning-dict-target";
        label.textContent = targetLanguage;
        card.append(label);
    }
    const translation = document.createElement("p");
    translation.className = "meaning-dict-translation";
    translation.textContent = result.text || "";
    card.append(translation);
    const groupList = document.createElement("div");
    groupList.className = "meaning-dict-groups";
    for (const group of groups) {
        const terms = (group.terms || [])
            .map((term) => term.trim())
            .filter(Boolean);
        if (terms.length === 0)
            continue;
        const row = document.createElement("div");
        row.className = "meaning-dict-group";
        const pos = document.createElement("span");
        pos.className = "meaning-dict-pos";
        pos.textContent = group.pos || "meaning";
        const termList = document.createElement("span");
        termList.className = "meaning-dict-terms";
        termList.textContent = terms.join(", ");
        row.append(pos, termList);
        groupList.append(row);
    }
    if (groupList.childElementCount > 0)
        card.append(groupList);
    meaningBody.append(card);
    const copyLines = [];
    if (sourceWord)
        copyLines.push(sourceWord);
    if (phonetic)
        copyLines.push(phonetic);
    if (result.text?.trim()) {
        copyLines.push(targetLanguage
            ? `${targetLanguage.toUpperCase()}: ${result.text.trim()}`
            : result.text.trim());
    }
    for (const group of groups) {
        const terms = (group.terms || [])
            .map((term) => term.trim())
            .filter(Boolean);
        if (terms.length > 0) {
            copyLines.push(`${group.pos || "meaning"}: ${terms.join(", ")}`);
        }
    }
    return copyLines.join("\n");
}
function renderMeaningResult(result, fallbackQuery) {
    meaningLoading.hidden = true;
    currentMeaningResult = result;
    meaningWord.textContent = result.query || fallbackQuery || "Meaning";
    meaningBody.replaceChildren();
    lastMeaningText = "";
    meaningSource.hidden = true;
    meaningAttribution.textContent = "";
    meaningAiExplain.hidden = true;
    meaningSuggest.hidden = true;
    meaningSuggestForm.hidden = true;
    meaningSuggestStatus.textContent = "";
    if (result.source === "local" || result.source === "shared") {
        meaningSource.textContent =
            result.source === "shared" ? "Shared dictionary" : "Local dictionary";
        meaningSource.hidden = false;
        meaningStatus.textContent =
            result.source === "shared"
                ? "Synced shared side dictionary · verified cache"
                : "";
        meaningAttribution.textContent = [result.license, result.attribution]
            .filter(Boolean)
            .join(" · ");
        let hasBengali = false;
        for (const entry of result.entries) {
            const article = document.createElement("article");
            article.className = "meaning-entry";
            const heading = document.createElement("h4");
            heading.textContent = entry.headword;
            if (entry.pos) {
                const pos = document.createElement("span");
                pos.className = "meaning-pos";
                pos.textContent = entry.pos;
                heading.append(pos);
            }
            article.append(heading);
            const all = [...entry.meanings, ...entry.translations].filter((line, index, list) => line.trim() && list.indexOf(line) === index);
            const bn = all.filter((line) => meaningIsBengali(line));
            const other = all.filter((line) => !meaningIsBengali(line));
            if (bn.length > 0)
                hasBengali = true;
            const addSection = (label, lines) => {
                if (lines.length === 0)
                    return;
                const sectionLabel = document.createElement("p");
                sectionLabel.className = "meaning-section-label";
                sectionLabel.textContent = label;
                const list = document.createElement("ul");
                for (const line of lines) {
                    const item = document.createElement("li");
                    item.textContent = line;
                    list.append(item);
                }
                article.append(sectionLabel, list);
            };
            addSection("বাংলা অর্থ", bn);
            addSection("English gloss", other);
            meaningBody.append(article);
        }
        lastMeaningText = Array.from(meaningBody.querySelectorAll(".meaning-entry"))
            .map((node) => {
            const head = node.querySelector("h4")?.textContent?.trim() ?? "";
            const lines = Array.from(node.querySelectorAll("li"))
                .map((li) => li.textContent?.trim() ?? "")
                .filter(Boolean);
            return [head, ...lines.map((line) => `- ${line}`)].join("\n");
        })
            .join("\n\n");
        if (!hasBengali) {
            meaningExplainQuery = result.query || fallbackQuery;
            meaningAiExplain.hidden = false;
        }
    }
    else if (result.source === "ai") {
        meaningSource.textContent = `AI · ${result.model || "model"}`;
        meaningSource.hidden = false;
        meaningStatus.textContent =
            "Not in the local dictionary — answered by the configured AI model.";
        const text = document.createElement("p");
        text.className = "meaning-ai-text";
        text.textContent = result.text;
        meaningBody.append(text);
        lastMeaningText = result.text;
        meaningAttribution.textContent = "AI result · not stored or learned";
    }
    else if (result.source === "google_translate") {
        meaningSource.textContent =
            result.model || "Google Translate · web dictionary (experimental)";
        meaningSource.hidden = false;
        meaningStatus.textContent =
            "Not in the local dictionary — translated with the experimental Google Translate web dictionary.";
        lastMeaningText = renderGoogleDictionaryCard(result, fallbackQuery);
        meaningAttribution.textContent =
            "Google Translate web dictionary · experimental · not stored or learned";
    }
    else {
        meaningStatus.textContent = result.message || "No meaning found.";
    }
    meaningCopy.disabled = lastMeaningText.length === 0;
    meaningSuggest.hidden = !(result.query || fallbackQuery || meaningWord.textContent || "").trim();
}
function suggestionLines(value) {
    return value
        .split(/\r?\n/)
        .map((line) => line.trim())
        .filter(Boolean);
}
function openMeaningSuggestForm() {
    const result = currentMeaningResult;
    const query = (result?.query || meaningWord.textContent || "").trim();
    if (!query)
        return;
    const entries = result?.entries ?? [];
    let meanings = entries.flatMap((entry) => entry.meanings ?? []);
    let translations = entries.flatMap((entry) => entry.translations ?? []);
    if (meanings.length === 0 && translations.length === 0 && result?.text?.trim()) {
        const dictionaryTerms = (result.dictionaryGroups ?? []).flatMap((group) => (group.terms ?? []).map((term) => term.trim()).filter(Boolean));
        meanings = [result.text.trim(), ...dictionaryTerms];
    }
    const pos = entries.find((entry) => entry.pos)?.pos ??
        result?.dictionaryGroups?.find((group) => group.pos)?.pos ??
        "";
    suggestWord.value = query;
    suggestLanguage.value = /[\u0980-\u09FF]/.test(query) ? "bn" : "en";
    suggestPos.value = pos;
    suggestMeanings.value = [...new Set(meanings)].join("\n");
    suggestTranslations.value = [...new Set(translations)].join("\n");
    suggestSource.value =
        result?.source === "ai"
            ? "AI-assisted user suggestion (pending review)"
            : result?.source === "google_translate"
                ? "Google Translate web dictionary-assisted user suggestion (pending review)"
                : "Lekhok user suggestion (pending review)";
    suggestLicense.value = result?.license || "CC0-1.0";
    suggestAttribution.value =
        result?.attribution || "Lekhok contributor (pending review)";
    meaningSuggestStatus.textContent =
        "Review the contribution payload. Saving keeps it only in your local pending queue.";
    meaningSuggestSave.disabled = false;
    meaningSuggestSave.textContent = "Save suggestion";
    meaningSuggestForm.hidden = false;
    meaningSuggest.hidden = true;
    suggestMeanings.focus();
}
async function saveMeaningSuggestion() {
    if (!window.__TAURI__)
        return;
    const suggestion = {
        query: suggestWord.value.trim(),
        language: suggestLanguage.value,
        pos: suggestPos.value.trim(),
        meanings: suggestionLines(suggestMeanings.value),
        translations: suggestionLines(suggestTranslations.value),
        source: suggestSource.value.trim(),
        attribution: suggestAttribution.value.trim(),
        license: suggestLicense.value.trim(),
    };
    if (suggestion.meanings.length === 0 && suggestion.translations.length === 0) {
        meaningSuggestStatus.textContent = "Add at least one meaning or translation.";
        return;
    }
    meaningSuggestSave.disabled = true;
    meaningSuggestSave.textContent = "Saving…";
    try {
        sharedSuggestions = await invoke("shared_dictionary_suggest", { suggestion });
        renderSharedSuggestions();
        meaningSuggestSave.textContent = "Saved";
        meaningSuggestStatus.textContent =
            "Saved locally in pending shared-dictionary suggestions for review. Nothing was uploaded.";
    }
    catch (error) {
        meaningSuggestSave.disabled = false;
        meaningSuggestSave.textContent = "Save suggestion";
        meaningSuggestStatus.textContent = String(error);
    }
}
async function lookupMeaningFromEditor() {
    if (!meaningPopup.hidden) {
        hideMeaningPopup();
        return;
    }
    const query = currentMeaningQuery();
    const seq = ++meaningSeq;
    meaningOpenedAt = performance.now();
    showMeaningLoading(query, "Looking up…");
    if (!query) {
        meaningLoading.hidden = true;
        meaningStatus.textContent =
            "Select a word or place the caret on a word in the editor.";
        return;
    }
    if (!window.__TAURI__) {
        meaningLoading.hidden = true;
        meaningStatus.textContent = "Meaning lookup needs the desktop app.";
        return;
    }
    meaningLookupActive = true;
    try {
        const result = await invoke("dictionary_lookup", {
            query,
            fieldKind: demoFieldKind,
        });
        if (seq !== meaningSeq || meaningPopup.hidden)
            return;
        meaningLookupActive = false;
        renderMeaningResult(result, query);
    }
    catch (error) {
        if (seq !== meaningSeq || meaningPopup.hidden)
            return;
        meaningLookupActive = false;
        meaningLoading.hidden = true;
        meaningStatus.textContent = String(error);
    }
}
function openSettingsSection(section) {
    const key = SETTINGS_DEEP_LINKS[section] ?? "appearance";
    openSettings(false);
    activateSettingsPanel(key);
}
function wireIssueEvents() {
    issuesRefresh.addEventListener("click", () => {
        void loadIssues(true);
    });
    issuesClear.addEventListener("click", () => {
        void clearIssues();
    });
    githubTokenSave.addEventListener("click", () => {
        void saveGitHubToken();
    });
    githubTokenTest.addEventListener("click", () => {
        void testGitHubConnection();
    });
    githubTokenRemove.addEventListener("click", () => {
        void removeGitHubToken();
    });
    githubIssuesRefresh.addEventListener("click", () => {
        void loadGitHubIssues(true);
    });
    window.__TAURI__?.event?.listen("lekhok-open-settings", (event) => {
        openSettingsSection(String(event.payload ?? "network"));
    });
}
function wireAppEvents() {
    appsList.addEventListener("change", (event) => {
        const input = event.target;
        if (!(input instanceof HTMLInputElement) || input.type !== "checkbox") {
            return;
        }
        void changeAppEnabled(input.dataset.appId ?? "", input.checked);
    });
    suggestAllAppsToggle.addEventListener("change", () => {
        void changeSuggestAllApps(suggestAllAppsToggle.checked);
    });
    appsRefresh.addEventListener("click", () => {
        void loadDisabledApps();
    });
}
function modifierNames(event) {
    const mods = [];
    if (event.ctrlKey)
        mods.push("Ctrl");
    if (event.altKey)
        mods.push("Alt");
    if (event.shiftKey)
        mods.push("Shift");
    if (event.metaKey)
        mods.push("Win");
    return mods;
}
function shortcutKeyName(event) {
    const code = event.code;
    if (/^Key[A-Z]$/.test(code))
        return code.slice(3);
    if (/^Digit[0-9]$/.test(code))
        return code.slice(5);
    if (/^F([1-9]|1[0-2])$/.test(code))
        return code;
    if (code === "Backquote")
        return "`";
    if ([
        "Space",
        "ArrowUp",
        "ArrowDown",
        "ArrowLeft",
        "ArrowRight",
        "Enter",
        "Tab",
        "Backspace",
        "Delete",
        "Home",
        "End",
        "PageUp",
        "PageDown",
        "Insert",
        "Backslash",
        "BracketLeft",
        "BracketRight",
        "Comma",
        "Equal",
        "Minus",
        "Period",
        "Quote",
        "Semicolon",
        "Slash",
    ].includes(code)) {
        return code;
    }
    return "";
}
function finishShortcutRecording(accept) {
    recordingShortcut = false;
    languageShortcut.classList.remove("recording");
    languageShortcut.blur();
    if (!accept) {
        setShortcutField(desktopSettings.languageShortcut);
    }
    languageShortcutHint.textContent =
        "Click the field, then press the keys you want - for example Ctrl+Alt+L.";
}
function finishLayoutShortcutRecording(accept) {
    recordingLayoutShortcut = false;
    layoutShortcut.classList.remove("recording");
    layoutShortcut.blur();
    if (!accept) {
        setLayoutShortcutField(desktopSettings.layoutShortcut);
    }
    layoutShortcutHint.textContent =
        "Click the field, then press the keys you want - for example Ctrl+Alt+B.";
}
function finishForceShortcutRecording(accept) {
    recordingForceShortcut = false;
    forceKey.classList.remove("recording");
    forceKey.blur();
    if (!accept) {
        setForceShortcutField(desktopSettings.forceKey);
    }
    forceKeyHint.textContent =
        "Click the field, then press the keys you want - for example Ctrl+Space.";
}
function finishMeaningShortcutRecording(accept) {
    recordingMeaningShortcut = false;
    meaningShortcut.classList.remove("recording");
    meaningShortcut.blur();
    if (!accept) {
        setMeaningShortcutField(desktopSettings.meaningShortcut);
    }
    meaningShortcutHint.textContent =
        "Click the field, then press the keys you want - default Ctrl+Shift+`.";
}
async function loadDesktopSettings() {
    if (!window.__TAURI__)
        return;
    try {
        renderDesktopSettings(await invoke("desktop_get_settings"));
    }
    catch {
        /* keep the cached theme and defaults */
    }
}
/**
 * Why the last Save had to keep the previously active language shortcut.
 * The backend hands it over once; a taken accelerator no longer fails the
 * whole save.
 */
async function takeShortcutWarning() {
    try {
        return await invoke("desktop_take_shortcut_warning");
    }
    catch {
        return null;
    }
}
function showSettingsStatus(message, warn = false) {
    settingsStatus.textContent = message;
    settingsStatus.classList.toggle("warn", warn);
}
/**
 * Bengali phonetic typing: with বাংলা selected, a finished Latin word is
 * replaced by its Bengali spelling (`ami` → আমি). Conversion happens on the
 * delimiter (space, punctuation, Enter) so Backspace keeps working on the
 * Latin word while it is still being typed.
 */
async function convertWordEndingAt(caret) {
    if (desktopSettings.suggestionLanguage !== "bengali")
        return;
    if (!desktopSettings.phoneticTyping)
        return;
    if (!window.__TAURI__)
        return;
    const value = editor.value;
    if (caret < 0 || caret > value.length)
        return;
    let end = caret;
    while (end > 0 && /[\s.,!?;:।)\]}"']/.test(value[end - 1]))
        end--;
    let start = end;
    while (start > 0 && /[A-Za-z0-9+'`:^$]/.test(value[start - 1]))
        start--;
    const word = value.slice(start, end);
    if (!/[A-Za-z]/.test(word))
        return;
    let converted;
    try {
        converted = await invoke("desktop_transliterate", { text: word });
    }
    catch {
        return;
    }
    if (!converted || converted === word)
        return;
    // The writer may have kept typing while the conversion was in flight.
    if (editor.value.slice(start, end) !== word)
        return;
    editor.setRangeText(converted, start, end, "preserve");
    renderGhost();
    scheduleRefresh(true);
}
/**
 * Bijoy Classic Unicode: the traditional positional board. The editor keeps
 * the raw physical keys and asks the shared pure Rust composer to render them,
 * so pending pre-base vowels, conjuncts and Backspace behave identically in the
 * editor and in Lekhok Keyboard without a global key hook.
 */
let unibijoyKeys = null;
/// Keys that actually carry an AltGr layer on the old board. Ctrl+Alt on any
/// other key must stay an application/global shortcut.
let unibijoyAltGrKeys = new Set();
async function loadBengaliLayout() {
    if (!window.__TAURI__)
        return;
    try {
        // Both positional boards cover the same US keys; the old table is the
        // superset for AltGr, so load it once and use it for validation only.
        const rows = await invoke("desktop_bengali_layout", { scheme: "unibijoy_old" });
        unibijoyKeys = new Set(rows.map(([key]) => key));
        unibijoyAltGrKeys = new Set(rows
            .filter(([, , , altgr, altgrShift]) => altgr || altgrShift)
            .map(([key]) => key));
    }
    catch {
        /* without the table the board stays inert; ordinary typing is untouched */
    }
}
/** Punctuation keys whose `event.code` differs from the character. */
const UNIBIJOY_CODES = {
    Backquote: "`",
    Minus: "-",
    Equal: "=",
    BracketLeft: "[",
    BracketRight: "]",
    Backslash: "\\",
    Semicolon: ";",
    Quote: "'",
    Comma: ",",
    Period: ".",
    Slash: "/",
};
function unibijoyKeyId(event) {
    if (/^Key[A-Z]$/.test(event.code))
        return event.code.slice(3).toLowerCase();
    if (/^Digit[0-9]$/.test(event.code))
        return event.code.slice(5);
    return UNIBIJOY_CODES[event.code] ?? null;
}
function unibijoyActive() {
    return (unibijoyKeys !== null &&
        (desktopSettings.bengaliInput === "unibijoy" ||
            desktopSettings.bengaliInput === "unibijoy_old") &&
        desktopSettings.suggestionLanguage === "bengali");
}
let bijoySession = null;
let applyingBijoy = false;
/// True while the physical right Alt key is held in the editor so UniBijoy
/// Old can use it as AltGr without swallowing Ctrl+Alt shortcuts.
let altRightDown = false;
const AUTO_MAX_STROKES = 256;
let autoSession = null;
let autoLastBoard = null;
let autoPending = Promise.resolve();
let autoPendingVersion = 0;
let autoAppliedVersion = 0;
let altRightLatched = false;
let altRightUsed = false;
function autoLayoutActive() {
    return Boolean(desktopSettings.autoLayout);
}
function autoBoardLabel(code) {
    switch (code) {
        case "english":
            return "English";
        case "avro":
            return "Avro";
        case "unibijoy":
            return "UniBijoy";
        case "unibijoy_old":
            return "UniBijoy Old";
        default:
            return "Auto layout";
    }
}
function setAutoBadge(text) {
    autoLayoutBadge.textContent = text;
    autoLayoutBadge.hidden = !text;
}
function clearAutoBadge() {
    setAutoBadge("");
}
function showAutoIdleBadge() {
    if (!autoLayoutActive()) {
        clearAutoBadge();
        return;
    }
    setAutoBadge(autoLastBoard
        ? `Auto · ${autoBoardLabel(autoLastBoard)}`
        : "Auto layout");
}
function resetAltGrState() {
    altRightDown = false;
    altRightLatched = false;
    altRightUsed = false;
}
function altGrFor(event) {
    const altGraphState = typeof event.getModifierState === "function" &&
        event.getModifierState("AltGraph");
    const held = altRightDown && event.altKey;
    const latched = altRightLatched && !event.ctrlKey && !event.altKey && !event.metaKey;
    const ctrlAltGraph = event.ctrlKey && event.altKey && altGraphState;
    return held || latched || ctrlAltGraph;
}
function consumeAltGr(altgr) {
    if (!altgr)
        return;
    if (altRightLatched)
        altRightLatched = false;
    if (altRightDown)
        altRightUsed = true;
}
async function applyAutoSession(session, version) {
    let result;
    try {
        result = await invoke("desktop_auto_layout", {
            keys: session.keys,
            session: autoLastBoard,
        });
    }
    catch {
        return;
    }
    if (autoSession !== session || session.version !== version)
        return;
    applyingBijoy = true;
    editor.setRangeText(result.preview, session.start, session.end, "end");
    applyingBijoy = false;
    session.end = session.start + result.preview.length;
    session.lastBoard = result.board;
    session.badge = result.badge;
    autoAppliedVersion = version;
    setAutoBadge(result.badge || `Auto layout · ${result.boardLabel}`);
    renderGhost();
    scheduleRefresh(true);
}
function queueAutoPreview(session) {
    const version = ++session.version;
    autoPendingVersion = version;
    autoPending = applyAutoSession(session, version).catch(() => undefined);
}
async function flushAutoPreview(session) {
    if (autoPendingVersion === session.version) {
        if (autoAppliedVersion !== session.version)
            await autoPending;
        return;
    }
    const version = ++session.version;
    autoPendingVersion = version;
    autoPending = applyAutoSession(session, version).catch(() => undefined);
    await autoPending;
}
function commitAutoSessionState(session) {
    if (session.lastBoard)
        autoLastBoard = session.lastBoard;
}
function insertEditorText(text) {
    const start = editor.selectionStart;
    const end = editor.selectionEnd;
    editor.setRangeText(text, start, end, "end");
    editor.dispatchEvent(new InputEvent("input", {
        inputType: "insertText",
        data: text,
        bubbles: true,
    }));
}
function focusAdjacentToEditor(backwards) {
    const selector = 'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';
    const focusable = Array.from(document.querySelectorAll(selector)).filter((element) => !element.hidden &&
        element.getAttribute("aria-hidden") !== "true" &&
        element.offsetParent !== null);
    const index = focusable.indexOf(editor);
    if (index < 0 || focusable.length < 2)
        return;
    const step = backwards ? -1 : 1;
    focusable[(index + step + focusable.length) % focusable.length]?.focus();
}
async function finishAutoBoundary(boundary, shiftKey, session) {
    await flushAutoPreview(session);
    if (autoSession !== session)
        return;
    commitAutoSessionState(session);
    autoSession = null;
    showAutoIdleBadge();
    if (boundary === "Space")
        insertEditorText(" ");
    else if (boundary === "Enter")
        insertEditorText("\n");
    else
        focusAdjacentToEditor(shiftKey);
}
function tryAutoLayoutKey(event) {
    if (!autoLayoutActive() || event.isComposing)
        return false;
    const altgr = altGrFor(event);
    if (event.metaKey || ((event.ctrlKey || event.altKey) && !altgr)) {
        if (event.ctrlKey || event.metaKey || event.altKey)
            altRightLatched = false;
        return false;
    }
    if (event.code === "AltRight")
        return false;
    if (event.key === "Backspace") {
        altRightLatched = false;
        if (!autoSession)
            return false;
        const session = autoSession;
        if (editor.selectionStart !== session.end ||
            editor.selectionEnd !== session.end) {
            autoSession = null;
            showAutoIdleBadge();
            return false;
        }
        event.preventDefault();
        altRightLatched = false;
        session.keys.pop();
        if (session.keys.length === 0) {
            applyingBijoy = true;
            editor.setRangeText("", session.start, session.end, "end");
            applyingBijoy = false;
            autoSession = null;
            autoPendingVersion = 0;
            autoAppliedVersion = 0;
            showAutoIdleBadge();
            renderGhost();
            scheduleRefresh(true);
        }
        else {
            queueAutoPreview(session);
        }
        return true;
    }
    const isSpaceKey = event.key === " " || event.key === "Space" || event.code === "Space";
    if (isSpaceKey || event.key === "Enter" || event.key === "Tab") {
        altRightLatched = false;
        if (!autoSession)
            return false;
        const session = autoSession;
        if (autoPendingVersion === session.version &&
            autoAppliedVersion === session.version) {
            commitAutoSessionState(session);
            autoSession = null;
            showAutoIdleBadge();
            return false;
        }
        event.preventDefault();
        const boundary = isSpaceKey ? "Space" : event.key;
        void finishAutoBoundary(boundary, event.shiftKey, session);
        return true;
    }
    if (event.key === "Escape") {
        altRightLatched = false;
        if (!autoSession)
            return false;
        event.preventDefault();
        const session = autoSession;
        applyingBijoy = true;
        editor.setRangeText("", session.start, session.end, "end");
        applyingBijoy = false;
        autoSession = null;
        autoPendingVersion = 0;
        autoAppliedVersion = 0;
        showAutoIdleBadge();
        renderGhost();
        scheduleRefresh(true);
        return true;
    }
    if ([
        "ArrowLeft",
        "ArrowRight",
        "ArrowUp",
        "ArrowDown",
        "Home",
        "End",
        "PageUp",
        "PageDown",
    ].includes(event.key)) {
        altRightLatched = false;
        if (autoSession) {
            commitAutoSessionState(autoSession);
            autoSession = null;
            showAutoIdleBadge();
        }
        return false;
    }
    const id = unibijoyKeyId(event);
    if (id === null) {
        altRightLatched = false;
        return false;
    }
    event.preventDefault();
    const caret = editor.selectionStart;
    if (!autoSession ||
        editor.selectionEnd !== caret ||
        caret !== autoSession.end ||
        autoSession.keys.length >= AUTO_MAX_STROKES) {
        if (autoSession)
            commitAutoSessionState(autoSession);
        autoSession = {
            start: caret,
            end: caret,
            keys: [],
            version: 0,
            lastBoard: "",
            badge: "",
        };
        autoPendingVersion = 0;
        autoAppliedVersion = 0;
    }
    const session = autoSession;
    consumeAltGr(altgr);
    session.keys.push([id, event.shiftKey, altgr]);
    queueAutoPreview(session);
    return true;
}
/** Keep the settings pickers, the floating-bar picker and live sessions in sync. */
function setBengaliScheme(scheme) {
    desktopSettings.bengaliInput = scheme;
    bengaliInput.value = scheme;
    quickBengaliLayout.value = scheme;
    // Avro is the only board that needs the phonetic pass; turning it off would
    // make the explicit Avro choice do nothing.
    if (scheme === "phonetic") {
        phoneticTyping.checked = true;
    }
    phoneticSession = null;
    bijoySession = null;
    autoSession = null;
    autoLastBoard = null;
    autoPendingVersion = 0;
    autoAppliedVersion = 0;
    resetAltGrState();
    clearAutoBadge();
}
async function applyBijoySession(session) {
    let converted;
    try {
        converted = await invoke("desktop_bengali_render", {
            keys: session.keys,
            scheme: desktopSettings.bengaliInput,
        });
    }
    catch {
        return;
    }
    if (bijoySession !== session)
        return;
    applyingBijoy = true;
    editor.setRangeText(converted, session.start, session.end, "end");
    applyingBijoy = false;
    session.end = session.start + converted.length;
    renderGhost();
    scheduleRefresh(true);
    void invoke("record_keystroke").catch(() => undefined);
}
/**
 * Consume a physical key while Bijoy Classic Unicode is active. The raw key and
 * Shift state are retained until a delimiter, navigation, or focus change.
 */
function tryUnibijoyKey(event) {
    if (!unibijoyActive() || event.isComposing)
        return false;
    // UniBijoy Old uses AltGr for independent vowels: right Alt (hold, tap latch
    // or Ctrl+Alt on AltGraph layouts) is AltGr; plain Ctrl/Alt stays a shortcut.
    const altgr = altGrFor(event);
    if (event.metaKey || ((event.ctrlKey || event.altKey) && !altgr)) {
        if (event.ctrlKey || event.metaKey || event.altKey)
            altRightLatched = false;
        return false;
    }
    if (event.key === "Backspace") {
        altRightLatched = false;
        if (!bijoySession)
            return false;
        const session = bijoySession;
        if (editor.selectionStart !== session.end ||
            editor.selectionEnd !== session.end) {
            bijoySession = null;
            return false;
        }
        event.preventDefault();
        session.keys.pop();
        session.version += 1;
        if (session.keys.length === 0) {
            editor.setRangeText("", session.start, session.end, "end");
            bijoySession = null;
            renderGhost();
            scheduleRefresh(true);
        }
        else {
            void applyBijoySession(session);
        }
        return true;
    }
    const isSpaceKey = event.key === " " || event.key === "Space" || event.code === "Space";
    if (isSpaceKey ||
        ["Space", "Enter", "Tab", "Escape", "ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "Home", "End"].includes(event.key)) {
        altRightLatched = false;
        bijoySession = null;
        return false;
    }
    const id = unibijoyKeyId(event);
    if (id === null || !unibijoyKeys?.has(id)) {
        altRightLatched = false;
        return false;
    }
    if (altgr &&
        (desktopSettings.bengaliInput !== "unibijoy_old" ||
            !unibijoyAltGrKeys.has(id))) {
        // Ctrl+Alt+B is the layout shortcut, not a Bengali letter on boards that
        // have no AltGr layer for that key.
        return false;
    }
    event.preventDefault();
    const caret = editor.selectionStart;
    if (!bijoySession ||
        editor.selectionEnd !== caret ||
        caret !== bijoySession.end) {
        bijoySession = { start: caret, end: caret, keys: [], version: 0 };
    }
    const session = bijoySession;
    consumeAltGr(altgr);
    session.keys.push([id, event.shiftKey, altgr]);
    session.version += 1;
    void applyBijoySession(session);
    return true;
}
async function saveDesktopSettings(announce = false, commitSetup = false) {
    const stagedShowOnStartup = setupHelperActive
        ? setupShowOnStartup.checked
        : false;
    const settings = collectDesktopSettings(commitSetup);
    const saved = await invoke("desktop_save_settings", {
        settings,
    });
    renderDesktopSettings(saved);
    if (setupHelperActive && !commitSetup) {
        // Intermediate panel saves (for example shortcut save/reset) must not close
        // the helper, mark it completed, or drop the staged Show on start up choice.
        setupShowOnStartup.checked = stagedShowOnStartup;
    }
    void loadStartupStatus();
    const warning = await takeShortcutWarning();
    if (warning) {
        languageShortcutHint.textContent = warning;
        if (/meaning/i.test(warning))
            meaningShortcutHint.textContent = warning;
        if (announce) {
            showSettingsStatus(`Saved. ${warning}`, true);
        }
    }
    else if (announce) {
        showSettingsStatus("Saved. Suggestions now follow this language.");
    }
    void refreshShortcutLiveState();
    scheduleRefresh(true);
    return saved;
}
function renderStartupStatus(status) {
    startupStatus.textContent = status.message;
    startupStatus.dataset.tone = status.enabled ? "ok" : "warn";
    startWithWindows.checked = status.enabled;
    startupRepair.disabled = status.enabled;
}
async function loadStartupStatus() {
    if (!window.__TAURI__)
        return;
    try {
        renderStartupStatus(await invoke("desktop_startup_status"));
    }
    catch (error) {
        startupStatus.textContent = String(error).slice(0, 220);
        startupStatus.dataset.tone = "warn";
    }
}
async function repairStartup() {
    if (!window.__TAURI__)
        return;
    startupRepair.disabled = true;
    startupStatus.textContent = "Repairing Start with Windows…";
    try {
        renderStartupStatus(await invoke("desktop_repair_startup"));
        showSettingsStatus("Start with Windows repaired.");
    }
    catch (error) {
        startupStatus.textContent = String(error).slice(0, 220);
        startupStatus.dataset.tone = "warn";
        startupRepair.disabled = false;
    }
}
let backupBusy = false;
let lastBackupStatus = null;
let lastSyncConfirmIdentity = "";
function formatBackupSyncTime(unix) {
    if (!unix)
        return "Never synced";
    return new Date(unix * 1000).toLocaleString();
}
function setBackupStatusMessage(message, tone = "idle") {
    backupSyncStatus.textContent = message;
    backupSyncStatus.dataset.tone = tone;
    backupManualStatus.textContent = message;
    backupManualStatus.dataset.tone = tone;
}
function clearPassphraseInputs() {
    backupPassphrase.value = "";
    manualPassphrase.value = "";
    backupKeepPassphrase.checked = false;
    manualKeepPassphrase.checked = false;
}
function currentBackupPassphrase() {
    return backupPassphrase.value || manualPassphrase.value;
}
function currentKeepPassphrase() {
    return backupKeepPassphrase.checked || manualKeepPassphrase.checked;
}
function updateSyncConfirmControls() {
    const status = lastBackupStatus;
    const show = Boolean(status &&
        status.drive.connected &&
        status.accountKey &&
        !status.folderConfirmed &&
        !status.needsReconnect);
    syncConfirmSection.hidden = !show;
    if (status) {
        syncConfirmDetails.textContent = `Google account: ${status.accountLabel ?? "Google account"} · Shared folder: My Drive / ${status.rootFolderName} / ${status.sharedFileName}${status.rootFolderId ? "" : " (not created yet)"}`;
        const identity = `${status.accountKey ?? ""}|${status.rootFolderId ?? ""}`;
        if (identity !== lastSyncConfirmIdentity) {
            lastSyncConfirmIdentity = identity;
            syncFolderConsent.checked = false;
        }
    }
    const disabled = backupBusy || !window.__TAURI__;
    syncNow.disabled = disabled;
    syncConfirmButton.disabled = disabled || !show || !syncFolderConsent.checked;
    syncCheckFolder.disabled = disabled;
    syncFolderConsent.disabled = disabled;
    googleApiDisclosure.disabled = disabled;
}
function setBackupBusy(busy) {
    backupBusy = busy;
    const disabled = busy || !window.__TAURI__;
    [
        backupExport,
        backupImport,
        driveDisconnect,
        backupLock,
        syncNow,
        syncConfirmButton,
        syncCheckFolder,
        syncFolderConsent,
        googleApiDisclosure,
    ].forEach((button) => {
        button.disabled = disabled;
    });
    if (!disabled && lastBackupStatus) {
        driveDisconnect.disabled = !lastBackupStatus.drive.connected;
        backupLock.disabled =
            !lastBackupStatus.passphraseInMemory &&
                !lastBackupStatus.passphraseRemembered;
    }
    updateSyncConfirmControls();
}
function renderBackupStatus(status) {
    lastBackupStatus = status;
    backupProfileStatus.textContent = status.localProfileProtected
        ? "Local profile: protected with Windows DPAPI."
        : "Local profile: plaintext until the next save, then protected with Windows DPAPI.";
    backupProfileStatus.dataset.tone = status.localProfileProtected
        ? "ok"
        : "warn";
    let passphraseText = "Passphrase not stored; enter it for each backup, restore or sync.";
    let passphraseTone = "idle";
    if (status.passphraseRemembered && status.passphraseInMemory) {
        passphraseText =
            "Passphrase remembered in Windows Credential Manager and kept in memory until quit.";
        passphraseTone = "ok";
    }
    else if (status.passphraseRemembered) {
        passphraseText = "Passphrase remembered in Windows Credential Manager.";
        passphraseTone = "ok";
    }
    else if (status.passphraseInMemory) {
        passphraseText =
            "Passphrase kept in memory only; not remembered on this PC.";
        passphraseTone = "ok";
    }
    backupPassphraseStatus.textContent = passphraseText;
    manualPassphraseStatus.textContent = passphraseText;
    backupPassphraseStatus.dataset.tone = passphraseTone;
    manualPassphraseStatus.dataset.tone = passphraseTone;
    const drive = status.drive;
    const account = status.accountLabel ? ` · ${status.accountLabel}` : "";
    backupDriveStatus.textContent = `${drive.message}${account}`;
    backupDriveStatus.dataset.tone =
        drive.connected && !status.needsReconnect
            ? "ok"
            : drive.connected
                ? "warn"
                : "idle";
    const passphraseState = status.passphraseRemembered
        ? status.passphraseInMemory
            ? " · Passphrase remembered + in memory"
            : " · Passphrase remembered"
        : status.passphraseInMemory
            ? " · Passphrase in memory"
            : "";
    syncFolderIdentity.textContent = `Shared folder: ${status.rootFolderName}/${status.sharedFileName}${status.folderConfirmed ? " — Confirmed" : " — Not confirmed"}${passphraseState}`;
    const intervalLabel = formatSyncInterval(status.autoSyncIntervalSecs);
    const bits = [`Last sync: ${formatBackupSyncTime(status.lastSyncUnix)}.`];
    if (status.lastSyncSummary)
        bits.push(status.lastSyncSummary);
    if (status.autoSync) {
        if (status.autoSyncReady) {
            const next = status.nextAutoSyncUnix
                ? ` Next sync: ${formatBackupSyncTime(status.nextAutoSyncUnix)}.`
                : " Startup catch-up is scheduled.";
            bits.push(`Auto-sync on every ${intervalLabel}.${next}`);
        }
        else {
            const waiting = [];
            if (!status.drive.connected) {
                waiting.push("Google Drive connection");
            }
            else if (status.needsReconnect) {
                waiting.push("reconnecting Google Drive");
            }
            if (status.drive.connected && !status.folderConfirmed) {
                waiting.push("shared folder confirmation");
            }
            if (!status.passphraseInMemory && !status.passphraseRemembered) {
                waiting.push("sync passphrase or Remember sync passphrase on this PC");
            }
            bits.push(`Auto-sync on every ${intervalLabel}; waiting for ${waiting.length ? waiting.join(", ") : "ready state"}.`);
        }
    }
    else {
        bits.push(`Auto-sync off (interval: every ${intervalLabel}).`);
    }
    if (status.lastError)
        bits.push(status.lastError);
    backupSyncStatus.textContent = bits.join(" ");
    backupSyncStatus.dataset.tone = status.lastError
        ? "warn"
        : status.autoSync && status.autoSyncReady
            ? "ok"
            : "idle";
    backupManualStatus.textContent =
        status.lastSyncSummary ?? status.lastError ?? "No manual backup action yet.";
    backupManualStatus.dataset.tone = status.lastError ? "warn" : "idle";
    updateSyncConfirmControls();
    setBackupBusy(backupBusy);
}
async function refreshBackupStatus() {
    if (!window.__TAURI__)
        return;
    try {
        renderBackupStatus(await invoke("backup_status"));
    }
    catch (error) {
        setBackupStatusMessage(String(error).slice(0, 260), "warn");
    }
}
async function runBackupAction(task) {
    if (backupBusy)
        return;
    setBackupBusy(true);
    try {
        await task();
    }
    catch (error) {
        const message = String(error).slice(0, 300);
        setBackupStatusMessage(message, "warn");
        showSettingsStatus(String(error).slice(0, 220), true);
    }
    finally {
        setBackupBusy(false);
    }
}
function hasUsablePassphrase() {
    const typed = currentBackupPassphrase();
    if (typed.length > 0)
        return typed.trim().length >= 8;
    return Boolean(lastBackupStatus?.passphraseRemembered ||
        lastBackupStatus?.passphraseInMemory);
}
function promptForSyncPassphrase() {
    syncAdvanced.open = true;
    backupPassphrase.focus();
    setBackupStatusMessage("Enter a Sync passphrase of at least 8 characters under Advanced. Use the same passphrase on every device signed into this Google account.", "warn");
}
async function doDriveSync(status) {
    if (!window.__TAURI__)
        return;
    if (!hasUsablePassphrase()) {
        promptForSyncPassphrase();
        return;
    }
    if (!status.folderConfirmed) {
        syncConfirmSection.hidden = false;
        updateSyncConfirmControls();
        setBackupStatusMessage("Confirm the shared app.lekhok.desktop folder before syncing.", "warn");
        return;
    }
    setBackupStatusMessage("Merging and syncing through the shared app.lekhok.desktop folder…", "idle");
    const remember = currentKeepPassphrase();
    const result = await invoke("drive_sync_now", {
        passphrase: currentBackupPassphrase(),
        remember,
    });
    if (!remember)
        clearPassphraseInputs();
    renderBackupStatus(result.status);
    await loadDesktopSettings();
    await loadStartupStatus();
    await loadLearnedData();
    setBackupStatusMessage(result.message, "ok");
    showSettingsStatus(result.message);
}
async function connectGoogleDrive() {
    setBackupStatusMessage("Waiting for Google sign-in in the browser tab…", "idle");
    // Blank args select the built-in Lekhok desktop client and clear any legacy
    // custom override saved by an older build.
    const status = await invoke("drive_connect", {
        clientId: "",
        clientSecret: null,
    });
    renderBackupStatus(status);
    await loadDesktopSettings();
    if (status.folderConfirmed) {
        await doDriveSync(status);
    }
    else if (status.accountKey && !status.folderConfirmed) {
        if (!hasUsablePassphrase()) {
            syncAdvanced.open = true;
            backupPassphrase.focus();
            setBackupStatusMessage("Google Drive connected. Enter a Sync passphrase of at least 8 characters under Advanced, then confirm the shared app.lekhok.desktop folder below.", "warn");
            syncAdvanced.scrollIntoView({ behavior: "smooth", block: "center" });
        }
        else {
            setBackupStatusMessage("Google Drive connected. Confirm the shared app.lekhok.desktop folder below before syncing.", "idle");
            syncConfirmSection.scrollIntoView({ behavior: "smooth", block: "center" });
        }
    }
    else {
        setBackupStatusMessage("Google Drive connected.", "ok");
    }
}
function wireBackupEvents() {
    backupPassphrase.addEventListener("input", () => {
        manualPassphrase.value = backupPassphrase.value;
    });
    manualPassphrase.addEventListener("input", () => {
        backupPassphrase.value = manualPassphrase.value;
    });
    backupKeepPassphrase.addEventListener("change", () => {
        manualKeepPassphrase.checked = backupKeepPassphrase.checked;
    });
    manualKeepPassphrase.addEventListener("change", () => {
        backupKeepPassphrase.checked = manualKeepPassphrase.checked;
    });
    syncFolderConsent.addEventListener("change", updateSyncConfirmControls);
    syncNow.addEventListener("click", () => {
        void runBackupAction(async () => {
            const current = await invoke("backup_status");
            renderBackupStatus(current);
            if (!current.drive.connected || current.needsReconnect) {
                await connectGoogleDrive();
                return;
            }
            if (!current.folderConfirmed) {
                syncConfirmSection.hidden = false;
                updateSyncConfirmControls();
                syncConfirmSection.scrollIntoView({
                    behavior: "smooth",
                    block: "center",
                });
                setBackupStatusMessage("Confirm the shared app.lekhok.desktop folder below before syncing.", "warn");
                return;
            }
            await doDriveSync(current);
        });
    });
    syncConfirmButton.addEventListener("click", () => {
        void runBackupAction(async () => {
            if (!syncFolderConsent.checked) {
                throw new Error("Confirm the shared app.lekhok.desktop folder first.");
            }
            if (!hasUsablePassphrase()) {
                promptForSyncPassphrase();
                return;
            }
            setBackupStatusMessage("Checking and confirming shared folder…", "idle");
            const confirmed = await invoke("drive_confirm_folder");
            renderBackupStatus(confirmed);
            await doDriveSync(confirmed);
        });
    });
    syncCheckFolder.addEventListener("click", () => {
        void runBackupAction(async () => {
            setBackupStatusMessage("Checking shared folder…", "idle");
            const checked = await invoke("drive_check_folder");
            renderBackupStatus(checked);
            if (checked.folderConfirmed) {
                setBackupStatusMessage("Shared app.lekhok.desktop folder confirmed.", "ok");
            }
            else {
                setBackupStatusMessage("Shared folder checked. Confirm it below before syncing.", "idle");
            }
        });
    });
    googleApiDisclosure.addEventListener("click", () => {
        void invoke("open_google_api_disclosure").catch((error) => {
            setBackupStatusMessage(String(error).slice(0, 260), "warn");
        });
    });
    backupExport.addEventListener("click", () => {
        void runBackupAction(async () => {
            const remember = currentKeepPassphrase();
            setBackupStatusMessage("Encrypting backup…", "idle");
            const message = await invoke("backup_export", {
                passphrase: currentBackupPassphrase(),
                remember,
            });
            if (!message) {
                setBackupStatusMessage("Backup export cancelled.", "idle");
                return;
            }
            if (!remember)
                clearPassphraseInputs();
            await refreshBackupStatus();
            setBackupStatusMessage(message, "ok");
            showSettingsStatus("Encrypted backup exported.");
        });
    });
    backupImport.addEventListener("click", () => {
        void runBackupAction(async () => {
            const remember = currentKeepPassphrase();
            setBackupStatusMessage("Select an encrypted backup to import…", "idle");
            const result = await invoke("backup_import", {
                passphrase: currentBackupPassphrase(),
                remember,
            });
            if (!result) {
                setBackupStatusMessage("Backup import cancelled.", "idle");
                return;
            }
            if (!remember)
                clearPassphraseInputs();
            await loadDesktopSettings();
            await loadStartupStatus();
            await loadLearnedData();
            await refreshBackupStatus();
            setBackupStatusMessage(result.message, "ok");
            showSettingsStatus(result.message);
        });
    });
    backupLock.addEventListener("click", () => {
        void runBackupAction(async () => {
            const status = await invoke("backup_lock");
            clearPassphraseInputs();
            renderBackupStatus(status);
            setBackupStatusMessage("Passphrase cleared from memory and Windows Credential Manager.", "ok");
            showSettingsStatus("Backup passphrase locked and remembered passphrase cleared.");
        });
    });
    driveDisconnect.addEventListener("click", () => {
        void runBackupAction(async () => {
            setBackupStatusMessage("Disconnecting Google Drive…", "idle");
            const status = await invoke("drive_disconnect");
            clearPassphraseInputs();
            renderBackupStatus(status);
            await refreshBackupStatus();
            setBackupStatusMessage("Google Drive disconnected; stored token, remembered passphrase and client secret were removed.", "ok");
            showSettingsStatus("Google Drive disconnected.");
        });
    });
    driveAutoSync.addEventListener("change", () => {
        void (async () => {
            if (!window.__TAURI__)
                return;
            try {
                await saveDesktopSettings(false);
                await refreshBackupStatus();
                showSettingsStatus(driveAutoSync.checked
                    ? "Auto-sync saved. It merges and uploads while open or in the tray, connected, folder-confirmed and unlocked."
                    : "Auto-sync turned off.");
            }
            catch (error) {
                showSettingsStatus(String(error).slice(0, 220), true);
            }
        })();
    });
    driveSyncInterval.addEventListener("change", () => {
        void (async () => {
            if (!window.__TAURI__)
                return;
            try {
                const saved = await saveDesktopSettings(false);
                await refreshBackupStatus();
                showSettingsStatus(`Auto-sync interval saved: every ${formatSyncInterval(saved.driveSyncIntervalSecs)}.`);
            }
            catch (error) {
                showSettingsStatus(String(error).slice(0, 220), true);
            }
        })();
    });
    driveRememberPassphrase.addEventListener("change", () => {
        void (async () => {
            if (!window.__TAURI__)
                return;
            try {
                await saveDesktopSettings(false);
                await refreshBackupStatus();
                showSettingsStatus(driveRememberPassphrase.checked
                    ? "Remember sync passphrase on this PC enabled. Run Sync to store the entered passphrase in Windows Credential Manager."
                    : "Remember sync passphrase on this PC turned off; the saved passphrase was cleared from Windows Credential Manager.");
            }
            catch (error) {
                showSettingsStatus(String(error).slice(0, 220), true);
            }
        })();
    });
}
function openSettings(focusAi = false) {
    if (setupHelperActive)
        exitSetupUi();
    settingsStatus.textContent = "";
    settingsSheet.hidden = false;
    void loadUpdateState();
    void loadDesktopSettings();
    void loadStartupStatus();
    void refreshBackupStatus();
    clearSettingsSearch(false);
    buildSettingsSearchIndex();
    void refreshShortcutLiveState();
    void loadDictionaryStatus();
    void loadLearnedData();
    activateSettingsPanel(focusAi ? "cloud-ai" : activeSettingsPanel);
    element("settingsClose").focus();
}
function closeSettings() {
    if (setupHelperActive) {
        void skipSetupHelper();
        return;
    }
    settingsSheet.hidden = true;
}
// --- Setup Helper wizard ----------------------------------------------------
const SETUP_BUSY_MESSAGE = "Cancel the active model download or import before leaving this step.";
const SETUP_STEP_LABELS = {
    choose: "Choose",
    basic: "Basic",
    "ai-choice": "AI setup",
    "ai-local": "Local AI",
    "ai-cloud": "Cloud AI",
    "advanced-all": "All settings",
};
const SETUP_STEP_INFO = {
    choose: {
        title: "Set up Lekhok",
        description: "Choose Basic for everyday settings or Advanced for all settings and AI setup.",
    },
    basic: {
        title: "Basic settings",
        description: "Theme, ghost, keyboard, dictionary, shortcuts, startup, Google Translate, network and app permissions.",
    },
    "ai-choice": {
        title: "AI setup",
        description: "Choose Local AI, Cloud BYOK, or keep AI off for now.",
    },
    "ai-local": {
        title: "Local AI Model",
        description: "Download a verified model or install one from a local file. Runs on this PC.",
    },
    "ai-cloud": {
        title: "Cloud AI Model and BYOK",
        description: "Choose a provider and save your API key in Windows Credential Manager.",
    },
};
function setupStepsFor(mode, ai) {
    if (mode === "basic")
        return ["choose", "basic"];
    if (mode === "advanced") {
        const steps = ["choose", "basic", "ai-choice"];
        if (ai === "local")
            steps.push("ai-local");
        if (ai === "cloud")
            steps.push("ai-cloud");
        steps.push("advanced-all");
        return steps;
    }
    return ["choose"];
}
function setupNavBusy() {
    return (catalogInstalling !== "" ||
        localPackInstalling ||
        dictionaryDownloading !== "" ||
        dictionaryInstalling);
}
function refreshSetupNav() {
    if (!setupHelperActive)
        return;
    const steps = setupStepsFor(setupHelperMode, setupAiChoice);
    if (!steps.includes(setupStep))
        setupStep = steps[0] ?? "choose";
    const index = steps.indexOf(setupStep);
    const isLast = setupStep !== "choose" && index === steps.length - 1;
    const busy = setupNavBusy();
    setupShowOnStartupRow.hidden = false;
    setupSkip.hidden = false;
    setupSkip.disabled = busy;
    setupBack.hidden = false;
    setupBack.disabled = busy || index === 0;
    setupNext.hidden = isLast;
    setupNext.disabled =
        busy || (setupStep === "choose" && setupHelperMode === null);
    setupFinish.hidden = !isLast;
    setupFinish.disabled = busy;
    settingsCancelButton.hidden = true;
    settingsSaveButton.hidden = true;
    settingsOpenSetupHelper.hidden = true;
    settingsGettingStartedGroup.hidden = true;
    setupProgress.hidden = false;
    setupProgress.dataset.step = setupStep;
    setupProgress.textContent = setupHelperMode
        ? `Setup ${index + 1} of ${steps.length} · ${SETUP_STEP_LABELS[setupStep]}`
        : "Setup · Choose";
    if (busy) {
        settingsStatus.textContent = SETUP_BUSY_MESSAGE;
    }
    else if (settingsStatus.textContent === SETUP_BUSY_MESSAGE) {
        settingsStatus.textContent = "";
    }
}
function exitSetupUi() {
    setupHelperActive = false;
    setupHelperMode = null;
    setupAiChoice = "off";
    setupStep = "choose";
    settingsSheetEl.classList.remove("setup-mode", "setup-all");
    setupProgress.hidden = true;
    setupProgress.textContent = "";
    setupShowOnStartupRow.hidden = true;
    setupBack.hidden = true;
    setupNext.hidden = true;
    setupFinish.hidden = true;
    setupSkip.hidden = true;
    settingsCancelButton.hidden = false;
    settingsSaveButton.hidden = false;
    settingsOpenSetupHelper.hidden = false;
    settingsGettingStartedGroup.hidden = false;
    settingsBody
        .querySelectorAll(".setup-step-panel")
        .forEach((panel) => {
        panel.hidden = true;
    });
}
function showSetupStep(step) {
    if (!setupHelperActive)
        return;
    const steps = setupStepsFor(setupHelperMode, setupAiChoice);
    setupStep = steps.includes(step) ? step : steps[0] ?? "choose";
    const all = setupStep === "advanced-all";
    settingsSheetEl.classList.add("setup-mode");
    settingsSheetEl.classList.toggle("setup-all", all);
    settingsBody
        .querySelectorAll(".setup-step-panel")
        .forEach((panel) => {
        panel.hidden = panel.dataset.setupStep !== setupStep;
    });
    if (all) {
        if (!SETTINGS_PANELS[activeSettingsPanel])
            activeSettingsPanel = "appearance";
        activateSettingsPanel(activeSettingsPanel);
    }
    else {
        clearSettingsSearch(false);
        settingsBody
            .querySelectorAll(".settings-panel")
            .forEach((panel) => {
            const key = panel.dataset.settingsPanel;
            let show = false;
            if (setupStep === "basic") {
                show =
                    key !== undefined &&
                        BASIC_SETUP_PANEL_KEYS.includes(key);
            }
            else if (setupStep === "ai-local") {
                show = key === "local-ai";
            }
            else if (setupStep === "ai-cloud") {
                show = key === "cloud-ai";
            }
            panel.hidden = !show;
        });
        const info = SETUP_STEP_INFO[setupStep];
        if (info) {
            settingsPanelTitle.textContent = info.title;
            settingsPanelDescription.textContent = info.description;
        }
    }
    refreshSetupNav();
    settingsBody.scrollTop = 0;
    window.requestAnimationFrame(() => {
        if (setupStep === "choose") {
            document
                .querySelector('input[name="setupMode"]')
                ?.focus();
        }
        else if (setupStep === "ai-choice") {
            document
                .querySelector('input[name="setupAiChoice"]')
                ?.focus();
        }
    });
}
async function openSetupHelper(reload = true) {
    if (!window.__TAURI__)
        return;
    if (reload) {
        await loadDesktopSettings();
    }
    setupHelperActive = true;
    setupHelperMode = null;
    setupAiChoice = "off";
    setupStep = "choose";
    document
        .querySelectorAll('input[name="setupMode"]')
        .forEach((input) => {
        input.checked = false;
    });
    const aiOff = document.querySelector('input[name="setupAiChoice"][value="off"]');
    if (aiOff)
        aiOff.checked = true;
    setupShowOnStartup.checked = Boolean(desktopSettings.showSetupOnStartup);
    settingsStatus.textContent = "";
    settingsSheet.hidden = false;
    void loadUpdateState();
    void loadStartupStatus();
    void refreshBackupStatus();
    clearSettingsSearch(false);
    buildSettingsSearchIndex();
    void refreshShortcutLiveState();
    void loadShortcutCatalog();
    void loadDictionaryStatus();
    void loadDictionaryCatalog();
    void loadSharedDictionaryStatus();
    void loadSharedSuggestions();
    void loadDisabledApps();
    void loadLearnedData();
    void loadAiConfig();
    void loadLocalPacks(false);
    void loadCatalog(false);
    activeSettingsPanel = "appearance";
    showSetupStep("choose");
}
async function setupGoNext() {
    if (!setupHelperActive || setupNavBusy())
        return;
    const steps = setupStepsFor(setupHelperMode, setupAiChoice);
    const index = steps.indexOf(setupStep);
    const next = steps[index + 1];
    if (!next)
        return;
    if (setupStep === "ai-local") {
        await loadLocalPacks(false);
    }
    else if (setupStep === "ai-cloud") {
        settingsStatus.textContent = "Saving AI configuration…";
        try {
            await saveAiConfig(false);
            settingsStatus.textContent = "";
        }
        catch (error) {
            settingsStatus.textContent = String(error).slice(0, 240);
            return;
        }
    }
    else {
        settingsStatus.textContent = "";
    }
    showSetupStep(next);
}
function setupGoBack() {
    if (!setupHelperActive || setupNavBusy())
        return;
    const steps = setupStepsFor(setupHelperMode, setupAiChoice);
    const index = steps.indexOf(setupStep);
    if (index > 0) {
        settingsStatus.textContent = "";
        showSetupStep(steps[index - 1]);
    }
}
async function finishSetupHelper() {
    if (!setupHelperActive || setupNavBusy())
        return;
    settingsStatus.textContent = "Saving…";
    try {
        // In Advanced → All settings the existing AI controls may have been
        // edited; persist them alongside the desktop settings on explicit finish.
        if (setupHelperMode === "advanced" && setupStep === "advanced-all") {
            await saveAiConfig(false);
        }
        await saveDesktopSettings(false, true);
    }
    catch (error) {
        settingsStatus.textContent = String(error).slice(0, 240);
        return;
    }
    exitSetupUi();
    settingsSheet.hidden = true;
    settingsStatus.textContent = "";
    editor.focus();
}
async function skipSetupHelper() {
    if (!setupHelperActive) {
        settingsSheet.hidden = true;
        return;
    }
    if (setupNavBusy()) {
        settingsStatus.textContent = SETUP_BUSY_MESSAGE;
        return;
    }
    const showOnStartup = setupShowOnStartup.checked;
    try {
        const saved = await invoke("desktop_set_setup_helper_state", {
            completed: true,
            showOnStartup,
        });
        desktopSettings = {
            ...desktopSettings,
            setupHelperCompleted: true,
            showSetupOnStartup: Boolean(saved.showSetupOnStartup),
        };
    }
    catch (error) {
        settingsStatus.textContent = String(error).slice(0, 240);
        return;
    }
    applyTheme(desktopSettings.theme);
    renderDesktopSettings(desktopSettings);
    exitSetupUi();
    settingsSheet.hidden = true;
    settingsStatus.textContent = "";
    editor.focus();
}
async function showFloatingBar() {
    if (!window.__TAURI__)
        return;
    try {
        await invoke("desktop_set_window_mode", { mode: "bar" });
    }
    catch {
        /* the tray still works even if the webview command fails */
    }
}
function setEngineState(text, healthy) {
    engineStateText.textContent = text;
    engineState.classList.toggle("off", !healthy);
}
function formatNumber(value) {
    return new Intl.NumberFormat().format(value);
}
function firstToken(text) {
    return text.trim().split(/\s+/)[0] ?? "";
}
// The engine counts `replaceChars` in Unicode scalar values, while the textarea
// reports the caret in UTF-16 units. These two helpers bridge the mismatch so
// Bengali conjuncts and emoji are never cut in half.
const codePoints = (value) => Array.from(value);
const caretToCodePoint = (value, caret) => codePoints(value.slice(0, caret)).length;
const ENDS_CLEAN = /[\s.,!?;:।…)\]}"'”’]$/u;
const STARTS_CLEAN = /^[\s.,!?;:।…)\]}"'”’\-–—]/u;
function showBlocked(reason) {
    blockedBanner.hidden = false;
    blockedBanner.textContent =
        blockedMessages[reason] ?? "Suggestions are off right now.";
}
function hideBlocked() {
    blockedBanner.hidden = true;
}
const BENGALI_RE = /[\u0980-\u09ff]/;
const QUESTION_START = /^(what|how|why|when|where|who|which|do|does|did|can|could|will|would|should|is|are|am|was|were)\b/i;
const BENGALI_QUESTION_START = /^(কী|কি|কেন|কোথায়|কখন|কে|কিভাবে|কেমন)/;
function lastSentenceStart(text) {
    let start = 0;
    for (let i = 0; i < text.length; i += 1) {
        if (".!?।".includes(text[i]))
            start = i + 1;
    }
    return start;
}
function ensureSentenceTerminal(text, contextBefore) {
    const trimmedEnd = text.trimEnd();
    const trailing = text.slice(trimmedEnd.length);
    const last = trimmedEnd.slice(-1);
    if (!last || !/[\p{L}\p{N}]/u.test(last))
        return text;
    const full = `${contextBefore}${trimmedEnd}`;
    const sentence = full.slice(lastSentenceStart(full)).trimStart();
    const terminal = QUESTION_START.test(sentence) || BENGALI_QUESTION_START.test(sentence)
        ? "?"
        : BENGALI_RE.test(trimmedEnd.split(/\s+/).pop() ?? "")
            ? "।"
            : ".";
    return `${trimmedEnd}${terminal}${trailing}`;
}
function withGhostTrailingSpace(text) {
    // Punctuation already closes the suggestion; otherwise accept inserts one
    // separator space. The preview and accepted text use this same rule.
    return /[\s.,!?;:।…)\]}"']$/u.test(text) ? text : `${text} `;
}
/** AI continuation ghost, only when the editor matches the corrected text and no correction chip is pending. */
function aiContinuationSuffix() {
    const ghost = inlineAiGhost;
    if (!ghost)
        return null;
    if (editor.value !== ghost.base)
        return null;
    if (inlineCorrections.length > 0)
        return null;
    const caret = editor.selectionStart;
    if (caret !== editor.selectionEnd || caret !== editor.value.length) {
        return null;
    }
    return ghost.suffix;
}
/**
 * Recompute the AI continuation ghost from the last AI answer. The ghost is
 * based on the corrected text: it appears only once the writer's line matches
 * the corrected form and all correction chips have been accepted.
 */
function syncAiContinuationGhost() {
    inlineAiGhost = null;
    const cache = inlineAiAssistCache;
    if (!cache || !cache.continuation.trim())
        return;
    if (inlineCorrections.length > 0)
        return;
    const correctedValue = `${cache.prefix}${cache.correctedTail}`;
    if (editor.value !== correctedValue)
        return;
    const suffix = withGhostTrailingSpace(cache.continuation);
    if (suffix.trim())
        inlineAiGhost = { base: correctedValue, suffix };
}
function ghostSuffix() {
    const suggestion = currentSuggestion;
    // Local suggestions always win; the correction-aware AI continuation is
    // shown only when the local engine has no offer for the current text.
    if (!suggestion)
        return aiContinuationSuffix();
    const value = editor.value;
    const caret = editor.selectionStart;
    if (caret !== editor.selectionEnd || caret !== value.length) {
        return null;
    }
    if (suggestion.replaceChars > 0) {
        const typedCps = codePoints(value);
        const textCps = codePoints(suggestion.text);
        const startCp = Math.max(0, typedCps.length - suggestion.replaceChars);
        const typedCp = typedCps.length - startCp;
        const typed = typedCps.slice(startCp).join("");
        if (!suggestion.text.toLowerCase().startsWith(typed.toLowerCase()) ||
            typedCp >= textCps.length) {
            return null;
        }
        const tail = textCps.slice(typedCp).join("");
        return withGhostTrailingSpace(tail);
    }
    if (!value)
        return null;
    const separator = /\s$/.test(value) ? "" : " ";
    let text = suggestion.text;
    if (suggestion.kind === "sentence") {
        text = ensureSentenceTerminal(text, value);
    }
    return withGhostTrailingSpace(`${separator}${text}`);
}
function beginPaintMeasurement() {
    keystrokeAt = performance.now();
}
/**
 * Record a keystroke→paint sample after the browser has actually painted the
 * updated ghost/suggestion. The desktop command stores the histogram; the
 * sample is dropped if the UI never painted (for example, a blocked field).
 */
function finishPaintMeasurement(renderStart) {
    const started = keystrokeAt;
    keystrokeAt = null;
    if (started === null)
        return;
    paintSamples += 1;
    if (!shouldSample(paintSamples))
        return;
    window.requestAnimationFrame(() => {
        const sample = paintSample(started, renderStart, performance.now());
        if (!sample)
            return;
        void invoke("record_paint", { ...sample }).catch(() => undefined);
    });
}
/** Draw the rest of the sentence inline, like ghost text in the reference app. */
function renderGhost() {
    // While an opt-in AI fallback request is in flight for the exact same text,
    // keep the current local ghost frozen. Typing changes editor.value and
    // immediately leaves this guard so stale visuals still disappear at once.
    if (inlineAiPendingValue !== null && inlineAiPendingValue === editor.value) {
        return;
    }
    const suffix = document.hidden || compositionActive || document.activeElement !== editor
        ? null
        : ghostSuffix();
    const key = suffix
        ? `${editor.value}\u0000${suffix}\u0000${editor.scrollTop}`
        : "";
    if (key === ghostRenderKey)
        return;
    ghostRenderKey = key;
    if (!suffix) {
        if (ghostContent.childNodes.length > 0)
            ghostContent.replaceChildren();
        return;
    }
    const prefix = document.createElement("span");
    prefix.textContent = editor.value;
    const ghost = document.createElement("span");
    ghost.className = "ghost-suffix";
    ghost.textContent = suffix;
    ghostContent.replaceChildren(prefix, ghost);
    ghostContent.style.transform = `translateY(${-editor.scrollTop}px)`;
}
// --- Inline square-bracket correction chips -------------------------------
function inlineFieldBlocked() {
    return ((demoFieldKind !== "normal" && demoFieldKind !== "chat") ||
        Boolean(desktopSettings.assistIncognito));
}
function inlineAiAllowed() {
    return aiEnabled.checked && !inlineFieldBlocked();
}
function validInlineSpan(fix, cps) {
    return (Number.isInteger(fix.start) &&
        Number.isInteger(fix.end) &&
        fix.start >= 0 &&
        fix.end > fix.start &&
        fix.end <= cps.length &&
        cps.slice(fix.start, fix.end).join("") === fix.original &&
        fix.original !== fix.replacement &&
        fix.replacement.length > 0);
}
function clearInlineChips() {
    const hadState = inlineLocal.length > 0 || inlineAi.length > 0 || inlineCorrections.length > 0;
    inlineLocal = [];
    inlineAi = [];
    inlineCorrections = [];
    if (!inlineChipsMounted && !hadState)
        return;
    inlineChipsMounted = false;
    chipsMirror.replaceChildren();
    chipsLayer
        .querySelectorAll(".correction-chip")
        .forEach((node) => node.remove());
}
function mergeInlineLists() {
    // Local fixes always stay first/primary; AI candidates are only appended
    // when their span does not overlap any kept local or AI correction.
    const merged = [...inlineLocal];
    for (const candidate of inlineAi) {
        if (merged.some((item) => candidate.start < item.end && item.start < candidate.end)) {
            continue;
        }
        if (merged.some((item) => item.original === candidate.original &&
            item.replacement === candidate.replacement)) {
            continue;
        }
        merged.push(candidate);
    }
    merged.sort((a, b) => a.start - b.start || a.end - b.end);
    inlineCorrections = merged;
}
function inlineCorrectionRank(fix) {
    if (fix.source === "learned" ||
        fix.source === "typo" ||
        fix.source === "dictionary") {
        return 0;
    }
    if (fix.source === "grammar")
        return 1;
    if (fix.source === "ai")
        return 2;
    return 3;
}
/** Tab priority: typo/learned first, then grammar/punctuation, then AI. */
function nextInlineCorrection() {
    let best = null;
    for (const fix of inlineCorrections) {
        if (!best ||
            inlineCorrectionRank(fix) < inlineCorrectionRank(best) ||
            (inlineCorrectionRank(fix) === inlineCorrectionRank(best) &&
                (fix.start < best.start ||
                    (fix.start === best.start && fix.end < best.end)))) {
            best = fix;
        }
    }
    return best;
}
function sourceBadge(source) {
    if (source === "ai")
        return "AI";
    if (source === "learned")
        return "learned";
    if (source === "grammar")
        return "grammar";
    if (source === "dictionary")
        return "dictionary";
    return "typo";
}
function renderInlineChips() {
    // Same pending-FIFO rule as the ghost: freeze mounted chips while an AI
    // correction request is pending for this exact text.
    if (inlineAiPendingValue !== null && inlineAiPendingValue === editor.value) {
        return;
    }
    chipsLayer
        .querySelectorAll(".correction-chip")
        .forEach((node) => node.remove());
    chipsMirror.replaceChildren();
    inlineChipsMounted = false;
    if (inlineCorrections.length === 0)
        return;
    const value = editor.value;
    const cps = codePoints(value);
    inlineCorrections = inlineCorrections.filter((fix) => validInlineSpan(fix, cps));
    if (inlineCorrections.length === 0)
        return;
    let cursor = 0;
    const markers = [];
    for (const fix of inlineCorrections) {
        if (fix.start > cursor) {
            chipsMirror.append(document.createTextNode(cps.slice(cursor, fix.start).join("")));
        }
        const node = document.createElement("span");
        node.textContent = cps.slice(fix.start, fix.end).join("");
        chipsMirror.append(node);
        markers.push({ fix, node });
        cursor = fix.end;
    }
    if (cursor < cps.length) {
        chipsMirror.append(document.createTextNode(cps.slice(cursor).join("")));
    }
    chipsMirror.style.transform = `translateY(${-editor.scrollTop}px)`;
    const wrap = editor.parentElement;
    if (!wrap)
        return;
    const wrapRect = wrap.getBoundingClientRect();
    // Each chip is anchored directly above its corrected word/span (DOM Range
    // rect from the mirror span). Neighbors that would overlap are stacked into
    // additional lanes above the same span and clamped inside the editor wrap.
    const placed = [];
    const gap = 4;
    for (const { fix, node } of markers) {
        const rect = node.getBoundingClientRect();
        const button = document.createElement("button");
        button.type = "button";
        button.className = "correction-chip";
        button.dataset.source = fix.source;
        button.textContent = `[ ${fix.original} → ${fix.replacement} ]`;
        const badge = document.createElement("small");
        badge.textContent = sourceBadge(fix.source);
        button.append(badge);
        button.title = `${fix.original} → ${fix.replacement} (${sourceBadge(fix.source)}) · Tab accepts`;
        button.setAttribute("aria-label", `Accept ${fix.source} correction ${fix.original} to ${fix.replacement}`);
        button.addEventListener("click", (event) => {
            event.preventDefault();
            acceptInlineCorrection(fix);
        });
        chipsLayer.append(button);
        const width = button.offsetWidth || 120;
        const height = button.offsetHeight || 22;
        const center = rect.left - wrapRect.left + (rect.width || 0) / 2;
        const left = Math.max(2, Math.min(Math.max(2, wrap.clientWidth - width - 2), Math.round(center - width / 2)));
        const spanTop = rect.top - wrapRect.top;
        let lane = 0;
        let top = Math.max(2, Math.round(spanTop - height - 3));
        for (let candidateLane = 0; candidateLane < 8; candidateLane += 1) {
            const candidateTop = candidateLane < 4
                ? Math.max(2, Math.round(spanTop - height - 3 - candidateLane * (height + gap)))
                : Math.min(Math.max(2, wrap.clientHeight - height - 2), Math.round(rect.bottom - wrapRect.top + 3 + (candidateLane - 4) * (height + gap)));
            const candidate = {
                left,
                right: left + width,
                top: candidateTop,
                bottom: candidateTop + height,
            };
            const overlaps = placed.some((other) => candidate.left < other.right + gap &&
                other.left < candidate.right + gap &&
                candidate.top < other.bottom + gap &&
                other.top < candidate.bottom + gap);
            if (!overlaps) {
                top = candidateTop;
                lane = candidateLane;
                break;
            }
        }
        placed.push({ left, right: left + width, top, bottom: top + height });
        button.style.left = `${left}px`;
        button.style.top = `${top}px`;
        button.dataset.lane = String(lane);
    }
    inlineChipsMounted = chipsLayer.querySelector(".correction-chip") !== null;
}
function utf16IndexForCodePoint(value, target) {
    let count = 0;
    let index = 0;
    for (const ch of value) {
        if (count >= target)
            break;
        count += 1;
        index += ch.length;
    }
    return index;
}
function editorLearningLines() {
    if (demoFieldKind !== "normal" && demoFieldKind !== "chat")
        return [];
    return editor.value
        .split("\n")
        .map((line) => line.trim())
        .filter((line) => line.length > 0 &&
        line.length <= 2000 &&
        !aiInsertedTexts.some((snippet) => line.includes(snippet)));
}
let editorLearnTimer = null;
const EDITOR_LEARN_IDLE_MS = 700;
function queueEditorLearning(lines) {
    if (lines.length === 0)
        return;
    let pending = lines.length;
    for (const line of lines) {
        void invoke("observe", { text: line })
            .then(() => {
            pending -= 1;
            if (pending === 0)
                return updateStatus();
        })
            .catch(() => {
            pending -= 1;
        });
    }
}
function scheduleEditorLearning() {
    if (editorLearnTimer !== null) {
        window.clearTimeout(editorLearnTimer);
    }
    editorLearnTimer = window.setTimeout(() => {
        editorLearnTimer = null;
        queueEditorLearning(editorLearningLines());
    }, EDITOR_LEARN_IDLE_MS);
}
function cancelScheduledEditorLearning() {
    if (editorLearnTimer !== null) {
        window.clearTimeout(editorLearnTimer);
        editorLearnTimer = null;
    }
}
function acceptInlineCorrection(target) {
    const fix = target ?? nextInlineCorrection();
    if (!fix)
        return false;
    const value = editor.value;
    const cps = codePoints(value);
    if (!validInlineSpan(fix, cps)) {
        clearInlineChips();
        scheduleInlineCheck();
        return false;
    }
    const startUtf16 = utf16IndexForCodePoint(value, fix.start);
    const endUtf16 = utf16IndexForCodePoint(value, fix.end);
    const next = `${value.slice(0, startUtf16)}${fix.replacement}${value.slice(endUtf16)}`;
    editor.value = next;
    const caret = startUtf16 + fix.replacement.length;
    editor.focus({ preventScroll: true });
    editor.setSelectionRange(caret, caret);
    // Only local/learned/grammar/typo accepts feed correction memory; model
    // output is never learned and is tracked so a later line commit skips it.
    if (fix.source !== "ai") {
        void invoke("record_correction", {
            original: fix.original,
            replacement: fix.replacement,
        }).catch(() => undefined);
    }
    else {
        rememberAiInserted(fix.replacement);
    }
    // Keep the remaining chips usable immediately for repeated Tab presses
    // instead of waiting for another idle check.
    const delta = codePoints(fix.replacement).length - (fix.end - fix.start);
    const shift = (items) => items
        .filter((item) => item !== fix)
        .map((item) => item.start >= fix.end
        ? { ...item, start: item.start + delta, end: item.end + delta }
        : item);
    inlineLocal = shift(inlineLocal);
    inlineAi = shift(inlineAi);
    inlineCorrections = shift(inlineCorrections);
    mergeInlineLists();
    syncAiContinuationGhost();
    renderGhost();
    hideSuggestion();
    renderInlineChips();
    scheduleInlineCheck();
    scheduleRefresh();
    return true;
}
async function runLocalInline(mode) {
    const seq = ++inlineLocalSeq;
    if (inlineFieldBlocked()) {
        clearInlineChips();
        return;
    }
    if (compositionActive || document.hidden)
        return;
    const value = editor.value;
    if (!value.trim() || codePoints(value).length > 8000) {
        inlineLocal = [];
        mergeInlineLists();
        renderInlineChips();
        return;
    }
    try {
        const fixes = await invoke("inline_corrections", {
            text: value,
            context: null,
            fieldKind: demoFieldKind,
            appId: "app.lekhok.desktop",
        });
        if (seq !== inlineLocalSeq || editor.value !== value)
            return;
        if (compositionActive || document.hidden)
            return;
        const cps = codePoints(value);
        let local = fixes.filter((fix) => validInlineSpan(fix, cps));
        if (mode === "grammar") {
            local = local.filter((fix) => fix.source === "grammar");
        }
        else if (mode === "typo") {
            local = local.filter((fix) => fix.source === "typo" || fix.source === "learned");
        }
        inlineLocal = local;
        mergeInlineLists();
        syncAiContinuationGhost();
        renderGhost();
        renderInlineChips();
        if (mode === undefined)
            scheduleAutoAiInline(value);
    }
    catch {
        /* local core unavailable: leave no chips */
    }
}
function tokenizeWithCodePoints(text) {
    const cps = codePoints(text);
    const tokens = [];
    let index = 0;
    while (index < cps.length) {
        const whitespace = /\s/.test(cps[index]);
        const start = index;
        while (index < cps.length &&
            /\s/.test(cps[index]) === whitespace) {
            index += 1;
        }
        tokens.push({ text: cps.slice(start, index).join(""), start, end: index });
    }
    return tokens;
}
/**
 * Align AI-corrected text back to exact span edits so the chips preview the
 * same change that accepting applies. Uses a token LCS and trims common
 * characters at both ends of each changed run.
 */
function alignCorrections(original, corrected) {
    if (original === corrected)
        return [];
    const a = tokenizeWithCodePoints(original);
    const b = tokenizeWithCodePoints(corrected);
    if (a.length === 0 || b.length === 0 || a.length > 400 || b.length > 400) {
        return [];
    }
    const n = a.length;
    const m = b.length;
    const dp = Array.from({ length: n + 1 }, () => new Uint16Array(m + 1));
    for (let i = n - 1; i >= 0; i -= 1) {
        for (let j = m - 1; j >= 0; j -= 1) {
            dp[i][j] =
                a[i].text === b[j].text
                    ? dp[i + 1][j + 1] + 1
                    : Math.max(dp[i + 1][j], dp[i][j + 1]);
        }
    }
    const matches = [];
    let i = 0;
    let j = 0;
    while (i < n && j < m) {
        if (a[i].text === b[j].text) {
            matches.push([i, j]);
            i += 1;
            j += 1;
        }
        else if (dp[i + 1][j] >= dp[i][j + 1]) {
            i += 1;
        }
        else {
            j += 1;
        }
    }
    matches.push([n, m]);
    const originalCps = codePoints(original);
    const correctedCps = codePoints(corrected);
    const out = [];
    let pa = 0;
    let pb = 0;
    for (const [ai, bj] of matches) {
        if (ai > pa || bj > pb) {
            const origStart = pa < ai ? a[pa].start : pa > 0 ? a[pa - 1].end : 0;
            const origEnd = ai > pa ? a[ai - 1].end : origStart;
            const newStart = pb < bj ? b[pb].start : 0;
            const newEnd = bj > pb ? b[bj - 1].end : newStart;
            if (origEnd > origStart && newEnd > newStart) {
                let s = origStart;
                let e = origEnd;
                let ns = newStart;
                let ne = newEnd;
                while (s < e &&
                    ns < ne &&
                    originalCps[s] === correctedCps[ns]) {
                    s += 1;
                    ns += 1;
                }
                while (e > s &&
                    ne > ns &&
                    originalCps[e - 1] === correctedCps[ne - 1]) {
                    e -= 1;
                    ne -= 1;
                }
                if (e > s && ne > ns) {
                    const spanOriginal = originalCps.slice(s, e).join("");
                    const spanReplacement = correctedCps.slice(ns, ne).join("");
                    const trimmedOriginal = spanOriginal.trim();
                    const trimmedReplacement = spanReplacement.trim();
                    if (trimmedOriginal &&
                        trimmedReplacement &&
                        trimmedOriginal !== trimmedReplacement) {
                        const lead = spanOriginal.indexOf(trimmedOriginal);
                        const rs = s + codePoints(spanOriginal.slice(0, lead)).length;
                        const re = rs + codePoints(trimmedOriginal).length;
                        out.push({
                            start: rs,
                            end: re,
                            original: trimmedOriginal,
                            replacement: trimmedReplacement,
                            source: "ai",
                        });
                    }
                }
            }
        }
        pa = ai + 1;
        pb = bj + 1;
    }
    return out;
}
function scheduleAutoAiInline(value) {
    if (inlineAiTimer !== null) {
        window.clearTimeout(inlineAiTimer);
        inlineAiTimer = null;
    }
    if (!inlineAiAllowed() || compositionActive)
        return;
    // Default local-first: wait until no local fix exists. The opt-in parallel
    // proofread setting lets the AI check run beside local fixes; mergeInlineLists
    // still keeps local fixes primary and drops overlapping AI candidates.
    if (inlineLocal.length > 0 && !assistParallelProofread.checked)
        return;
    if (!value.trim() || value === lastInlineAiValue)
        return;
    if (codePoints(value).length > 8000)
        return;
    if (value.trim().split(/\s+/).length < 2)
        return;
    inlineAiTimer = window.setTimeout(() => {
        inlineAiTimer = null;
        if (document.hidden || compositionActive)
            return;
        if (editor.value !== value || document.activeElement !== editor)
            return;
        if (inlineLocal.length > 0 && !assistParallelProofread.checked)
            return;
        void runAiInline();
    }, INLINE_AI_IDLE_MS);
}
/** Focused tail sent with the editor AI pass: bounded and aligned to a word. */
function aiAssistTail(value) {
    const cps = codePoints(value);
    const maxTail = 320;
    let start = Math.max(0, cps.length - maxTail);
    while (start > 0 && !/\s/.test(cps[start] ?? ""))
        start -= 1;
    return {
        prefix: cps.slice(0, start).join(""),
        tail: cps.slice(start).join(""),
        offsetCp: start,
    };
}
async function runAiInline() {
    if (!inlineAiAllowed()) {
        inlineAi = [];
        inlineAiAssistCache = null;
        inlineAiGhost = null;
        mergeInlineLists();
        renderInlineChips();
        renderGhost();
        return;
    }
    if (inlineLocal.length > 0 && !assistParallelProofread.checked)
        return;
    if (inlineAiBusy || compositionActive || document.hidden)
        return;
    const value = editor.value;
    if (!value.trim() || value === lastInlineAiValue)
        return;
    if (codePoints(value).length > 8000)
        return;
    // Never call the model per word/keystroke; a single word is local-only.
    if (value.trim().split(/\s+/).length < 2)
        return;
    const seq = ++inlineAiSeq;
    const local = aiSource.value === "lekhokmodel";
    const tailInfo = aiAssistTail(value);
    inlineAiBusy = true;
    inlineAiPendingValue = value;
    try {
        const result = await invoke("inline_ai_assist", {
            text: tailInfo.tail,
            context: null,
            fieldKind: demoFieldKind,
            local,
        });
        if (seq !== inlineAiSeq || editor.value !== value)
            return;
        if (compositionActive || document.hidden)
            return;
        lastInlineAiValue = value;
        inlineAiAssistCache = {
            prefix: tailInfo.prefix,
            tail: tailInfo.tail,
            correctedTail: result.corrected,
            continuation: result.continuation,
        };
        const cps = codePoints(value);
        inlineAi = alignCorrections(tailInfo.tail, result.corrected)
            .map((fix) => ({
            ...fix,
            start: fix.start + tailInfo.offsetCp,
            end: fix.end + tailInfo.offsetCp,
        }))
            .filter((fix) => validInlineSpan(fix, cps));
        mergeInlineLists();
        syncAiContinuationGhost();
        renderInlineChips();
    }
    catch {
        if (seq === inlineAiSeq && editor.value === value) {
            lastInlineAiValue = value;
        }
    }
    finally {
        inlineAiBusy = false;
        if (inlineAiPendingValue === value) {
            inlineAiPendingValue = null;
            if (editor.value === value) {
                renderGhost();
                renderInlineChips();
            }
        }
    }
}
/** Tab accepts the AI ghost exactly as previewed: append the shown suffix. */
function acceptAiContinuation(suffix) {
    const value = editor.value;
    const caret = editor.selectionStart;
    if (!suffix || caret !== editor.selectionEnd || caret !== value.length)
        return;
    editor.value = `${value}${suffix}`;
    const nextCaret = editor.value.length;
    editor.focus({ preventScroll: true });
    editor.setSelectionRange(nextCaret, nextCaret);
    if (nextCaret >= editor.value.length) {
        editor.scrollTop = editor.scrollHeight;
    }
    // Model continuation text must never enter the personal learning profile.
    rememberAiInserted(suffix);
    inlineAiGhost = null;
    inlineAiAssistCache = null;
    lastInlineAiValue = "";
    dismissSuggestionImmediately();
    renderGhost();
    scheduleInlineCheck();
    scheduleRefresh(true);
}
function scheduleInlineCheck() {
    if (inlineLocalTimer !== null)
        window.clearTimeout(inlineLocalTimer);
    if (inlineAiTimer !== null)
        window.clearTimeout(inlineAiTimer);
    inlineLocalTimer = null;
    inlineAiTimer = null;
    if (inlineFieldBlocked()) {
        clearInlineChips();
        return;
    }
    if (compositionActive)
        return;
    inlineLocalTimer = window.setTimeout(() => {
        inlineLocalTimer = null;
        if (document.hidden || compositionActive)
            return;
        if (document.activeElement !== editor)
            return;
        void runLocalInline();
    }, INLINE_LOCAL_IDLE_MS);
}
async function runExplicitInline(mode) {
    if (inlineLocalTimer !== null) {
        window.clearTimeout(inlineLocalTimer);
        inlineLocalTimer = null;
    }
    if (inlineAiTimer !== null) {
        window.clearTimeout(inlineAiTimer);
        inlineAiTimer = null;
    }
    await runLocalInline(mode);
    if (inlineAiAllowed() &&
        (inlineLocal.length === 0 || assistParallelProofread.checked)) {
        lastInlineAiValue = "";
        await runAiInline();
    }
}
function renderSuggestions() {
    if (!currentSuggestion) {
        suggestionBar.hidden = true;
        alternatives.hidden = true;
        alternatives.replaceChildren();
        renderGhost();
        return;
    }
    suggestionBar.hidden = false;
    suggestionKind.textContent = labelForKind(currentSuggestion.kind);
    suggestionText.textContent = currentSuggestion.text;
    alternatives.replaceChildren();
    const rest = visibleSuggestions.slice(1);
    for (const suggestion of rest) {
        const chip = document.createElement("button");
        chip.className = "chip";
        chip.type = "button";
        chip.textContent = suggestion.text;
        chip.addEventListener("click", () => {
            currentSuggestion = suggestion;
            void acceptSuggestion(false);
        });
        alternatives.append(chip);
    }
    alternatives.hidden = rest.length === 0;
    renderGhost();
}
function labelForKind(kind) {
    switch (kind) {
        case "word_completion":
            return "COMPLETE";
        case "next_word":
            return "NEXT WORD";
        case "phrase":
            return "PHRASE";
        case "sentence":
            return "SENTENCE";
        case "correction":
            return "FIX";
    }
}
function hideSuggestion() {
    refreshSeq += 1;
    refreshQueued = false;
    currentSuggestion = null;
    visibleSuggestions = [];
    renderSuggestions();
}
/** Hide stale visuals synchronously on a keystroke without layout work. */
function dismissSuggestionImmediately() {
    refreshSeq += 1;
    refreshQueued = false;
    currentSuggestion = null;
    visibleSuggestions = [];
    ghostRenderKey = "";
    if (ghostContent.childNodes.length > 0)
        ghostContent.replaceChildren();
    if (!suggestionBar.hidden)
        suggestionBar.hidden = true;
    if (!alternatives.hidden || alternatives.childNodes.length > 0) {
        alternatives.hidden = true;
        alternatives.replaceChildren();
    }
    if (!blockedBanner.hidden)
        blockedBanner.hidden = true;
}
function debounceForTiming(timing) {
    if (timing === "immediate")
        return 0;
    if (timing === "on_pause")
        return 180;
    return 45;
}
function scheduleRefresh(immediate = false) {
    window.clearTimeout(refreshTimer);
    const base = immediate ? 0 : debounceForTiming(preferences?.timing ?? "balanced");
    const delay = compositionActive
        ? 180
        : Math.max(base, TYPING_QUIET_MS);
    refreshTimer = window.setTimeout(() => {
        refreshTimer = 0;
        void refresh();
    }, delay);
}
async function refresh() {
    if (!window.__TAURI__)
        return;
    if (document.hidden || compositionActive || document.activeElement !== editor) {
        return;
    }
    if (refreshInFlight) {
        refreshQueued = true;
        return;
    }
    refreshInFlight = true;
    const seq = ++refreshSeq;
    const value = editor.value;
    const caret = editor.selectionStart;
    try {
        // Keep the keystroke path bounded. The editor still gets useful surrounding
        // context, but a long document never turns every prediction into a scan of
        // the whole buffer. Align the window to a word so a truncated token is not
        // mistaken for a typo.
        let focusStart = Math.max(0, caret - 600);
        while (focusStart > 0 && !/\s/.test(value[focusStart - 1] ?? "")) {
            focusStart -= 1;
        }
        const contextStart = Math.max(0, focusStart - 1200);
        const context = value.slice(contextStart, focusStart);
        const textBefore = value.slice(focusStart, caret);
        let prediction;
        try {
            prediction = await invoke("predict", {
                request: {
                    textBefore,
                    context,
                    appId: "app.lekhok.desktop",
                    fieldKind: demoFieldKind,
                },
            });
        }
        catch {
            if (seq === refreshSeq)
                setEngineState("Core unavailable", false);
            return;
        }
        if (seq !== refreshSeq ||
            editor.value !== value ||
            editor.selectionStart !== caret ||
            document.activeElement !== editor ||
            compositionActive ||
            document.hidden) {
            return;
        }
        if (prediction.blocked) {
            const renderStart = performance.now();
            hideSuggestion();
            showBlocked(prediction.blocked);
            finishPaintMeasurement(renderStart);
            return;
        }
        const renderStart = performance.now();
        hideBlocked();
        visibleSuggestions = prediction.suggestions;
        currentSuggestion = prediction.suggestions[0] ?? null;
        renderSuggestions();
        finishPaintMeasurement(renderStart);
    }
    finally {
        refreshInFlight = false;
        if (refreshQueued) {
            refreshQueued = false;
            if (!document.hidden && !compositionActive)
                scheduleRefresh();
        }
    }
}
async function acceptSuggestion(firstWordOnly) {
    const suggestion = currentSuggestion;
    if (!suggestion)
        return;
    const value = editor.value;
    const caret = editor.selectionStart;
    const caretCp = caretToCodePoint(value, caret);
    const cps = codePoints(value);
    const replace = Math.min(suggestion.replaceChars, caretCp);
    let inserted = firstWordOnly
        ? firstToken(suggestion.text)
        : suggestion.text;
    if (!inserted)
        return;
    const before = cps.slice(0, caretCp - replace).join("");
    const after = cps.slice(caretCp).join("");
    if (!firstWordOnly && after === "" && suggestion.kind === "sentence") {
        inserted = ensureSentenceTerminal(inserted, before);
    }
    // Keep the words apart only where a space is genuinely missing. A suggestion
    // that already ends in whitespace or punctuation, or a caret followed by
    // punctuation, must not gain a stray — or second — space.
    // Complete ghost accepts end with terminal punctuation or one separator space,
    // matching the ghost preview. Mid-line suffixes stay clean and punctuation is
    // never duplicated.
    const needsSeparator = after === ""
        ? !ENDS_CLEAN.test(inserted)
        : !ENDS_CLEAN.test(inserted) && !STARTS_CLEAN.test(after);
    const insertedWithSeparator = needsSeparator ? `${inserted} ` : inserted;
    editor.value = `${before}${insertedWithSeparator}${after}`;
    const nextCaret = before.length + insertedWithSeparator.length;
    // Focus first, then place the caret, so WebView2 never resets the selection
    // to the old position when the editor regains focus (for example after a
    // suggestion chip click or a Tab accept).
    editor.focus({ preventScroll: true });
    editor.setSelectionRange(nextCaret, nextCaret);
    if (nextCaret >= editor.value.length) {
        editor.scrollTop = editor.scrollHeight;
    }
    hideSuggestion();
    clearInlineChips();
    scheduleInlineCheck();
    try {
        const status = await invoke("accept", {
            suggestion,
            firstWordOnly,
        });
        applyStatus(status);
    }
    catch {
        /* stats are best-effort */
    }
    scheduleRefresh(true);
}
function applyStatus(status) {
    preferences = status.preferences;
    wordsSaved.textContent = formatNumber(status.stats.wordsSaved);
    keystrokes.textContent = formatNumber(status.stats.keystrokesSaved);
    acceptRate.textContent = `${Math.round(status.acceptanceRate * 100)}%`;
    corrections.textContent = formatNumber(status.stats.correctionsAccepted);
    wpmLabel.textContent =
        status.wpm > 0.5 ? `${Math.round(status.wpm)} wpm` : "— wpm";
    profilePath.textContent = status.profilePath || "profile not configured";
    aboutProfilePath.textContent = status.profilePath || "profile not configured";
    if (status.paused) {
        setEngineState("Paused", false);
    }
    else {
        setEngineState("On-device · no telemetry", true);
    }
    timingSelect.value = status.preferences.timing;
    maxWordsRange.value = String(status.preferences.maxSuggestionWords);
    maxWordsValue.textContent = String(status.preferences.maxSuggestionWords);
    shownRange.value = String(status.preferences.suggestionsShown);
    shownValue.textContent = String(status.preferences.suggestionsShown);
    renderLearned(status.topLearned, status.learnedPhrases);
}
async function cleanLearnedProfile() {
    const confirmed = window.confirm("Delete all learned words and phrases? Your settings, enabled apps and AI key stay.");
    if (!confirmed)
        return;
    const label = cleanLearned.textContent ?? "Clean learned words";
    try {
        await invoke("clean_learned_words");
        await updateStatus();
        cleanLearned.textContent = "Cleaned";
    }
    catch {
        cleanLearned.textContent = "Could not clean";
    }
    finally {
        window.setTimeout(() => {
            cleanLearned.textContent = label;
        }, 1600);
    }
}
function renderLearned(items, total) {
    learnedList.replaceChildren();
    learnedCount.textContent = `${total} ${total === 1 ? "phrase" : "phrases"}`;
    if (items.length === 0) {
        const empty = document.createElement("li");
        empty.className = "empty";
        empty.textContent =
            "Type a line and press Enter twice — it will appear here.";
        learnedList.append(empty);
        return;
    }
    for (const [phrase, count] of items) {
        const row = document.createElement("li");
        const label = document.createElement("span");
        label.className = "phrase";
        label.textContent = phrase;
        const badge = document.createElement("span");
        badge.className = "count";
        badge.textContent = `${count}×`;
        row.append(label, badge);
        learnedList.append(row);
    }
}
async function updateStatus() {
    if (!window.__TAURI__)
        return;
    try {
        applyStatus(await invoke("status"));
    }
    catch {
        setEngineState("Core unavailable", false);
    }
}
async function savePreferences(patch) {
    if (!preferences)
        return;
    preferences = { ...preferences, ...patch };
    try {
        await invoke("set_preferences", { preferences });
        await updateStatus();
    }
    catch {
        /* ignore */
    }
    scheduleRefresh(true);
}
function wireEvents() {
    wireSettingsNavigation();
    wireShortcutWorkspace();
    wireGhostColorPicker();
    wireBackupEvents();
    startupRepair.addEventListener("click", () => {
        void repairStartup();
    });
    dictionaryInstall.addEventListener("click", () => {
        void installDictionaryPack();
    });
    dictionaryReverify.addEventListener("click", () => {
        void reverifyDictionaryPack();
    });
    dictionaryRemove.addEventListener("click", () => {
        void removeDictionaryPack();
    });
    dictionaryRefresh.addEventListener("click", () => {
        void loadDictionaryStatus(true);
        void loadDictionaryCatalog();
        void loadSharedDictionaryStatus();
        void loadSharedSuggestions();
    });
    googleTranslateWebEnabled.addEventListener("change", () => {
        renderGoogleTranslateWebState();
    });
    meaningAiSource.addEventListener("change", () => {
        renderMeaningAiSourceState();
    });
    sharedDictionarySync.addEventListener("click", () => {
        void syncSharedDictionary();
    });
    sharedDictionaryRelease.addEventListener("click", () => {
        if (!window.__TAURI__)
            return;
        void invoke("shared_dictionary_open_release").catch((error) => {
            sharedDictionaryHint.textContent = String(error);
        });
    });
    sharedSuggestionsExport.addEventListener("click", () => {
        void exportSharedSuggestions();
    });
    sharedSuggestionsClear.addEventListener("click", () => {
        void clearSharedSuggestions();
    });
    meaningSuggest.addEventListener("click", () => {
        openMeaningSuggestForm();
    });
    meaningSuggestCancel.addEventListener("click", () => {
        hideMeaningSuggestForm();
    });
    meaningSuggestSave.addEventListener("click", () => {
        void saveMeaningSuggestion();
    });
    meaningClose.addEventListener("click", () => {
        hideMeaningPopup();
    });
    meaningAiExplain.addEventListener("click", () => {
        const query = meaningExplainQuery || meaningWord.textContent || "";
        if (!query.trim() || !window.__TAURI__)
            return;
        meaningAiExplain.disabled = true;
        meaningAiExplain.textContent = "Asking AI…";
        meaningStatus.textContent = "Asking the configured AI model for a Bengali explanation…";
        const seq = ++meaningSeq;
        void invoke("dictionary_ai_explain", {
            query,
            fieldKind: demoFieldKind,
        })
            .then((result) => {
            meaningAiExplain.disabled = false;
            meaningAiExplain.textContent = "Ask AI for Bengali explanation";
            if (seq !== meaningSeq || meaningPopup.hidden)
                return;
            renderMeaningResult(result, query);
        })
            .catch((error) => {
            meaningAiExplain.disabled = false;
            meaningAiExplain.textContent = "Ask AI for Bengali explanation";
            if (seq !== meaningSeq || meaningPopup.hidden)
                return;
            meaningStatus.textContent = String(error);
        });
    });
    meaningCopy.addEventListener("click", () => {
        if (!lastMeaningText)
            return;
        const clipboard = navigator.clipboard;
        if (!clipboard) {
            meaningStatus.textContent = "Could not copy to clipboard.";
            return;
        }
        void clipboard
            .writeText(lastMeaningText)
            .then(() => {
            meaningStatus.textContent = "Copied.";
        })
            .catch(() => {
            meaningStatus.textContent = "Could not copy to clipboard.";
        });
    });
    document.addEventListener("keydown", (event) => {
        if (event.key === "Escape" && !meaningPopup.hidden) {
            event.preventDefault();
            hideMeaningPopup();
        }
    });
    window.__TAURI__?.event?.listen("lekhok-meaning-shortcut", () => {
        const now = performance.now();
        if (now < meaningShortcutGuardUntil)
            return;
        meaningShortcutGuardUntil = now + 250;
        void lookupMeaningFromEditor();
    });
    void loadDictionaryStatus();
    void loadDictionaryCatalog();
    void loadSharedDictionaryStatus();
    void loadSharedSuggestions();
    window.__TAURI__?.event?.listen("lekhok-shared-dictionary-sync", (event) => {
        handleSharedDictionarySync(event.payload);
    });
    void loadLearnedData();
    window.addEventListener("resize", () => renderInlineChips());
    window.__TAURI__?.event?.listen("lekhok-inline-shortcut", (event) => {
        const mode = event.payload?.mode === "typo" ? "typo" : "grammar";
        void runExplicitInline(mode);
    });
    ghostStatsRefresh.addEventListener("click", () => {
        void loadGhostMetrics(true);
    });
    ghostStatsReset.addEventListener("click", () => {
        void resetGhostMetrics();
    });
    assistDiagnosticsRefresh.addEventListener("click", () => {
        void loadAssistDiagnostics(true);
    });
    assistContextPreviewButton.addEventListener("click", () => {
        void (async () => {
            try {
                await saveDesktopSettings(false);
                const context = await invoke("assist_preview_context");
                assistContextPreview.textContent =
                    context ?? "No window text is available for the focused field.";
                assistContextPreview.hidden = false;
            }
            catch (error) {
                assistContextPreview.textContent = String(error);
                assistContextPreview.hidden = false;
            }
        })();
    });
    editor.addEventListener("input", (event) => {
        if (applyingBijoy)
            return;
        lastInputAt = performance.now();
        if (keystrokeAt === null)
            beginPaintMeasurement();
        void invoke("record_keystroke").catch(() => undefined);
        const input = event;
        const value = editor.value;
        const caret = editor.selectionStart;
        const before = caret > 0 ? value[caret - 1] : "";
        const inserted = input.data ?? "";
        // Typing priority: hide stale ghost/chips at once without layout work.
        // Keep a freshly opened meaning popup through the shortcut's own
        // key/input echo, but hide it for any real typing after that.
        if (!meaningPopup.hidden &&
            performance.now() - meaningOpenedAt > 120) {
            hideMeaningPopup();
        }
        dismissSuggestionImmediately();
        clearInlineChips();
        inlineAiGhost = null;
        inlineAiAssistCache = null;
        inlineLocalSeq += 1;
        inlineAiSeq += 1;
        scheduleInlineCheck();
        const inserting = !input.inputType.startsWith("delete") &&
            !input.inputType.startsWith("history");
        if (phoneticTypingActive() && inserting) {
            // WebView2 may report `data = null` for ordinary keys, so read the
            // character that actually landed before the caret. Composition events
            // are accepted here too.
            if (/^[A-Za-z0-9+'`:^$]$/.test(before) && inserted.length <= 1) {
                handleLivePhoneticInput(before);
                scheduleRefresh();
                return;
            }
            if (/[\s.,!?;:।)\]}"']/.test(before)) {
                if (phoneticSession) {
                    void finishLivePhoneticWord();
                }
                else {
                    void convertWordEndingAt(caret);
                }
                scheduleRefresh();
                return;
            }
        }
        if (!phoneticTypingActive() || !inserting) {
            phoneticSession = null;
            bijoySession = null;
        }
        // Commit completed words/phrases at natural boundaries and on blur/Enter.
        // The background worker applies local-first spelling and insert-only
        // exact-match skip, so repeated line snapshots never double-count.
        if (inserting && /[\s.,!?;:।]/u.test(inserted)) {
            scheduleEditorLearning();
        }
        scheduleRefresh();
    });
    editor.addEventListener("scroll", () => {
        if (scrollRenderQueued)
            return;
        scrollRenderQueued = true;
        window.requestAnimationFrame(() => {
            scrollRenderQueued = false;
            renderGhost();
            if (inlineChipsMounted)
                renderInlineChips();
        });
    });
    editor.addEventListener("click", () => {
        phoneticSession = null;
        bijoySession = null;
        resetAltGrState();
        if (autoSession)
            commitAutoSessionState(autoSession);
        autoSession = null;
        autoLastBoard = null;
        autoPendingVersion = 0;
        autoAppliedVersion = 0;
        showAutoIdleBadge();
        dismissSuggestionImmediately();
        scheduleRefresh();
    });
    editor.addEventListener("blur", () => {
        resetAltGrState();
        if (autoSession)
            commitAutoSessionState(autoSession);
        autoSession = null;
        autoLastBoard = null;
        autoPendingVersion = 0;
        autoAppliedVersion = 0;
        showAutoIdleBadge();
    });
    editor.addEventListener("keydown", (event) => {
        keydownValue = editor.value;
        if (!["Shift", "Control", "Alt", "Meta"].includes(event.key)) {
            beginPaintMeasurement();
        }
        if (event.code === "AltRight") {
            const altgrMode = unibijoyActive() || autoLayoutActive();
            if (event.repeat) {
                if (altgrMode)
                    event.preventDefault();
                return;
            }
            if (!altRightDown)
                altRightUsed = false;
            altRightDown = true;
            if (altgrMode)
                event.preventDefault();
            return;
        }
        if (tryAutoLayoutKey(event))
            return;
        if (tryUnibijoyKey(event))
            return;
        if (event.key === "Backspace" &&
            phoneticTypingActive() &&
            phoneticSession &&
            !event.ctrlKey &&
            !event.altKey &&
            !event.metaKey &&
            editor.selectionStart === phoneticSession.end &&
            editor.selectionEnd === phoneticSession.end) {
            event.preventDefault();
            const session = phoneticSession;
            session.latin = session.latin.slice(0, -1);
            session.version += 1;
            if (!session.latin) {
                editor.setRangeText("", session.start, session.end, "end");
                phoneticSession = null;
                renderGhost();
                scheduleRefresh(true);
            }
            else {
                void applyPhoneticSession(session, session.version);
            }
            return;
        }
        if (matchesShortcutAction("editor.accept", event)) {
            if (inlineCorrections.length > 0) {
                event.preventDefault();
                acceptInlineCorrection();
                return;
            }
            if (currentSuggestion) {
                event.preventDefault();
                void acceptSuggestion(false);
                return;
            }
            const aiSuffix = aiContinuationSuffix();
            if (aiSuffix) {
                event.preventDefault();
                acceptAiContinuation(aiSuffix);
            }
            return;
        }
        if (matchesShortcutAction("editor.next_word", event)) {
            if (currentSuggestion && editor.selectionStart === editor.value.length) {
                event.preventDefault();
                void acceptSuggestion(true);
            }
            return;
        }
        if (matchesShortcutAction("editor.dismiss", event)) {
            if (inlineCorrections.length > 0) {
                event.preventDefault();
                if (inlineLocalTimer !== null) {
                    window.clearTimeout(inlineLocalTimer);
                    inlineLocalTimer = null;
                }
                if (inlineAiTimer !== null) {
                    window.clearTimeout(inlineAiTimer);
                    inlineAiTimer = null;
                }
                inlineLocalSeq += 1;
                inlineAiSeq += 1;
                clearInlineChips();
                return;
            }
            if (currentSuggestion) {
                event.preventDefault();
                hideSuggestion();
                return;
            }
            if (aiContinuationSuffix()) {
                event.preventDefault();
                inlineAiGhost = null;
                inlineAiAssistCache = null;
                renderGhost();
            }
            return;
        }
        if (matchesShortcutAction("editor.commit", event) && !event.shiftKey) {
            const caret = editor.selectionStart;
            const lineStart = editor.value.lastIndexOf("\n", caret - 1) + 1;
            const line = editor.value.slice(lineStart, caret).trim();
            // The field-kind simulator must not learn from a password, email, URL,
            // search or number field. Prediction was already blocked there; learning
            // is a separate path and needs the same rule.
            const learnable = demoFieldKind === "normal" || demoFieldKind === "chat";
            // Never learn model output that was inserted into the editor.
            const containsAiText = aiInsertedTexts.some((snippet) => line.includes(snippet));
            if (line.length > 0 && line.length <= 2000 && learnable && !containsAiText) {
                cancelScheduledEditorLearning();
                window.setTimeout(() => {
                    queueEditorLearning([line]);
                }, 20);
            }
        }
    });
    editor.addEventListener("keyup", (event) => {
        if (event.code === "AltRight") {
            const altgrMode = unibijoyActive() || autoLayoutActive();
            const wasDown = altRightDown;
            const used = altRightUsed;
            altRightDown = false;
            altRightUsed = false;
            if (altgrMode)
                event.preventDefault();
            if (altgrMode && wasDown && !used)
                altRightLatched = !altRightLatched;
            return;
        }
        if (![
            "ArrowLeft",
            "ArrowRight",
            "ArrowUp",
            "ArrowDown",
            "Home",
            "End",
            "PageUp",
            "PageDown",
        ].includes(event.key)) {
            return;
        }
        if (editor.value !== keydownValue)
            return;
        dismissSuggestionImmediately();
        scheduleRefresh();
    });
    editor.addEventListener("compositionstart", () => {
        compositionActive = true;
        lastInputAt = performance.now();
        dismissSuggestionImmediately();
        if (inlineLocalTimer !== null) {
            window.clearTimeout(inlineLocalTimer);
            inlineLocalTimer = null;
        }
        if (inlineAiTimer !== null) {
            window.clearTimeout(inlineAiTimer);
            inlineAiTimer = null;
        }
        inlineLocalSeq += 1;
        inlineAiSeq += 1;
        clearInlineChips();
    });
    editor.addEventListener("compositionend", () => {
        compositionActive = false;
        lastInputAt = performance.now();
        scheduleRefresh();
        scheduleInlineCheck();
    });
    editor.addEventListener("focus", () => {
        if (lastInputAt > 0 && !compositionActive)
            scheduleRefresh();
    });
    editor.addEventListener("blur", () => {
        cancelScheduledEditorLearning();
        queueEditorLearning(editorLearningLines());
        if (inlineLocalTimer !== null) {
            window.clearTimeout(inlineLocalTimer);
            inlineLocalTimer = null;
        }
        if (inlineAiTimer !== null) {
            window.clearTimeout(inlineAiTimer);
            inlineAiTimer = null;
        }
        inlineLocalSeq += 1;
        inlineAiSeq += 1;
    });
    fieldKindSelect.addEventListener("change", () => {
        demoFieldKind = fieldKindSelect.value;
        clearInlineChips();
        scheduleInlineCheck();
        scheduleRefresh(true);
    });
    timingSelect.addEventListener("change", () => {
        void savePreferences({ timing: timingSelect.value });
    });
    maxWordsRange.addEventListener("input", () => {
        const value = Number(maxWordsRange.value);
        maxWordsValue.textContent = String(value);
        void savePreferences({ maxSuggestionWords: value });
    });
    shownRange.addEventListener("input", () => {
        const value = Number(shownRange.value);
        shownValue.textContent = String(value);
        void savePreferences({ suggestionsShown: value });
    });
    element("pause30").addEventListener("click", () => {
        void invoke("pause", { minutes: 30 })
            .then(() => updateStatus())
            .catch(() => undefined);
    });
    element("pause60").addEventListener("click", () => {
        void invoke("pause", { minutes: 60 })
            .then(() => updateStatus())
            .catch(() => undefined);
    });
    element("resume").addEventListener("click", () => {
        void invoke("resume")
            .then(() => updateStatus())
            .catch(() => undefined);
    });
    element("forgetBtn").addEventListener("click", () => {
        const word = forgetInput.value.trim();
        if (!word)
            return;
        void invoke("forget", { word })
            .then(() => {
            forgetInput.value = "";
            return updateStatus();
        })
            .catch(() => undefined);
    });
    forgetInput.addEventListener("keydown", (event) => {
        if (event.key === "Enter") {
            element("forgetBtn").click();
        }
    });
    cleanLearned.addEventListener("click", () => {
        void cleanLearnedProfile();
    });
    element("openBar").addEventListener("click", () => {
        void showFloatingBar();
    });
    openKeyboard.addEventListener("click", () => {
        if (!window.__TAURI__)
            return;
        void invoke("keyboard_open").catch(() => undefined);
    });
    languageShortcut.addEventListener("focus", () => {
        recordingShortcut = true;
        languageShortcut.classList.add("recording");
        languageShortcut.value = SHORTCUT_PROMPT;
        languageShortcutHint.textContent =
            "Press a key combination with Ctrl, Alt, Shift or Win. Esc cancels.";
    });
    languageShortcut.addEventListener("keydown", (event) => {
        if (!recordingShortcut)
            return;
        event.preventDefault();
        event.stopPropagation();
        if (event.key === "Escape") {
            finishShortcutRecording(false);
            return;
        }
        const mods = modifierNames(event);
        const key = shortcutKeyName(event);
        if (!key) {
            languageShortcut.value = `${mods.length ? `${mods.join("+")}+` : ""}…`;
            return;
        }
        if (mods.length === 0) {
            languageShortcutHint.textContent =
                "Add Ctrl, Alt, Shift or Win so normal typing is not captured.";
            return;
        }
        setShortcutField([...mods, key].join("+"));
        recordingShortcut = false;
        languageShortcut.classList.remove("recording");
        languageShortcut.blur();
        languageShortcutHint.textContent =
            "Press Save settings to register this shortcut.";
    });
    languageShortcut.addEventListener("blur", () => {
        if (recordingShortcut)
            finishShortcutRecording(false);
    });
    languageShortcutReset.addEventListener("click", () => {
        finishShortcutRecording(false);
        setShortcutField(DEFAULT_LANGUAGE_SHORTCUT);
        languageShortcutHint.textContent =
            "Default restored. Press Save settings to register it.";
    });
    layoutShortcut.addEventListener("focus", () => {
        recordingLayoutShortcut = true;
        layoutShortcut.classList.add("recording");
        layoutShortcut.value = SHORTCUT_PROMPT;
        layoutShortcutHint.textContent =
            "Press a key combination with Ctrl, Alt, Shift or Win. Esc cancels.";
    });
    layoutShortcut.addEventListener("keydown", (event) => {
        if (!recordingLayoutShortcut)
            return;
        event.preventDefault();
        event.stopPropagation();
        if (event.key === "Escape") {
            finishLayoutShortcutRecording(false);
            return;
        }
        const mods = modifierNames(event);
        const key = shortcutKeyName(event);
        if (!key) {
            layoutShortcut.value = `${mods.length ? `${mods.join("+")}+` : ""}…`;
            return;
        }
        if (mods.length === 0) {
            layoutShortcutHint.textContent =
                "Add Ctrl, Alt, Shift or Win so normal typing is not captured.";
            return;
        }
        setLayoutShortcutField([...mods, key].join("+"));
        recordingLayoutShortcut = false;
        layoutShortcut.classList.remove("recording");
        layoutShortcut.blur();
        layoutShortcutHint.textContent =
            "Press Save settings to register this shortcut.";
    });
    layoutShortcut.addEventListener("blur", () => {
        if (recordingLayoutShortcut)
            finishLayoutShortcutRecording(false);
    });
    layoutShortcutReset.addEventListener("click", () => {
        finishLayoutShortcutRecording(false);
        setLayoutShortcutField(DEFAULT_LAYOUT_SHORTCUT);
        layoutShortcutHint.textContent =
            "Default restored. Press Save settings to register it.";
    });
    meaningShortcut.addEventListener("focus", () => {
        recordingMeaningShortcut = true;
        meaningShortcut.classList.add("recording");
        meaningShortcut.value = SHORTCUT_PROMPT;
        meaningShortcutHint.textContent =
            "Press a key combination with Ctrl, Alt, Shift or Win. Esc cancels.";
    });
    meaningShortcut.addEventListener("keydown", (event) => {
        if (!recordingMeaningShortcut)
            return;
        event.preventDefault();
        event.stopPropagation();
        if (event.key === "Escape") {
            finishMeaningShortcutRecording(false);
            return;
        }
        const mods = modifierNames(event);
        const key = shortcutKeyName(event);
        if (!key) {
            meaningShortcut.value = `${mods.length ? `${mods.join("+")}+` : ""}…`;
            return;
        }
        if (mods.length === 0) {
            meaningShortcutHint.textContent =
                "Add Ctrl, Alt, Shift or Win so normal typing is not captured.";
            return;
        }
        setMeaningShortcutField([...mods, key].join("+"));
        recordingMeaningShortcut = false;
        meaningShortcut.classList.remove("recording");
        meaningShortcut.blur();
        meaningShortcutHint.textContent =
            "Press Save settings to register this shortcut.";
    });
    meaningShortcut.addEventListener("blur", () => {
        if (recordingMeaningShortcut)
            finishMeaningShortcutRecording(false);
    });
    meaningShortcutReset.addEventListener("click", () => {
        finishMeaningShortcutRecording(false);
        setMeaningShortcutField(DEFAULT_MEANING_SHORTCUT);
        meaningShortcutHint.textContent =
            "Default restored. Press Save settings to register it.";
    });
    openDeveloperWebsite.addEventListener("click", () => {
        void openDeveloperLink("website");
    });
    openDeveloperGithub.addEventListener("click", () => {
        void openDeveloperLink("github");
    });
    openDeveloperLinkedin.addEventListener("click", () => {
        void openDeveloperLink("linkedin");
    });
    learnedDataRefresh.addEventListener("click", () => {
        void loadLearnedData();
    });
    learnedDataSearch.addEventListener("input", () => {
        learnedQuery = learnedDataSearch.value;
        learnedDataSearchClear.hidden = learnedDataSearch.value.length === 0;
        selectedLearned.clear();
        if (learnedSearchTimer !== null)
            window.clearTimeout(learnedSearchTimer);
        learnedSearchTimer = window.setTimeout(() => {
            learnedSearchTimer = null;
            void loadLearnedData();
        }, 120);
    });
    learnedDataSearchClear.addEventListener("click", () => {
        learnedDataSearch.value = "";
        learnedDataSearchClear.hidden = true;
        learnedQuery = "";
        selectedLearned.clear();
        learnedDataSearch.focus();
        if (learnedSearchTimer !== null) {
            window.clearTimeout(learnedSearchTimer);
            learnedSearchTimer = null;
        }
        void loadLearnedData();
    });
    [learnedTabWords, learnedTabPhrases, learnedTabCorrections].forEach((tab) => {
        tab.addEventListener("click", () => {
            learnedKind = tab.dataset.learnedKind ?? "words";
            editingLearned = null;
            selectedLearned.clear();
            renderLearnedData();
        });
    });
    learnedDataSelectAll.addEventListener("click", toggleLearnedSelectAll);
    learnedDataRemoveSelected.addEventListener("click", () => {
        void removeSelectedLearned();
    });
    learnedDataClearWords.addEventListener("click", () => {
        void clearLearnedCategory("words");
    });
    learnedDataClearPhrases.addEventListener("click", () => {
        void clearLearnedCategory("phrases");
    });
    learnedDataClearCorrections.addEventListener("click", () => {
        void clearLearnedCategory("corrections");
    });
    learnedDataClearAll.addEventListener("click", () => {
        void clearLearnedCategory("all");
    });
    learnedDataCleanCorrect.addEventListener("click", () => {
        void previewLearnedRepair();
    });
    learnedRepairApply.addEventListener("click", () => {
        void applyLearnedRepair();
    });
    learnedRepairCancel.addEventListener("click", () => {
        closeLearnedRepair();
    });
    learnedRepairRestore.addEventListener("click", () => {
        void restoreLearnedRepair();
    });
    forceKey.addEventListener("focus", () => {
        recordingForceShortcut = true;
        forceKey.classList.add("recording");
        forceKey.value = SHORTCUT_PROMPT;
        forceKeyHint.textContent =
            "Press a key combination with Ctrl, Alt, Shift or Win. Esc cancels.";
    });
    forceKey.addEventListener("keydown", (event) => {
        if (!recordingForceShortcut)
            return;
        event.preventDefault();
        event.stopPropagation();
        if (event.key === "Escape") {
            finishForceShortcutRecording(false);
            return;
        }
        const mods = modifierNames(event);
        const key = shortcutKeyName(event);
        if (!key) {
            forceKey.value = `${mods.length ? `${mods.join("+")}+` : ""}.`;
            return;
        }
        if (mods.length === 0) {
            forceKeyHint.textContent =
                "Add Ctrl, Alt, Shift or Win so normal typing is not captured.";
            return;
        }
        setForceShortcutField([...mods, key].join("+"));
        recordingForceShortcut = false;
        forceKey.classList.remove("recording");
        forceKey.blur();
        forceKeyHint.textContent = "Press Save settings to register this shortcut.";
    });
    forceKey.addEventListener("blur", () => {
        if (recordingForceShortcut)
            finishForceShortcutRecording(false);
    });
    forceKeyReset.addEventListener("click", () => {
        finishForceShortcutRecording(false);
        setForceShortcutField(DEFAULT_FORCE_SHORTCUT);
        forceKeyHint.textContent =
            "Default restored. Press Save settings to register it.";
    });
    element("openSettings").addEventListener("click", () => {
        openSettings();
    });
    element("settingsClose").addEventListener("click", () => {
        closeSettings();
    });
    element("settingsCancel").addEventListener("click", () => {
        applyTheme(desktopSettings.theme);
        renderDesktopSettings(desktopSettings);
        closeSettings();
    });
    element("settingsSave").addEventListener("click", () => {
        void saveDesktopSettings(true).catch((error) => {
            settingsStatus.textContent = String(error);
        });
    });
    settingsOpenSetupHelper.addEventListener("click", (event) => {
        event.stopPropagation();
        void openSetupHelper();
    });
    setupBack.addEventListener("click", () => {
        setupGoBack();
    });
    setupNext.addEventListener("click", () => {
        void setupGoNext();
    });
    setupFinish.addEventListener("click", () => {
        void finishSetupHelper();
    });
    setupSkip.addEventListener("click", () => {
        void skipSetupHelper();
    });
    setupBasicJumps?.addEventListener("click", (event) => {
        const button = event.target.closest("[data-setup-jump]");
        const key = button?.dataset.setupJump;
        if (!key)
            return;
        const panel = settingsBody.querySelector(`.settings-panel[data-settings-panel="${key}"]`);
        if (!panel)
            return;
        const reducedMotion = window.matchMedia?.("(prefers-reduced-motion: reduce)")?.matches ??
            false;
        panel.scrollIntoView({
            behavior: reducedMotion ? "auto" : "smooth",
            block: "start",
        });
    });
    document
        .querySelectorAll('input[name="setupMode"]')
        .forEach((input) => {
        input.addEventListener("change", () => {
            if (!input.checked)
                return;
            setupHelperMode = input.value === "advanced" ? "advanced" : "basic";
            refreshSetupNav();
        });
    });
    document
        .querySelectorAll('input[name="setupAiChoice"]')
        .forEach((input) => {
        input.addEventListener("change", () => {
            if (!input.checked)
                return;
            setupAiChoice =
                input.value === "local"
                    ? "local"
                    : input.value === "cloud"
                        ? "cloud"
                        : "off";
            refreshSetupNav();
        });
    });
    assistEnabled.addEventListener("change", () => {
        refreshAssistTuning();
    });
    assistAi.addEventListener("change", () => {
        refreshAssistTuning();
    });
    assistOpacity.addEventListener("input", () => {
        assistOpacityValue.textContent = `${assistOpacity.value}%`;
        applyGhostPreviewAppearance();
    });
    autoLayoutEnabled.addEventListener("change", () => {
        const enabled = autoLayoutEnabled.checked;
        desktopSettings.autoLayout = enabled;
        autoSession = null;
        autoLastBoard = null;
        autoPendingVersion = 0;
        autoAppliedVersion = 0;
        resetAltGrState();
        if (enabled) {
            desktopSettings.suggestionLanguage = "auto";
            const autoRadio = document.querySelector('input[name="language"][value="auto"]');
            if (autoRadio)
                autoRadio.checked = true;
            showAutoIdleBadge();
        }
        else {
            clearAutoBadge();
        }
    });
    document
        .querySelectorAll('input[name="language"]')
        .forEach((input) => {
        input.addEventListener("change", () => {
            if (!input.checked)
                return;
            autoLayoutEnabled.checked = false;
            desktopSettings.autoLayout = false;
            autoSession = null;
            autoLastBoard = null;
            autoPendingVersion = 0;
            autoAppliedVersion = 0;
            resetAltGrState();
            clearAutoBadge();
        });
    });
    phoneticTyping.addEventListener("change", () => {
        if (!phoneticTyping.checked)
            return;
        // Phonetic typing is only meaningful in Bengali mode and with the Avro
        // board. Selecting the checkbox without both would silently do nothing.
        autoLayoutEnabled.checked = false;
        desktopSettings.autoLayout = false;
        setBengaliScheme("phonetic");
        desktopSettings.suggestionLanguage = "bengali";
        const bengaliRadio = document.querySelector('input[name="language"][value="bengali"]');
        if (bengaliRadio)
            bengaliRadio.checked = true;
        showSettingsStatus("Writing language set to বাংলা with Avro phonetic typing.");
    });
    quickBengaliLayout.addEventListener("change", () => {
        // Every choice is a Bengali input method; keep the writing language on
        // বাংলা so the picked board actually applies.
        autoLayoutEnabled.checked = false;
        desktopSettings.autoLayout = false;
        autoSession = null;
        clearAutoBadge();
        const scheme = quickBengaliLayout.value;
        setBengaliScheme(scheme);
        desktopSettings.suggestionLanguage = "bengali";
        const bengaliRadio = document.querySelector('input[name="language"][value="bengali"]');
        if (bengaliRadio)
            bengaliRadio.checked = true;
        void saveDesktopSettings(true).catch((error) => {
            settingsStatus.textContent = String(error);
        });
    });
    element("settingsOpenBar").addEventListener("click", () => {
        void showFloatingBar();
    });
    element("aiOpenSettings").addEventListener("click", () => {
        openSettings(true);
    });
    document
        .querySelectorAll('input[name="theme"]')
        .forEach((input) => {
        input.addEventListener("change", () => {
            if (input.checked)
                applyTheme(input.value);
        });
    });
    settingsSheet.addEventListener("click", (event) => {
        if (event.target === settingsSheet)
            closeSettings();
    });
    document.addEventListener("keydown", (event) => {
        if (settingsSheet.hidden)
            return;
        if (matchesShortcutAction("settings.search", event)) {
            event.preventDefault();
            settingsSearch.focus();
            settingsSearch.select();
            return;
        }
        if (event.key === "Escape") {
            if (settingsSearch.value.trim() !== "" ||
                !settingsSearchResults.hidden) {
                event.preventDefault();
                clearSettingsSearch(true);
                return;
            }
            closeSettings();
        }
    });
}
const AI_PRESETS = {
    ollama: {
        label: "Ollama",
        format: "openai_compatible",
        baseUrl: "http://localhost:11434/v1",
        modelPlaceholder: "e.g. llama3.2",
        local: true,
    },
    lmstudio: {
        label: "LM Studio",
        format: "openai_compatible",
        baseUrl: "http://localhost:1234/v1",
        modelPlaceholder: "local model id",
        local: true,
    },
    llamacpp: {
        label: "llama.cpp",
        format: "openai_compatible",
        baseUrl: "http://localhost:8080/v1",
        modelPlaceholder: "local model id",
        local: true,
    },
    opencode: {
        label: "OpenCode",
        format: "openai_compatible",
        baseUrl: "https://opencode.ai/inference/openai/v1",
        modelPlaceholder: "OpenCode model id",
    },
    openrouter: {
        label: "OpenRouter",
        format: "openai_compatible",
        baseUrl: "https://openrouter.ai/api/v1",
        modelPlaceholder: "e.g. anthropic/claude-sonnet-5.5",
    },
    openai: {
        label: "OpenAI",
        format: "openai_compatible",
        baseUrl: "https://api.openai.com/v1",
        modelPlaceholder: "e.g. gpt-4.1-mini",
    },
    anthropic: {
        label: "Anthropic",
        format: "anthropic",
        baseUrl: "https://api.anthropic.com/v1",
        modelPlaceholder: "e.g. claude-sonnet-5-5",
    },
    google: {
        label: "Google AI Studio (Gemini)",
        format: "google",
        baseUrl: "https://generativelanguage.googleapis.com/v1beta",
        modelPlaceholder: "e.g. gemini-2.5-flash",
    },
    groq: {
        label: "Groq",
        format: "openai_compatible",
        baseUrl: "https://api.groq.com/openai/v1",
        modelPlaceholder: "e.g. llama-3.3-70b-versatile",
    },
    deepseek: {
        label: "DeepSeek",
        format: "openai_compatible",
        baseUrl: "https://api.deepseek.com/v1",
        modelPlaceholder: "e.g. deepseek-chat",
    },
};
function ipv4Octets(host) {
    const parts = host.split(".");
    if (parts.length !== 4 || parts.some((part) => !/^\d{1,3}$/.test(part))) {
        return null;
    }
    const octets = parts.map(Number);
    return octets.every((part) => part >= 0 && part <= 255) ? octets : null;
}
function isPrivateIpv4(octets) {
    const [a, b] = octets;
    return (a === 10 ||
        (a === 172 && b >= 16 && b <= 31) ||
        (a === 192 && b === 168));
}
function isLocalBase(baseUrl) {
    try {
        const url = new URL(baseUrl);
        if (url.protocol !== "http:" && url.protocol !== "https:")
            return false;
        if (url.username || url.password)
            return false;
        const host = url.hostname.toLowerCase();
        if (host === "localhost" || host === "::1" || host === "[::1]")
            return true;
        const octets = ipv4Octets(host);
        return octets !== null && (octets[0] === 127 || isPrivateIpv4(octets));
    }
    catch {
        return false;
    }
}
function isPrivateLanBase(baseUrl) {
    try {
        const url = new URL(baseUrl);
        if (url.protocol !== "http:" && url.protocol !== "https:")
            return false;
        if (url.username || url.password)
            return false;
        const octets = ipv4Octets(url.hostname.toLowerCase());
        return octets !== null && isPrivateIpv4(octets);
    }
    catch {
        return false;
    }
}
let aiConfig = defaultAiConfig();
let customEndpointDraft = { baseUrl: "", model: "" };
let customPresetActive = false;
let lastAiOutput = "";
let aiInsertedTexts = [];
function rememberAiInserted(snippet) {
    const trimmed = snippet.trim();
    if (!trimmed)
        return;
    aiInsertedTexts.push(trimmed);
    if (aiInsertedTexts.length > 20)
        aiInsertedTexts.shift();
}
let lastAiRange = { start: 0, end: 0 };
function defaultAiConfig() {
    return {
        schemaVersion: 2,
        enabled: false,
        provider: "open_code",
        format: "openai_compatible",
        baseUrl: "https://opencode.ai/inference/openai/v1",
        model: "",
        opencodeLane: "zen",
        opencodeZenBaseUrl: "https://opencode.ai/inference/openai/v1",
        opencodeZenModel: "",
        opencodeGoBaseUrl: "https://opencode.ai/inference/go/openai/v1",
        opencodeGoModel: "",
        opencodeSessionId: "",
        maxTokens: 1200,
        temperature: 0.4,
        timeoutSecs: 30,
        monthlyRequestLimit: 0,
        requestsThisMonth: 0,
        periodStartUnix: 0,
        keyHint: "",
        keyPresent: false,
    };
}
function detectPreset(config) {
    if (config.provider === "open_code")
        return "opencode";
    const base = config.baseUrl.replace(/\/+$/, "");
    for (const [key, preset] of Object.entries(AI_PRESETS)) {
        if (preset.baseUrl === base && preset.format === config.format) {
            return key;
        }
    }
    return "custom";
}
function updateAiSummary(config) {
    const model = config.provider === "open_code"
        ? config.opencodeLane === "go"
            ? config.opencodeGoModel
            : config.opencodeZenModel
        : config.model;
    if (!model.trim()) {
        aiSummary.textContent = "Not configured";
        return;
    }
    const preset = customPresetActive && config.provider === "other" ? "custom" : detectPreset(config);
    const label = AI_PRESETS[preset]?.label ??
        (isPrivateLanBase(config.baseUrl) ? "Private network" : "Custom");
    const local = AI_PRESETS[preset]?.local ?? isLocalBase(config.baseUrl);
    const state = !config.enabled
        ? "off"
        : local || config.keyPresent
            ? "ready"
            : "needs a key";
    const lane = config.provider === "open_code" ? ` ${config.opencodeLane}` : "";
    aiSummary.textContent = `${label}${lane} · ${model.trim()} · ${state}`;
    aiOpenCodeSummary.textContent =
        config.provider === "open_code"
            ? `Active: ${config.opencodeLane === "go" ? "Go" : "Zen"} · shared key ${config.keyPresent ? "saved" : "not saved"} · session ${config.opencodeSessionId || "assigned on save"}`
            : "Both lanes use the shared key below.";
}
function markPresetChips(preset) {
    document
        .querySelectorAll("[data-preset]")
        .forEach((chip) => {
        chip.classList.toggle("active", chip.dataset.preset === preset);
    });
}
function updateAiProviderUi() {
    const opencode = aiConfig.provider === "open_code";
    aiOpenCodePanel.hidden = !opencode;
    aiFormatField.hidden = opencode;
    aiBaseUrlField.hidden = opencode;
    aiModelField.hidden = opencode;
    aiLaneZen.classList.toggle("active", aiConfig.opencodeLane === "zen");
    aiLaneGo.classList.toggle("active", aiConfig.opencodeLane === "go");
    aiLaneZen.setAttribute("aria-pressed", String(aiConfig.opencodeLane === "zen"));
    aiLaneGo.setAttribute("aria-pressed", String(aiConfig.opencodeLane === "go"));
}
function applyPreset(key) {
    const leavingCustom = customPresetActive || detectPreset(collectAiConfig()) === "custom";
    if (leavingCustom) {
        const draftBase = aiBaseUrl.value.trim().replace(/\/+$/, "");
        if (draftBase) {
            customEndpointDraft = { baseUrl: draftBase, model: aiModel.value.trim() };
        }
    }
    if (key === "custom") {
        aiConfig = collectAiConfig();
        aiPreset.value = "custom";
        aiConfig.provider = "other";
        aiConfig.format = aiFormat.value;
        if (customEndpointDraft.baseUrl) {
            aiConfig.baseUrl = customEndpointDraft.baseUrl;
            aiConfig.model = customEndpointDraft.model;
            aiBaseUrl.value = aiConfig.baseUrl;
            aiModel.value = aiConfig.model;
        }
        customPresetActive = true;
        aiModel.placeholder = "model id";
        aiEnabled.checked = true;
        aiConfig.enabled = true;
        const local = isLocalBase(aiConfig.baseUrl) || isPrivateLanBase(aiConfig.baseUrl);
        aiKeyState.textContent = local
            ? isPrivateLanBase(aiConfig.baseUrl)
                ? "Private network server · no key needed"
                : "Local server · no key needed"
            : aiConfig.keyPresent
                ? `Key saved · ${aiConfig.keyHint || "credential manager"}`
                : "No key saved";
        aiStatus.textContent = local
            ? "Custom endpoint selected. Enter its Base URL and model, then Find models or Test; no key is needed for a local server."
            : "Custom endpoint selected. Enter Base URL and model, add a key if required, then Save config or Test.";
        markPresetChips("custom");
        updateAiProviderUi();
        updateAiSummary(aiConfig);
        return;
    }
    customPresetActive = false;
    const preset = AI_PRESETS[key];
    if (!preset) {
        aiBaseUrl.focus();
        return;
    }
    // Commit the visible drafts before changing provider so lane fields and the
    // other provider's base/model are never overwritten by a preset click.
    aiConfig = collectAiConfig();
    aiPreset.value = key;
    if (key === "opencode") {
        aiConfig.provider = "open_code";
        aiConfig.format = "openai_compatible";
    }
    else {
        aiConfig.provider = "other";
        aiConfig.format = preset.format;
        aiConfig.baseUrl = preset.baseUrl;
    }
    aiFormat.value = aiConfig.format;
    aiBaseUrl.value = aiConfig.baseUrl;
    aiModel.placeholder = preset.modelPlaceholder;
    aiEnabled.checked = true;
    aiConfig.enabled = true;
    aiKeyState.textContent = preset.local
        ? "Local server · no key needed"
        : aiConfig.keyPresent
            ? `Key saved · ${aiConfig.keyHint || "credential manager"}`
            : "No key saved";
    aiStatus.textContent = preset.local
        ? `${preset.label} selected. Press Find models, pick one, then Test.`
        : key === "opencode"
            ? "OpenCode selected. Pick Zen or Go, add the shared key, then Test."
            : `${preset.label} selected. Add a key and a model, then Test.`;
    markPresetChips(key);
    updateAiProviderUi();
    updateAiSummary(aiConfig);
}
function renderAiConfig(config) {
    aiConfig = config;
    const detected = detectPreset(config);
    const preset = customPresetActive && config.provider === "other" ? "custom" : detected;
    if (preset === "custom") {
        customPresetActive = true;
        customEndpointDraft = { baseUrl: config.baseUrl, model: config.model };
    }
    else {
        customPresetActive = false;
    }
    aiPreset.value = preset;
    aiFormat.value = config.format;
    aiBaseUrl.value = config.baseUrl;
    aiModel.value = config.model;
    aiModel.placeholder = AI_PRESETS[preset]?.modelPlaceholder ?? "model id";
    aiZenBaseUrl.value = config.opencodeZenBaseUrl;
    aiZenModel.value = config.opencodeZenModel;
    aiGoBaseUrl.value = config.opencodeGoBaseUrl;
    aiGoModel.value = config.opencodeGoModel;
    aiLimit.value = String(config.monthlyRequestLimit);
    aiEnabled.checked = config.enabled;
    aiKey.value = "";
    const local = AI_PRESETS[preset]?.local ?? isLocalBase(config.baseUrl);
    if (preset === "custom" && local) {
        aiKeyState.textContent = isPrivateLanBase(config.baseUrl)
            ? "Private network server · no key needed"
            : "Local server · no key needed";
    }
    else {
        aiKeyState.textContent = config.keyPresent
            ? `Key saved · ${config.keyHint || "credential manager"}`
            : local
                ? isPrivateLanBase(config.baseUrl)
                    ? "Private network server · no key needed"
                    : "Local server · no key needed"
                : "No key saved";
    }
    markPresetChips(preset);
    updateAiProviderUi();
    updateAiSummary(config);
}
function collectAiConfig() {
    return {
        ...aiConfig,
        enabled: aiEnabled.checked,
        provider: aiPreset.value === "opencode" ? "open_code" : "other",
        format: aiFormat.value,
        baseUrl: aiBaseUrl.value.trim().replace(/\/+$/, ""),
        model: aiModel.value.trim(),
        opencodeZenBaseUrl: aiZenBaseUrl.value.trim().replace(/\/+$/, ""),
        opencodeZenModel: aiZenModel.value.trim(),
        opencodeGoBaseUrl: aiGoBaseUrl.value.trim().replace(/\/+$/, ""),
        opencodeGoModel: aiGoModel.value.trim(),
        monthlyRequestLimit: Math.max(0, Math.min(10_000, Number(aiLimit.value) || 0)),
    };
}
async function saveAiConfig(announce) {
    const saved = await invoke("ai_save_config", {
        config: collectAiConfig(),
        apiKey: aiKey.value.trim() || null,
    });
    renderAiConfig(saved);
    if (announce) {
        aiStatus.textContent = "Configuration saved.";
    }
    return saved;
}
async function loadAiConfig() {
    if (!window.__TAURI__)
        return;
    try {
        renderAiConfig(await invoke("ai_get_config"));
    }
    catch (error) {
        aiStatus.textContent = String(error);
    }
}
function renderGhostMetrics(view) {
    ghostShown.textContent = String(view.shown);
    ghostAccepted.textContent = String(view.accepted);
    ghostDismissed.textContent = String(view.dismissed);
    ghostAcceptRate.textContent = `${Math.round(view.acceptanceRate * 100)}%`;
    ghostLatency.textContent =
        view.firstTokenSamples > 0
            ? `${view.firstTokenSamples} local first-token samples · p50 ${view.firstTokenP50Ms} ms · p95 ${view.firstTokenP95Ms} ms`
            : "No local model first-token samples yet.";
    ghostModelCounts.textContent =
        view.modelStarted > 0
            ? `Model requests: ${view.modelStarted} started · ${view.modelCompleted} completed · ${view.modelCancelled} cancelled · ${view.modelFailed} failed`
            : "No model requests yet.";
}
async function loadGhostMetrics(announce = false) {
    if (!window.__TAURI__)
        return;
    try {
        renderGhostMetrics(await invoke("assist_metrics"));
        if (announce)
            ghostStatsStatus.textContent = "Ghost activity refreshed.";
    }
    catch (error) {
        ghostStatsStatus.textContent = String(error);
    }
}
async function resetGhostMetrics() {
    if (!window.__TAURI__)
        return;
    try {
        renderGhostMetrics(await invoke("assist_metrics_reset"));
        ghostStatsStatus.textContent = "Session counters reset.";
    }
    catch (error) {
        ghostStatsStatus.textContent = String(error);
    }
}
async function loadAssistDiagnostics(announce = false) {
    if (!window.__TAURI__)
        return;
    try {
        const value = await invoke("assist_diagnostics");
        // Metadata only. The backend snapshot contains no field text or titles.
        assistDiagnostics.textContent = JSON.stringify(value, null, 2);
        assistDiagnostics.hidden = false;
        assistDiagnosticsStatus.textContent = announce
            ? "Write-anywhere diagnostics refreshed (metadata only)."
            : "";
    }
    catch (error) {
        assistDiagnosticsStatus.textContent = String(error);
    }
}
// --- Unified local AI models (shared catalog + verified packs) -------------
function formatBytes(value) {
    if (value >= 1024 * 1024 * 1024)
        return `${(value / (1024 * 1024 * 1024)).toFixed(2)} GB`;
    if (value >= 1024 * 1024)
        return `${(value / (1024 * 1024)).toFixed(1)} MB`;
    if (value >= 1024)
        return `${(value / 1024).toFixed(1)} KB`;
    return `${value} B`;
}
let catalogModels = [];
let totalRamMb = 0;
let catalogInstalling = "";
let localModelStatus = null;
function languageLabels(codes) {
    return codes
        .map((code) => ({ en: "English", bn: "Bengali" })[code] ?? code)
        .join(" / ");
}
function updateLocalRuntimeLine() {
    const status = localModelStatus;
    if (!status)
        return;
    localPackRuntimeState.textContent = status.runtimeAvailable
        ? `${status.runtimeVersion} — ${status.loaded ? `loaded ${status.loadedModel ?? ""}` : "not loaded"}${status.gpuEnabled
            ? status.gpuActive
                ? " · Vulkan GPU"
                : status.loaded
                    ? " · CPU fallback (GPU load failed)"
                    : status.gpuRuntimeAvailable
                        ? " · Vulkan GPU available"
                        : " · GPU requested, CPU fallback"
            : " · CPU"}`
        : "Pinned llama.cpp runtime unavailable";
    localPackRuntimeState.title = status.runtimeMessage;
    localPackUnload.disabled = !status.loaded;
}
function activeLocalPack() {
    return localModelStatus?.packs.find((pack) => pack.active) ?? null;
}
function activeLocalPackLabel(pack) {
    const catalogModel = catalogModels.find((model) => model.id === pack.manifest.id);
    return catalogModel
        ? `${catalogModel.name} (${pack.manifest.id}:${pack.manifest.version})`
        : `${pack.manifest.id}:${pack.manifest.version}`;
}
function renderLocalAiSourceHint() {
    const pack = activeLocalPack();
    if (!pack) {
        assistAiSourceHint.textContent = localModelStatus
            ? "No verified local model pack is active yet. Install or use one in Local AI Model."
            : "Checking local model packs…";
        return;
    }
    assistAiSourceHint.textContent = `Active local pack: ${activeLocalPackLabel(pack)}. Local model pack uses this model offline.`;
}
function actionButton(label, onClick, disabled = false) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "ghost";
    button.textContent = label;
    button.disabled = disabled;
    button.addEventListener("click", onClick);
    return button;
}
function appendActivePackStatus(actions, pack) {
    const selected = desktopSettings.assistAiSource === "local";
    const badge = document.createElement("span");
    badge.className = "muted";
    badge.textContent = selected ? "Active · local AI source" : "Active";
    actions.append(badge);
    if (!selected) {
        actions.append(actionButton("Use for AI", () => {
            void markLocalPackSelected(`${pack.manifest.id} ${pack.manifest.version} is selected as the local AI source.`);
        }));
    }
}
function renderUnifiedLocalModels() {
    updateLocalRuntimeLine();
    renderLocalAiSourceHint();
    localModelList.replaceChildren();
    const packs = localModelStatus?.packs ?? [];
    const catalogKeys = new Set();
    for (const model of catalogModels) {
        catalogKeys.add(`${model.id}:1`);
        const pack = packs.find((item) => item.manifest.id === model.id && item.manifest.version === "1");
        const row = document.createElement("div");
        row.className = "local-model";
        const text = document.createElement("div");
        text.className = "local-model-text";
        const title = document.createElement("strong");
        title.textContent = model.recommended ? `${model.name} · Recommended` : model.name;
        const note = document.createElement("small");
        note.textContent = `${formatBytes(model.bytes)} · needs ${model.minRamMb} MB RAM · ${model.license} · ${languageLabels(model.languages)} · ${model.quantization} · ${model.promptFormat} · ${model.notes}`;
        text.append(title, note);
        const actions = document.createElement("div");
        actions.className = "pause-group";
        if (pack?.active) {
            appendActivePackStatus(actions, pack);
            actions.append(actionButton("Remove", () => {
                void removeLocalPack(pack.manifest.id, pack.manifest.version);
            }));
        }
        else if (pack) {
            actions.append(actionButton("Use", () => {
                void selectLocalPack(pack.manifest.id, pack.manifest.version);
            }), actionButton("Remove", () => {
                void removeLocalPack(pack.manifest.id, pack.manifest.version);
            }));
        }
        else if (catalogInstalling === model.id) {
            actions.append(actionButton("Downloading…", () => { }, true));
            actions.append(actionButton("Cancel", () => {
                void cancelCatalogModel();
            }));
        }
        else if (model.minRamMb > totalRamMb) {
            const needs = document.createElement("span");
            needs.className = "muted";
            needs.textContent = `Needs ${model.minRamMb} MB RAM`;
            actions.append(needs);
        }
        else {
            actions.append(actionButton("Install", () => {
                void installCatalogModel(model.id);
            }, catalogInstalling !== ""));
        }
        row.append(text, actions);
        localModelList.append(row);
    }
    for (const pack of packs) {
        if (catalogKeys.has(`${pack.manifest.id}:${pack.manifest.version}`))
            continue;
        const row = document.createElement("div");
        row.className = "local-model";
        const text = document.createElement("div");
        text.className = "local-model-text";
        const title = document.createElement("strong");
        title.textContent = `${pack.manifest.id} ${pack.manifest.version} · Imported pack`;
        const note = document.createElement("small");
        note.textContent = `${formatBytes(pack.manifest.bytes)} · min RAM ${pack.manifest.minRamMb} MB · ${languageLabels(pack.manifest.languages)} · ${pack.manifest.promptFormat ?? "chatml"} · user-supplied`;
        text.append(title, note);
        const actions = document.createElement("div");
        actions.className = "pause-group";
        if (pack.active) {
            appendActivePackStatus(actions, pack);
        }
        else {
            actions.append(actionButton("Use", () => {
                void selectLocalPack(pack.manifest.id, pack.manifest.version);
            }));
        }
        actions.append(actionButton("Remove", () => {
            void removeLocalPack(pack.manifest.id, pack.manifest.version);
        }));
        row.append(text, actions);
        localModelList.append(row);
    }
    if (catalogModels.length === 0 && packs.length === 0) {
        const empty = document.createElement("div");
        empty.className = "local-model";
        empty.textContent = "No local models yet. Check your connection and press Refresh.";
        localModelList.append(empty);
    }
    refreshSetupNav();
}
async function loadLocalPacks(announce = false) {
    if (!window.__TAURI__)
        return;
    try {
        localModelStatus = await invoke("local_model_status");
        renderUnifiedLocalModels();
        if (announce)
            catalogStatus.textContent = "Local model status refreshed.";
    }
    catch (error) {
        localPackRuntimeState.textContent = "Local model check failed";
        catalogStatus.textContent = String(error);
    }
}
async function loadCatalog(updateStatus = true) {
    if (!window.__TAURI__) {
        catalogStatus.textContent = "The model catalog needs the desktop app.";
        return;
    }
    try {
        const data = await invoke("model_catalog");
        totalRamMb = data.totalRamMb;
        catalogModels = data.models;
        renderUnifiedLocalModels();
        if (updateStatus) {
            const recommended = data.models.find((model) => model.id === data.recommended);
            catalogStatus.textContent = recommended
                ? `${Math.round(data.totalRamMb / 1024)} GB RAM detected. Recommended: ${recommended.name}.`
                : "No recommended model for this PC.";
        }
    }
    catch (error) {
        catalogStatus.textContent = String(error);
    }
}
async function installCatalogModel(id) {
    if (!window.__TAURI__ || catalogInstalling !== "")
        return;
    catalogInstalling = id;
    catalogProgressWrap.hidden = false;
    catalogProgressBar.style.width = "0%";
    catalogProgressText.textContent = "Starting download…";
    catalogStatus.textContent =
        "Downloading and verifying. Nothing is installed until size and SHA-256 match.";
    renderUnifiedLocalModels();
    try {
        await invoke("model_catalog_install", { id });
    }
    catch (error) {
        catalogInstalling = "";
        catalogProgressWrap.hidden = true;
        catalogStatus.textContent = String(error);
        renderUnifiedLocalModels();
    }
}
async function cancelCatalogModel() {
    if (!window.__TAURI__)
        return;
    try {
        const wasBusy = await invoke("model_catalog_cancel");
        if (wasBusy) {
            catalogProgressText.textContent = "Cancelling…";
        }
        else {
            catalogInstalling = "";
            catalogProgressWrap.hidden = true;
            renderUnifiedLocalModels();
        }
    }
    catch (error) {
        catalogStatus.textContent = String(error);
    }
}
function handleCatalogDownload(event) {
    if (event.id !== catalogInstalling)
        return;
    if (event.phase === "downloading" || event.phase === "verified" || event.phase === "packing" || event.phase === "installing") {
        catalogProgressWrap.hidden = false;
        if (event.phase === "downloading") {
            const received = event.downloaded ?? 0;
            const total = event.total ?? 0;
            const percent = total > 0 ? Math.min(100, (received / total) * 100) : 0;
            catalogProgressBar.style.width = `${percent.toFixed(1)}%`;
            catalogProgressText.textContent = `${formatBytes(received)} of ${formatBytes(total)} · ${percent.toFixed(1)}%`;
        }
        else {
            catalogProgressBar.style.width = "100%";
            catalogProgressText.textContent =
                event.phase === "verified"
                    ? "SHA-256 verified. Packing…"
                    : event.phase === "packing"
                        ? "Packing the verified model…"
                        : "Installing into the local model store…";
        }
        return;
    }
    if (event.phase === "installed") {
        catalogInstalling = "";
        catalogProgressWrap.hidden = true;
        catalogStatus.textContent =
            "Model installed and verified. Selecting it as the local AI source…";
        void (async () => {
            await loadLocalPacks(false);
            await markLocalPackSelected("Model installed, verified and selected as the local AI source. It runs offline.");
            void loadCatalog(false);
        })();
        return;
    }
    if (event.phase === "cancelled") {
        catalogInstalling = "";
        catalogProgressWrap.hidden = true;
        catalogStatus.textContent = "Download cancelled. Nothing was installed.";
        renderUnifiedLocalModels();
        return;
    }
    if (event.phase === "error") {
        catalogInstalling = "";
        catalogProgressWrap.hidden = true;
        catalogStatus.textContent = event.message ?? "Model install failed.";
        renderUnifiedLocalModels();
    }
}
async function installLocalPack() {
    localPackInstall.disabled = true;
    localPackInstalling = true;
    refreshSetupNav();
    catalogStatus.textContent = "Choose a .lekhokmodel file or a verified catalog GGUF…";
    try {
        const path = await invoke("local_model_pick");
        if (!path) {
            catalogStatus.textContent = "Install cancelled.";
            return;
        }
        catalogStatus.textContent = "Verifying size, SHA-256, schema, RAM, languages and capabilities…";
        await invoke("local_model_install", { path });
        await loadLocalPacks(false);
        await markLocalPackSelected("Model verified, installed and selected as the local AI source. Imported packs stay user-supplied and unsigned.");
    }
    catch (error) {
        await loadLocalPacks(false).catch(() => undefined);
        catalogStatus.textContent = String(error);
    }
    finally {
        localPackInstalling = false;
        localPackInstall.disabled = false;
        refreshSetupNav();
    }
}
async function activateLocalAiSource() {
    const saved = await invoke("desktop_set_local_ai_source");
    desktopSettings = {
        ...desktopSettings,
        assistAiSource: saved.assistAiSource,
    };
    assistAiSource.value = saved.assistAiSource;
    aiSource.value = "lekhokmodel";
    refreshAssistTuning();
    renderAiSourceNote();
    renderUnifiedLocalModels();
}
async function markLocalPackSelected(successMessage) {
    try {
        await activateLocalAiSource();
        catalogStatus.textContent = successMessage;
    }
    catch (error) {
        catalogStatus.textContent = `Model pack is active, but could not select it as the AI source: ${String(error)}`;
    }
}
async function selectLocalPack(id, version) {
    try {
        localModelStatus = await invoke("local_model_select", { id, version });
        renderUnifiedLocalModels();
        await markLocalPackSelected(`${id} ${version} is now active and selected as the local AI source.`);
    }
    catch (error) {
        catalogStatus.textContent = String(error);
    }
}
async function removeLocalPack(id, version) {
    try {
        localModelStatus = await invoke("local_model_remove", { id, version });
        renderUnifiedLocalModels();
        catalogStatus.textContent = `${id} ${version} removed.`;
    }
    catch (error) {
        catalogStatus.textContent = String(error);
    }
}
function applyAutoLayoutEvent(enabled) {
    desktopSettings = { ...desktopSettings, autoLayout: enabled };
    autoLayoutEnabled.checked = enabled;
    autoSession = null;
    autoLastBoard = null;
    autoPendingVersion = 0;
    autoAppliedVersion = 0;
    resetAltGrState();
    if (enabled)
        showAutoIdleBadge();
    else
        clearAutoBadge();
}
function applyLanguageEvent(language) {
    const next = language === "english" || language === "bengali" ? language : "auto";
    phoneticSession = null;
    bijoySession = null;
    if (next !== "auto") {
        autoLayoutEnabled.checked = false;
        desktopSettings = {
            ...desktopSettings,
            autoLayout: false,
            suggestionLanguage: next,
        };
        autoSession = null;
        autoLastBoard = null;
        autoPendingVersion = 0;
        autoAppliedVersion = 0;
        resetAltGrState();
        clearAutoBadge();
    }
    else {
        desktopSettings = {
            ...desktopSettings,
            suggestionLanguage: next,
        };
    }
    const radio = document.querySelector(`input[name="language"][value="${next}"]`);
    if (radio)
        radio.checked = true;
}
/** The global Bengali-layout shortcut or a Save picked a new board. */
function applyBengaliLayoutEvent(scheme) {
    if (scheme !== "phonetic" &&
        scheme !== "unibijoy" &&
        scheme !== "unibijoy_old") {
        return;
    }
    desktopSettings = {
        ...desktopSettings,
        autoLayout: false,
        suggestionLanguage: "bengali",
        phoneticTyping: scheme === "phonetic" ? true : desktopSettings.phoneticTyping,
    };
    setBengaliScheme(scheme);
    const radio = document.querySelector('input[name="language"][value="bengali"]');
    if (radio)
        radio.checked = true;
}
async function runAiAction() {
    const start = editor.selectionStart;
    const end = editor.selectionEnd;
    const hasSelection = start !== end;
    const text = hasSelection
        ? editor.value.slice(start, end)
        : editor.value.trim();
    if (!text) {
        aiStatus.textContent = "Type or select some text first.";
        return;
    }
    try {
        if (aiSource.value === "configured") {
            await saveAiConfig(false);
        }
    }
    catch (error) {
        aiStatus.textContent = String(error);
        return;
    }
    lastAiRange = hasSelection
        ? { start, end }
        : { start: 0, end: editor.value.length };
    aiRun.disabled = true;
    aiRun.textContent = "Working…";
    aiStatus.textContent = "";
    try {
        const request = {
            action: aiAction.value,
            text,
            instruction: aiInstruction.value.trim() || null,
        };
        let outputText;
        let model;
        let latency;
        let budget = "on-device · no network";
        if (aiSource.value === "lekhokmodel") {
            const result = await invoke("local_model_run", { request });
            outputText = result.text;
            model = result.model;
            latency = result.latencyMs;
            await loadLocalPacks(false);
        }
        else {
            const result = await invoke("ai_run", { request });
            outputText = result.text;
            model = result.model;
            latency = result.latencyMs;
            budget =
                result.monthlyRequestLimit > 0
                    ? `${result.requestsThisMonth}/${result.monthlyRequestLimit} requests`
                    : `${result.requestsThisMonth} requests`;
        }
        lastAiOutput = outputText;
        aiOutput.textContent = outputText;
        aiOutputWrap.hidden = false;
        aiMeta.textContent = `${model} · ${latency} ms · ${budget}`;
        aiNote.textContent =
            "Done. Nothing was learned from this text and no keystroke data was sent.";
    }
    catch (error) {
        aiStatus.textContent = `Last failed: ${formatAiError(error)}`;
    }
    finally {
        aiRun.disabled = false;
        aiRun.textContent = "Run on selection";
    }
}
async function testAi() {
    aiTest.disabled = true;
    aiTest.textContent = "Testing…";
    aiStatus.textContent = "Connecting… transient network errors retry automatically.";
    let failed = false;
    try {
        const request = {
            action: "rewrite",
            text: "Lekhok connectivity test.",
            instruction: null,
        };
        if (aiSource.value === "lekhokmodel" && aiPreset.value !== "custom") {
            const result = await invoke("local_model_run", { request });
            aiStatus.textContent = `Local model ready · ${result.model} · ${result.latencyMs} ms`;
            await loadLocalPacks(false);
        }
        else {
            await saveAiConfig(false);
            const result = await invoke("ai_run", { request });
            aiStatus.textContent = `Connected · ${result.model} · ${result.latencyMs} ms`;
        }
    }
    catch (error) {
        failed = true;
        aiStatus.textContent = `Last failed: ${formatAiError(error)}`;
    }
    finally {
        aiTest.disabled = false;
        aiTest.textContent = failed ? "Retry" : "Test";
    }
}
function formatAiError(error) {
    const message = String(error).slice(0, 320);
    if (/quota|billing|insufficient_quota|credit balance|resource_exhausted/i.test(message)) {
        return "Quota or billing limit reached — check your plan/billing or switch models.";
    }
    if (/Authentication failed|HTTP 401|HTTP 403|API key not valid|invalid api key|API_KEY_INVALID|invalid credential/i.test(message)) {
        return "API key rejected — update it in Settings → Cloud AI Model and BYOK.";
    }
    if (/HTTP 429|rate limit|too many requests/i.test(message)) {
        return "AI endpoint is rate limiting requests — wait a moment, then Retry.";
    }
    if (/Network unavailable|timed out|timeout|connection|offline|transport|reset|DNS/i.test(message)) {
        return "AI endpoint connection was unstable — retried automatically; check the URL/proxy, then Retry.";
    }
    return message;
}
function fillModelPicker(models, picker = aiModelPick, input = aiModel) {
    picker.replaceChildren();
    const placeholder = document.createElement("option");
    placeholder.value = "";
    placeholder.textContent = "Choose a model…";
    picker.append(placeholder);
    const groups = [
        ["Free tier available", models.filter((model) => model.free === true)],
        ["Paid", models.filter((model) => model.free === false)],
        [
            "Pricing unknown — check Google AI Studio",
            models.filter((model) => model.free === null),
        ],
    ];
    for (const [label, list] of groups) {
        if (list.length === 0)
            continue;
        const group = document.createElement("optgroup");
        group.label = `${label} (${list.length})`;
        for (const model of list) {
            const option = document.createElement("option");
            option.value = model.id;
            option.textContent =
                model.name && model.name !== model.id
                    ? `${model.name} — ${model.id}`
                    : model.id;
            group.append(option);
        }
        picker.append(group);
    }
    const current = input.value.trim();
    picker.value = models.some((model) => model.id === current)
        ? current
        : "";
    picker.hidden = models.length === 0;
}
async function findModels() {
    const label = aiFindModels.textContent ?? "Find models";
    aiFindModels.disabled = true;
    aiFindModels.textContent = "Looking…";
    aiStatus.textContent = "Asking the endpoint for its model list (transient network errors retry automatically)…";
    try {
        await saveAiConfig(false);
        const models = await invoke("ai_list_models");
        aiModelList.replaceChildren();
        for (const model of models) {
            const option = document.createElement("option");
            option.value = model.id;
            option.label = model.name;
            aiModelList.append(option);
        }
        fillModelPicker(models);
        if (!aiModel.value.trim() && models.length > 0) {
            aiModel.value = models[0].id;
            aiModelPick.value = models[0].id;
            await saveAiConfig(false);
        }
        const free = models.filter((model) => model.free === true).length;
        const paid = models.filter((model) => model.free === false).length;
        const unknown = models.filter((model) => model.free === null).length;
        const counts = [
            free > 0 ? `${free} free tier` : "",
            paid > 0 ? `${paid} paid` : "",
            unknown > 0 ? `${unknown} pricing unknown` : "",
        ]
            .filter(Boolean)
            .join(" · ");
        aiStatus.textContent = `${models.length} model${models.length === 1 ? "" : "s"} found${counts ? ` · ${counts}` : ""}. Pick one from the list.`;
        aiModelPick.focus();
    }
    catch (error) {
        aiStatus.textContent = `Last failed: ${formatAiError(error)}`;
    }
    finally {
        aiFindModels.disabled = false;
        aiFindModels.textContent = label;
    }
}
async function findOpenCodeModels(lane) {
    const button = lane === "zen" ? aiFindZenModels : aiFindGoModels;
    const picker = lane === "zen" ? aiZenModelPick : aiGoModelPick;
    const input = lane === "zen" ? aiZenModel : aiGoModel;
    const list = lane === "zen" ? aiZenModelList : aiGoModelList;
    const label = button.textContent ?? "Find models";
    button.disabled = true;
    button.textContent = "Looking…";
    try {
        aiConfig = collectAiConfig();
        aiConfig.provider = "open_code";
        aiConfig.opencodeLane = lane;
        await saveAiConfig(false);
        const models = await invoke("ai_list_models");
        list.replaceChildren();
        for (const model of models) {
            const option = document.createElement("option");
            option.value = model.id;
            option.label = model.name;
            list.append(option);
        }
        fillModelPicker(models, picker, input);
        if (!input.value.trim() && models.length > 0) {
            input.value = models[0].id;
            await saveAiConfig(false);
        }
        aiStatus.textContent = `${models.length} ${lane === "zen" ? "Zen" : "Go"} model${models.length === 1 ? "" : "s"} found.`;
        picker.focus();
    }
    catch (error) {
        aiStatus.textContent = String(error);
    }
    finally {
        button.disabled = false;
        button.textContent = label;
    }
}
async function selectAiLane(lane) {
    if (aiConfig.provider !== "open_code") {
        applyPreset("opencode");
    }
    const draft = collectAiConfig();
    draft.provider = "open_code";
    draft.opencodeLane = lane;
    try {
        renderAiConfig(await invoke("ai_save_config", {
            config: draft,
            apiKey: aiKey.value.trim() || null,
        }));
        aiStatus.textContent = `${lane === "zen" ? "Zen" : "Go"} lane selected. The other lane is unchanged.`;
    }
    catch (error) {
        aiStatus.textContent = String(error);
    }
}
function replaceWithAiOutput() {
    if (!lastAiOutput)
        return;
    const { start, end } = lastAiRange;
    editor.value =
        editor.value.slice(0, start) +
            lastAiOutput +
            editor.value.slice(end);
    const snippet = lastAiOutput.trim();
    if (snippet) {
        rememberAiInserted(snippet);
    }
    const caret = start + lastAiOutput.length;
    editor.setSelectionRange(caret, caret);
    editor.focus();
    hideSuggestion();
    scheduleRefresh(true);
    aiStatus.textContent = "Replaced in the playground.";
}
async function copyAiOutput() {
    if (!lastAiOutput)
        return;
    try {
        await navigator.clipboard.writeText(lastAiOutput);
        aiStatus.textContent = "Copied.";
    }
    catch {
        aiStatus.textContent = "Copy is unavailable here; select the text above.";
    }
}
function wireAiEvents() {
    aiPreset.addEventListener("change", () => {
        applyPreset(aiPreset.value);
    });
    document
        .querySelectorAll("[data-preset]")
        .forEach((chip) => {
        chip.addEventListener("click", () => {
            applyPreset(chip.dataset.preset ?? "");
        });
    });
    aiFindModels.addEventListener("click", () => {
        void findModels();
    });
    aiFindZenModels.addEventListener("click", () => {
        void findOpenCodeModels("zen");
    });
    aiFindGoModels.addEventListener("click", () => {
        void findOpenCodeModels("go");
    });
    aiLaneZen.addEventListener("click", () => {
        void selectAiLane("zen");
    });
    aiLaneGo.addEventListener("click", () => {
        void selectAiLane("go");
    });
    aiZenModelPick.addEventListener("change", () => {
        if (!aiZenModelPick.value)
            return;
        aiZenModel.value = aiZenModelPick.value;
        void saveAiConfig(false).catch((error) => {
            aiStatus.textContent = String(error);
        });
    });
    aiGoModelPick.addEventListener("change", () => {
        if (!aiGoModelPick.value)
            return;
        aiGoModel.value = aiGoModelPick.value;
        void saveAiConfig(false).catch((error) => {
            aiStatus.textContent = String(error);
        });
    });
    aiSource.addEventListener("change", () => {
        renderAiSourceNote();
    });
    localPackInstall.addEventListener("click", () => {
        void installLocalPack();
    });
    localPackRefresh.addEventListener("click", () => {
        void loadLocalPacks(true);
    });
    localPackUnload.addEventListener("click", () => {
        void invoke("local_model_unload")
            .then(() => loadLocalPacks(true))
            .catch((error) => {
            catalogStatus.textContent = String(error);
        });
    });
    aiModelPick.addEventListener("change", () => {
        const id = aiModelPick.value;
        if (!id)
            return;
        aiModel.value = id;
        void saveAiConfig(false).then(() => {
            aiStatus.textContent = `Model set to ${id}.`;
        }, (error) => {
            aiStatus.textContent = String(error);
        });
    });
    aiSave.addEventListener("click", () => {
        void saveAiConfig(true).catch((error) => {
            aiStatus.textContent = String(error);
        });
    });
    aiTest.addEventListener("click", () => {
        void testAi();
    });
    aiRemoveKey.addEventListener("click", () => {
        void invoke("ai_clear_key")
            .then((config) => {
            renderAiConfig(config);
            aiStatus.textContent = "Key removed.";
        })
            .catch((error) => {
            aiStatus.textContent = String(error);
        });
    });
    aiRun.addEventListener("click", () => {
        void runAiAction();
    });
    aiReplace.addEventListener("click", () => {
        replaceWithAiOutput();
    });
    aiCopy.addEventListener("click", () => {
        void copyAiOutput();
    });
}
async function wireTauriEvents() {
    const event = window.__TAURI__?.event;
    if (!event)
        return;
    try {
        await event.listen("lekhok-language", (message) => {
            applyLanguageEvent(message.payload);
        });
        await event.listen("lekhok-bengali-layout", (message) => {
            applyBengaliLayoutEvent(message.payload);
        });
        await event.listen("lekhok-auto-layout", (message) => {
            applyAutoLayoutEvent(Boolean(message.payload));
        });
        await event.listen("lekhok-model-download", (message) => handleCatalogDownload(message.payload));
        await event.listen("lekhok-dictionary-download", (message) => handleDictionaryDownload(message.payload));
        await event.listen("lekhok-refresh", () => {
            void updateStatus();
        });
        await event.listen("lekhok-backup-status", (message) => {
            if (message.payload)
                renderBackupStatus(message.payload);
        });
        await event.listen("lekhok-assist-enabled", (message) => {
            desktopSettings.assistEnabled = Boolean(message.payload);
            assistEnabled.checked = desktopSettings.assistEnabled;
            refreshAssistTuning();
        });
        await event.listen("lekhok-ai-assist-open", () => {
            const card = document.querySelector(".ai-card");
            if (card) {
                card.scrollIntoView({ behavior: "smooth", block: "center" });
            }
            aiStatus.textContent =
                "AI Assist opened. This panel runs only on the editor's text; for the focused app use the caret icon or Ctrl+Shift+Space. Nothing is sent until you run it.";
            aiAction.focus();
        });
    }
    catch {
        /* older shell without events */
    }
}
async function init() {
    wireEvents();
    wireAppEvents();
    wireNetworkEvents();
    wireIssueEvents();
    wireUpdateEvents();
    wireAiEvents();
    await loadDisabledApps();
    if (!window.__TAURI__) {
        setEngineState("Browser preview", false);
        showBlocked("This page is open without the desktop bridge. Run `npm run dev` in the desktop folder to start Lekhok with its Rust core.");
        return;
    }
    await loadDesktopSettings();
    void refreshShortcutLiveState();
    await loadStartupStatus();
    await loadUpdateState();
    await loadBengaliLayout();
    const shortcutWarning = await takeShortcutWarning();
    if (shortcutWarning) {
        showSettingsStatus(shortcutWarning, true);
        languageShortcutHint.textContent = shortcutWarning;
        if (/meaning/i.test(shortcutWarning)) {
            meaningShortcutHint.textContent = shortcutWarning;
        }
    }
    await updateStatus();
    await loadAiConfig();
    await loadLocalPacks(false);
    await loadCatalog();
    await loadGhostMetrics(false);
    await wireTauriEvents();
    if (!desktopSettings.setupHelperCompleted ||
        desktopSettings.showSetupOnStartup) {
        void openSetupHelper(false);
    }
    else {
        editor.focus();
    }
}
void init();
