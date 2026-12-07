// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
use crate::{Request, Response};
use serde::{Serialize, de::DeserializeOwned};
use std::{
    ffi::OsString,
    io,
    os::windows::{ffi::OsStringExt, io::AsRawHandle},
    path::{Path, PathBuf},
    time::Duration,
};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
    net::windows::named_pipe::{ClientOptions, NamedPipeClient, NamedPipeServer, ServerOptions},
};
use windows::{
    Win32::{
        Foundation::{CloseHandle, HANDLE, HLOCAL, LocalFree},
        Security::{
            Authorization::{
                ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
            },
            GetTokenInformation, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES, TOKEN_QUERY,
            TOKEN_USER, TokenUser,
        },
        System::{
            Pipes::{GetNamedPipeClientSessionId, GetNamedPipeServerProcessId},
            RemoteDesktop::ProcessIdToSessionId,
            Threading::{
                GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_NAME_WIN32,
                PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
            },
        },
    },
    core::{HSTRING, PWSTR},
};

const MAX_REQUEST: usize = 8 * 1024;
const MAX_RESPONSE: usize = 1024 * 1024;
const RESPONSE_RECEIVED: u8 = 6;

struct OwnedHandle(HANDLE);
impl Drop for OwnedHandle {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

struct LocalAllocation(HLOCAL);
impl Drop for LocalAllocation {
    fn drop(&mut self) {
        unsafe {
            LocalFree(Some(self.0));
        }
    }
}

fn win(error: windows::core::Error) -> io::Error {
    io::Error::from_raw_os_error(error.code().0 & 0xffff)
}

fn user_sid(process: HANDLE) -> io::Result<String> {
    let mut token = HANDLE::default();
    unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) }.map_err(win)?;
    let token = OwnedHandle(token);
    let mut length = 0;
    let _ = unsafe { GetTokenInformation(token.0, TokenUser, None, 0, &mut length) };
    if length < size_of::<TOKEN_USER>() as u32 {
        return Err(io::Error::other("Invalid token size"));
    }
    let mut buffer = vec![0usize; (length as usize).div_ceil(size_of::<usize>())];
    unsafe {
        GetTokenInformation(
            token.0,
            TokenUser,
            Some(buffer.as_mut_ptr().cast()),
            length,
            &mut length,
        )
    }
    .map_err(win)?;
    let user = unsafe { &*buffer.as_ptr().cast::<TOKEN_USER>() };
    let mut text = PWSTR::null();
    unsafe { ConvertSidToStringSidW(user.User.Sid, &mut text) }.map_err(win)?;
    let _allocation = LocalAllocation(HLOCAL(text.0.cast()));
    unsafe { text.to_string() }.map_err(io::Error::other)
}

fn session_id(pid: u32) -> io::Result<u32> {
    let mut session = 0;
    unsafe { ProcessIdToSessionId(pid, &mut session) }.map_err(win)?;
    Ok(session)
}

#[derive(Clone)]
pub struct Endpoint {
    name: String,
    sid: String,
    session: u32,
}

impl Endpoint {
    pub fn current() -> io::Result<Self> {
        let sid = user_sid(unsafe { GetCurrentProcess() })?;
        let session = session_id(std::process::id())?;
        Ok(Self {
            name: format!(r"\\.\pipe\MultiHear.v1.{sid}.{session}"),
            sid,
            session,
        })
    }

