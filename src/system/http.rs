use std::cell::RefCell;
use std::ffi::c_void;
use std::io::Write;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use windows_sys::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpCrackUrl, WinHttpOpen, WinHttpOpenRequest,
    WinHttpQueryHeaders, WinHttpQueryOption, WinHttpReadData, WinHttpReceiveResponse,
    WinHttpSendRequest, WinHttpSetOption, WinHttpSetTimeouts, URL_COMPONENTS,
    ERROR_WINHTTP_HEADER_NOT_FOUND, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE,
    WINHTTP_INTERNET_SCHEME_HTTPS,
    WINHTTP_QUERY_CACHE_CONTROL, WINHTTP_QUERY_AGE, WINHTTP_QUERY_FLAG_SYSTEMTIME, WINHTTP_QUERY_DATE,
    WINHTTP_OPTION_DECOMPRESSION, WINHTTP_OPTION_URL, WINHTTP_QUERY_CONTENT_LENGTH,
    WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_FLAG_NUMBER64, WINHTTP_QUERY_STATUS_CODE,
};

const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64)";
const MAX_TEXT_BYTES: usize = 16 * 1024 * 1024;
const CHUNK: usize = 64 * 1024;
const DECOMPRESSION_ALL: u32 = 3;

struct Handle(*mut c_void);

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                WinHttpCloseHandle(self.0);
            }
        }
    }
}

struct Request {
    request: Handle,
    _connection: Rc<Connection>,
    status: u32,
    deadline: Option<Instant>,
}

struct Connection {
    host: String,
    port: u16,
    connect: Handle,
    _session: Handle,
}

thread_local! {
    static CONNECTION: RefCell<Option<Rc<Connection>>> = const { RefCell::new(None) };
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HttpError {
    Offline,
    Timeout,
    Secure,
    Status(u32),
    Incomplete,
    Untrusted,
    TooLarge,
    Disk(String),
    Other(String),
}

impl std::fmt::Display for HttpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HttpError::Offline => f.write_str("connection failed"),
            HttpError::Timeout => f.write_str("timeout"),
            HttpError::Secure => f.write_str("secure connection failed"),
            HttpError::Status(code) => write!(f, "HTTP {code}"),
            HttpError::Incomplete => f.write_str("incomplete download"),
            HttpError::Untrusted => f.write_str("untrusted download source"),
            HttpError::TooLarge => f.write_str("HTTP response too large"),
            HttpError::Disk(detail) | HttpError::Other(detail) => f.write_str(detail),
        }
    }
}

impl From<HttpError> for String {
    fn from(error: HttpError) -> Self {
        error.to_string()
    }
}

fn last_error(context: &str) -> HttpError {
    let error = std::io::Error::last_os_error();
    match error.raw_os_error() {
        Some(12002) => HttpError::Timeout,
        Some(12007 | 12029 | 12030) => HttpError::Offline,
        Some(12157 | 12175) => HttpError::Secure,
        Some(code) => HttpError::Other(format!("{context}: WinHTTP {code}")),
        None => HttpError::Other(format!("{context}: {error}")),
    }
}

fn connect(host: &str, port: u16) -> Result<Rc<Connection>, HttpError> {
    CONNECTION.with(|cached| {
        if let Some(connection) = cached
            .borrow()
            .as_ref()
            .filter(|info| info.host == host && info.port == port)
        {
            return Ok(Rc::clone(connection));
        }
        let session = Handle(unsafe {
            WinHttpOpen(
                wide(USER_AGENT).as_ptr(),
                WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                std::ptr::null(),
                std::ptr::null(),
                0,
            )
        });
        if session.0.is_null() {
            return Err(last_error("WinHttpOpen"));
        }
        if unsafe { WinHttpSetTimeouts(session.0, 15_000, 15_000, 30_000, 30_000) } == 0 {
            return Err(last_error("WinHttpSetTimeouts"));
        }
        let handle = Handle(unsafe { WinHttpConnect(session.0, wide(host).as_ptr(), port, 0) });
        if handle.0.is_null() {
            return Err(last_error(host));
        }
        let connection = Rc::new(Connection {
            host: host.to_string(),
            port,
            connect: handle,
            _session: session,
        });
        cached.replace(Some(Rc::clone(&connection)));
        Ok(connection)
    })
}

