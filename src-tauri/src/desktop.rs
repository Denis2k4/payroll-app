use base64::{engine::general_purpose::STANDARD, Engine};
use rfd::FileDialog;
use serde_json::{json, Value};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    sync::Mutex,
};
use tauri::Manager;
use windows_sys::Win32::{
    Foundation::LocalFree,
    Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    },
    UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
};

#[derive(Default)]
pub struct Desktop {
    pub folder: Option<PathBuf>,
    pub logo: Option<(String, String)>,
}
impl Desktop {
    pub fn logo_src(&self) -> String {
        self.logo
            .as_ref()
            .map(|x| x.1.clone())
            .unwrap_or_else(|| image("png", include_bytes!("../../template/Logo_PHG_1.png")))
    }
}

fn image(kind: &str, bytes: &[u8]) -> String {
    format!("data:image/{kind};base64,{}", STANDARD.encode(bytes))
}

pub fn atomic_save(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().ok_or("Đường dẫn không hợp lệ")?)
        .map_err(|e| e.to_string())?;
    tmp.write_all(bytes).map_err(|e| e.to_string())?;
    tmp.persist(path).map_err(|e| e.to_string())?;
    Ok(())
}

fn protect(bytes: &[u8], encode: bool) -> Result<Vec<u8>, String> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: bytes.len().try_into().map_err(|_| "Cấu hình quá lớn")?,
        pbData: bytes.as_ptr() as *mut u8,
    };
    let mut out = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: null_mut(),
    };
    // DPAPI allocates the output with LocalAlloc. Copy it before releasing it.
    unsafe {
        let ok = if encode {
            CryptProtectData(
                &input,
                null(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        } else {
            CryptUnprotectData(
                &input,
                null_mut(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        };
        if ok == 0 {
            return Err(format!(
                "Windows DPAPI: {}",
                std::io::Error::last_os_error()
            ));
        }
        let result = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        LocalFree(out.pbData.cast());
        Ok(result)
    }
}

#[tauri::command]
pub fn settings(
    app: tauri::AppHandle,
    state: tauri::State<'_, Mutex<Desktop>>,
    action: &str,
    mut data: Value,
) -> Result<Value, String> {
    let dir = if cfg!(feature = "smoke-test") {
        std::env::current_dir().map_err(|e|e.to_string())?
    } else {
        app.path().app_config_dir().map_err(|e| e.to_string())?
    };
    let path = dir.join("settings.dpapi");
    let mut state = state.lock().map_err(|e| e.to_string())?;
    match action {
        "save" => {
            if !data.is_object() {
                return Err("Cấu hình không hợp lệ".into());
            }
            if let Some((name, uri)) = &state.logo {
                data["logoFileName"] = json!(name);
                data["logoDataUri"] = json!(uri);
            }
            let ciphertext = protect(&serde_json::to_vec(&data).map_err(|e| e.to_string())?, true)?;
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            atomic_save(&path, &ciphertext)?;
            Ok(json!({"ok":true,"daLuuMatKhau":true}))
        }
        "load" => {
            if !path.exists() {
                return Ok(Value::Null);
            }
            let encrypted = fs::read(path).map_err(|e| e.to_string())?;
            let settings: Value =
                serde_json::from_slice(&protect(&encrypted, false)?).map_err(|e| e.to_string())?;
            state.logo = settings["logoFileName"]
                .as_str()
                .zip(settings["logoDataUri"].as_str())
                .map(|(a, b)| (a.into(), b.into()));
            Ok(settings)
        }
        "clear" => {
            if path.exists() {
                fs::remove_file(path).map_err(|e| e.to_string())?
            }
            Ok(json!({"ok":true}))
        }
        "resetLogo" => {
            state.logo = None;
            Ok(Value::Null)
        }
        _ => Err("Thao tác không hợp lệ.".into()),
    }
}

#[tauri::command]
pub async fn choose(
    action: String,
    state: tauri::State<'_, Mutex<Desktop>>,
) -> Result<Value, String> {
    let selection = tauri::async_runtime::spawn_blocking(move || match action.as_str() {
        "folder" => FileDialog::new().pick_folder().map(|p| ("folder", p)),
        "logo" => FileDialog::new()
            .add_filter("Logo", &["png", "jpg", "jpeg", "svg"])
            .pick_file()
            .map(|p| ("logo", p)),
        "template" => FileDialog::new()
            .set_file_name("mau-danh-sach-nhan-vien.xlsx")
            .add_filter("Excel", &["xlsx"])
            .save_file()
            .map(|p| ("template", p)),
        _ => None,
    })
    .await
    .map_err(|e| e.to_string())?;
    let Some((kind, path)) = selection else {
        return Ok(Value::Null);
    };
    match kind {
        "folder" => {
            state.lock().map_err(|e| e.to_string())?.folder = Some(path.clone());
            Ok(json!(path))
        }
        "logo" => {
            if fs::metadata(&path).map_err(|e| e.to_string())?.len() > 4 * 1024 * 1024 {
                return Err("Logo tối đa 4 MB.".into());
            }
            let ext = path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or_default()
                .to_ascii_lowercase();
            let mime = match ext.as_str() {
                "png" => "png",
                "jpg" | "jpeg" => "jpeg",
                "svg" => "svg+xml",
                _ => return Err("Định dạng logo không được hỗ trợ".into()),
            };
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            let uri = image(mime, &fs::read(&path).map_err(|e| e.to_string())?);
            let result = json!({"fileName":name,"dataUri":uri});
            state.lock().map_err(|e| e.to_string())?.logo = Some((name, uri));
            Ok(result)
        }
        _ => {
            atomic_save(
                &path,
                include_bytes!("../../template/mau-danh-sach-nhan-vien.xlsx"),
            )?;
            Ok(json!({"savedPath":path}))
        }
    }
}

pub fn open(target: &str) -> Result<(), String> {
    let wide: Vec<u16> = target.encode_utf16().chain(Some(0)).collect();
    let verb: Vec<u16> = "open".encode_utf16().chain(Some(0)).collect();
    let result = unsafe {
        ShellExecuteW(
            null_mut(),
            verb.as_ptr(),
            wide.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        )
    };
    if result as usize <= 32 {
        return Err("Windows không thể mở tệp hoặc liên kết.".into());
    }
    Ok(())
}

#[tauri::command]
pub fn open_url(url: String) -> Result<(), String> {
    let url = reqwest::Url::parse(&url).map_err(|e| e.to_string())?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err("Liên kết không được hỗ trợ.".into());
    }
    open(url.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dpapi_roundtrip() {
        let fake = b"test-credential-123";
        let data = protect(fake, true).unwrap();
        assert_ne!(&data, fake);
        assert_eq!(protect(&data, false).unwrap(), fake);
    }
}
