# SignPath Foundation application

Prepared for the free open-source code-signing service at
[signpath.org](https://signpath.org/). SignPath signs qualifying open-source
projects at no cost; the certificate is issued to SignPath Foundation, so the
publisher shown by Windows is **SignPath Foundation**, not Lekhok.

## Project details

| Field | Value |
|---|---|
| Project name | Lekhok |
| Repository | https://github.com/rjruet/compilot |
| License | MIT (`LICENSE`) |
| Release page | https://github.com/rjruet/compilot-release/releases |
| Code signing policy | https://github.com/rjruet/compilot/blob/main/CODE_SIGNING_POLICY.md |
| Build system | GitHub Actions, Windows runner, Rust + Tauri v2 |
| Artifacts to sign | `lekhok-desktop.exe`, `Lekhok_<version>_x64-setup.exe` |
| Commercial status | Free; no paid tier, no commercial dual licensing |
| Maintainer | Md. Rabiul Alam (`rjruet`) |

Short description for the application:

> Lekhok is an on-device Bengali + English predictive writing tool for Windows
> and Android. The Windows app is a Tauri v2/Rust desktop application with an
> opt-in inline ghost, a local learning profile and optional bring-your-own-key
> AI. The source is MIT-licensed; builds and releases are produced by public
> GitHub Actions.

## Before applying

- [x] Root `LICENSE` (MIT) added.
- [x] `CODE_SIGNING_POLICY.md` added with the required SignPath wording.
- [x] README links the license and signing policy.
- [x] Repository is public.
- [x] GitHub Actions workflow builds the Windows installer and portable ZIP.
- [x] No signing key, PFX, password or API key is committed.
- [ ] Maintainer enables MFA on the GitHub account.
- [ ] SignPath application submitted with the repository and release URLs.

## Application steps

1. Sign in at https://signpath.org/ and choose **Apply for Free Code Signing**.
2. Submit the repository, release page, MIT license and description above.
3. Complete SignPath's project verification and accept its code of conduct.
4. After approval, create a SignPath project and artifact configuration for the
   Windows installer and executable.
5. Add these GitHub Actions secrets (values from the SignPath project):
   - `SIGNPATH_API_TOKEN`
   - `SIGNPATH_ORGANIZATION_ID`
   - `SIGNPATH_PROJECT_SLUG`
   - `SIGNPATH_SIGNING_POLICY_SLUG`
   - `SIGNPATH_ARTIFACT_CONFIGURATION_SLUG`
6. Add the signing job after the Windows installer build. SignPath signs the
   artifact and returns the signed file; publish that file instead of the
   unsigned one.

## GitHub Actions shape after approval

```yaml
- name: Submit signing request
  uses: signpath/github-action-submit-signing-request@v1
  with:
    api-token: ${{ secrets.SIGNPATH_API_TOKEN }}
    organization-id: ${{ secrets.SIGNPATH_ORGANIZATION_ID }}
    project-slug: ${{ secrets.SIGNPATH_PROJECT_SLUG }}
    signing-policy-slug: ${{ secrets.SIGNPATH_SIGNING_POLICY_SLUG }}
    artifact-configuration-slug: ${{ secrets.SIGNPATH_ARTIFACT_CONFIGURATION_SLUG }}
    github-artifact-id: ${{ steps.upload-unsigned.outputs.artifact-id }}
    wait-for-completion: true
    output-artifact-directory: signed
```

The exact action version and input names must match the SignPath project
configuration created after approval. Do not add the workflow until SignPath
provides the project and artifact slugs.

## Notes

- SignPath Foundation requires a public repository and an OSI-approved license.
- The foundation's name appears as the publisher; this is the trade-off for the
  free certificate.
- A future paid OV/EV certificate can use the same policy and artifacts but
  would show the project's own verified publisher name.