fn remaining_ms(deadline: Instant, now: Instant) -> Result<i32, HttpError> {
    if now >= deadline {
        return Err(HttpError::Timeout);
    }
    Ok((deadline - now).as_millis().clamp(1, 30_000) as i32)
}

fn limit_request(request: &Handle, deadline: Option<Instant>) -> Result<(), HttpError> {
    if let Some(end) = deadline {
        let wait = remaining_ms(end, Instant::now())?;
        let connect = wait.min(15_000);
        if unsafe { WinHttpSetTimeouts(request.0, connect, connect, wait, wait) } == 0 {
            return Err(last_error("WinHttpSetTimeouts"));
        }
    }
    Ok(())
}

fn open(
    url: &str,
    method: &str,
    body: &[u8],
    headers: &str,
    deadline: Option<Instant>,
) -> Result<Request, HttpError> {
    let url_w: Vec<u16> = url.encode_utf16().collect();
    let mut parts: URL_COMPONENTS = unsafe { std::mem::zeroed() };
    parts.dwStructSize = std::mem::size_of::<URL_COMPONENTS>() as u32;
    parts.dwSchemeLength = u32::MAX;
    parts.dwHostNameLength = u32::MAX;
    parts.dwUrlPathLength = u32::MAX;
    parts.dwExtraInfoLength = u32::MAX;
    if unsafe { WinHttpCrackUrl(url_w.as_ptr(), url_w.len() as u32, 0, &mut parts) } == 0 {
        return Err(last_error(url));
    }
    let slice = |ptr: *mut u16, len: u32| -> String {
        if ptr.is_null() || len == 0 {
            String::new()
        } else {
            String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(ptr, len as usize) })
        }
    };
    let host = slice(parts.lpszHostName, parts.dwHostNameLength);
    let mut path = slice(parts.lpszUrlPath, parts.dwUrlPathLength);
    path.push_str(&slice(parts.lpszExtraInfo, parts.dwExtraInfoLength));
    if path.is_empty() {
        path.push('/');
    }
    let secure = parts.nScheme == WINHTTP_INTERNET_SCHEME_HTTPS;
    if !secure {
        return Err(HttpError::Untrusted);
    }

    let connection = connect(&host, parts.nPort)?;
    let method_w = wide(method);
    let path_w = wide(&path);
    let request = Handle(unsafe {
        WinHttpOpenRequest(
            connection.connect.0,
            method_w.as_ptr(),
            path_w.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        )
    });
    if request.0.is_null() {
        return Err(last_error(&host));
    }
    unsafe {
        WinHttpSetOption(
            request.0,
            WINHTTP_OPTION_DECOMPRESSION,
            &DECOMPRESSION_ALL as *const u32 as *const c_void,
            std::mem::size_of::<u32>() as u32,
        );
    }
    let headers_w: Vec<u16> = headers.encode_utf16().collect();
    limit_request(&request, deadline)?;
    let sent = unsafe {
        WinHttpSendRequest(
            request.0,
            if headers_w.is_empty() {
                std::ptr::null()
            } else {
                headers_w.as_ptr()
            },
            headers_w.len() as u32,
            if body.is_empty() {
                std::ptr::null()
            } else {
                body.as_ptr() as *const c_void
            },
            body.len() as u32,
            body.len() as u32,
            0,
        )
    };
    if sent == 0 {
        return Err(last_error(&host));
    }
    limit_request(&request, deadline)?;
    if unsafe { WinHttpReceiveResponse(request.0, std::ptr::null_mut()) } == 0 {
        return Err(last_error(&host));
    }
    let mut status: u32 = 0;
    let mut size = std::mem::size_of::<u32>() as u32;
    let queried = unsafe {
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            std::ptr::null(),
            &mut status as *mut u32 as *mut c_void,
            &mut size,
            std::ptr::null_mut(),
        )
    };
    if queried == 0 {
        return Err(last_error(&host));
    }
    Ok(Request {
        request,
        _connection: connection,
        status,
        deadline,
    })
}

