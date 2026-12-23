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

/// Inhibición del sueño del sistema vía systemd-logind (D-Bus).
/// RAII: al soltar el `OwnedFd`, systemd libera el bloqueo al instante.
pub struct SleepInhibitor {
    conn: Connection,
    fd: Option<OwnedFd>,
}

impl SleepInhibitor {
    pub async fn new() -> Result<Self> {
        let m = crate::i18n::messages();
        let conn = Connection::system().await.context(m.err_dbus_connect)?;
        Ok(Self { conn, fd: None })
    }

    pub async fn lock(&mut self) -> Result<()> {
        if self.fd.is_some() {
            return Ok(());
        }

        let m = crate::i18n::messages();
        let proxy = LoginManagerProxy::new(&self.conn).await?;
        let fd = proxy
            .inhibit("idle:sleep", "kafhe", m.dbus_why, "block")
            .await
            .context(m.err_dbus_inhibit)?;

        self.fd = Some(fd);
        Ok(())
    }

    pub fn unlock(&mut self) {
        // Al asignar None, Rust libera el OwnedFd y systemd suelta el bloqueo al instante
        self.fd = None;
    }
}
