//! Wedding Hub desktop shell (Tauri 2, feature 101 remainder).
//!
//! The webview loads the shared Nuxt frontend: in dev from
//! `http://localhost:3000` (`apps/web` dev server), in release from the
//! static output of `nuxt generate` (`apps/web/.output/public`), both
//! wired in `tauri.conf.json`. The frontend talks to the Wedding Hub
//! backend over HTTP exactly like the web/PWA build; this scaffold adds
//! no native commands beyond [`desktop_info`] and grants the frontend
//! no plugin permissions (`capabilities/default.json` = core defaults
//! only). Signing, store publishing and real-device push are external
//! release steps, deliberately not part of this scaffold.

use serde::Serialize;

/// Static facts about this desktop build, exposed to the frontend so it
/// can tell a desktop shell apart from the web/PWA build. Plain data
/// with no Tauri types, so it is testable headlessly.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DesktopInfo {
    pub version: &'static str,
    pub os: &'static str,
    pub identifier: &'static str,
}

/// The application identifier from `tauri.conf.json`. Kept in sync by
/// hand; changing it after a release breaks update continuity, so
/// confirm the official identifier before publishing anywhere.
pub const APP_IDENTIFIER: &str = "vn.weddinghub.app";

pub fn desktop_info() -> DesktopInfo {
    DesktopInfo {
        version: env!("CARGO_PKG_VERSION"),
        os: std::env::consts::OS,
        identifier: APP_IDENTIFIER,
    }
}

#[cfg(feature = "gui")]
mod gui {
    use crate::DesktopInfo;

    #[tauri::command]
    pub fn desktop_info() -> DesktopInfo {
        crate::desktop_info()
    }

    pub fn run() {
        tauri::Builder::default()
            .invoke_handler(tauri::generate_handler![desktop_info])
            .run(tauri::generate_context!())
            .expect("error while running Wedding Hub desktop");
    }
}

#[cfg(feature = "gui")]
pub use gui::run;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_info_reports_version_os_and_identifier() {
        let info = desktop_info();
        assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(info.os, std::env::consts::OS);
        assert_eq!(info.identifier, "vn.weddinghub.app");
    }
}
