# BTWN for Windows

1. Install BTWN on both PCs and open Codex once on each. Save a local chat to initialize each profile.
2. Open BTWN on both PCs on the same private Wi-Fi or wired LAN. Choose **Create pairing file** on one PC and privately transfer the file to the other. Choose **Open pairing file** there.
3. Finish any active conversations and fully quit Codex or ChatGPT, including the tray. On the PC with the work you want to transfer, choose **Send**. Enable **Include project files** if needed and click **Start sync**.
4. Once BTWN confirms completion, open Codex on the receiving PC. If BTWN reports items to review, open **Settings → Transfers → Open received files** to find preserved versions.

**Resume or start over.** During a network transfer, use the large **Pause sync** button on either PC. **Resume sync** continues the same job. Use **Stop sync** to end the job and start a fresh one. The hosting PC can do either while its peer is offline. The next transfer rechecks the destination and skips files that are already identical.

**Receive folder.** In **Settings → Transfers**, automatic mode reads the folders registered in local Codex and uses those paths across drives. New projects go in the shared parent folder with the most existing registered projects, or in Documents if BTWN finds no parent with multiple projects. Use **Choose folder** to set a different location for new projects.

**Keep edits on both PCs.** A one-way sync adds missing chats and updates a shared chat only if the incoming history contains everything already on the receiving PC. If both PCs have different messages, the receiving PC keeps its chat and saves the incoming version for review. Install BTWN 1.1.4 or later on both PCs for this one-way behavior.

**External drive (offline).** Fully quit Codex, open **External drive**, and select your USB drive from the connected drive cards. Each card shows the drive name, letter and available space. Select **Export chats to drive**, or use **Browse & export** to choose a location manually. After the export finishes, safely eject the drive and plug it into the other PC. Open BTWN and fully quit Codex to let the import start automatically. The export includes chats, available attachments, and the sidebar. No pairing is needed. The drive contains readable private chat data, so keep it secure.

[Website](https://iamo3.github.io/BTWN/) · [Feature guide and source code](https://github.com/iaMO3/BTWN) · [Current release](https://github.com/iaMO3/BTWN/releases/latest)

See the included LICENSE.txt for the BTWN license and the two notices files for dependency licenses.
