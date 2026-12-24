# Code signing policy

**Flix Desk is not signed yet.** We are preparing to apply to the SignPath Foundation, which signs open source programs free of charge. Until a release says otherwise, no file of Flix Desk has a signature, and nobody but this project stands behind it. This page says how signing will work, so that you can hold us to it.

Once the application is accepted: free code signing provided by [SignPath.io](https://signpath.io), certificate by [SignPath Foundation](https://signpath.org). Windows will then name SignPath Foundation as the publisher.

## Who does what

| Role | Who |
|---|---|
| Authors: may change the code without a review by someone else | [Sattout-Flix](https://github.com/Sattout-Flix) |
| Reviewers: read every pull request from anyone else before it is merged | [Sattout-Flix](https://github.com/Sattout-Flix) |
| Approvers: approve each release that is to be signed, by hand | [Sattout-Flix](https://github.com/Sattout-Flix) |

SignPath asks everyone in this table to use two-factor authentication, on GitHub and on SignPath.

## What is signed

- `Flix-Desk-Setup.exe`, the only file of a release that you run
- `FlixDesk.exe`, the program inside it

Only files that GitHub Actions built from a tag of this repository are signed ([release.yml](../.github/workflows/release.yml)), never one from somebody's own computer.

These parts come with the program and are not signed by us:

- `ExplorerBlurMica.dll` is its author's own file, unchanged ([Maplespe/ExplorerBlurMica](https://github.com/Maplespe/ExplorerBlurMica), LGPL-3.0).
- The DLLs in `native/out` are built from the sources in `native`, some of them from mods for [Windhawk](https://github.com/ramensoftware/windhawk-mods) (GPL-3.0). They are built beforehand today, and not yet by GitHub Actions.

## What Flix Desk does to your computer

It changes how Windows looks, and for that it loads its own DLLs into Explorer and a few other Windows programs that draw the taskbar, the Start menu, the notifications and Settings. It starts when you sign in, if you leave that on in the setup. *Quit* in its tray icon gives Windows its own look back, and *Uninstall Flix Desk* removes it. It needs no administrator rights and changes no setting that protects your computer.

## Privacy

No account, no ads, and nothing about you is collected. [What Flix Desk goes online for, and where](../README.md#privacy).

## Something is wrong with a signed file?

[Open an issue](https://github.com/Sattout-Flix/Flix-Desk/issues), or write to SignPath at support@signpath.io.
