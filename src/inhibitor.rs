use anyhow::{Context, Result};
use zbus::zvariant::OwnedFd;
use zbus::{Connection, proxy};

#[proxy(
    interface = "org.freedesktop.login1.Manager",
    default_service = "org.freedesktop.login1",
    default_path = "/org/freedesktop/login1"
)]
trait LoginManager {
    fn inhibit(&self, what: &str, who: &str, why: &str, mode: &str) -> zbus::Result<OwnedFd>;
}

pub struct SleepInhibitor {
    conn: Connection,
    fd: Option<OwnedFd>,
}

impl SleepInhibitor {
    pub async fn new() -> Result<Self> {
        let conn = Connection::system()
            .await
            .context("No se pudo conectar al bus D-Bus del sistema")?;
        Ok(Self { conn, fd: None })
    }

    pub async fn lock(&mut self) -> Result<()> {
        if self.fd.is_some() {
            return Ok(());
        }

        let proxy = LoginManagerProxy::new(&self.conn).await?;
        let fd = proxy
            .inhibit(
                "idle:sleep",
                "kafhe",
                "Bloqueo manual desde la bandeja del sistema",
                "block",
            )
            .await
            .context("Error al solicitar inhibición a systemd-logind")?;

        self.fd = Some(fd);
        Ok(())
    }

    pub fn unlock(&mut self) {
        // Al asignar None, Rust libera el OwnedFd y systemd suelta el bloqueo al instante
        self.fd = None;
    }
}