fn content_length(request: &Request) -> Option<u64> {
    let mut value: u64 = 0;
    let mut size = std::mem::size_of::<u64>() as u32;
    let ok = unsafe {
        WinHttpQueryHeaders(
            request.request.0,
            WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER64,
            std::ptr::null(),
            &mut value as *mut u64 as *mut c_void,
            &mut size,
            std::ptr::null_mut(),
        )
    };
    if ok != 0 && value > 0 {
        Some(value)
    } else {
        None
    }
}

fn read_chunk(request: &Request, buffer: &mut [u8]) -> Result<usize, HttpError> {
    let mut read: u32 = 0;
    let ok = unsafe {
        WinHttpReadData(
            request.request.0,
            buffer.as_mut_ptr() as *mut c_void,
            buffer.len() as u32,
            &mut read,
        )
    };
    if ok == 0 {
        Err(last_error("WinHttpReadData"))
    } else {
        Ok(read as usize)
    }
}

fn read_text(request: Request) -> Result<String, HttpError> {
    if request.status != 200 {
        return Err(HttpError::Status(request.status));
    }
    let mut body: Vec<u8> = Vec::new();
    let mut buffer = vec![0u8; CHUNK];
    loop {
        limit_request(&request.request, request.deadline)?;
        let read = read_chunk(&request, &mut buffer)?;
        if read == 0 {
            break;
        }
        if body.len() + read > MAX_TEXT_BYTES {
            return Err(HttpError::TooLarge);
        }
        body.extend_from_slice(&buffer[..read]);
    }
    Ok(String::from_utf8_lossy(&body).into_owned())
}

