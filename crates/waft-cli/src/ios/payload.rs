//! An `.ipa` made without Xcode, for `build ipa --no-codesign`: the app, as it is signed, in a
//! `Payload` folder, zipped, which is all an `.ipa` is, and what a store that signs the app again
//! (AltStore, SideStore) installs.
//!
//! The invariant an editor could break: the zip holds `Payload/<name>.app` at its root, with the
//! executable's mode and the signature's files as `ditto` copied them.

use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};

use crate::tools;

/// The `.app` at `app` in `Payload/`, zipped into `ipa`.
pub(super) fn package_ipa(app: &Path, ipa: &Path) -> Result<()> {
    let staging = ipa.with_extension("payload");
    if staging.exists() {
        fs::remove_dir_all(&staging)?;
    }
    let payload = staging.join("Payload");
    fs::create_dir_all(&payload)?;
    let name = app.file_name().context("the app folder has no name")?;
    tools::run(
        Command::new("ditto").arg(app).arg(payload.join(name)),
        "ditto",
    )?;
    if ipa.exists() {
        fs::remove_file(ipa)?;
    }
    // A zip with no resource forks or extended attributes beside the files, as an `.ipa` has.
    tools::run(
        Command::new("ditto")
            .args([
                "-c",
                "-k",
                "--norsrc",
                "--noextattr",
                "--noacl",
                "--keepParent",
            ])
            .arg(&payload)
            .arg(ipa),
        "ditto",
    )?;
    fs::remove_dir_all(&staging)?;
    Ok(())
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    #[test]
    fn the_ipa_holds_the_app_in_payload_with_its_executable_runnable() {
        let dir = std::env::temp_dir().join(format!("waft-ipa-payload-{}", std::process::id()));
        let app = dir.join("Example.app");
        fs::create_dir_all(app.join("_CodeSignature")).unwrap();
        fs::write(app.join("Example"), b"an executable").unwrap();
        fs::set_permissions(app.join("Example"), fs::Permissions::from_mode(0o755)).unwrap();
        fs::write(app.join("_CodeSignature/CodeResources"), b"a signature").unwrap();
        let ipa = dir.join("Example.ipa");

        package_ipa(&app, &ipa).unwrap();

        let mut archive = zip::ZipArchive::new(fs::File::open(&ipa).unwrap()).unwrap();
        let mut names: Vec<String> = archive.file_names().map(str::to_owned).collect();
        names.sort();
        assert_eq!(
            names,
            [
                "Payload/",
                "Payload/Example.app/",
                "Payload/Example.app/Example",
                "Payload/Example.app/_CodeSignature/",
                "Payload/Example.app/_CodeSignature/CodeResources",
            ]
        );
        let executable = archive.by_name("Payload/Example.app/Example").unwrap();
        assert_eq!(executable.unix_mode().unwrap() & 0o111, 0o111);
        assert!(!dir.join("Example.payload").exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
