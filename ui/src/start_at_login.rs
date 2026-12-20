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
    use cosmic::app::Task;
    use data::dir_manager::DirManager;

    use crate::message::AppMsg;

    pub fn start_at_login(_start_at_login: bool, _config: &mut DirManager) -> Task<AppMsg> {
        todo!()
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
