<h1 align="center">
  <a href="https://iamo3.github.io/BTWN/"><img src="assets/website-cover.svg" width="1120" alt="BTWN — Two PCs. One workspace. Local Codex projects, chats and files over a network or external drive."></a>
</h1>

<p align="center"><strong>Sync local Codex projects between two Windows PCs.</strong><br>Pick up your chats, working files, attachments and sidebar wherever you work.<br>Transfer over your own network or take your chats and sidebar with you on a USB drive.</p>

<p align="center">
  <a href="https://github.com/iaMO3/BTWN/releases/latest"><img src="assets/download-windows.svg" width="246" alt="Download BTWN for Windows x64"></a>
</p>

<p align="center"><a href="https://github.com/iaMO3/BTWN/releases/tag/v1.1.14"><strong>v1.1.14</strong></a> &nbsp;·&nbsp; Windows x64 &nbsp;·&nbsp; <a href="LICENSE.txt">MIT License</a></p>

<p align="center"><a href="https://iamo3.github.io/BTWN/">Product website</a> &nbsp;·&nbsp; <a href="#first-time-setup">Quick start</a> &nbsp;·&nbsp; <a href="#your-work-travels-with-you">Features</a> &nbsp;·&nbsp; <a href="#sync-controls">Sync controls</a> &nbsp;·&nbsp; <a href="#build-from-source">Build from source</a></p>

## What's new in 1.1.14

An interrupted Codex context compaction can leave a record ending in zero bytes. BTWN now skips that record during attachment scanning, preserves the original session file, and continues checking later messages. Update both PCs and start a new sync if the previous transfer failed.

## Introduced in 1.1.13

- **Pause, resume and stop.** Larger controls let you pause an active or queued network job, resume it on either connected PC, or stop it and start a new sync.
- **Shared progress.** Both devices display the receiving PC's reported transfer progress. Verified content can be reused after an interruption.
- **External drive mode.** Choose a connected USB drive using visual destination cards with its name, drive letter and free space, or browse to a destination.
- **Refined interface.** Dedicated Network and External drive dashboards, responsive layouts, device icon previews, and visual transfer and appearance settings.

