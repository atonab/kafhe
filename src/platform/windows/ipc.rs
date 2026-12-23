use std::io;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, RawHandle};
use std::path::PathBuf;
use std::ptr;

use crate::core::command::Command;
use crate::core::error::KafheResult;
use crate::core::ports::{DaemonListener, IpcStream, IpcTransport};

const PIPE_BUFFER_SIZE: u32 = 4096;

const GENERIC_READ: u32 = 0x80000000;
const GENERIC_WRITE: u32 = 0x40000000;
const OPEN_EXISTING: u32 = 3;
const FILE_FLAG_OVERLAPPED: u32 = 0x40000000;
const PIPE_ACCESS_DUPLEX: u32 = 0x00000003;
const PIPE_TYPE_MESSAGE: u32 = 0x00000004;
const PIPE_READMODE_MESSAGE: u32 = 0x00000002;
const PIPE_WAIT: u32 = 0x00000000;
const ERROR_PIPE_BUSY: u32 = 231;
const INVALID_HANDLE_VALUE: RawHandle = -1isize as RawHandle;

#[link(name = "kernel32", kind = "dylib")]
unsafe extern "system" {
    fn CreateNamedPipeW(
        name: *const u16,
        open_mode: u32,
        pipe_mode: u32,
        max_instances: u32,
        out_buffer_size: u32,
        in_buffer_size: u32,
        default_timeout: u32,
        security_attributes: *mut u8,
    ) -> RawHandle;
    fn ConnectNamedPipe(handle: RawHandle, overlapped: *mut u8) -> i32;
    fn CreateFileW(
        name: *const u16,
        desired_access: u32,
        share_mode: u32,
        security_attributes: *mut u8,
        creation_disposition: u32,
        flags_and_attributes: u32,
        template_file: RawHandle,
    ) -> RawHandle;
    fn CloseHandle(handle: RawHandle) -> i32;
    fn ReadFile(
        handle: RawHandle,
        buffer: *mut u8,
        n_bytes: u32,
        n_read: *mut u32,
        overlapped: *mut u8,
    ) -> i32;
    fn WriteFile(
        handle: RawHandle,
        buffer: *const u8,
        n_bytes: u32,
        n_written: *mut u32,
        overlapped: *mut u8,
    ) -> i32;
    fn GetLastError() -> u32;
    fn DisconnectNamedPipe(handle: RawHandle) -> i32;
}

/// Transporte IPC cliente para Windows (named pipe).
pub struct NamedPipeIpc {
    pipe_name: PathBuf,
}

impl NamedPipeIpc {
    pub fn new(pipe_name: impl Into<PathBuf>) -> Self {
        Self {
            pipe_name: pipe_name.into(),
        }
    }
}

