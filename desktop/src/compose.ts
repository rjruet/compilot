export {};

interface ComposePayload {
  text?: string;
  board?: string;
  theme?: string;
  fontPx?: number;
  fontFamily?: string;
  fontWeight?: number;
  italic?: boolean;
  align?: "left" | "right";
  visible?: boolean;
}

interface Bridge {
  core: {
    invoke<T>(command: string, args?: Record<string, unknown>): Promise<T>;
  };
  event?: {
    listen<T = unknown>(
      event: string,
      handler: (event: { payload: T }) => void,
    ): Promise<() => void>;
  };
}

const bridge = (window as unknown as { __TAURI__?: Bridge }).__TAURI__;
const KNOWN_THEMES = new Set([
  "dark",
  "light",
  "colorful",
  "midnight",
  "emerald",
  "sunrise",
]);
const FALLBACK_FAMILY =
  '"Segoe UI Variable", "Segoe UI", "Noto Sans Bengali", system-ui, sans-serif';

const card = document.getElementById("composeCard") as HTMLElement | null;
const composeText = document.getElementById(
  "composeText",
) as HTMLSpanElement | null;
const composeBoard = document.getElementById(
  "composeBoard",
) as HTMLSpanElement | null;

function applyTheme(theme: unknown): void {
  if (typeof theme === "string" && KNOWN_THEMES.has(theme)) {
    document.documentElement.dataset.theme = theme;
  }
}

function clearComposition(): void {
  if (composeText) composeText.textContent = "";
  if (composeBoard) {
    composeBoard.textContent = "";
    composeBoard.hidden = true;
  }
  if (card) card.classList.remove("italic");
  document.body.classList.remove("align-right");
}

function applyPayload(payload: ComposePayload | null | undefined): void {
  if (
    !payload ||
    !payload.visible ||
    typeof payload.text !== "string" ||
    payload.text.length === 0
  ) {
    clearComposition();
    return;
  }
  applyTheme(payload.theme);
  if (composeText) composeText.textContent = payload.text;
  if (composeBoard) {
    const board =
      typeof payload.board === "string" ? payload.board.trim() : "";
    composeBoard.textContent = board;
    composeBoard.hidden = board.length === 0;
  }
  if (card) {
    card.classList.toggle("italic", Boolean(payload.italic));
  }
  document.body.classList.toggle("align-right", payload.align === "right");
  const fontPx = Number(payload.fontPx);
  if (Number.isFinite(fontPx) && fontPx >= 9 && fontPx <= 48) {
    document.documentElement.style.setProperty(
      "--compose-font-size",
      `${fontPx}px`,
    );
  }
  const fontFamily =
    typeof payload.fontFamily === "string" ? payload.fontFamily.trim() : "";
  if (
    fontFamily &&
    fontFamily.length <= 64 &&
    !/["',;{}]/.test(fontFamily)
  ) {
    document.documentElement.style.setProperty(
      "--compose-family",
      `"${fontFamily}", ${FALLBACK_FAMILY}`,
    );
  } else {
    document.documentElement.style.removeProperty("--compose-family");
  }
  const fontWeight = Number(payload.fontWeight);
  if (Number.isFinite(fontWeight) && fontWeight >= 100 && fontWeight <= 900) {
    document.documentElement.style.setProperty(
      "--compose-weight",
      String(Math.round(fontWeight / 100) * 100),
    );
  }
}

async function init(): Promise<void> {
  if (bridge?.event?.listen) {
    await bridge.event.listen<ComposePayload>(
      "lekhok-compose-update",
      (message) => {
        applyPayload(message.payload);
      },
    );
    await bridge.event.listen("lekhok-compose-hide", () => {
      clearComposition();
    });
    await bridge.event.listen<string>("lekhok-theme", (message) => {
      applyTheme(message.payload);
    });
  }
  if (bridge?.core) {
    try {
      const payload =
        await bridge.core.invoke<ComposePayload | null>(
          "compose_overlay_payload",
        );
      if (payload) applyPayload(payload);
    } catch {
      /* compose overlay is optional if the shell is still starting */
    }
  }
}

void init();
