// 설정 저장/로드 (mdmonster.toml). 휴대용 우선 + OS 경로 폴백.
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Config {
    pub theme: String, // "auto" | "light" | "dark"
    pub font: Font,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Font {
    pub body_family: String, // 비어 있으면 스타일시트 기본값 사용
    pub code_family: String,
    pub size: u32,       // px
    pub line_height: f32,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            theme: "auto".to_string(),
            font: Font::default(),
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
    // 실행파일 옆 파일을 우선 읽고, 없으면 OS 설정 경로에서 읽는다.
    pub fn load() -> Config {
        for p in [exe_config_path(), os_config_path()].into_iter().flatten() {
            if let Ok(s) = fs::read_to_string(&p) {
                if let Ok(c) = toml::from_str::<Config>(&s) {
                    return c;
                }
            }
        }
        Config::default()
    }

    // 실행파일 옆에 저장을 시도하고, 쓰기 불가 시 OS 설정 경로로 폴백한다.
    pub fn save(&self) {
        let s = match toml::to_string_pretty(self) {
            Ok(s) => s,
            Err(_) => return,
        };
        if let Some(p) = exe_config_path() {
            if fs::write(&p, &s).is_ok() {
                return;
            }
        }
        if let Some(p) = os_config_path() {
            if let Some(dir) = p.parent() {
                let _ = fs::create_dir_all(dir);
            }
            let _ = fs::write(&p, &s);
        }
    }
}
