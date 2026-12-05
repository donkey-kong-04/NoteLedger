//! Email drafts: open a `mailto:` link as a NEW DRAFT in the email app chosen
//! in Settings → Email. Nothing is sent — the user writes and sends the email.
//!
//! Handing the link to the system opens whatever it uses for email links; on
//! Windows (Default apps → MAILTO) that can be a browser. So the Outlook
//! choices launch Outlook itself:
//! - new Outlook (a Store app): activated for the link, the way Windows does it
//!   when new Outlook is the default email app;
//! - classic Outlook: `outlook.exe /c ipm.note /m "<mailto link>"`, the command
//!   classic Outlook registers with Windows for email links;
//! - Outlook for Mac: `open -b com.microsoft.Outlook <mailto link>`.
//!
//! The app ids match `src/lib/emailApp.ts`. Nothing here depends on Tauri, so
//! the Windows code can be compile-checked on its own.

#[cfg(windows)]
#[path = "email_draft/windows_launch.rs"]
mod windows_launch;

/// The app the system uses for email links.
const DEFAULT: &str = "default";
/// New Outlook for Windows (olk.exe, a Store app).
#[cfg(windows)]
const OUTLOOK_NEW: &str = "outlook-new";
/// Classic Outlook for Windows (outlook.exe, Microsoft 365 / Office).
#[cfg(windows)]
const OUTLOOK_CLASSIC: &str = "outlook-classic";
/// Microsoft Outlook for Mac.
#[cfg(target_os = "macos")]
const OUTLOOK_MAC: &str = "outlook-mac";

/// Ends the error messages: the way out is another app.
const PICK_ANOTHER: &str = "Pick another email app in Settings → Email.";

/// Open a new draft for the `mailto:` link `url` in `app` (an id above).
/// Blocking — call it off the main thread. Errors are messages for the user.
pub fn open(app: &str, url: &str) -> Result<(), String> {
    check_mailto(url)?;
    match app {
        DEFAULT => open_default(url),
        #[cfg(windows)]
        OUTLOOK_NEW => windows_launch::open_new_outlook(url),
        #[cfg(windows)]
        OUTLOOK_CLASSIC => windows_launch::open_classic_outlook(url),
        #[cfg(target_os = "macos")]
        OUTLOOK_MAC => mac_open(&["-b", "com.microsoft.Outlook", url], "Microsoft Outlook"),
        other => Err(format!("The email app \"{other}\" isn't available on this computer. {PICK_ANOTHER}")),
    }
}

/// Only `mailto:` links, without `"` (it would end the quoted link on classic
/// Outlook's command line) or control characters. The app builds them with
/// every address and the subject percent-encoded, so they never hold either.
fn check_mailto(url: &str) -> Result<(), String> {
    let is_mailto = url.get(..7).is_some_and(|scheme| scheme.eq_ignore_ascii_case("mailto:"));
    if !is_mailto || url.chars().any(|c| c == '"' || c.is_control()) {
        return Err("This isn't a valid email link.".into());
    }
    Ok(())
}

/// Classic Outlook's switches for a new email from a `mailto:` link, as in the
/// command it registers for email links: `/c ipm.note /m "<link>"`.
#[cfg(any(windows, test))]
fn classic_outlook_args(url: &str) -> String {
    format!("/c ipm.note /m \"{url}\"")
}

#[cfg(windows)]
fn open_default(url: &str) -> Result<(), String> {
    windows_launch::open_default(url)
}

#[cfg(target_os = "macos")]
fn open_default(url: &str) -> Result<(), String> {
    mac_open(&[url], "your default email app")
}

#[cfg(not(any(windows, target_os = "macos")))]
fn open_default(url: &str) -> Result<(), String> {
    let mut child = std::process::Command::new("xdg-open")
        .arg(url)
        .spawn()
        .map_err(|e| format!("Couldn't open your default email app ({e})."))?;
    std::thread::spawn(move || child.wait()); // reap it, whenever it ends
    Ok(())
}

/// Run macOS' `open` with `args` — it returns once `app` has the link.
#[cfg(target_os = "macos")]
fn mac_open(args: &[&str], app: &str) -> Result<(), String> {
    let out = std::process::Command::new("/usr/bin/open")
        .args(args)
        .output()
        .map_err(|e| format!("Couldn't open {app} ({e}). {PICK_ANOTHER}"))?;
    if out.status.success() {
        return Ok(());
    }
    let why = String::from_utf8_lossy(&out.stderr);
    // "Unable to find application named …" / "…the application with bundle identifier …"
    if why.contains("Unable to find application") || why.contains("bundle identifier") {
        Err(format!("{app} isn't installed on this computer. {PICK_ANOTHER}"))
    } else {
        Err(format!("Couldn't open {app} ({}). {PICK_ANOTHER}", why.trim()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_mailto_links() {
        assert!(check_mailto("mailto:a@x.com").is_ok());
        assert!(check_mailto("mailto:a@x.com;b@x.com?subject=ABC%20%E2%80%BA%202").is_ok());
        assert!(check_mailto("MAILTO:a@x.com").is_ok());
        assert!(check_mailto("mailto:?subject=Test").is_ok());
    }

    #[test]
    fn refuses_other_links_and_breaking_characters() {
        for url in [
            "",
            "mailto",
            "https://example.com",
            "file:///C:/Windows/System32/calc.exe",
            "mailto:a@x.com\" /a \"evil",
            "mailto:a@x.com\n/evil",
            "mailtoé:a@x.com",
        ] {
            assert!(check_mailto(url).is_err(), "should refuse {url:?}");
        }
    }

    #[test]
    fn classic_outlook_gets_the_link_quoted() {
        assert_eq!(
            classic_outlook_args("mailto:a@x.com;b@x.com?subject=Hi%20there"),
            r#"/c ipm.note /m "mailto:a@x.com;b@x.com?subject=Hi%20there""#
        );
    }

    // Only calls that fail before launching anything: a test must never open
    // a real email app.
    #[test]
    fn refuses_a_bad_link_before_launching() {
        assert!(open(DEFAULT, "https://example.com").is_err());
        assert!(open("outlook-new", "mailto:a@x.com\"").is_err());
    }

    #[test]
    fn refuses_an_unknown_app() {
        let err = open("thunderbird", "mailto:a@x.com").unwrap_err();
        assert!(err.contains("Settings → Email"), "{err}");
    }

    #[cfg(not(windows))]
    #[test]
    fn windows_apps_are_refused_elsewhere() {
        assert!(open("outlook-new", "mailto:a@x.com").is_err());
        assert!(open("outlook-classic", "mailto:a@x.com").is_err());
    }
}
