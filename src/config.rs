// 설정 저장/로드 (mdmonster.toml). 휴대용 우선 + OS 경로 폴백.
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Config {
    pub theme: String, // "auto" | "light" | "dark"
    pub font: Font,
    pub window: Window,
    #[serde(skip_serializing_if = "Option::is_none")]
    portable_fallback: Option<PathBuf>,
    #[serde(skip)]
    storage: Storage,
}

#[derive(Clone, Default)]
struct Storage {
    portable: Option<PathBuf>,
    user: Option<PathBuf>,
    prefer_user: bool,
}

// 창 위치/크기(물리 픽셀). 값이 없으면 기본 위치/크기로 표시한다.
// min_width/min_height(논리 픽셀)는 최소 크기이며 설정에서 더 작게 지정할 수 있다.
#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Window {
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub min_width: u32,
    pub min_height: u32,
}

impl Default for Window {
    fn default() -> Self {
        Window {
            x: None,
            y: None,
            width: None,
            height: None,
            min_width: 960,
            min_height: 520,
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Font {
    pub body_family: String, // 비어 있으면 스타일시트 기본값 사용
    pub code_family: String,
    pub size: u32, // px
    pub line_height: f32,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            theme: "auto".to_string(),
            font: Font::default(),
            window: Window::default(),
            portable_fallback: None,
            storage: Storage::default(),
        }
    }
}

impl Default for Font {
    fn default() -> Self {
        Font {
            body_family: String::new(),
            code_family: String::new(),
            size: 16,
            line_height: 1.6,
        }
    }
}

fn exe_config_path() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()?
        .parent()
        .map(|d| d.join("mdmonster.toml"))
}

fn os_config_path() -> Option<PathBuf> {
    ProjectDirs::from("", "", "mdmonster").map(|d| d.config_dir().join("mdmonster.toml"))
}

impl Config {
    pub fn load() -> Config {
        Self::load_from(exe_config_path(), os_config_path())
    }

    fn load_from(portable: Option<PathBuf>, user: Option<PathBuf>) -> Config {
        let read =
            |path: Option<&Path>| toml::from_str::<Config>(&fs::read_to_string(path?).ok()?).ok();
        let portable_config = read(portable.as_deref());
        let user_config = read(user.as_deref());
        let prefer_user = user_config.as_ref().is_some_and(|config| {
            portable_config.is_none()
                || config
                    .portable_fallback
                    .as_ref()
                    .is_some_and(|path| Some(path) == portable.as_ref())
                || portable
                    .as_ref()
                    .is_some_and(|path| fs::OpenOptions::new().write(true).open(path).is_err())
        });
        let mut config = if prefer_user {
            user_config
        } else {
            portable_config
        }
        .unwrap_or_default();
        config.storage = Storage {
            portable,
            user,
            prefer_user,
        };
        config
    }

    pub fn save(&mut self) {
        self.portable_fallback = None;
        if !self.storage.prefer_user
            && self
                .storage
                .portable
                .as_deref()
                .is_some_and(|path| write_config(path, self).is_ok())
        {
            return;
        }
        self.portable_fallback = self.storage.portable.clone();
        if self
            .storage
            .user
            .as_deref()
            .is_some_and(|path| write_config(path, self).is_ok())
        {
            self.storage.prefer_user = true;
        }
    }
}

fn write_config(path: &Path, config: &Config) -> io::Result<()> {
    let dir = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    // Replacing an existing file could bypass its read-only attribute on some platforms.
    match fs::metadata(path) {
        Ok(metadata) if metadata.permissions().readonly() => {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    let body = toml::to_string_pretty(config).map_err(io::Error::other)?;
    fs::create_dir_all(dir)?;
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    temp.write_all(body.as_bytes())?;
    temp.as_file().sync_all()?;
    temp.persist(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn windows_user_settings_use_the_roaming_config_subdirectory() {
        assert!(
            os_config_path()
                .unwrap()
                .ends_with(r"mdmonster\config\mdmonster.toml")
        );
    }

    #[test]
    fn readonly_portable_settings_seed_user_settings_that_survive_restart() {
        let temp = tempfile::tempdir().unwrap();
        let portable = temp.path().join("mdmonster.toml");
        let user = temp.path().join("user").join("mdmonster.toml");
        let original = "theme = \"dark\"\n[font]\nbody_family = \"Georgia, serif\"\nsize = 19\n[window]\nmin_width = 512\n";
        fs::write(&portable, original).unwrap();
        let permissions = fs::metadata(&portable).unwrap().permissions();
        let mut readonly = permissions.clone();
        readonly.set_readonly(true);
        fs::set_permissions(&portable, readonly).unwrap();
        let load = || Config::load_from(Some(portable.clone()), Some(user.clone()));
        let mut config = load();
        assert_eq!(config.theme, "dark");
        assert_eq!(config.font.size, 19);
        config.theme = "light".to_owned();
        config.window.width = Some(842);
        config.save();
        assert!(user.is_file());
        assert_eq!(fs::read_to_string(&portable).unwrap(), original);
        assert_eq!(load().theme, "light");
        // The same installation keeps using its fallback after becoming writable again.
        fs::set_permissions(&portable, permissions).unwrap();
        let config = load();
        assert_eq!(config.theme, "light");
        assert_eq!(config.font.body_family, "Georgia, serif");
        assert_eq!(config.font.size, 19);
        assert_eq!(config.window.min_width, 512);
        assert_eq!(config.window.width, Some(842));

        let other = temp.path().join("other").join("mdmonster.toml");
        fs::create_dir(other.parent().unwrap()).unwrap();
        fs::write(&other, "theme = \"dark\"").unwrap();
        let mut config = Config::load_from(Some(other.clone()), Some(user));
        assert_eq!(config.theme, "dark");
        config.theme = "auto".to_owned();
        config.save();
        assert!(
            fs::read_to_string(other)
                .unwrap()
                .contains("theme = \"auto\"")
        );
    }
}
