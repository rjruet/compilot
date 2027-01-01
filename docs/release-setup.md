# GitHub release setup

The source repository is public. Public builds are published to a separate
public repository, `rjruet/compilot-release`, by the `Release` workflow. The
public repository contains release assets, support documents and the public
issue tracker only; it never contains source code or signing keys.

## 1. Create the public repository

```powershell
gh repo create rjruet/compilot-release --public `
  --description "Lekhok public release builds - Windows installer and Android APK" `
  --add-readme

gh repo edit rjruet/compilot-release `
  --add-topic lekhok --add-topic bengali --add-topic keyboard --add-topic predictive-text
```

The repository must exist before the first release. The workflow uses the
GitHub Releases API and does not need Actions enabled in the public repository.

## 2. Create the release token

The source repository's automatic `GITHUB_TOKEN` can read the source
but cannot create releases in another repository. Create a fine-grained PAT:

1. GitHub -> Settings -> Developer settings -> Fine-grained tokens -> **Generate new token**.
2. Repository access: **Only select repositories** -> `rjruet/compilot-release`.
3. Permissions: **Contents: Read and write**.
4. Expiry: 90 days; rotate it before it expires.

Store it as an Actions secret in the source repository:

```powershell
gh secret set RELEASE_REPO_TOKEN --repo rjruet/compilot
```

Do not use a classic PAT with broad access to the source or other repositories. If the token leaks,
the blast radius should be the public artifact repository only.

## 3. Create a protected `release` environment

In `rjruet/compilot` -> Settings -> Environments -> **New environment**:
`release`.

Recommended protection:

- Required reviewers: at least one maintainer.
- Deployment branches and tags: only `main` and tags matching `v*`.
- Add the signing secrets below to this environment rather than repository-wide.

The `publish` job uses this environment, so a public release can require a human
approval. If the current GitHub plan does not offer required reviewers, protect
`v*` tags and use a manual `Release` run with `publish: true` instead; the
workflow still refuses a stable release without signing secrets.

Protect `main` as well: require the CI checks (core, desktop, Android) before
merge. The initial hosted run passed on the current source; the first run with
the Node 24 action majors is the regression check for the workflow bump.

## 4. Signing secrets

### Windows Authenticode

Provide a PFX and its password:

- `WINDOWS_CERTIFICATE_PFX_BASE64` — base64 of the `.pfx` file.
- `WINDOWS_CERTIFICATE_PASSWORD` — PFX password.

`desktop/src-tauri/tauri.conf.json` configures Tauri's Windows `signCommand` to
run `desktop/src-tauri/scripts/sign-windows.ps1` for each binary. The release
workflow also runs the script after bundling as a final check, which signs the
portable EXE and the NSIS installer. A **stable** release fails when the secrets
are absent; a **preview** is allowed to be unsigned and is labelled in
`WINDOWS-SIGNING.txt`.

### Android

Generate a release keystore once and keep a secure backup. Losing it prevents
updates to an installed app signed with the same key.

```powershell
keytool -genkeypair -v -keystore lekhok-release.jks -alias lekhok `
  -keyalg RSA -keysize 4096 -validity 10000
```

Base64-encode it and set:

- `ANDROID_KEYSTORE_BASE64`
- `ANDROID_KEYSTORE_PASSWORD`
- `ANDROID_KEY_ALIAS`
- `ANDROID_KEY_PASSWORD`

A stable release fails without these. A preview falls back to a debug-signed APK
and labels it in `ANDROID-SIGNING.txt`.

### Tauri updater (not wired yet)

The workflow already supports shipping a `latest.json` when the updater is
enabled, but the plugin/config is not added in this slice. When it is:

- `TAURI_SIGNING_PRIVATE_KEY`
- `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`
- Public key in `desktop/src-tauri/tauri.conf.json`.

Do not publish an updater endpoint before the signing keys and the public
release repository are both live.

## 4.1 Google OAuth desktop client defaults (Sync)

Lekhok Sync opens a browser tab for each user to sign in with their own
Gmail/Google account. The public OAuth desktop client ID for the
`lekhok-sync` Google Cloud project is built into `backup.rs`
(`DEFAULT_GOOGLE_CLIENT_ID`), and builds can override it with
`LEKHOK_GOOGLE_CLIENT_ID`. The client secret must never be committed. Store
it as a repository Actions secret; official workflows pass both values into
the desktop test, main installer and release Windows builds:

- Repository variable `LEKHOK_GOOGLE_CLIENT_ID` (public desktop client ID).
- Repository secret `LEKHOK_GOOGLE_CLIENT_SECRET` (never log, print, commit or
  paste into chat).

```powershell
gh variable set LEKHOK_GOOGLE_CLIENT_ID --repo rjruet/compilot --body "<desktop client id>"
gh secret set LEKHOK_GOOGLE_CLIENT_SECRET --repo rjruet/compilot
```

Configure the Google Cloud project (`lekhok-sync` or your own equivalent):

- Enable **Google Drive API**.
- OAuth consent screen: **External** for personal Gmail users, scope
  `https://www.googleapis.com/auth/drive.file`, publish to **Production** when
  any Gmail user should be able to connect (Testing limits sign-in to listed
  test users).
