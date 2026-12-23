#[cfg(target_os = "windows")]
pub use windows::start_at_login;

#[cfg(target_os = "linux")]
pub use linux::start_at_login;

#[cfg(target_os = "macos")]
pub use macos::start_at_login;

#[cfg(target_os = "windows")]
mod windows {
    use std::{env, fs, path::Path};

    use cosmic::app::Task;
    use data::dir_manager::DirManager;
    use directories::BaseDirs;

    use crate::message::AppMsg;

    fn create_shortcut(lnk: &Path) -> anyhow::Result<()> {
        let target = env::current_exe()?;

        mslnk::ShellLink::new(target)?.create_lnk(lnk)?;

        Ok(())
    }

    fn remove_shortcut(lnk: &Path) -> anyhow::Result<()> {
        fs::remove_file(lnk)?;
        Ok(())
    }

    pub fn start_at_login(start_at_login: bool, config: &mut DirManager) -> Task<AppMsg> {
        let dirs = BaseDirs::new().unwrap();
        let file_path = dirs
            .data_dir()
            .join("Microsoft/Windows/Start Menu/Programs/Startup/fan-control.lnk");

        if start_at_login {
            if let Err(e) = create_shortcut(&file_path) {
                error!("can't create shortcut: {e}");
                config.update_settings(|s| s.start_at_login = false);
            } else {
                config.update_settings(|s| s.start_at_login = true);
            }
        } else {
            if let Err(e) = remove_shortcut(&file_path) {
                error!("can't remove shortcut: {e}");
            }
            config.update_settings(|s| s.start_at_login = false);
        }

        Task::none()
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use std::{env, fs, path::Path};

    use common::{APP, APP_ID};
    use cosmic::{app::Task, dialog::ashpd::desktop::background::Background};
    use data::dir_manager::DirManager;
    use directories::BaseDirs;

    use crate::message::{AppMsg, SettingsMsg};

    fn create_autostart_entry(file_path: &Path) -> anyhow::Result<()> {
        let exe = env::current_exe()?;
        let entry = include_str!("../../res/linux/desktop_entry.desktop")
            .replace("Exec=fan-control", &format!("Exec=\"{}\"", exe.display()));

        fs::create_dir_all(file_path.parent().unwrap())?;
        fs::write(file_path, entry)?;
        Ok(())
    }

    fn remove_autostart_entry(file_path: &Path) -> anyhow::Result<()> {
        fs::remove_file(file_path)?;
        Ok(())
    }

    /// The Flatpak sandbox can't write to the autostart directory,
    /// so the autostart entry is requested from the Background portal.
    fn request_autostart_entry(start_at_login: bool) -> Task<AppMsg> {
        cosmic::task::future(async move {
            let response = Background::request()
                .auto_start(start_at_login)
                .command(&[APP])
                .send()
                .await
                .and_then(|request| request.response());

            let start_at_login = match response {
                Ok(background) => background.auto_start(),
                Err(e) => {
                    error!("can't request autostart from the background portal: {e}");
                    false
                }
            };

            AppMsg::Settings(SettingsMsg::StartAtLoginPortalResponse(start_at_login))
        })
    }

    pub fn start_at_login(start_at_login: bool, config: &mut DirManager) -> Task<AppMsg> {
        if cfg!(FAN_CONTROL_FORMAT = "flatpak") {
            return request_autostart_entry(start_at_login);
        }

        let dirs = BaseDirs::new().unwrap();
        let file_path = dirs
            .config_dir()
            .join(format!("autostart/{APP_ID}.desktop"));

        if start_at_login {
            if let Err(e) = create_autostart_entry(&file_path) {
                error!("can't create autostart entry: {e}");
                config.update_settings(|s| s.start_at_login = false);
            } else {
                config.update_settings(|s| s.start_at_login = true);
            }
        } else {
            if let Err(e) = remove_autostart_entry(&file_path) {
                error!("can't remove autostart entry: {e}");
            }
            config.update_settings(|s| s.start_at_login = false);
        }

        Task::none()
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use cosmic::app::Task;
    use data::dir_manager::DirManager;

    use crate::message::AppMsg;

    pub fn start_at_login(_start_at_login: bool, _config: &mut DirManager) -> Task<AppMsg> {
        todo!()
    }
}