#[async_trait::async_trait]
impl IpcTransport for NamedPipeIpc {
    async fn send(&self, cmd: &Command) -> KafheResult<String> {
        let wide: Vec<u16> = self
            .pipe_name
            .as_os_str()
            .encode_wide()
            .chain(Some(0))
            .collect();
        let handle = unsafe {
            CreateFileW(
                wide.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                0,
                ptr::null_mut(),
                OPEN_EXISTING,
                0,
                INVALID_HANDLE_VALUE,
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            return Err(crate::core::error::KafheError::IpcNotRunning);
        }

        let msg = format!("{cmd}\n");
        let bytes = msg.as_bytes();
        let mut written: u32 = 0;
        let ok = unsafe {
            WriteFile(
                handle,
                bytes.as_ptr(),
                bytes.len() as u32,
                &mut written,
                ptr::null_mut(),
            )
        };
        if ok == 0 {
            unsafe { CloseHandle(handle) };
            return Err(crate::core::error::KafheError::Io(
                io::Error::last_os_error(),
            ));
        }

        let mut buf = [0u8; PIPE_BUFFER_SIZE as usize];
        let mut read: u32 = 0;
        let ok = unsafe {
            ReadFile(
                handle,
                buf.as_mut_ptr(),
                PIPE_BUFFER_SIZE,
                &mut read,
                ptr::null_mut(),
            )
        };
        unsafe { CloseHandle(handle) };
        if ok == 0 {
            return Err(crate::core::error::KafheError::Io(
                io::Error::last_os_error(),
            ));
        }

        Ok(String::from_utf8_lossy(&buf[..read as usize])
            .trim()
            .to_string())
    }
}

/// Servidor de escucha de IPC para Windows (named pipe).
pub struct NamedPipeListener {
    pipe_name: PathBuf,
}

impl NamedPipeListener {
    pub fn new(pipe_name: impl Into<PathBuf>) -> Self {
        Self {
            pipe_name: pipe_name.into(),
        }
    }
}

#[async_trait::async_trait]
impl DaemonListener for NamedPipeListener {
    async fn accept(&mut self) -> KafheResult<Box<dyn IpcStream>> {
        let wide: Vec<u16> = self
            .pipe_name
            .as_os_str()
            .encode_wide()
            .chain(Some(0))
            .collect();
        let handle = unsafe {
            CreateNamedPipeW(
                wide.as_ptr(),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED,
                PIPE_TYPE_MESSAGE | PIPE_READMODE_MESSAGE | PIPE_WAIT,
                1,
                PIPE_BUFFER_SIZE,
                PIPE_BUFFER_SIZE,
                0,
                ptr::null_mut(),
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            return Err(crate::core::error::KafheError::IpcConnect(
                self.pipe_name.to_string_lossy().into_owned(),
            ));
        }

        let connected = unsafe { ConnectNamedPipe(handle, ptr::null_mut()) };
        if connected == 0 {
            let err = unsafe { GetLastError() };
            if err != ERROR_PIPE_BUSY {
                unsafe { CloseHandle(handle) };
                return Err(crate::core::error::KafheError::Io(
                    io::Error::last_os_error(),
                ));
            }
        }

        Ok(Box::new(NamedPipeStream { handle }))
    }
}

/// Flujo de IPC bidireccional sobre named pipe de Windows.
///
/// El handle se guarda como `RawHandle` (alias de `isize` en Windows), que es
/// `Send + Sync` porque es un tipo primitivo. El `Drop` cierra el handle una
/// sola vez, por lo que mover el struct entre hilos es seguro.
pub struct NamedPipeStream {
    handle: RawHandle,
}

unsafe impl Send for NamedPipeStream {}
unsafe impl Sync for NamedPipeStream {}

#[async_trait::async_trait]
impl IpcStream for NamedPipeStream {
    async fn write_all(&mut self, buf: &[u8]) -> KafheResult<()> {
        let mut written: u32 = 0;
        let ok = unsafe {
            WriteFile(
                self.handle,
                buf.as_ptr(),
                buf.len() as u32,
                &mut written,
                ptr::null_mut(),
            )
        };
        if ok == 0 || written != buf.len() as u32 {
            return Err(crate::core::error::KafheError::Io(
                io::Error::last_os_error(),
            ));
        }
        Ok(())
    }

    async fn read_line(&mut self, line: &mut String) -> KafheResult<()> {
        let mut buf = [0u8; PIPE_BUFFER_SIZE as usize];
        let mut read: u32 = 0;
        let ok = unsafe {
            ReadFile(
                self.handle,
                buf.as_mut_ptr(),
                PIPE_BUFFER_SIZE,
                &mut read,
                ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(crate::core::error::KafheError::Io(
                io::Error::last_os_error(),
            ));
        }
        *line = String::from_utf8_lossy(&buf[..read as usize])
            .trim()
            .to_string();
        Ok(())
    }
}

impl AsRawHandle for NamedPipeStream {
    fn as_raw_handle(&self) -> RawHandle {
        self.handle
    }
}

impl Drop for NamedPipeStream {
    fn drop(&mut self) {
        unsafe {
            DisconnectNamedPipe(self.handle);
            CloseHandle(self.handle);
        }
    }
}

impl Drop for NamedPipeListener {
    fn drop(&mut self) {
        // El handle se cierra en accept(); aquí no hay handle persistente.
    }
}

#[allow(dead_code)]
fn _ensure_i18n_used() {
    let _ = crate::i18n::messages().err_ipc_pipe_connect;
}