fn seconds(value: &str) -> Option<u64> {
    if !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

fn cache_ttl(control: &str, age: u64) -> Duration {
    let mut max_age = None;
    let mut public = false;
    for item in control.split(',').map(|s| s.trim_matches([' ', '\t'])) {
        if item.eq_ignore_ascii_case("public") && !public {
            public = true;
        } else if let Some((name, value)) = item.split_once('=') {
            if !name.eq_ignore_ascii_case("max-age") || max_age.is_some() {
                return Duration::ZERO;
            }
            let Some(limit) = seconds(value) else {
                return Duration::ZERO;
            };
            max_age = Some(limit);
        } else {
            return Duration::ZERO;
        }
    }
    if public {
        Duration::from_secs(max_age.unwrap_or(0).min(600).saturating_sub(age))
    } else {
        Duration::ZERO
    }
}

fn cache_header(request: &Request, field: u32) -> Result<Option<String>, ()> {
    use windows_sys::Win32::Foundation::GetLastError;
    let mut buffer = [0u16; 256];
    let mut bytes = std::mem::size_of_val(&buffer) as u32;
    let mut index = 0;
    let ok = unsafe {
        WinHttpQueryHeaders(
            request.request.0,
            field,
            std::ptr::null(),
            buffer.as_mut_ptr().cast(),
            &mut bytes,
            &mut index,
        )
    };
    if ok == 0 {
        return if unsafe { GetLastError() } == ERROR_WINHTTP_HEADER_NOT_FOUND {
            Ok(None)
        } else {
            Err(())
        };
    }
    if bytes % 2 != 0 {
        return Err(());
    }
    let value = String::from_utf16(&buffer[..bytes as usize / 2]).map_err(|_| ())?;
    bytes = 0;
    let next = unsafe {
        WinHttpQueryHeaders(
            request.request.0,
            field,
            std::ptr::null(),
            std::ptr::null_mut(),
            &mut bytes,
            &mut index,
        )
    };
    if next != 0 || unsafe { GetLastError() } != ERROR_WINHTTP_HEADER_NOT_FOUND {
        return Err(());
    }
    Ok(Some(value))
}

fn freshness(request: &Request) -> Duration {
    use windows_sys::Win32::Foundation::{FILETIME, SYSTEMTIME};
    use windows_sys::Win32::System::SystemInformation::GetSystemTimeAsFileTime;
    use windows_sys::Win32::System::Time::SystemTimeToFileTime;
    let Ok(Some(control)) = cache_header(request, WINHTTP_QUERY_CACHE_CONTROL) else {
        return Duration::ZERO;
    };
    let age = match cache_header(request, WINHTTP_QUERY_AGE) {
        Ok(Some(value)) => seconds(&value).unwrap_or(u64::MAX),
        Ok(None) => 0,
        Err(()) => return Duration::ZERO,
    };
    let mut date: SYSTEMTIME = unsafe { std::mem::zeroed() };
    let mut size = std::mem::size_of::<SYSTEMTIME>() as u32;
    let mut server: FILETIME = unsafe { std::mem::zeroed() };
    let mut now: FILETIME = unsafe { std::mem::zeroed() };
    unsafe {
        if WinHttpQueryHeaders(request.request.0, WINHTTP_QUERY_DATE | WINHTTP_QUERY_FLAG_SYSTEMTIME,
            std::ptr::null(), std::ptr::addr_of_mut!(date).cast(), &mut size, std::ptr::null_mut()) == 0
            || SystemTimeToFileTime(&date, &mut server) == 0 {
            return Duration::ZERO;
        }
        GetSystemTimeAsFileTime(&mut now);
    }
    let ticks = |t: FILETIME| ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64;
    let elapsed = ticks(now).saturating_sub(ticks(server)).div_ceil(10_000_000);
    cache_ttl(&control, elapsed.max(age))
}

pub fn get_catalog_metadata(url: &str, deadline: Instant) -> Result<(String, Instant), HttpError> {
    let start = Instant::now();
    remaining_ms(deadline, start)?;
    let result = open(url, "GET", &[], "", Some(deadline)).and_then(|request| {
        let expires = start + freshness(&request);
        Ok((read_text(request)?, expires))
    });
    remaining_ms(deadline, Instant::now())?;
    result
}

pub fn get_text(url: &str) -> Result<String, HttpError> {
    read_text(open(url, "GET", &[], "", None)?)
}

pub fn post_form(url: &str, form: &str) -> Result<String, HttpError> {
    read_text(open(
        url,
        "POST",
        form.as_bytes(),
        "Content-Type: application/x-www-form-urlencoded\r\n",
        None,
    )?)
}

pub fn download(
    url: &str,
    target: &Path,
    progress: &mut dyn FnMut(u64, Option<u64>),
) -> Result<(), HttpError> {
    if !official_download(url) {
        return Err(HttpError::Untrusted);
    }
    let request = open(url, "GET", &[], "", None)?;
    if request.status != 200 {
        return Err(HttpError::Status(request.status));
    }
    let mut resolved = [0u16; 4096];
    let mut bytes = std::mem::size_of_val(&resolved) as u32;
    if unsafe {
        WinHttpQueryOption(
            request.request.0,
            WINHTTP_OPTION_URL,
            resolved.as_mut_ptr().cast(),
            &mut bytes,
        )
    } == 0
    {
        return Err(last_error("WinHttpQueryOption"));
    }
    let end = resolved
        .iter()
        .position(|unit| *unit == 0)
        .unwrap_or(resolved.len());
    let resolved = String::from_utf16_lossy(&resolved[..end]);
    if !official_download(&resolved) {
        return Err(HttpError::Untrusted);
    }
    let total = content_length(&request);
    let partial = target.with_extension("part");
    let mut file = std::fs::File::create_new(&partial)
        .map_err(|e| HttpError::Disk(e.to_string()))?;
    let mut buffer = vec![0u8; CHUNK];
    let mut done: u64 = 0;
    let outcome = loop {
        let read = match read_chunk(&request, &mut buffer) {
            Ok(read) => read,
            Err(err) => break Err(err),
        };
        if read == 0 {
            break match total {
                Some(expected) if expected != done => Err(HttpError::Incomplete),
                _ => Ok(()),
            };
        }
        if let Err(err) = file.write_all(&buffer[..read]) {
            break Err(HttpError::Disk(err.to_string()));
        }
        done += read as u64;
        progress(done, total);
    };
    drop(file);
    match outcome {
        Ok(()) => std::fs::rename(&partial, target)
            .map_err(|e| HttpError::Disk(e.to_string())),
        Err(err) => {
            let _ = std::fs::remove_file(&partial);
            Err(err)
        }
    }
}

fn official_download(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    let Some((host, _)) = lower
        .strip_prefix("https://")
        .and_then(|url| url.split_once('/'))
    else {
        return false;
    };
    host.bytes()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-'))
        && (matches!(host, "aka.ms" | "www.openal.org" | "openal.org")
            || [".microsoft.com", ".windowsupdate.com", ".nvidia.com"]
                .iter()
                .any(|suffix| host.ends_with(suffix)))
}

pub struct DownloadDirectory(PathBuf);

fn program_files() -> Result<PathBuf, String> {
    use windows_sys::Win32::System::Com::CoTaskMemFree;
    use windows_sys::Win32::UI::Shell::{FOLDERID_ProgramFiles, SHGetKnownFolderPath};
    let mut path = std::ptr::null_mut();
    let result =
        unsafe { SHGetKnownFolderPath(&FOLDERID_ProgramFiles, 0, std::ptr::null_mut(), &mut path) };
    if result < 0 || path.is_null() {
        return Err(format!("Program Files: {result:#010X}"));
    }
    Ok(unsafe {
        let mut length = 0;
        while *path.add(length) != 0 {
            length += 1;
        }
        let folder = std::ffi::OsString::from_wide(std::slice::from_raw_parts(path, length));
        CoTaskMemFree(path.cast());
        PathBuf::from(folder)
    })
}

fn process_alive(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, STILL_ACTIVE};
    use windows_sys::Win32::System::Threading::{
        GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        return false;
    }
    let mut code = 0u32;
    let alive = unsafe { GetExitCodeProcess(handle, &mut code) } != 0 && code == STILL_ACTIVE as u32;
    unsafe {
        CloseHandle(handle);
    }
    alive
}

