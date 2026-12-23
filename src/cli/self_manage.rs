use std::fs;

use crate::core::error::{KafheError, KafheResult};
use crate::core::ports::{Autostart, IpcTransport};
use crate::i18n;
use crate::platform::{DesktopAutostart, PlatformIpcTransport};

const LATEST_RELEASE_URL: &str = "https://api.github.com/repos/atonab/kafhe/releases/latest";

#[cfg(target_os = "linux")]
const ASSET_NAME: &str = "kafhe-linux-x86_64";
#[cfg(target_os = "windows")]
const ASSET_NAME: &str = "kafhe-windows-x86_64.exe";

/// `kafhe update`: consulta el último release de GitHub, compara versión,
/// descarga, verifica SHA256SUMS, cierra la instancia vía IPC y reemplaza el binario.
pub async fn update() -> KafheResult<()> {
    let m = i18n::messages();
    let current = env!("CARGO_PKG_VERSION");
    let client = reqwest::Client::new();

    let release: serde_json::Value = client
        .get(LATEST_RELEASE_URL)
        .header("User-Agent", "kafhe")
        .send()
        .await
        .map_err(|e| KafheError::Update(format!("{} {e}", m.err_update_github)))?
        .error_for_status()
        .map_err(|e| KafheError::Update(format!("{} {e}", m.err_update_release)))?
        .json()
        .await
        .map_err(|e| KafheError::Update(format!("{} {e}", m.err_update_parse)))?;

    let latest = release["tag_name"]
        .as_str()
        .ok_or_else(|| KafheError::Update(m.err_update_no_tag.to_string()))?
        .trim_start_matches('v');

    if latest == current {
        println!("{}", m.self_uptodate.replace("{version}", current));
        return Ok(());
    }

    let asset_url = release["assets"]
        .as_array()
        .and_then(|assets| {
            assets.iter().find_map(|a| {
                a["name"]
                    .as_str()
                    .filter(|n| *n == ASSET_NAME)
                    .and_then(|_| a["browser_download_url"].as_str().map(String::from))
            })
        })
        .ok_or_else(|| KafheError::Update(m.err_update_no_asset.to_string()))?;

    let exe = std::env::current_exe().map_err(KafheError::Io)?;
    let exe_dir = exe
        .parent()
        .ok_or_else(|| KafheError::Update(m.err_update_no_bin_dir.to_string()))?;
    let tmp = exe_dir.join(format!(".kafhe-update-{ASSET_NAME}"));
    let _ = fs::remove_file(&tmp);

    println!("{}", m.self_downloading.replace("{version}", latest));
    let bytes = client
        .get(asset_url)
        .header("User-Agent", "kafhe")
        .send()
        .await
        .map_err(|e| KafheError::Update(format!("{} {e}", m.err_update_download)))?
        .error_for_status()
        .map_err(|e| KafheError::Update(format!("{} {e}", m.err_update_download)))?
        .bytes()
        .await
        .map_err(|e| KafheError::Update(format!("{} {e}", m.err_update_read)))?;

    // Verificar SHA256SUMS si está disponible en el release
    let sums_url = release["assets"].as_array().and_then(|assets| {
        assets.iter().find_map(|a| {
            a["name"]
                .as_str()
                .filter(|n| *n == "SHA256SUMS")
                .and_then(|_| a["browser_download_url"].as_str().map(String::from))
        })
    });

    if let Some(sums_url) = sums_url {
        let sums_text = match client
            .get(sums_url)
            .header("User-Agent", "kafhe")
            .send()
            .await
        {
            Ok(resp) => match resp.error_for_status() {
                Ok(resp) => resp.text().await.ok(),
                Err(_) => None,
            },
            Err(_) => None,
        };
        if let Some(sums) = sums_text {
            let expected = sums
                .lines()
                .find(|l| l.contains(ASSET_NAME))
                .and_then(|l| l.split_whitespace().next());
            if let Some(expected) = expected {
                let actual = sha256_hex(&bytes);
                if actual != expected {
                    return Err(KafheError::Update(m.err_update_checksum.to_string()));
                }
            }
        }
    }

    fs::write(&tmp, &bytes).map_err(KafheError::Io)?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755))
            .map_err(KafheError::Io)?;
    }

    // Cerrar la instancia activa vía IPC antes de reemplazar
    #[cfg(target_os = "linux")]
    {
        let sock_path = exe_dir.join("kafhe.sock");
        let _ = PlatformIpcTransport::new(sock_path)
            .send(&crate::core::command::Command::Quit)
            .await;
    }
    #[cfg(target_os = "windows")]
    {
        let pipe_path = r"\\.\pipe\kafhe".to_string();
        let _ = PlatformIpcTransport::new(pipe_path)
            .send(&crate::core::command::Command::Quit)
            .await;
    }

    // Reemplazo atómico con rename dentro del mismo directorio
    fs::rename(&tmp, &exe).map_err(KafheError::Io)?;
    println!("{}", m.self_updated.replace("{version}", latest));
    Ok(())
}

/// `kafhe uninstall`: cierra la instancia activa vía IPC, elimina la entrada
/// de autostart si existe y elimina el binario actual.
pub async fn uninstall() -> KafheResult<()> {
    let m = i18n::messages();
    let exe = std::env::current_exe().map_err(KafheError::Io)?;
    // Cerrar la instancia activa vía IPC
    #[cfg(target_os = "linux")]
    {
        let exe_dir = exe
            .parent()
            .ok_or_else(|| KafheError::Uninstall(m.err_uninstall_no_bin_dir.to_string()))?;
        let sock_path = exe_dir.join("kafhe.sock");
        let _ = PlatformIpcTransport::new(sock_path)
            .send(&crate::core::command::Command::Quit)
            .await;
    }
    #[cfg(target_os = "windows")]
    {
        let pipe_path = r"\\.\pipe\kafhe".to_string();
        let _ = PlatformIpcTransport::new(pipe_path)
            .send(&crate::core::command::Command::Quit)
            .await;
    }

    // Eliminar entrada de autostart
    let mut autostart = DesktopAutostart::new(exe.to_string_lossy().into_owned());
    if autostart.is_enabled() {
        autostart
            .toggle()
            .map_err(|e| KafheError::Uninstall(format!("{} {e}", m.err_uninstall_autostart)))?;
    }

    // Eliminar el binario actual
    fs::remove_file(&exe).map_err(KafheError::Io)?;
    println!("{}", m.self_uninstalled);
    Ok(())
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::Digest;
    let mut hasher = sha2::Sha256::new();
    hasher.update(bytes);
    let result = hasher.finalize();
    result.iter().map(|b| format!("{b:02x}")).collect()
}
