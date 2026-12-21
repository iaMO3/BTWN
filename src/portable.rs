use crate::{
    backup, codex,
    lan::{self, Entry, Offer, Phase, Status},
    storage,
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

const FOLDER: &str = "BTWN-Transfer";
const READY: &str = "READY.json";

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Package {
    format: u32,
    device: String,
    name: String,
    offer: Offer,
}

#[derive(Clone, Debug)]
pub struct Pending {
    pub drive: PathBuf,
    package: Package,
}

impl Pending {
    pub fn name(&self) -> &str {
        &self.package.name
    }
    pub fn snapshot(&self) -> &str {
        &self.package.offer.snapshot
    }
}

fn identity(base: &Path) -> Result<String> {
    let folder = base.join("Portable");
    let _lock = storage::lock(&folder.join("identity.lock"))?;
    let path = folder.join("device.json");
    if path.exists() {
        let id: String = storage::read(&path)?;
        ensure!(
            uuid::Uuid::parse_str(&id).is_ok(),
            "Invalid portable device identity"
        );
        return Ok(id);
    }
    let id = uuid::Uuid::new_v4().to_string();
    storage::write(&path, &id)?;
    Ok(id)
}

#[cfg(windows)]
fn drives() -> Vec<PathBuf> {
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
    let mask = unsafe { GetLogicalDrives() };
    (0..26)
        .filter_map(|index| {
            if mask & (1 << index) == 0 {
                return None;
            }
            let letter = b'A' + index;
            let root = [u16::from(letter), b':' as u16, b'\\' as u16, 0];
            // USB hard drives may be reported as fixed disks by Windows.
            matches!(unsafe { GetDriveTypeW(root.as_ptr()) }, 2 | 3)
                .then(|| PathBuf::from(format!("{}:\\", char::from(letter))))
        })
        .collect()
}

#[cfg(not(windows))]
fn drives() -> Vec<PathBuf> {
    Vec::new()
}

fn package_root(drive: &Path) -> Result<PathBuf> {
    storage::scoped(drive, FOLDER)
}

fn read_package(drive: &Path) -> Result<Package> {
    let root = package_root(drive)?;
    let package: Package = storage::read(&storage::scoped(&root, READY)?)?;
    ensure!(
        package.format == 1 && uuid::Uuid::parse_str(&package.device).is_ok(),
        "Unsupported portable transfer"
    );
    package.offer.validate(&package.offer.source)?;
    Ok(package)
}

fn receipt(base: &Path, package: &Package) -> Result<PathBuf> {
    let pointer = package.offer.pointer()?;
    storage::scoped(
        &base.join("Portable/Imported"),
        &format!("{}-{}.json", pointer.snapshot, pointer.manifest_sha256),
    )
}

fn pending_on(base: &Path, drive: &Path, id: &str) -> Result<Option<Pending>> {
    let root = package_root(drive)?;
    if !storage::scoped(&root, READY)?.is_file() {
        return Ok(None);
    }
    let package = read_package(drive)?;
    if package.device == id || receipt(base, &package)?.is_file() {
        return Ok(None);
    }
    Ok(Some(Pending {
        drive: drive.to_owned(),
        package,
    }))
}

pub fn scan(base: &Path) -> Result<Option<Pending>> {
    let id = identity(base)?;
    let mut failure = None;
    for drive in drives() {
        match pending_on(base, &drive, &id) {
            Ok(Some(pending)) => return Ok(Some(pending)),
            Ok(None) => {}
            Err(error) => failure = Some(error),
        }
    }
    match failure {
        Some(error) => Err(error),
        None => Ok(None),
    }
}

fn object(root: &Path, row: &Entry) -> Result<PathBuf> {
    let path = lan::object(root, &row.sha256)?;
    storage::scoped(root, &path.strip_prefix(root)?.to_string_lossy())
}

fn matches(path: &Path, row: &Entry) -> Result<bool> {
    Ok(path.is_file() && path.metadata()?.len() == row.bytes && storage::hash(path)? == row.sha256)
}

fn copy_verified(from: &Path, into: &Path, row: &Entry) -> Result<()> {
    if matches(into, row)? {
        return Ok(());
    }
    ensure!(
        !into.exists(),
        "A stored file is damaged: {}",
        into.display()
    );
    ensure!(
        from.metadata()?.len() == row.bytes,
        "A transfer file has an unexpected size"
    );
    storage::verified_stream(&mut fs::File::open(from)?, into, row.bytes, &row.sha256)
}

fn save_package(
    root: &Path,
    staged: &Path,
    package: &Package,
    progress: &impl Fn(Status),
) -> Result<()> {
    let total = package.offer.files.iter().map(|row| row.bytes).sum();
    let mut done = 0;
    for row in &package.offer.files {
        progress(
            Status::new(
                &package.offer.snapshot,
                Phase::Receiving,
                "Checking and saving chats to the drive",
            )
            .with_counts(done, total),
        );
        copy_verified(
            &storage::scoped(staged, &row.path)?,
            &object(root, row)?,
            row,
        )?;
        done += row.bytes;
    }
    // The ready marker is installed only after every object has been verified and flushed.
    storage::write(
        &storage::scoped(root, &format!("Exports/{}.json", package.offer.snapshot))?,
        package,
    )?;
    storage::write(&storage::scoped(root, READY)?, package)?;
    Ok(())
}

pub fn export(base: &Path, drive: &Path, name: &str, progress: &impl Fn(Status)) -> Result<String> {
    let selected = storage::windows_path(&fs::canonicalize(drive)?);
    ensure!(
        drives()
            .iter()
            .any(|root| root.to_string_lossy().eq_ignore_ascii_case(&selected)),
        "Choose the root of a connected drive, such as E:\\"
    );
    let drive = Path::new(&selected);
    let _lock = storage::lock(&base.join("sync.lock"))?;
    let home = codex::home()?;
    let _profile = storage::lock(
        &home
            .parent()
            .context("Missing profile folder")?
            .join("PC-Chat-Repair.lock"),
    )?;
    ensure!(
        !codex::is_open()?,
        "Fully quit Codex before exporting your chats."
    );
    let root = package_root(drive)?;
    fs::create_dir_all(&root)?;
    let _drive = storage::lock(&storage::scoped(&root, "export.lock")?)?;
    let id = identity(base)?;
    ensure!(
        pending_on(base, drive, &id)?.is_none(),
        "Import the existing drive transfer before exporting to this drive."
    );
    let stage = tempfile::tempdir_in(base)?;
    let offer = backup::publish(
        &home,
        stage.path(),
        Some(&base.join("Cache")),
        lan::PC,
        Vec::new(),
        &|detail| {
            progress(Status::new("", Phase::Preparing, detail));
            Ok(())
        },
    )?;
    let package = Package {
        format: 1,
        device: id,
        name: name.to_owned(),
        offer,
    };
    save_package(&root, stage.path(), &package, progress)?;
    Ok(format!(
        "Chats saved to {}. You can safely eject the drive and open BTWN on your other PC.",
        drive.display()
    ))
}

fn materialize(
    root: &Path,
    output: &Path,
    cache: &Path,
    profile: &Path,
    offer: &Offer,
    progress: &impl Fn(Status),
) -> Result<()> {
    let total = offer.files.iter().map(|row| row.bytes).sum();
    let prefix = format!("Snapshots/{}/VerifiedChatData/", offer.snapshot);
    let mut done = 0;
    for row in &offer.files {
        progress(
            Status::new(
                &offer.snapshot,
                Phase::Receiving,
                "Checking and importing chat files",
            )
            .with_counts(done, total),
        );
        let dest = storage::scoped(output, &row.path)?;
        if !matches(&dest, row)? {
            let blob = object(cache, row)?;
            if !matches(&blob, row)? {
                let local = row
                    .path
                    .strip_prefix(&prefix)
                    .map(|name| storage::scoped(profile, name))
                    .transpose()?;
                if let Some(local) = local.filter(|file| matches(file, row).unwrap_or(false)) {
                    copy_verified(&local, &blob, row)?;
                } else {
                    copy_verified(&object(root, row)?, &blob, row)?;
                }
            }
            ensure!(
                !dest.exists(),
                "A previous imported file is damaged: {}",
                dest.display()
            );
            storage::copy_link(&blob, &dest)?;
            ensure!(matches(&dest, row)?, "Imported file failed verification");
        }
        done += row.bytes;
    }
    storage::write(&output.join("CURRENT.json"), &offer.pointer()?)
}

pub fn import(
    base: &Path,
    pending: &Pending,
    projects_folder: Option<&Path>,
    progress: &(impl Fn(Status) + Sync),
) -> Result<String> {
    let _lock = storage::lock(&base.join("sync.lock"))?;
    let home = codex::home()?;
    let _profile = storage::lock(
        &home
            .parent()
            .context("Missing profile folder")?
            .join("PC-Chat-Repair.lock"),
    )?;
    ensure!(
        !codex::is_open()?,
        "Fully quit Codex before importing your chats."
    );
    let root = package_root(&pending.drive)?;
    let package = read_package(&pending.drive)?;
    ensure!(
        package.device != identity(base)?
            && package.offer.snapshot == pending.snapshot()
            && package.offer.pointer()?.manifest_sha256
                == pending.package.offer.pointer()?.manifest_sha256,
        "The drive transfer changed. Reconnect the drive and try again."
    );
    let marker = receipt(base, &package)?;
    if marker.is_file() {
        return Ok("This drive transfer was already imported.".into());
    }
    let offer = &package.offer;
    let output = storage::scoped(&base.join("Incoming"), &offer.snapshot)?;
    materialize(&root, &output, &base.join("Cache"), &home, offer, progress)?;
    let projects: serde_json::Value = storage::read(&storage::scoped(
        &output,
        &format!("Snapshots/{}/PROJECTS.json", offer.snapshot),
    )?)?;
    ensure!(
        ["files", "archives"].iter().all(|key| projects
            .get(*key)
            .is_none_or(|value| value.as_array().is_some_and(|rows| rows.is_empty()))),
        "The drive transfer must contain chats and attachments only."
    );
    let options = backup::RestoreOptions {
        match_sender: false,
        projects_folder,
        original_chat: None,
    };
    let result = backup::apply(
        &output,
        &home,
        base,
        &offer.source,
        options,
        &|path, row| {
            ensure!(
                row.is_none() && path.is_file(),
                "This drive transfer contains an unavailable file"
            );
            Ok(())
        },
        &|detail| {
            progress(Status::new(&offer.snapshot, Phase::Applying, detail));
            Ok(())
        },
    )?;
    let outcome = backup::outcome(&output, &home, base, &offer.snapshot)?;
    storage::write(&marker, &result)?;
    if outcome.chat_conflicts + outcome.project_conflicts > 0 {
        Ok(format!("Import finished with items to review. {result}"))
    } else {
        Ok(format!(
            "Chats imported and verified. You can open Codex. {result}"
        ))
    }
}

#[cfg(test)]
pub(crate) fn test_drive_roundtrip(
    drive: &Path,
    stage: &Path,
    home: &Path,
    base: &Path,
    offer: Offer,
) -> Result<PathBuf> {
    let sender = uuid::Uuid::new_v4().to_string();
    let package = Package {
        format: 1,
        device: sender.clone(),
        name: "Office test PC".into(),
        offer,
    };
    let root = package_root(drive)?;
    let noop = |_: Status| {};
    save_package(&root, stage, &package, &noop)?;
    assert!(pending_on(base, drive, &sender)?.is_none());
    let pending =
        pending_on(base, drive, &identity(base)?)?.context("Expected a foreign drive transfer")?;
    let output = base.join("Incoming").join(pending.snapshot());
    materialize(
        &root,
        &output,
        &base.join("Cache"),
        home,
        &pending.package.offer,
        &noop,
    )?;
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn package(stage: &Path, snapshot: &str, device: &str, content: &[u8]) -> Result<Package> {
        let path = format!("Snapshots/{snapshot}/TRANSFER.json");
        let file = storage::scoped(stage, &path)?;
        storage::mkdir_parent(&file)?;
        fs::write(file, content)?;
        Ok(Package {
            format: 1,
            device: device.into(),
            name: "Office PC".into(),
            offer: Offer {
                source: lan::PC.into(),
                snapshot: snapshot.into(),
                files: vec![Entry {
                    path,
                    sha256: storage::checksum(content),
                    bytes: content.len() as u64,
                }],
            },
        })
    }

    #[test]
    fn portable_transfer_reuses_bytes_and_detects_only_unimported_foreign_exports() -> Result<()> {
        let temp = match std::env::var_os("BTWN_PORTABLE_TEST_ROOT") {
            Some(root) => tempfile::Builder::new()
                .prefix("btwn-drive-test-")
                .tempdir_in(root)?,
            None => tempfile::tempdir()?,
        };
        let drive = temp.path().join("drive");
        let media = package_root(&drive)?;
        let stage = temp.path().join("stage");
        let receiver = temp.path().join("receiver");
        let sender_id = uuid::Uuid::new_v4().to_string();
        let receiver_id = uuid::Uuid::new_v4().to_string();
        let first = package(&stage, "20260101-120000-abcdef01", &sender_id, b"same data")?;
        save_package(&media, &stage, &first, &|_| {})?;
        let blob = object(&media, &first.offer.files[0])?;
        let time = blob.metadata()?.modified()?;
        assert!(pending_on(&receiver, &drive, &sender_id)?.is_none());
        assert!(pending_on(&receiver, &drive, &receiver_id)?.is_some());
        let second = package(&stage, "20260101-120001-abcdef02", &sender_id, b"same data")?;
        save_package(&media, &stage, &second, &|_| {})?;
        assert_eq!(blob.metadata()?.modified()?, time);
        let output = receiver.join("Incoming");
        let cache = receiver.join("Cache");
        materialize(&media, &output, &cache, &receiver, &second.offer, &|_| {})?;
        let pointer: lan::Pointer = storage::read(&output.join("CURRENT.json"))?;
        assert_eq!(pointer.snapshot, second.offer.snapshot);
        storage::write(&receipt(&receiver, &second)?, &"imported")?;
        assert!(pending_on(&receiver, &drive, &receiver_id)?.is_none());
        // A failed export must leave the previous ready package discoverable.
        let broken = package(&stage, "20260101-120002-abcdef03", &sender_id, b"new data")?;
        fs::remove_file(storage::scoped(&stage, &broken.offer.files[0].path)?)?;
        assert!(save_package(&media, &stage, &broken, &|_| {}).is_err());
        assert_eq!(read_package(&drive)?.offer.snapshot, second.offer.snapshot);
        // Damaged content on a drive must never become a verified import.
        fs::write(&blob, b"bad bytes")?;
        let fresh = temp.path().join("fresh");
        assert!(
            materialize(
                &media,
                &fresh,
                &fresh.join("Cache"),
                &receiver,
                &second.offer,
                &|_| {}
            )
            .is_err()
        );
        assert!(!fresh.join("CURRENT.json").exists());
        Ok(())
    }
}
