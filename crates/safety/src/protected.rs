//! The list of places that no tool, setting or confirmation can touch.

use crate::{Reason, STAGING};
use phclean_platform::{Folder, Identity, Places};
use std::ffi::OsStr;
use std::path::Path;

/// One protected folder, found in two independent ways.
#[derive(Clone, Debug)]
pub struct Guarded {
    pub reason: Reason,
    /// By number: different spelling, short names and firmlinks cannot get around it.
    identity: Option<Identity>,
    /// By name: still works if the folder could not be opened.
    text: Vec<String>,
}

impl Guarded {
    pub fn new(path: &Path, reason: Reason) -> Guarded {
        // The user may have replaced Documents by a link to another drive. The real place is what counts.
        let real = std::fs::canonicalize(path).ok();
        let identity = real.as_deref().and_then(|r| Folder::open(r).ok()).and_then(|f| f.identity().ok());
        Guarded { reason, identity, text: words(path) }
    }

    pub fn is(&self, path: &[String], identity: Identity) -> bool {
        self.identity == Some(identity) || self.text == path
    }

    /// True if this place is the folder `path` or somewhere in it.
    pub fn is_below(&self, path: &[String]) -> bool {
        self.text.starts_with(path)
    }
}

/// A path as a list of names in lower case. Upper and lower case always count as the same, which is the stricter reading.
pub fn words(path: &Path) -> Vec<String> {
    use std::path::Component;
    path.components()
        .filter_map(|c| match c {
            Component::RootDir => None,
            Component::Prefix(p) => Some(p.as_os_str().to_string_lossy().trim_start_matches(r"\\?\").to_lowercase()),
            other => Some(other.as_os_str().to_string_lossy().to_lowercase()),
        })
        .collect()
}

/// Folder names that are protected wherever they are.
pub fn by_name(name: &OsStr) -> Option<Reason> {
    let name = name.to_string_lossy().to_lowercase();
    Some(match name.as_str() {
        ".ssh" | ".gnupg" | ".password-store" | "keychains" | "keyrings" => Reason::Credentials,
        "system volume information" | "winsxs" | "lost+found" => Reason::System,
        "windowsapps" => Reason::Programs,
        "$recycle.bin" | ".trash" | ".trashes" => Reason::Trash,
        n if n.starts_with(".trash-") => Reason::Trash,
        n if n.starts_with(STAGING) => Reason::PhClean,
        _ => return None,
    })
}

/// All protected folders of this system.
pub fn list(places: &Places) -> Vec<Guarded> {
    let mut all: Vec<Guarded> = places.system.iter().map(|p| Guarded::new(p, Reason::System)).collect();
    all.extend(places.programs.iter().map(|p| Guarded::new(p, Reason::Programs)));
    let mut add = |base: &Path, names: &[&str], reason: Reason| all.extend(names.iter().map(|n| Guarded::new(&base.join(n), reason.clone())));
    let (root, home) = (&places.root, &places.home);
    add(home, &[".ssh", ".gnupg"], Reason::Credentials);

    #[cfg(windows)]
    {
        use phclean_platform::Base;
        add(root, &["Boot", "Recovery", "EFI", "System Volume Information"], Reason::System);
        if let Some(local) = places.base(Base::LocalAppData) {
            add(local, &["Programs", "PhClean", r"Microsoft\WindowsApps"], Reason::Programs);
            add(local, &[r"Microsoft\Credentials", r"Microsoft\Vault", r"Microsoft\Protect"], Reason::Credentials);
            add(
                local,
                &[
                    r"Google\Chrome\User Data",
                    r"Microsoft\Edge\User Data",
                    r"BraveSoftware\Brave-Browser\User Data",
                    r"Chromium\User Data",
                    r"Vivaldi\User Data",
                    "Opera Software",
                    r"Microsoft\Outlook",
                    r"Microsoft\Windows Mail",
                ],
                Reason::Profile,
            );
        }
        if let Some(roaming) = places.base(Base::RoamingAppData) {
            let secrets = [r"Microsoft\Credentials", r"Microsoft\Vault", r"Microsoft\Protect", r"Microsoft\Crypto", r"Microsoft\SystemCertificates"];
            add(roaming, &secrets, Reason::Credentials);
            add(roaming, &["Mozilla", "Thunderbird", "Opera Software", r"Microsoft\Outlook"], Reason::Profile);
        }
    }
    #[cfg(target_os = "macos")]
    {
        let system = ["System", "usr", "bin", "sbin", "Library", "private/var", "private/etc", "etc", "var", "dev", "cores", "opt", "Network"];
        add(root, &system, Reason::System);
        add(root, &["Applications"], Reason::Programs);
        add(home, &["Applications"], Reason::Programs);
        let library = home.join("Library");
        add(&library, &["Keychains"], Reason::Credentials);
        add(
            &library,
            &[
                "Application Support/Google/Chrome",
                "Application Support/Microsoft Edge",
                "Application Support/BraveSoftware",
                "Application Support/Chromium",
                "Application Support/Vivaldi",
                "Application Support/com.operasoftware.Opera",
                "Application Support/Firefox",
                "Safari",
                "Containers/com.apple.Safari/Data/Library/Safari",
                "Mail",
                "Containers/com.apple.mail",
                "Messages",
                "Thunderbird",
            ],
            Reason::Profile,
        );
    }
    #[cfg(target_os = "linux")]
    {
        let system = ["boot", "etc", "usr", "bin", "sbin", "lib", "lib32", "lib64", "libx32", "var", "dev", "proc", "sys", "run", "opt", "snap", "root"];
        add(root, &system, Reason::System);
        add(home, &[".local/bin", ".local/share/flatpak", ".var/app", "snap"], Reason::Programs);
        add(home, &[".local/share/keyrings", ".local/share/kwalletd", ".password-store", ".pki"], Reason::Credentials);
        add(home, &[".mozilla", ".thunderbird", ".local/share/evolution"], Reason::Profile);
        let config = places.base(phclean_platform::Base::Config).cloned().unwrap_or_else(|| home.join(".config"));
        let profiles = ["google-chrome", "chromium", "microsoft-edge", "BraveSoftware", "vivaldi", "opera", "mozilla", "evolution"];
        add(&config, &profiles, Reason::Profile);
    }
    all.push(Guarded::new(&places.own, Reason::PhClean));
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_that_are_protected_everywhere() {
        for (name, reason) in [
            (".SSH", Reason::Credentials),
            ("Keychains", Reason::Credentials),
            ("System Volume Information", Reason::System),
            ("WinSxS", Reason::System),
            ("lost+found", Reason::System),
            ("WindowsApps", Reason::Programs),
            ("$RECYCLE.BIN", Reason::Trash),
            (".Trash-1000", Reason::Trash),
            (".phclean-staging-1000", Reason::PhClean),
        ] {
            assert_eq!(by_name(OsStr::new(name)), Some(reason), "{name}");
        }
        assert_eq!(by_name(OsStr::new("trash")), None);
    }
}