impl DownloadDirectory {
    pub fn remove_stale() {
        if let Ok(base) = program_files() {
            Self::remove_stale_in(&base, &[]);
        }
    }

    pub fn remove_stale_in(base: &Path, keep: &[PathBuf]) {
        let Ok(entries) = std::fs::read_dir(base) else {
            return;
        };
        let own = std::process::id();
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let Some(pid) = name
                .strip_prefix("Overload-")
                .and_then(|rest| rest.split('-').next())
                .and_then(|pid| pid.parse::<u32>().ok())
            else {
                continue;
            };
            if pid != own
                && !process_alive(pid)
                && entry.path().is_dir()
                && !keep.iter().any(|path| path.starts_with(entry.path()))
            {
                let _ = std::fs::remove_dir_all(entry.path());
            }
        }
    }

    pub fn new() -> Result<Self, String> {
        Self::new_in(&program_files()?)
    }

    pub fn new_in(base: &Path) -> Result<Self, String> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        std::fs::create_dir_all(base).map_err(|err| err.to_string())?;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|err| err.to_string())?;
        let directory = base.join(format!(
            "Overload-{}-{}-{}",
            std::process::id(),
            now.as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&directory).map_err(|err| err.to_string())?;
        Ok(Self(directory))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn persist(self) {
        let _ = std::mem::ManuallyDrop::new(self);
    }
}

impl Drop for DownloadDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn verify_installer(path: &Path) -> Result<(), String> {
    use windows_sys::Win32::Security::WinTrust::{
        WinVerifyTrustEx, WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_FILE_INFO,
        WTD_CHOICE_FILE, WTD_UI_NONE,
    };
    let filename: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut file = WINTRUST_FILE_INFO {
        cbStruct: std::mem::size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: filename.as_ptr(),
        hFile: std::ptr::null_mut(),
        pgKnownSubject: std::ptr::null_mut(),
    };
    let mut data: WINTRUST_DATA = unsafe { std::mem::zeroed() };
    data.cbStruct = std::mem::size_of::<WINTRUST_DATA>() as u32;
    data.dwUIChoice = WTD_UI_NONE;
    data.dwUnionChoice = WTD_CHOICE_FILE;
    data.Anonymous.pFile = &mut file;
    let status = unsafe {
        WinVerifyTrustEx(
            std::ptr::null_mut(),
            &mut { WINTRUST_ACTION_GENERIC_VERIFY_V2 },
            &mut data,
        )
    };
    if status == 0 {
        Ok(())
    } else {
        Err(format!("{}: Authenticode {status:#010X}", path.display()))
    }
}