[Download the latest release and see the full changelog](https://github.com/iaMO3/BTWN/releases/tag/v1.1.14).

## A seamless handoff

One pair of PCs. Choose what moves between them, pause and resume from either connected computer, and see when the receiving PC confirms it.

<p align="center">
  <a href="assets/dashboard.webp"><img src="assets/dashboard.webp" width="365" alt="BTWN's light dashboard with Studio PC and Travel PC connected, Send selected and project files included."></a>
  <a href="docs/media/progress.webp"><img src="docs/media/progress.webp" width="365" alt="BTWN's dark network dashboard during a transfer with 75 percent progress and large Pause sync and Stop sync controls."></a>
</p>

<p align="center">Real BTWN interface previews with example device names.<br><a href="https://iamo3.github.io/BTWN/#product"><strong>Explore the interactive product showcase</strong></a> and try the shared sync controls.</p>

## Your work travels with you

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="#what-btwn-syncs"><img src="docs/media/files-glass.webp" alt="Translucent blue and violet glass folders with a single document moving between them." width="440"></a>
      <h3>Only what changed.</h3>
      <p>Compare first. Copy missing project files directly from registered folders across drives. Reuse verified content and preserve local edits.</p>
      <a href="#what-btwn-syncs">Explore file and chat sync &rarr;</a>
    </td>
    <td width="50%" valign="top">
      <a href="#transfer-chats-offline-with-an-external-drive"><img src="docs/media/portable-ssd.webp" alt="Graphite portable SSD with cyan and violet lighting and a USB-C cable." width="440"></a>
      <h3>Take it offline.</h3>
      <p>Choose a connected drive by name and free space. Carry saved chats, available attachments and the project sidebar, even between locations without a shared network.</p>
      <a href="#transfer-chats-offline-with-an-external-drive">Explore external drive mode &rarr;</a>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="#what-btwn-syncs"><img src="assets/workspace-visual.svg" alt="Illustrative project workspace with chats, sidebar grouping and a verified image attachment." width="440"></a>
      <h3>Every conversation. Every project.</h3>
      <p>Bring your saved history and its context, including available attachments, project groups and sidebar preferences.</p>
      <a href="#what-btwn-syncs">Explore conversation sync &rarr;</a>
    </td>
    <td width="50%" valign="top">
      <a href="#connection-and-storage"><img src="assets/private-lan.svg" alt="Two computers connected over an authenticated private local network with pinned HTTPS and SHA-256 verification." width="440"></a>
      <h3>Private by design.</h3>
      <p>Transfer locally over authenticated, encrypted connections. Verify content and keep local history and conflicting versions recoverable.</p>
      <a href="#connection-and-storage">Explore connection and storage &rarr;</a>
    </td>
  </tr>
</table>

| Feature | Experience |
| --- | --- |
| **Every conversation. Every project.** | Saved and archived local chats, available inline images and linked attachments, project names, icons, colors, groupings and sidebar order. [What BTWN syncs](#what-btwn-syncs) |
| **Only what changed.** | Incremental file comparison, matching content reused, direct file transfers and automatic or custom project placement across drives. [Project files](#what-btwn-syncs) |
| **Sync on your terms.** | Send, Receive or Automatic. Synchronized receiver progress, Pause, Resume and Stop; verified files can be reused after an interruption. [Sync controls](#sync-controls) |
| **Take it offline.** | Dedicated External drive tab, detected USB storage with available space, checksum-verified export and automatic import when Codex is closed. [External drive guide](#transfer-chats-offline-with-an-external-drive) |
| **Private by design.** | Authenticated LAN discovery, pinned HTTPS, SHA-256 verification, preserved receiver-only histories and local files, and recoverable conflicting versions. [Connection and storage](#connection-and-storage) |
| **Make it feel like yours.** | Custom device names, types and icons, light and dark themes, system appearance, motion preferences and responsive settings. [Settings](#settings) |

## First-time setup

1. **Install on both PCs.** Download the Windows x64 MSI from [Releases](https://github.com/iaMO3/BTWN/releases/latest). Use the same current version of Codex on both PCs. Open Codex and save a local chat on each so both profiles are initialized.
2. **Pair the PCs.** Open BTWN on the same private network. On either PC, click **Create pairing file**. Share the JSON privately with the other PC and click **Open pairing file** there. The first PC hosts the connection. Either one can initiate a sync.
3. **Send your projects.** Fully quit Codex or ChatGPT on both PCs, including the tray. Leave BTWN open. On the PC containing the work you want to take with you, choose **Send**, turn on **Include project files**, and click **Start sync**.
4. **Continue on the other PC.** Wait for BTWN to confirm completion. Open Codex on the receiving PC, select a familiar project, and check its latest chat and a working file. For a later transfer in the other direction, choose **Send** on that PC.

> [!IMPORTANT]
> The pairing file grants access to your pair. Share it only with your other PC. If you need another copy, open **Settings → Transfers → Export pairing file** on the hosting PC.

## What BTWN syncs

| Feature | What you get on the receiving PC |
| --- | --- |
| **Local project files** | With **Include project files** on, BTWN scans registered local project folders, skips identical files, and copies missing files. Existing projects use their registered folders across drives. BTWN detects a home for new projects from your existing folders, and you can choose a different destination in Settings. |
| **Saved conversations** | New chats and later turns travel with local Codex history, including saved active and archived sessions. Receiver-only chats are preserved. BTWN checks related and forked histories before changing a shared conversation. |
| **Project sidebar** | Project names, icons, colors, order, chat groups, and expanded or collapsed projects. BTWN also carries supported sidebar preferences such as width, sorting, and how recents are displayed. Receiver-only projects are retained. |
| **Attachments and linked outputs** | BTWN collects eligible local files it can still find in saved messages, including images and documents. Recovered copies are accessible under **Received → Attachments**. BTWN reconnects inline chat images to their verified local copies when the original paths are unavailable. Other links may still point to the original location. |

Project scans skip linked folders and common generated or private files, including `.git`, `node_modules`, build caches, `.env`, key files, and local database files. Leaving **Include project files** off lets you transfer chat history, available attachments, and the sidebar without copying the project folders.

## Transfer chats offline with an external drive

<p align="center"><a href="assets/external-drive.webp"><img src="assets/external-drive.webp" width="410" alt="BTWN external drive dashboard with USB destination selection, drive names, capacity indicators and export action."></a></p>

1. Install the latest BTWN on both PCs and initialize Codex on each. Fully quit Codex on the sending PC.
2. Plug in a USB hard drive or flash drive. Open **External drive** and select the connected drive card. BTWN shows the drive label, letter, free space and storage usage. Click **Export chats to drive** or use **Browse & export** to choose a destination manually. Wait for BTWN to confirm the export, then safely eject the drive.
3. Plug the drive into the receiving PC and open BTWN. It detects the completed transfer automatically and imports it as soon as Codex is fully closed. No network or pairing file is needed.
4. Open Codex after BTWN confirms the import. If histories differ, the incoming versions remain available for review in **Settings → Transfers → Open received files**.

Each drive transfer includes local chats, available attachments and project sidebar metadata. Whole project working folders are available through Wi-Fi sync. BTWN verifies checksums, reuses matching content on the drive and prevents repeat imports of the same transfer. The `BTWN-Transfer` folder contains private chat data in readable form. Keep the drive secure.

## Sync controls

| Select on either PC | Use it when… |
| --- | --- |
| **Send** | This PC has the project and conversation history you want on the other PC. |
| **Receive** | The paired PC has the work you want on this one. |
| **Automatic** | You work on both PCs. BTWN checks both directions about every two minutes while it is open and the PCs can reach each other. Divergent chat histories are kept for review. |

The dashboard shows the paired device names, connection status and transfer direction. Both PCs use the receiver's reported progress.

| During a network job | What happens |
| --- | --- |
| **Pause sync** | Pauses the shared job. Both connected PCs receive the updated state and display the pause status. |
| **Resume sync** | Continues the same job. Previously verified content is reused and interrupted transfers can retry. |
| **Stop sync** | Ends the current job and makes Start sync available again. A new sync compares the available data before copying. |

The hosting PC can manage pause, resume and stop while its peer is offline. When the joined PC loses its connection, use the host controls or reconnect before continuing. The pause and resume controls also work while a network job is waiting for Codex to close.

[Try the synchronized Pause, Resume and Stop controls in the website's simulated transfer.](https://iamo3.github.io/BTWN/#product) Select **Sync controls** in the product showcase.

Keep BTWN current on both PCs for compatible one-way sync. BTWN adds missing chats and updates a shared chat when the incoming history contains the messages you already have. When both copies have different messages, BTWN preserves the local chat and saves the incoming version for review.

BTWN can resolve a reviewed desktop-to-laptop chat explicitly using `BTWN.exe --update-original-chat <snapshot> <chat-id> <report-path>` on the receiving PC. This uses a completed desktop transfer and keeps a verified backup of the previous laptop profile. Fully quit Codex before running it.

<p align="center">
  <picture>
    <source media="(max-width: 600px)" srcset="assets/transfer-progress-mobile.webp">
    <img src="assets/transfer-progress.webp" width="960" alt="Example transfer. Studio PC is sending to Travel PC. Both BTWN windows show 75 percent.">
  </picture>
</p>

### What happens during a sync

1. **Compare.** BTWN checks the saved history and file index, reuses verified content, and requests the project files the receiver needs. It can send project files directly from their source folders without staging a second copy of the project tree.
2. **Restore.** BTWN applies and checks chats and sidebar changes before transferring larger project files. If a transfer is interrupted, a retry can reuse verified files and completed restore steps.
3. **Confirm.** The receiving PC reports its result to both windows. **Everything selected is synced** or **Chats and sidebar are synced** means you can reopen Codex. **Sync finished with items to review** means some versions were saved separately.

### If both PCs changed something

Open **Settings → Transfers → Open received files** on the receiving PC. Open the folder for the transfer you want to inspect.

| Situation | Where your work goes |
| --- | --- |
| Both PCs have a different file at the same project path | The local file stays in place. The incoming version is saved under **Project conflicts**. |
| A one-way sync needs to replace a shared chat with the sender's history | BTWN verifies a recoverable copy before replacing the local version. **Previous chat versions.json** points to the recovery data when this applies. |
| A chat diverged in Automatic mode, or replacing it would affect a receiver-only fork | BTWN preserves the separate histories. **Chats to review.json** identifies the chats and the saved incoming copy. |

## Settings

<p align="center">
  <a href="assets/device-settings.webp"><img src="assets/device-settings.webp" width="365" alt="BTWN device settings with example device name, desktop or laptop type and five device icon choices."></a>
  <a href="assets/transfer-settings.webp"><img src="assets/transfer-settings.webp" width="365" alt="BTWN transfer settings with automatic destination selection, custom receive folder and private network controls."></a>
</p>

| Tab | Available controls |
| --- | --- |
| **My device** | Name each PC so you can recognize it in both windows. Leave the type as **PC** or choose a desktop or laptop appearance. Pick **Auto**, **Monitor**, **Notebook**, **Tower**, or **Mini** as the icon, preview it, then click **Save changes**. |
| **Transfers** | Choose or reset the destination for new projects, open received files, and check the network port. The hosting PC can export its pairing file. The PC that joined can adjust the discovery timeout from 500 to 5,000 ms. |
| **Appearance** | Choose **Light**, **Dark**, or **Match Windows**. Use the dashboard theme button for a quick switch. **Reduce motion** controls animations, and BTWN respects the Windows animation preference. |

Network and External drive each have a dedicated dashboard with a visual connection card. The device, transfer and appearance settings use consistent cards, controls and icon previews. The dashboard adapts as you resize it. Wide windows put device status and sync controls side by side. Short, narrow windows keep the main action within reach while the content scrolls. Settings keeps its tabs and Save or Done button accessible.

## Connection and storage

- **Local discovery.** Paired PCs find each other using authenticated discovery on the LAN. Transfers use HTTPS pinned to the hosting PC's certificate, and received content is verified with SHA-256 checksums.
- **Windows integration.** The MSI installs BTWN in Program Files, adds a Start menu entry, and registers private-network firewall rules for local-subnet TCP and UDP port **53328**. The release includes an installer checksum. The MSI is unsigned.
- **Local storage.** BTWN stores pairing, transfer, receipt, and recovery data under `%LOCALAPPDATA%\BTWN`. Automatic placement uses registered local Codex folders across drives and detects a parent for new projects. Choose another folder under **Settings → Transfers**.
- **Compatibility.** BTWN reads the Windows Codex app's local project and chat storage. ChatGPT website conversations and cloud workspace memberships are outside its scope. The receiving PC must have the same or a newer app version than the sender.

## Troubleshooting

<details>
<summary><strong>The paired PC stays on “Searching”</strong></summary>

Open BTWN on the **Network** tab on both PCs and confirm they are on the same trusted LAN. Guest Wi-Fi can isolate devices even when the network name matches. On your trusted LAN, check that the Windows network profile is **Private** and that the hosting PC has BTWN's private-network firewall rules for TCP and UDP port 53328. If discovery is slow, increase **Discovery timeout** on the PC that opened the pairing file.

</details>

<details>
<summary><strong>A transfer is paused or the connection drops</strong></summary>

Keep BTWN open on both PCs and check the connection status. Select **Resume sync** to continue the paused job. On the hosting PC, **Stop sync** remains available if the other device has disconnected. If you stop a job, reconnect both PCs and choose **Start sync** to compare the content again. A completed file is reused when its checksum matches.

</details>

<details>
<summary><strong>A chat is older than expected, or a project file is missing</strong></summary>

Finish the conversation and fully quit Codex on both PCs. Choose **Send** on the machine with the latest saved turn. For a working file, confirm **Include project files** is on and the file belongs to a registered local project folder. Wait for the receiver's confirmation and check **Open received files** for conflicts or recovered attachments.

</details>

<details>
<summary><strong>I'm upgrading from an earlier release</strong></summary>

Public 1.1.x releases use the same pairing format. An existing 1.1.0 pairing and custom device names carry forward. If you used a private preview, install the public release on both PCs and create a fresh pairing file.

</details>

<details>
<summary><strong>I want to report a problem</strong></summary>

Include the BTWN and Codex versions on both PCs, the sync direction, and the exact status text. Redact device names and personal paths. Keep pairing files, private keys, chat databases, and conversation text out of public issues. [Report a problem](https://github.com/iaMO3/BTWN/issues)

</details>

## Build from source

This repository contains the Rust desktop app, its sync and recovery engine, the Windows MSI installer, and the GitHub Pages website. BTWN uses the Codex desktop app already installed on each PC to read its saved local conversations.

On Windows x64, install Rust with rustup and the MSYS2 UCRT64 GCC toolchain, including `gcc` and `windres`. In PowerShell, from the repository root:

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu
$env:RUSTUP_TOOLCHAIN = 'stable-x86_64-pc-windows-gnu'
$env:Path = 'C:\msys64\ucrt64\bin;' + $env:Path
cargo build --release --locked
cargo test --release --locked
```

Launch `target\release\between.exe`. Adjust the MSYS2 path if you installed it elsewhere. The default suite uses temporary test data and covers paired HTTPS transfer, interruption and resume, shared progress, incremental file selection, conflict preservation, attachment repair, external-drive reuse and responsive controls. The 1.1.14 release passed all 20 standard tests. The optional native restore test additionally needs the installed Codex app and a compatible disposable fixture supplied through `BETWEEN_RESTORE_SOURCE`.

To produce the MSI, install WiX Toolset 3.14.1 and point the packaging script at the directory containing `candle.exe` and `light.exe`. It builds the app and bundles the icon, quick-start guide, license, and third-party notices.

```powershell
.\installer\build-setup.ps1 -WixTools 'C:\Program Files (x86)\WiX Toolset v3.14\bin'
```

The MSI is written to `target\installer` under the Cargo target directory. The website is static HTML, CSS, and JavaScript served by GitHub Pages from [docs/](docs/). The desktop source is in [src/](src/) and the packaging scripts are in [installer/](installer/).

## License

BTWN is free and open source under the [MIT License](LICENSE.txt). You can use, modify, and redistribute it, including commercially, with the copyright and license notice. Dependencies and the website's Geist typeface retain their own licenses. [Geist font license](docs/media/Geist-LICENSE.txt).

Independent software by [MO3](https://github.com/iaMO3).