    pub fn listen(&self, first: bool) -> io::Result<NamedPipeServer> {
        // Explicit owner and protected DACL restrict access to this Windows user.
        let sddl = HSTRING::from(format!("O:{}D:P(A;;GA;;;{})", self.sid, self.sid));
        let mut descriptor = PSECURITY_DESCRIPTOR::default();
        unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(&sddl, 1, &mut descriptor, None)
        }
        .map_err(win)?;
        let _allocation = LocalAllocation(HLOCAL(descriptor.0));
        let mut attributes = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor.0,
            bInheritHandle: false.into(),
        };
        unsafe {
            ServerOptions::new()
                .first_pipe_instance(first)
                .reject_remote_clients(true)
                .create_with_security_attributes_raw(&self.name, (&raw mut attributes).cast())
        }
    }

    pub fn check_client_session(&self, pipe: &NamedPipeServer) -> io::Result<()> {
        let mut session = 0;
        unsafe { GetNamedPipeClientSessionId(HANDLE(pipe.as_raw_handle()), &mut session) }
            .map_err(win)?;
        if session == self.session {
            Ok(())
        } else {
            Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Client belongs to another session",
            ))
        }
    }

    fn connect(&self, owner_path: Option<&Path>) -> io::Result<Option<NamedPipeClient>> {
        // Identification-level SQOS prevents a pipe server from acting as the client.
        let pipe = ClientOptions::new()
            .security_qos_flags(0x0001_0000)
            .open(&self.name)?;
        let mut pid = 0;
        unsafe { GetNamedPipeServerProcessId(HANDLE(pipe.as_raw_handle()), &mut pid) }
            .map_err(win)?;
        let server = OwnedHandle(
            unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.map_err(win)?,
        );
        if session_id(pid)? != self.session || user_sid(server.0)? != self.sid {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Agent belongs to another user or session",
            ));
        }
        if let Some(owner_path) = owner_path {
            let mut image = vec![0u16; 32768];
            let mut length = image.len() as u32;
            unsafe {
                QueryFullProcessImageNameW(
                    server.0,
                    PROCESS_NAME_WIN32,
                    PWSTR(image.as_mut_ptr()),
                    &mut length,
                )
            }
            .map_err(win)?;
            let path = PathBuf::from(OsString::from_wide(&image[..length as usize]));
            if path.canonicalize()? != owner_path {
                return Ok(None);
            }
        }
        Ok(Some(pipe))
    }

    pub async fn request(&self, request: &Request) -> io::Result<Response> {
        self.request_from(request, None)
            .await?
            .ok_or_else(|| io::Error::other("Agent executable did not match"))
    }

    pub async fn stop_installed_agent(&self, executable: &Path) -> io::Result<()> {
        let executable = executable.canonicalize()?;
        match self
            .request_from(&Request::Shutdown, Some(&executable))
            .await
        {
            Ok(None | Some(Response::Accepted)) => Ok(()),
            Ok(Some(_)) => Err(io::Error::other("Agent refused to shut down")),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        }
    }

    async fn request_from(
        &self,
        request: &Request,
        owner_path: Option<&Path>,
    ) -> io::Result<Option<Response>> {
        let timeout = if matches!(request, Request::Shutdown | Request::ShutdownIfIdle) {
            35
        } else {
            25
        };
        tokio::time::timeout(Duration::from_secs(timeout), async {
            let start = tokio::time::Instant::now();
            let mut connection = loop {
                match self.connect(owner_path) {
                    Ok(Some(connection)) => break connection,
                    Ok(None) => return Ok(None),
                    Err(error)
                        if error.raw_os_error() == Some(231)
                            && start.elapsed() < Duration::from_secs(2) =>
                    {
                        // The server rotates the listener after accepting a client.
                        // Wait for a slot before sending anything.
                        tokio::time::sleep(Duration::from_millis(12)).await;
                    }
                    Err(error) => return Err(error),
                }
            };
            write_frame(&mut connection, request, MAX_REQUEST).await?;
            let response = read_frame(&mut connection, MAX_RESPONSE).await?;
            // Older servers may already have closed. The response is usable either way.
            let _ = connection.write_u8(RESPONSE_RECEIVED).await;
            Ok(Some(response))
        })
        .await
        .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "Agent response timed out"))?
    }
}

pub async fn read_request(connection: &mut NamedPipeServer) -> io::Result<Request> {
    read_frame(connection, MAX_REQUEST).await
}

pub async fn write_response(
    connection: &mut NamedPipeServer,
    response: &Response,
) -> io::Result<()> {
    write_frame(connection, response, MAX_RESPONSE).await?;
    // Closing a server handle immediately can discard unread bytes on Windows.
    // Acknowledgement or EOF confirms the peer is done. Bound the wait for stalled clients.
    let _ = tokio::time::timeout(Duration::from_millis(750), connection.read_u8()).await;
    Ok(())
}

async fn read_frame<T: DeserializeOwned>(
    reader: &mut (impl AsyncRead + Unpin),
    max: usize,
) -> io::Result<T> {
    let length = reader.read_u32().await? as usize;
    if length == 0 || length > max {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid message length",
        ));
    }
    let mut payload = vec![0; length];
    reader.read_exact(&mut payload).await?;
    serde_json::from_slice(&payload).map_err(io::Error::other)
}

async fn write_frame(
    writer: &mut (impl AsyncWrite + Unpin),
    value: &impl Serialize,
    max: usize,
) -> io::Result<()> {
    let payload = serde_json::to_vec(value)?;
    if payload.len() > max {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Message too large",
        ));
    }
    writer.write_u32(payload.len() as u32).await?;
    writer.write_all(&payload).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn request_decoder_rejects_invalid_frames() {
        for length in [0u32, (MAX_REQUEST + 1) as u32, u32::MAX] {
            let header = length.to_be_bytes();
            let mut input = header.as_slice();
            let error = read_frame::<Request>(&mut input, MAX_REQUEST)
                .await
                .err()
                .unwrap();
            assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        }
        let truncated = [0, 0, 0, 2, b'{'];
        let error = read_frame::<Request>(&mut truncated.as_slice(), MAX_REQUEST)
            .await
            .err()
            .unwrap();
        assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
        let malformed = [0, 0, 0, 2, b'{', b'}'];
        assert!(
            read_frame::<Request>(&mut malformed.as_slice(), MAX_REQUEST)
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn client_refuses_an_unexpected_server_identity() {
        let mut endpoint = Endpoint::current().unwrap();
        endpoint
            .name
            .push_str(&format!(".identity-test.{}", std::process::id()));
        let _server = endpoint.listen(true).unwrap();
        endpoint.session ^= 1;
        let error = endpoint.connect(None).err().unwrap();
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
    }

    #[tokio::test]
    async fn user_pipe_resists_duplicate_owner_and_round_trips() {
        let mut endpoint = Endpoint::current().unwrap();
        endpoint
            .name
            .push_str(&format!(".test.{}", std::process::id()));
        let mut server = endpoint.listen(true).unwrap();
        assert!(endpoint.listen(true).is_err());
        let (sent, received) = tokio::join!(
            async {
                server.connect().await.unwrap();
                endpoint.check_client_session(&server).unwrap();
                assert!(matches!(
                    read_request(&mut server).await.unwrap(),
                    Request::Shutdown
                ));
                write_response(&mut server, &Response::Accepted)
                    .await
                    .unwrap();
            },
            endpoint.request(&Request::Shutdown)
        );
        let () = sent;
        assert!(matches!(received.unwrap(), Response::Accepted));
    }
}
