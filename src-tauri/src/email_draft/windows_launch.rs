//! Windows launchers for email drafts (see `email_draft`). Each launch runs on
//! a thread of its own with COM set up, as ShellExecuteEx and the activation
//! manager want.

use windows::core::{HSTRING, PCWSTR};
use windows::ApplicationModel::Package;
use windows::Management::Deployment::PackageManager;
use windows::Win32::System::Com::{
    CoAllowSetForegroundWindow, CoCreateInstance, CoInitializeEx, CoUninitialize,
    CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
};
use windows::Win32::UI::Shell::{
    ApplicationActivationManager, IApplicationActivationManager, IShellItem, IShellItemArray,
    SHCreateItemFromParsingName, SHCreateShellItemArrayFromShellItem, ShellExecuteExW,
    SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use super::{classic_outlook_args, PICK_ANOTHER};

/// New Outlook's package family (its Store package name, without the version).
const NEW_OUTLOOK_FAMILY: &str = "Microsoft.OutlookForWindows_8wekyb3d8bbwe";
/// Its app id (AppUserModelID), for when Windows can't list the packages.
const NEW_OUTLOOK_APP_ID: &str = "Microsoft.OutlookForWindows_8wekyb3d8bbwe!Microsoft.OutlookforWindows";
/// ShellExecuteEx's error when the program isn't there (ERROR_FILE_NOT_FOUND).
const FILE_NOT_FOUND: i32 = 0x8007_0002_u32 as i32;

pub fn open_new_outlook(url: &str) -> Result<(), String> {
    let url = url.to_owned();
    with_com(move || {
        let Some(app_id) = new_outlook_app_id() else {
            return Err(format!("New Outlook isn't installed on this computer. {PICK_ANOTHER}"));
        };
        activate_for_link(&app_id, &url)
            .map_err(|e| format!("Couldn't open new Outlook ({}). {PICK_ANOTHER}", describe(&e)))
    })
}

pub fn open_classic_outlook(url: &str) -> Result<(), String> {
    let args = classic_outlook_args(url);
    with_com(move || {
        // `outlook.exe` alone: Windows finds it through its App Paths entry.
        shell_execute("outlook.exe", Some(&args), true).map_err(|e| {
            if e.code().0 == FILE_NOT_FOUND {
                format!("Classic Outlook isn't installed on this computer. {PICK_ANOTHER}")
            } else {
                format!("Couldn't open classic Outlook ({}). {PICK_ANOTHER}", describe(&e))
            }
        })
    })
}

pub fn open_default(url: &str) -> Result<(), String> {
    let url = url.to_owned();
    with_com(move || {
        // With Windows' own messages (e.g. "pick an app") when nothing handles the link.
        shell_execute(&url, None, false).map_err(|e| {
            format!("Windows couldn't open the email link ({}). {PICK_ANOTHER}", describe(&e))
        })
    })
}

/// Run `launch` on a new thread with COM initialized (single-threaded apartment).
fn with_com(launch: impl FnOnce() -> Result<(), String> + Send + 'static) -> Result<(), String> {
    std::thread::spawn(move || {
        // SAFETY: balanced by CoUninitialize on this same thread, once `launch`
        // has returned and dropped every COM object it made.
        let init = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
        if let Err(e) = init.ok() {
            return Err(format!("Couldn't start the email app ({}).", describe(&e)));
        }
        let result = launch();
        unsafe { CoUninitialize() };
        result
    })
    .join()
    .unwrap_or_else(|_| Err("Couldn't start the email app (the launcher stopped).".into()))
}

/// New Outlook's app id as installed for this user; None when it isn't
/// installed. When Windows can't tell, the usual id is tried.
fn new_outlook_app_id() -> Option<HSTRING> {
    match installed_package(NEW_OUTLOOK_FAMILY) {
        Ok(None) => None,
        Ok(Some(package)) => Some(first_app_id(&package).unwrap_or_else(|| HSTRING::from(NEW_OUTLOOK_APP_ID))),
        Err(_) => Some(HSTRING::from(NEW_OUTLOOK_APP_ID)),
    }
}

/// The package of `family` installed for the current user (empty user id), if any.
fn installed_package(family: &str) -> windows::core::Result<Option<Package>> {
    let packages = PackageManager::new()?
        .FindPackagesByUserSecurityIdPackageFamilyName(&HSTRING::new(), &HSTRING::from(family))?;
    let first = packages.First()?;
    Ok(if first.HasCurrent()? { Some(first.Current()?) } else { None })
}

/// The app id of the package's first app.
fn first_app_id(package: &Package) -> Option<HSTRING> {
    let apps = package.GetAppListEntries().ok()?;
    if apps.Size().ok()? == 0 {
        return None;
    }
    apps.GetAt(0).ok()?.AppUserModelId().ok()
}

/// Have Windows activate the Store app `app_id` for the link `url`, as it does
/// for the default app of the link's scheme.
fn activate_for_link(app_id: &HSTRING, url: &str) -> windows::core::Result<()> {
    let url = HSTRING::from(url);
    unsafe {
        let item: IShellItem = SHCreateItemFromParsingName(PCWSTR(url.as_ptr()), None)?;
        let items: IShellItemArray = SHCreateShellItemArrayFromShellItem(&item)?;
        let manager: IApplicationActivationManager =
            CoCreateInstance(&ApplicationActivationManager, None, CLSCTX_LOCAL_SERVER)?;
        // Lets the app come to the front over this one. Not needed to open it.
        let _ = CoAllowSetForegroundWindow(&manager, None);
        manager.ActivateForProtocol(PCWSTR(app_id.as_ptr()), &items)?;
    }
    Ok(())
}

/// ShellExecuteEx `file` (a program, or a link to hand to its app) with `args`.
/// `no_ui`: no error box from Windows — the error comes back here instead.
fn shell_execute(file: &str, args: Option<&str>, no_ui: bool) -> windows::core::Result<()> {
    let file = HSTRING::from(file);
    let args = args.map(HSTRING::from);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        // NOASYNC: finish the launch before returning — the thread ends right after.
        fMask: SEE_MASK_NOASYNC | if no_ui { SEE_MASK_FLAG_NO_UI } else { 0 },
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: args.as_ref().map_or(PCWSTR::null(), |a| PCWSTR(a.as_ptr())),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    unsafe { ShellExecuteExW(&mut info) }
}

/// "<Windows' message> (0x…)", or just the code when there is no message.
fn describe(e: &windows::core::Error) -> String {
    let code = format!("0x{:08X}", e.code().0 as u32);
    let message = e.message();
    let message = message.trim();
    if message.is_empty() { code } else { format!("{message} — {code}") }
}