struct HashHandle(*mut c_void);

impl Drop for HashHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                windows_sys::Win32::Security::Cryptography::BCryptDestroyHash(self.0);
            }
        }
    }
}

pub enum DigestError {
    Read(std::io::Error),
    Crypto(String),
}

pub fn file_digest_base64(path: &Path, sha256: bool) -> Result<String, DigestError> {
    use std::io::Read;
    use windows_sys::Win32::Security::Cryptography::{
        BCryptCreateHash, BCryptFinishHash, BCryptHashData, BCRYPT_SHA1_ALG_HANDLE,
        BCRYPT_SHA256_ALG_HANDLE,
    };
    let (algorithm, size) = if sha256 {
        (BCRYPT_SHA256_ALG_HANDLE, 32)
    } else {
        (BCRYPT_SHA1_ALG_HANDLE, 20)
    };
    let mut handle = HashHandle(std::ptr::null_mut());
    let status = unsafe {
        BCryptCreateHash(
            algorithm,
            &mut handle.0,
            std::ptr::null_mut(),
            0,
            std::ptr::null(),
            0,
            0,
        )
    };
    if status != 0 || handle.0.is_null() {
        return Err(DigestError::Crypto(format!("BCryptCreateHash {status:#010X}")));
    }
    let mut file = std::fs::File::open(path).map_err(DigestError::Read)?;
    let mut buffer = vec![0u8; CHUNK];
    loop {
        let read = file.read(&mut buffer).map_err(DigestError::Read)?;
        if read == 0 {
            break;
        }
        let status = unsafe { BCryptHashData(handle.0, buffer.as_ptr(), read as u32, 0) };
        if status != 0 {
            return Err(DigestError::Crypto(format!("BCryptHashData {status:#010X}")));
        }
    }
    let mut digest = vec![0u8; size];
    let status = unsafe { BCryptFinishHash(handle.0, digest.as_mut_ptr(), size as u32, 0) };
    if status != 0 {
        return Err(DigestError::Crypto(format!("BCryptFinishHash {status:#010X}")));
    }
    Ok(base64(&digest))
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for (i, shift) in [18u32, 12, 6, 0].into_iter().enumerate() {
            if i <= chunk.len() {
                out.push(ALPHABET[((n >> shift) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

pub fn url_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 3);
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{:02X}", byte)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_timeout_never_becomes_infinite_or_exceeds_the_default() {
        let now = Instant::now();
        let end = now + Duration::from_secs(61);
        assert_eq!(remaining_ms(end, now), Ok(30_000));
        assert_eq!(remaining_ms(end, end - Duration::from_millis(125)), Ok(125));
        assert_eq!(remaining_ms(end, end - Duration::from_micros(100)), Ok(1));
        assert_eq!(remaining_ms(end, end), Err(HttpError::Timeout));
        assert_eq!(remaining_ms(now, end), Err(HttpError::Timeout));
        assert_eq!(get_catalog_metadata("", now), Err(HttpError::Timeout));
    }

    #[test]
    fn only_explicitly_fresh_public_responses_are_reused() {
        assert_eq!(cache_ttl("public, max-age=600", 17), Duration::from_secs(583));
        assert_eq!(cache_ttl("MAX-AGE=2000, Public", 0), Duration::from_secs(600));
        for control in ["", "max-age=60", "public, max-age=10", "public, max-age=abc",
            "public, max-age=600, private", "public, no-cache, max-age=60",
            "no-store, public, max-age=80", "public, max-age=100, max-age=200",
            "public, max-age=600, no-store", "public, max-age=600, no-cache=\"X-Test\"",
            "public, public, max-age=600", "public=private, max-age=600",
            "public, max-age=+90", "public, max-age=600,",
            "public, max-age=600, private=\"X-Test\"", "public, max-age=18446744073709551616"] {
            assert_eq!(cache_ttl(control, 10), Duration::ZERO);
        }
        assert_eq!(cache_ttl("public, max-age=60", u64::MAX), Duration::ZERO);
    }
}