- OAuth client type: **Desktop app** (not Web application). PKCE loopback uses
  `http://127.0.0.1:<random-port>/callback`, so no redirect URI needs to be
  registered.

`desktop/src-tauri/build.rs` writes these values to a generated source file in
`OUT_DIR` and never prints them. `.gitignore` excludes local
`client_secret_*.json` downloads. `--build-info` reports only presence:

```text
google_oauth_client=builtin
google_oauth_client_secret=embedded
```

Main installer and release workflow checks fail when either is missing.
Clicking Sync uses the built-in client automatically. Sync → Advanced also
carries optional custom OAuth client ID/secret fields for local builds
compiled without `LEKHOK_GOOGLE_CLIENT_SECRET` or for a custom Google Cloud
project (blank fields keep the built-in client; a supplied secret is stored
bound to that client ID in Windows Credential Manager only after Google
accepts the sign-in); the redundant manual Connect/Upload/Merge buttons stay
removed. For a custom
Google Cloud project, set `LEKHOK_GOOGLE_CLIENT_ID` /
`LEKHOK_GOOGLE_CLIENT_SECRET` at build time (or pass explicit arguments to the
`drive_connect` command for automation; a user-supplied secret is stored bound
to that client ID in Windows Credential Manager only after Google accepts the
sign-in). Built-in secrets are never written to settings, Credential Manager,
backups, synced data or logs.

## 5. First preview release

Use **Actions -> Release -> Run workflow**:

- `version`: `v0.1.1`
- `channel`: `preview`
- `publish`: `true`

The workflow checks that the tag matches every version file, builds the unsigned
or signed installer, builds the debug or signed APK, writes `SHA256SUMS.txt`, and
creates a prerelease in `rjruet/compilot-release`.

Only use a stable tag (`v0.1.1` pushed as a tag, or channel `stable`) after:

- Windows and Android signing secrets are configured.
- The three `gaps.md` §2.5 workflows are Verified.
- The privacy policy, support page, and changelog are published.

## 5a. Shared side dictionary releases

The desktop shared side-dictionary catalog is pinned in
`desktop/src-tauri/src/dictionary.rs` (`SHARED_CATALOG`). It points at a
versioned open-license `.lekhokdict` asset in a public
`rjruet/compilot-release` release; the initial asset is
`shared-dictionary-2026.12.18` / `lekhok-shared-side-2026.12.18.lekhokdict`
(4,802 bytes, SHA-256
`14ca7e8c827b42101b59abfbc5c3973e2813a14169b0a6aa4c2bc8a2628c7050`) with
`SHA256SUMS.txt`. Never overwrite a published tag, asset, or checksum.

User suggestions are explicit and local-only
(`shared-dictionary-suggestions.json`); export them from Settings → Offline
Dictionary, review licenses/attribution and meanings, then build the next
versioned pack with `scripts/build-dictionary-pack.mjs`, publish it with its
`SHA256SUMS.txt`, and update the pinned id/version/URL/bytes/SHA-256 and tests
in the same change. No app workflow uploads suggestions automatically.

## 6. What runs on push

`.github/workflows/ci.yml` runs on every push and pull request:

- Core formatting, tests, and the prediction benchmark.
- Desktop web build, formatting, and shell tests.
- Android debug APK and artifact upload.
- On pushes to `main`, the Windows NSIS installer and portable ZIP are built and
  uploaded to the private workflow run.

No public release is created by a push. Public artifacts come from the `Release`
workflow only.

## Current state (2026-11-22)

- `rjruet/compilot-release` is public and its README/privacy/security/support/
  changelog docs are published.
- [`v0.1.1`](https://github.com/rjruet/compilot-release/releases/tag/v0.1.1) is
  published as a **prerelease**: unsigned Windows installer/portable ZIP plus a
  debug-signed Android APK. It is not a stable release.
- [`v0.1.0-preview`](https://github.com/rjruet/compilot-release/releases/tag/v0.1.0-preview)
  remains published as the rollback artifact; its installer hash was rechecked.
- The `release` environment exists but the current GitHub plan did not allow
  required-reviewer or wait-timer rules; protect tags and use manual runs.
- Release workflow run 44980828582 passed the version check, Android build, and
  Windows installer build with `publish: false`. The token-gated publish job was
  skipped.
- `RELEASE_REPO_TOKEN` is **not set**, so v0.1.1 was published manually from the
  verified workflow artifacts. Configure the PAT from section 2 to let the
  publish job run directly.
- Windows and Android signing secrets are **not set**. Stable remains blocked;
  previews build unsigned/debug-signed and are clearly labelled.
- v0.1.1 verification: checksums match, Android clean install/uninstall passed,
  Windows app install/uninstall passed, and the previous preview rollback asset
  hash matches. A true clean-Windows-user test is still pending because this
  profile already had the separate TSF IME installed.
- Historical v0.1.1 assets contained the old TSF payload and hooks. The current
  source installer has removed the TSF payload, staging and NSIS hooks, and
  `scripts/verify-tsf-bundle.ps1` now fails if any TSF payload/hook or
  `regsvr32` reference appears. A new preview is required after the clean-profile
  install test and signing decision.
