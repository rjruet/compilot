# Code signing policy

Free code signing provided by [SignPath.io](https://signpath.io/), certificate
by [SignPath Foundation](https://signpath.org/).

## Signed artifacts

The release workflow signs the Windows desktop executable and the NSIS
installer built from this repository:

- `lekhok-desktop.exe`
- `Lekhok_<version>_x64-setup.exe`

The portable ZIP is published alongside the signed installer; its executable is
the same signed desktop build.

## Build and approval

- Release binaries are built from the source in
  [`rjruet/compilot`](https://github.com/rjruet/compilot) by the repository's
  GitHub Actions workflow on a GitHub-hosted Windows runner.
- A project maintainer approves every signing request.
- Only artifacts built from this repository are submitted. Third-party
  binaries are not signed under this policy.
- The signing private key is held by SignPath Foundation in its HSM; this
  repository never stores the key or its password.

## Project and license

Lekhok is MIT-licensed open-source software. The source, build scripts and
release configuration are public. The project has no proprietary components and
no commercial dual licensing.

## Reporting a problem

Report a suspicious signed binary or a policy violation by opening an issue in
[`rjruet/compilot`](https://github.com/rjruet/compilot/issues) or by contacting
the maintainer through the repository profile.
