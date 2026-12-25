//! Windows 클립보드 감시 — `AddClipboardFormatListener` (T-14b).
//!
//! 외부 crate 없이 Win32를 `#[link]` + `extern`으로 직접 부른다(DR-8).
//!
//! ## 왜 전용 스레드인가
//!
//! `AddClipboardFormatListener`는 **창**에 붙고, 알림은 **그 창의 메시지 큐**로 온다.
//! UI 이벤트 루프에 얹으면 감시가 창 생명주기에 묶인다 — 설정 창을 닫으면 감시가 멎는다.
//! ★ 그래서 **메시지 전용 창**(`HWND_MESSAGE`)을 **자기 스레드**에 띄운다.
//! 그 창은 화면에 없고, 입력도 안 받고, 오직 `WM_CLIPBOARDUPDATE`만 받는다.
//!
//! ## ⚠️ 클립보드는 **한 번에 한 프로세스**만 연다
//!
//! `OpenClipboard`는 다른 앱이 잡고 있으면 실패한다. 복사 직후에는 **복사한 앱이 아직
//! 잡고 있는 일이 흔하다**. 실패를 그대로 흘리면 *"가끔 복사가 안 잡히는"* 유령 버그가 된다
//! → [`open_with_retry`]가 짧게 물러섰다 다시 시도한다.
//!
//! ## ⚠️ 핸들 포맷은 `GlobalLock`으로 읽으면 안 된다
//!
//! 대부분의 포맷은 `HGLOBAL`(메모리 블록)이지만 `CF_BITMAP`은 `HBITMAP`,
//! `CF_ENHMETAFILE`은 `HENHMETAFILE`, `CF_PALETTE`는 `HPALETTE`다.
//! 이것들에 `GlobalSize`를 부르면 **엉뚱한 값이 나오거나 죽는다**.
//! → [`is_handle_format`]으로 걸러 **이름만** 담는다(날바이트는 빈 벡터).
//! 분류는 이름만 보므로([`nclip_core::capture`]) 종류 판정에는 지장이 없다.

// ★ Win32 타입 이름은 **원문 그대로** 둔다(`HWND`·`LPARAM`…).
// 러스트 관례로 고쳐 쓰면(`Hwnd`) MSDN 문서와 대조가 어려워지고, 시그니처를
// 눈으로 검증하기가 나빠진다. FFI 선언부에 한해 린트를 끈다.
#![allow(clippy::upper_case_acronyms)]

use nclip_core::{ClipSnapshot, RawRep, WatchError};
use std::sync::mpsc;

// ★ 겹치는 Win32 선언은 [`crate::win32`] **한 곳에만** 둔다 — 다른 시그니처로
// 두 번 선언하면 `clashing_extern_declarations`(우리 설정에서 오류)다.
use crate::win32::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, GetModuleHandleW,
    RegisterClassW, HANDLE, HWND, LPARAM, LRESULT, MSG, WNDCLASSW, WPARAM,
};

/// 변화가 있을 때 부를 것 — 스레드를 건너가므로 `Send`.
pub type Sink = Box<dyn Fn(ClipSnapshot) + Send>;

// ───────────────────────────── Win32 선언(이 모듈 전용)

const WM_CLIPBOARDUPDATE: u32 = 0x031D;
const WM_TIMER: u32 = 0x0113;
const WM_DESTROY: u32 = 0x0002;
/// 메시지 전용 창의 부모 — 화면에 뜨지 않는다.
const HWND_MESSAGE: HWND = -3;

/// 읽기 실패 재시도 타이머(§감시 루프). id는 이 창에서만 유일하면 된다.
const RETRY_TIMER_ID: usize = 1;
/// 재시도 간격 — 복사한 앱이 클립보드를 놓기를 기다리는 시간.
const RETRY_MS: u32 = 200;
/// ★ 재시도 횟수 상한 — 합쳐 약 3초. 그 뒤에도 못 열면 그 변화는 포기한다.
const RETRY_MAX: u32 = 15;

/// ★ **유실 안전망 하트비트** — `WM_CLIPBOARDUPDATE`가 **안 오는 일이 실제로 있다**
/// (08-27 실기: 탐색기 복사가 간헐적으로 유실 — 같은 절차가 잡히기도 안 잡히기도 했다).
///
/// 2초마다 `GetClipboardSequenceNumber`(클립보드를 **열지 않는** 시스템 호출 하나)만 비교하고,
/// 마지막으로 처리한 번호와 다를 때만 실제로 읽는다 — 유휴 비용은 2초당 호출 1회다(DR-9).
const POLL_TIMER_ID: usize = 2;
/// 하트비트 간격.
const POLL_MS: u32 = 2000;

/// ★ 양보 타이머(12-25) — 남의 복사 통지를 받으면 이만큼 기다렸다 읽는다(`wnd_proc` 참조).
const YIELD_TIMER_ID: usize = 3;
/// 양보 시간 — 복사한 앱·원격 클립보드 중계·붙여넣을 앱이 먼저 열고 닫기에 충분하고,
/// 사람이 복사 직후 팝업을 여는 것보다는 짧다.
const YIELD_MS: u32 = 100;

/// 창 없음 / 실패를 뜻하는 핸들 값.
const NULL_HANDLE: HANDLE = 0;

#[link(name = "user32")]
extern "system" {
    fn AddClipboardFormatListener(hwnd: HWND) -> i32;
    fn OpenClipboard(hwnd: HWND) -> i32;
    fn CloseClipboard() -> i32;
    fn EnumClipboardFormats(format: u32) -> u32;
    fn GetClipboardData(format: u32) -> HANDLE;
    fn GetClipboardFormatNameW(format: u32, buf: *mut u16, cch: i32) -> i32;
    fn RegisterClipboardFormatW(name: *const u16) -> u32;
    fn GetClipboardSequenceNumber() -> u32;
    fn GetClipboardOwner() -> HWND;
    fn GetWindowThreadProcessId(hwnd: HWND, pid: *mut u32) -> u32;
    fn IsClipboardFormatAvailable(format: u32) -> i32;
    fn SetTimer(hwnd: HWND, id: usize, elapse_ms: u32, callback: isize) -> usize;
    fn KillTimer(hwnd: HWND, id: usize) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn GetEnhMetaFileBits(hemf: HANDLE, cb: u32, buf: *mut u8) -> u32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GlobalLock(h: HANDLE) -> *mut core::ffi::c_void;
    fn GlobalUnlock(h: HANDLE) -> i32;
    fn GlobalSize(h: HANDLE) -> usize;
    fn Sleep(ms: u32);
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> HANDLE;
    fn CloseHandle(h: HANDLE) -> i32;
    fn QueryFullProcessImageNameW(h: HANDLE, flags: u32, buf: *mut u16, size: *mut u32) -> i32;
}

/// `PROCESS_QUERY_LIMITED_INFORMATION` — 이름만 알면 되므로 **가장 약한 권한**.
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

// ───────────────────────────── 표준 포맷 이름표

/// 번호로 오는 표준 포맷의 **이름**([docs/12 §2](../../../docs/12-clipboard-formats.md)).
///
/// `GetClipboardFormatNameW`는 **등록 포맷에만** 이름을 준다 — 표준 번호는 빈 문자열이다.
/// 이름이 없으면 분류가 전부 "벤더"가 되므로 여기서 채운다.
fn standard_name(fmt: u32) -> Option<&'static str> {
    Some(match fmt {
        1 => "CF_TEXT",
        2 => "CF_BITMAP",
        3 => "CF_METAFILEPICT",
        4 => "CF_SYLK",
        5 => "CF_DIF",
        6 => "CF_TIFF",
        7 => "CF_OEMTEXT",
        8 => "CF_DIB",
        9 => "CF_PALETTE",
        10 => "CF_PENDATA",
        11 => "CF_RIFF",
        12 => "CF_WAVE",
        13 => "CF_UNICODETEXT",
        14 => "CF_ENHMETAFILE",
        15 => "CF_HDROP",
        16 => "CF_LOCALE",
        17 => "CF_DIBV5",
        _ => return None,
    })
}

/// ⚠️ `HGLOBAL`이 **아닌** 포맷 — `GlobalLock`/`GlobalSize`를 부르면 안 된다.
fn is_handle_format(fmt: u32) -> bool {
    matches!(fmt, 2 | 3 | 9 | 14) // CF_BITMAP · CF_METAFILEPICT · CF_PALETTE · CF_ENHMETAFILE
}

// ───────────────────────────── 문자열 도우미

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

// ───────────────────────────── 민감 표식

/// ★ 이 표식이 하나라도 있으면 **저장하지 않는다**(FR-S-1 · fail-closed).
///
/// | 표식 | 누가 쓰나 |
/// |---|---|
/// | `ExcludeClipboardContentFromMonitorProcessing` | 비밀번호 관리자 — *"감시 도구는 손대지 마"* |
/// | `CanIncludeInClipboardHistory` = 0 | Windows 클립보드 기록에서 제외 |
/// | `CanUploadToCloudClipboard` = 0 | 클라우드 동기화에서 제외 |
///
/// ⚠️ 앞의 것은 **존재만으로** 금지, 뒤의 둘은 **값이 0일 때** 금지다.
/// 값을 안 읽고 존재만 보면 *"기록해도 된다(=1)"* 를 금지로 잘못 읽는다.
fn read_concealed() -> bool {
    const EXCLUDE: &str = "ExcludeClipboardContentFromMonitorProcessing";
    const HISTORY: &str = "CanIncludeInClipboardHistory";
    const CLOUD: &str = "CanUploadToCloudClipboard";

    // SAFETY: 클립보드는 이미 열려 있다(호출자 계약). 포맷 등록은 부작용이 없다.
    unsafe {
        let ex = RegisterClipboardFormatW(wide(EXCLUDE).as_ptr());
        if ex != 0 && IsClipboardFormatAvailable(ex) != 0 {
            return true;
        }
        for name in [HISTORY, CLOUD] {
            let f = RegisterClipboardFormatW(wide(name).as_ptr());
            if f == 0 || IsClipboardFormatAvailable(f) == 0 {
                continue;
            }
            // DWORD 하나가 담겨 온다 — 0이면 "하지 마".
            if let Some(bytes) = read_hglobal(f) {
                if bytes.len() >= 4
                    && u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) == 0
                {
                    return true;
                }
            }
        }
    }
    false
}

// ───────────────────────────── 읽기

/// 1단 읽기용 — 이름과 크기만(T-81). [`nclip_core::capture::RepInfo`]로 상한 판정에 들어간다.
struct SizeOnly {
    name: String,
    bytes: u64,
}

impl nclip_core::capture::RepInfo for SizeOnly {
    fn format(&self) -> &str {
        &self.name
    }
    fn bytes(&self) -> u64 {
        self.bytes
    }
}

impl nclip_core::capture::RepInfo for &SizeOnly {
    fn format(&self) -> &str {
        &self.name
    }
    fn bytes(&self) -> u64 {
        self.bytes
    }
}

/// 포맷 하나를 **한 번만** 청해 핸들과 바이트 크기를 얻는다 — 복사 없이(HGLOBAL = `GlobalSize` ·
/// EMF = 바이트 수 조회 · 핸들 포맷 = 청하지 않음).
///
/// ★ 핸들을 돌려주는 이유(12-25): `GetClipboardData`는 지연 렌더링을 일으킨다 — 원격 데스크톱의
/// 클립보드(rdpclip)에서는 그 한 번이 원격 채널 왕복이다. 종전에는 크기를 묻는 데 한 번, 바이트를
/// 읽는 데 또 한 번 청했다. 핸들은 클립보드를 닫을 때까지 유효하므로 받은 것을 그대로 읽는다.
///
/// # Safety
/// 클립보드가 열려 있어야 한다.
unsafe fn probe_format(fmt: u32) -> (HANDLE, u64) {
    unsafe {
        if fmt == 14 {
            let h = GetClipboardData(14);
            if h == NULL_HANDLE {
                return (NULL_HANDLE, 0);
            }
            return (
                h,
                u64::from(GetEnhMetaFileBits(h, 0, core::ptr::null_mut())),
            );
        }
        if is_handle_format(fmt) {
            return (NULL_HANDLE, 0);
        }
        let h = GetClipboardData(fmt);
        if h == NULL_HANDLE {
            return (NULL_HANDLE, 0);
        }
        (h, GlobalSize(h) as u64)
    }
}

/// `HGLOBAL` 포맷의 날바이트. 실패하면 `None`(빈 벡터와 구분한다).
///
/// # Safety
/// 클립보드가 열려 있어야 한다.
unsafe fn read_hglobal(fmt: u32) -> Option<Vec<u8>> {
    unsafe { hglobal_bytes(GetClipboardData(fmt)) }
}

/// 이미 받은 `HGLOBAL` 핸들의 날바이트([`probe_format`]이 준 것 — 다시 청하지 않는다).
///
/// # Safety
/// 클립보드가 열려 있고 `h`가 이번 열기에서 받은 HGLOBAL이어야 한다.
unsafe fn hglobal_bytes(h: HANDLE) -> Option<Vec<u8>> {
    unsafe {
        if h == NULL_HANDLE {
            return None;
        }
        let size = GlobalSize(h);
        if size == 0 {
            return Some(Vec::new());
        }
        let p = GlobalLock(h);
        if p.is_null() {
            return None;
        }
        let out = core::slice::from_raw_parts(p.cast::<u8>(), size).to_vec();
        GlobalUnlock(h);
        Some(out)
    }
}

/// `CF_ENHMETAFILE` 실바이트 — 핸들 포맷이지만 EMF는 바이트를 뽑을 수 있다
/// (09-02 — PPT 글상자 렌더 미리보기의 재료 · GDI가 그린다).
///
/// # Safety
/// 클립보드가 열려 있고 `h`가 이번 열기에서 받은 `CF_ENHMETAFILE` 핸들이어야 한다.
unsafe fn emf_bytes(h: HANDLE) -> Option<Vec<u8>> {
    /// 상한 — 슬라이드 통째 복사도 넘지 않는 넓은 값(초과 = 손상 취급).
    const EMF_MAX: u32 = 16 * 1024 * 1024;
    unsafe {
        if h == NULL_HANDLE {
            return None;
        }
        let n = GetEnhMetaFileBits(h, 0, core::ptr::null_mut());
        if n == 0 || n > EMF_MAX {
            return None;
        }
        let mut buf = vec![0u8; n as usize];
        (GetEnhMetaFileBits(h, n, buf.as_mut_ptr()) == n).then_some(buf)
    }
}

/// 클립보드를 연다 — ★ **다른 앱이 잡고 있으면 짧게 물러섰다 다시 시도**한다.
///
/// 복사 직후에는 복사한 앱이 아직 쥐고 있는 일이 흔하다. 한 번 실패하고 포기하면
/// *"가끔 복사가 안 잡힌다"* 가 된다.
fn open_with_retry() -> bool {
    for attempt in 0..10 {
        // SAFETY: 인자 없는 단순 호출.
        if unsafe { OpenClipboard(NULL_HANDLE) } != 0 {
            return true;
        }
        // 5·10·15… ms — 합쳐도 275ms를 넘지 않는다(팝업 예산 밖의 백그라운드 작업).
        unsafe { Sleep(5 * (attempt + 1)) };
    }
    false
}

/// 클립보드 주인 프로세스의 **실행 파일 이름**(확장자 뺀 것). 실패하면 `None`.
fn owner_app() -> Option<String> {
    // SAFETY: 실패는 전부 널/0으로 돌아오고 그때마다 빠져나간다.
    unsafe {
        let hwnd = GetClipboardOwner();
        if hwnd == NULL_HANDLE {
            return None;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return None;
        }
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h == NULL_HANDLE {
            return None;
        }
        let mut buf = [0u16; 260];
        let mut len: u32 = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(h);
        if ok == 0 {
            return None;
        }
        let path = from_wide(&buf[..len as usize]);
        // 경로 전체가 아니라 **앱 이름만** — 목록 배지에 경로를 띄우면 길고 사생활이다.
        let name = path.rsplit(['\\', '/']).next()?;
        Some(
            name.trim_end_matches(".exe")
                .trim_end_matches(".EXE")
                .to_string(),
        )
    }
}

/// 지금 클립보드를 한 벌 읽는다. 열지 못하면 `None`.
///
/// ★ **`WM_CLIPBOARDUPDATE` 없이도 부를 수 있다** — 첫 실행 때 이미 있던 내용을 담거나,
/// 진단(`spike-watch`)에서 한 번만 볼 때 쓴다.
#[must_use]
pub fn read_snapshot() -> Option<ClipSnapshot> {
    let t_open = std::time::Instant::now();
    if !open_with_retry() {
        return None;
    }
    let waited_ms = t_open.elapsed().as_millis();
    // ★ 쥔 시간을 잰다(12-25) — 여기서 닫기까지 다른 앱(원격 클립보드 중계 포함)은 클립보드를 못 연다.
    let t_hold = std::time::Instant::now();
    // 가장 오래 걸린 포맷(이름 · ms) — 지연 렌더링이 어디서 막히는지 로그로 보기 위한 것.
    let mut slowest: Option<(String, u128)> = None;
    // SAFETY: 위에서 열었고, 어떤 경로로 빠져나가든 아래에서 반드시 닫는다.
    let snap = unsafe {
        let concealed = read_concealed();
        // ★ 이름을 **먼저 전부** 모은다 — `GetClipboardData`는 지연 렌더링을 일으키므로
        //   무엇을 청할지는 표현 목록 전체를 보고 정한다([`nclip_core::capture::skip_render`]).
        let mut formats = Vec::new();
        let mut fmt = EnumClipboardFormats(0);
        while fmt != 0 {
            let name = standard_name(fmt).map_or_else(
                || {
                    let mut buf = [0u16; 256];
                    let n = GetClipboardFormatNameW(fmt, buf.as_mut_ptr(), buf.len() as i32);
                    if n > 0 {
                        from_wide(&buf[..n as usize])
                    } else {
                        // 이름을 못 얻는 등록 포맷 — 번호로라도 **구분은 되게** 남긴다.
                        format!("CF_{fmt}")
                    }
                },
                str::to_string,
            );
            formats.push((fmt, name));
            fmt = EnumClipboardFormats(fmt);
        }
        let names: Vec<&str> = formats.iter().map(|(_, n)| n.as_str()).collect();
        // ★ Excel 범위 주소(`Link` — 없으면 `ObjectLink`) — 주소 글자뿐이라 청해도 그리지 않는다.
        //   그림을 청할지 말지를 이것으로 정한다([`nclip_core::capture::cell_range_dims`]).
        let link: Option<Vec<u8>> = ["Link", "ObjectLink"].iter().find_map(|want| {
            let (id, _) = formats.iter().find(|(_, n)| n == want)?;
            read_hglobal(*id)
        });
        // ★ 1단 — **크기만** 묻는다(T-81 · 10-17): 전엔 모든 포맷을 통째로 복사한 뒤에야 상한을 볼 수 있었다 — Office
        //   한 번 복사(HTML·RTF·DIB·DIBV5·EMF·Embed Source…)는 수십~수백 MB라 그 복사 자체가 피크 메모리였다.
        //   HGLOBAL은 `GlobalSize` · EMF는 `GetEnhMetaFileBits(…, 0, null)` · 핸들 포맷은 0(안 읽는다).
        //   `GetClipboardData`는 지연 렌더링을 일으키지만 복사는 아니다(렌더 비용은 종전과 같다).
        //   ★ 포맷마다 **한 번만** 청한다(12-25) — 받은 핸들을 2단에서 그대로 읽는다([`probe_format`]).
        let mut plan: Vec<(u32, HANDLE, SizeOnly)> = Vec::new();
        // 건너뛴 `CF_DIBV5` — `CF_DIB`가 빈 것으로 오면 마저 청한다(아래).
        let mut v5_skipped: Option<(u32, String)> = None;
        for (i, (fmt, name)) in formats.iter().enumerate() {
            let fmt = *fmt;
            // ★ Excel 행·열 전체 복사 — 그림 표현을 청하면 Excel이 "그림이 너무 커서
            //   잘립니다"를 띄운다(10-04 실기). 상한 이내의 일반 범위에서 벡터 그림만 청한다.
            if nclip_core::capture::skip_render(&names, name, link.as_deref()) {
                diag(&format!(
                    "셀 범위 — 그림 표현 건너뜀({name} · 범위 {:?})",
                    link.as_deref()
                        .and_then(nclip_core::capture::cell_range_dims)
                ));
                continue;
            }
            // ★ 같은 그림의 다른 포장은 청하지 않는다(12-26) — `CF_DIB`·`CF_DIBV5`는 둘 다 무압축이고 하나만
            //   올려도 OS가 나머지를 지어낸다. 원격 데스크톱 클립보드에서는 청할 때마다 그림 한 장이
            //   무압축으로 건너온다(화면 캡처 한 번에 10~33MB씩 두 번 → 그동안 그 세션이 멎는다).
            if nclip_core::capture::redundant_image(&names, i) {
                diag(&format!("같은 그림의 다른 형식 — 건너뜀({name})"));
                v5_skipped = Some((fmt, name.clone()));
                continue;
            }
            let t_fmt = std::time::Instant::now();
            let (handle, bytes) = probe_format(fmt);
            let ms = t_fmt.elapsed().as_millis();
            if slowest.as_ref().is_none_or(|(_, top)| ms > *top) {
                slowest = Some((name.clone(), ms));
            }
            plan.push((
                fmt,
                handle,
                SizeOnly {
                    name: name.clone(),
                    bytes,
                },
            ));
        }
        // ★ `CF_DIB`가 빈 것으로 왔으면 건너뛴 `CF_DIBV5`를 마저 청한다(12-26 실측 — 색 공간 칸이 0인 V5만
        //   올린 주인은 목록에 `CF_DIB`가 있어도 OS가 지어내지 못해 0바이트다. 그대로 두면 그림이 통째로 빠진다).
        if let Some((fmt, name)) = v5_skipped {
            // ⚠️ `CF_DIB`를 **청했는데 비었을 때만** — 일부러 청하지 않은 경우(Excel 셀 범위 · 위 `skip_render`)에
            //   V5를 청하면 그 생략이 무의미해진다("그림이 너무 커서 잘립니다" 창 · 10-04).
            let dib_empty = plan.iter().any(|(f, _, i)| *f == 8 && i.bytes == 0);
            if dib_empty {
                diag("CF_DIB가 비어 있음 — CF_DIBV5를 마저 읽음");
                let (handle, bytes) = probe_format(fmt);
                plan.push((fmt, handle, SizeOnly { name, bytes }));
            }
        }
        // ★ 항목 용량 상한(docs/27 §7 C-1·C-2 · `cap.max_item_mb`) — 필수(대표·HTML·RTF·평문·파일·썸네일 원천)는
        //   남기고 **큰 것부터** 버린다 · 버린 것은 **읽지도 않는다**. 셸도 같은 규칙을 한 번 더 적용한다(mac·Linux 공통).
        let infos: Vec<&SizeOnly> = plan.iter().map(|(_, _, i)| i).collect();
        let sel = nclip_core::capture::select_reps(&infos, nclip_core::capture::item_cap_bytes());
        if !sel.dropped.is_empty() {
            let names: Vec<&str> = sel
                .dropped
                .iter()
                .map(|&i| infos[i].name.as_str())
                .collect();
            diag(&format!(
                "용량 상한 — 표현 {}개 건너뜀({} KB · {:?}){}",
                sel.dropped.len(),
                sel.dropped_bytes >> 10,
                names,
                if sel.over_budget {
                    " · 필수만으로도 초과"
                } else {
                    ""
                }
            ));
        }
        let mut reps = Vec::with_capacity(sel.keep.len());
        for &i in &sel.keep {
            let (fmt, handle, info) = &plan[i];
            let (fmt, handle) = (*fmt, *handle);
            // ⚠️ 핸들 포맷은 바이트를 읽지 않는다 — 이름만 담는다.
            //   ★ 예외: EMF(14)는 GetEnhMetaFileBits로 실바이트를 뽑는다(09-02).
            let data = if fmt == 14 {
                emf_bytes(handle).unwrap_or_default()
            } else if is_handle_format(fmt) {
                Vec::new()
            } else {
                hglobal_bytes(handle).unwrap_or_default()
            };
            reps.push(RawRep {
                format: info.name.clone(),
                data,
            });
        }
        ClipSnapshot {
            reps,
            source_app: owner_app(),
            concealed,
            // ★ 번호는 **닫기 직전**에 읽는다(12-25) — 우리가 청한 지연 렌더링이 번호를 올렸더라도
            //   그 뒤의 값이 이 스냅숏의 번호다. 열려 있는 동안은 남이 내용을 바꿀 수 없으므로,
            //   닫은 뒤 번호가 이 값 그대로면 내용도 그대로다([`read_settled`]가 이것으로 판정한다).
            seq: u64::from(GetClipboardSequenceNumber()),
        }
    };
    // SAFETY: 짝 맞춘 닫기. 안 닫으면 **다른 앱이 클립보드를 못 쓴다**.
    unsafe { CloseClipboard() };
    report_read(waited_ms, t_hold.elapsed().as_millis(), &snap, slowest);
    Some(snap)
}

/// 이만큼(ms) 넘게 걸린 읽기는 진단 스위치와 무관하게 한 줄 남긴다 — 실사용에서 수치를 얻기 위한 것.
const SLOW_READ_MS: u128 = 300;

/// 읽기 한 번의 소요 시간 줄(12-25) — 평소에는 진단(`NEXA_CLIP_DIAG`)일 때만, 느리면 항상 stderr로
/// (`adv.log`가 켜져 있으면 `diag.log`에 남는다). 원격 세션에서 "누가 얼마나 쥐었나"를 수치로 본다.
fn report_read(
    waited_ms: u128,
    hold_ms: u128,
    snap: &ClipSnapshot,
    slowest: Option<(String, u128)>,
) {
    let slow = waited_ms + hold_ms >= SLOW_READ_MS;
    if !slow && std::env::var_os("NEXA_CLIP_DIAG").is_none() {
        return;
    }
    let bytes: usize = snap.reps.iter().map(|r| r.data.len()).sum();
    let (slow_name, slow_ms) = slowest.unwrap_or_default();
    eprintln!(
        "[diag {}] {}클립보드 읽기 {hold_ms}ms(열기 대기 {waited_ms}ms) · seq {} · 표현 {}개 · {} KB · 가장 느린 형식 {slow_name} {slow_ms}ms · 주인 {} · 스레드 {}",
        now_hms(),
        if slow { "느린 " } else { "" },
        snap.seq,
        snap.reps.len(),
        bytes >> 10,
        snap.source_app.as_deref().unwrap_or("?"),
        std::thread::current().name().unwrap_or("?"),
    );
}

// ───────────────────────────── 감시 루프

thread_local! {
    /// 이 스레드의 콜백 — 창 프로시저가 `WM_CLIPBOARDUPDATE`에서 부른다.
    static SINK: std::cell::RefCell<Option<Sink>> = const { std::cell::RefCell::new(None) };
    /// 직전에 처리한 일련번호 — ★ **같은 변화를 두 번 받는 것을 막는다**.
    static LAST_SEQ: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    /// 남은 재시도 횟수([`RETRY_MAX`]부터 줄어든다).
    static RETRIES_LEFT: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// 양보 타이머([`YIELD_TIMER_ID`])가 걸려 있는가 — 걸려 있으면 그 사이의 통지는 그 한 번에 합친다.
    static YIELD_ARMED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// 내용 없는 스냅숏을 마지막으로 본 번호와, 하트비트가 그 번호를 연달아 빈 것으로 읽은 횟수.
    static EMPTY_SEQ: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static EMPTY_STREAK: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// 하트비트가 읽지 않고 넘길 남은 횟수([`empty_hb_skip`]).
    static HB_SKIP: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// ★ 우리 프로세스가 마지막으로 **쓴** 직후의 일련번호(0 = 없음 · 12-25).
///
/// 쓰기([`crate::clipboard::set_reps`])가 닫은 직후에 적는다(닫기가 번호를 올리는 경우까지 담으려고 —
/// 그 사이 남이 바꾸면 값이 어긋나 평소 경로로 갈 뿐이다). 감시는 통지 때 지금 번호가 이 값이면
/// "방금 우리가 쓴 것"으로 보고 **양보·자리 잡기 없이 한 번만** 읽는다 — 우리 것은 한 번에 다 올리고
/// 메모리에서 바로 나오므로 기다릴 이유가 없고, 붙여넣기 주입(쓰기 60ms 뒤)보다 먼저 끝내야 대상 앱의
/// 붙여넣기와 겹치지 않는다. 읽기를 아예 건너뛰지는 않는다(되읽은 에코가 이력 승격을 일으킨다).
static SELF_SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// 그 앞에 적은 값 — 쓰기는 **닫기 직전과 직후** 두 번 적는다(닫는 순간 통지가 나가므로, 직후에만
/// 적으면 감시 스레드가 먼저 깨어 "남의 것"으로 볼 틈이 있다).
static SELF_SEQ_PREV: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// 쓰기 쪽이 **닫기 직전과 직후**에 부른다 — 지금 번호를 "우리가 쓴 것"으로 적는다.
pub(crate) fn note_self_write() {
    use std::sync::atomic::Ordering::Relaxed;
    // SAFETY: 인자 없는 조회 호출.
    let seq = unsafe { GetClipboardSequenceNumber() };
    let prev = SELF_SEQ.swap(seq, Relaxed);
    if prev != seq {
        SELF_SEQ_PREV.store(prev, Relaxed);
    }
}

/// 지금 클립보드가 우리가 마지막으로 쓴 그대로인가.
fn is_self_write() -> bool {
    use std::sync::atomic::Ordering::Relaxed;
    // SAFETY: 인자 없는 조회 호출.
    let seq = unsafe { GetClipboardSequenceNumber() };
    seq != 0 && (seq == SELF_SEQ.load(Relaxed) || seq == SELF_SEQ_PREV.load(Relaxed))
}

/// 방금 동기화로 받은 그림이 **원격 데스크톱 클립보드로 돌아온 것**인가(12-26 · [`crate::watch::rdp_echo_due`]).
///
/// 클립보드를 열지 않는다 — 주인 프로세스 이름과 `IsClipboardFormatAvailable`만 본다.
fn rdp_echo() -> bool {
    const PROBE: [(u32, &str); 6] = [
        (8, "CF_DIB"),
        (17, "CF_DIBV5"),
        (2, "CF_BITMAP"),
        (13, "CF_UNICODETEXT"),
        (1, "CF_TEXT"),
        (15, "CF_HDROP"),
    ];
    crate::watch::rdp_echo_due(owner_app, || {
        PROBE
            .iter()
            // SAFETY: 인자 하나짜리 조회 호출 — 클립보드를 열지 않는다.
            .filter(|(f, _)| unsafe { IsClipboardFormatAvailable(*f) } != 0)
            .map(|(_, n)| (*n).to_string())
            .collect()
    })
}

/// 같은 번호가 연달아 빈 것으로 읽힌 횟수 → 하트비트가 읽지 않고 넘길 횟수(12-25).
///
/// 내용이 올라오지 않는 클립보드(원격 클립보드 표식뿐 등)를 2초마다 영원히 열던 것을 물린다 —
/// 2 · 4 · 6 · 8 · 10초 간격으로 늘고 10초에서 멈춘다. 번호는 여전히 "미처리"라 나중에 채워지면 읽힌다
/// (mac `after_empty` 12-12와 같은 뜻).
fn empty_hb_skip(streak: u32) -> u32 {
    streak.min(4)
}

/// `NEXA_CLIP_DIAG=1`일 때만 stderr로 진단을 찍는다 — 실기에서 *"이벤트가 안 온다"* 와
/// *"와서 버려진다"* 를 구분하는 용도(08-27 탐색기 복사 유실 조사).
fn diag(msg: &str) {
    if std::env::var_os("NEXA_CLIP_DIAG").is_some() {
        eprintln!("[diag {}] {msg}", now_hms());
    }
}

/// 지금 로컬 시각 `HH:MM:SS.mmm`(std만 · 진단 줄 접두 · 11-16 — 팝업 "1행 복귀" 발화원 A(재공지) 간격 판정용).
fn now_hms() -> String {
    let d = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let secs = i64::try_from(d.as_secs()).unwrap_or(0) + i64::from(crate::host::utc_offset_secs());
    let day = secs.rem_euclid(86_400);
    format!(
        "{:02}:{:02}:{:02}.{:03}",
        day / 3600,
        (day % 3600) / 60,
        day % 60,
        d.subsec_millis()
    )
}

/// ★ 안정화 읽기(09-01 — Sublime `Ctrl+C` 연타 실기) — 앱이 표현을 **순차 게시하는
/// 도중**을 읽으면 부분 스냅숏이 되고, 다음 읽기와 표현 구성이 달라 같은 복사가
/// 여러 항목이 된다(Linux 결함 ⑥의 Windows판). **두 번 연속 같게 읽힐 때까지**
/// 잠깐 기다렸다 확인한다(30ms × 최대 4회 — 전용 감시 스레드라 UI 무관).
///
/// ★ 확인은 **다시 읽지 않고 일련번호로** 한다(12-25) — 종전에는 전 포맷을 한 번 더 읽어 지문을 견줬다
/// (복사 한 번에 열기·읽기 2~5회). 클립보드를 쥔 시간이 그만큼 길었고, 원격 데스크톱에서는 읽기마다
/// 원격 채널 왕복이 붙었다. 스냅숏의 번호는 닫기 직전 값이므로, 30ms 뒤에도 번호가 그대로면 그 사이
/// 누구도 내용을 바꾸지 않은 것이다 — 그때만 끝내고, 움직였으면 그때 다시 읽는다.
///
/// `settle = false`(우리가 방금 쓴 것)면 한 번 읽고 끝낸다.
fn read_settled(settle: bool) -> Option<ClipSnapshot> {
    let mut cur = read_snapshot()?;
    // 빈 스냅숏은 자리 잡기를 기다리지 않는다 — 어차피 미처리로 두고 재시도가 다시 읽는다.
    if !settle || !nclip_core::capture::has_content(&cur.reps) {
        return Some(cur);
    }
    for _ in 0..4 {
        std::thread::sleep(std::time::Duration::from_millis(30));
        // SAFETY: 인자 없는 조회 호출(클립보드를 열지 않는다).
        let now = u64::from(unsafe { GetClipboardSequenceNumber() });
        if now == cur.seq {
            return Some(cur);
        }
        diag(&format!(
            "아직 자리 잡는 중(seq {} → {now}) — 다시 읽음",
            cur.seq
        ));
        // ★ 한 벌만 든다(T-81 · 10-17) — 직전 것을 버린 뒤에 다시 읽는다(큰 복사의 피크 2배 방지).
        //   재읽기에 실패하면 `None` → 호출자의 재시도 타이머(200ms)가 다시 읽는다(내용은 그대로라 잃지 않는다).
        drop(cur);
        let Some(next) = read_snapshot() else {
            diag("안정화 재읽기 실패(다른 앱이 잠깐 잡음) — 재시도에 맡김");
            return None;
        };
        cur = next;
    }
    Some(cur)
}

/// [`try_deliver`]의 결과.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Outcome {
    /// 처리했다(전달했거나 중복 번호라 건너뜀) — 재시도할 일이 아니다.
    Done,
    /// 열었지만 내용이 없다 — 번호를 "미처리"로 두고 재시도한다.
    Empty,
    /// 클립보드를 열지 못했다.
    Busy,
}

/// 스냅숏을 읽어 콜백에 넘긴다.
fn try_deliver(settle: bool) -> Outcome {
    let Some(snap) = read_settled(settle) else {
        diag("클립보드 열기 실패");
        return Outcome::Busy;
    };
    // ★ **전이 중간의 빈 스냅숏은 "처리했다"고 치면 안 된다**(08-27 실기 ⑫).
    //
    // 탐색기는 비우기와 채우기를 별개 트랜잭션으로 한다. 그 틈을 읽으면 표현 0개인데
    // 일련번호는 이미 최종값이고, **이후 채우기는 번호를 더 올리지 않는다**(지연 렌더링 경로).
    // 여기서 `LAST_SEQ`를 갱신해 버리면 하트비트도 이벤트도 그 복사를 **영영 못 본다** —
    // 실패로 돌려 재시도 타이머(200ms)가 채워진 뒤를 다시 읽게 한다.
    if !nclip_core::capture::has_content(&snap.reps) {
        // 같은 번호가 이어지는 동안은 첫 줄만 찍는다(재시도마다 같은 줄이 쌓이지 않게).
        if EMPTY_SEQ.with(|c| c.replace(snap.seq)) != snap.seq {
            EMPTY_STREAK.with(|c| c.set(0));
            diag(&format!("내용 없는 스냅숏(seq {}) — 재시도", snap.seq));
        }
        return Outcome::Empty;
    }
    EMPTY_SEQ.with(|c| c.set(0));
    EMPTY_STREAK.with(|c| c.set(0));
    HB_SKIP.with(|c| c.set(0));
    // ⚠️ 같은 일련번호가 두 번 오는 일이 있다(리스너 중복 등록·앱의 재게시).
    //    걸러 내지 않으면 목록에 같은 항목이 쌍으로 쌓인다.
    let dup = LAST_SEQ.with(|c| {
        let same = snap.seq != 0 && c.get() == snap.seq;
        c.set(snap.seq);
        same
    });
    if dup {
        diag(&format!("seq 중복({}) — 건너뜀", snap.seq));
    } else {
        diag(&format!("전달 seq={} 표현 {}개", snap.seq, snap.reps.len()));
        SINK.with(|s| {
            if let Some(f) = s.borrow().as_ref() {
                f(snap);
            }
        });
    }
    Outcome::Done
}

/// 통지·양보 타이머에서 한 번 읽어 보고, 안 되면 재시도 타이머를 건다.
///
/// # Safety
/// `hwnd`는 이 스레드의 감시 창이어야 한다.
unsafe fn deliver_or_retry(hwnd: HWND, settle: bool) {
    // ⚠️ **실패를 조용히 버리면 안 된다** — 탐색기 복사는 비동기 플러시(`AsyncFlag`)
    //    동안 클립보드를 계속 쥐고 있어 [`open_with_retry`]의 275ms를 넘기기도 한다.
    //    그리고 `WM_CLIPBOARDUPDATE`는 **병합**되므로 다시 오지 않는다 —
    //    여기서 놓치면 *"복사가 안 잡혔다"* 로 끝난다(08-27 실기 2차).
    // SAFETY: 호출자가 준 창 핸들로 타이머를 걸고 끈다.
    unsafe {
        if try_deliver(settle) == Outcome::Done {
            KillTimer(hwnd, RETRY_TIMER_ID);
            RETRIES_LEFT.with(|c| c.set(0));
        } else {
            RETRIES_LEFT.with(|c| c.set(RETRY_MAX));
            SetTimer(hwnd, RETRY_TIMER_ID, RETRY_MS, 0);
        }
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if msg == WM_CLIPBOARDUPDATE {
        diag("WM_CLIPBOARDUPDATE 수신");
        // SAFETY: 방금 받은 창 핸들로 타이머를 걸고 끈다.
        unsafe {
            if is_self_write() {
                // 우리가 방금 쓴 것 — 양보·자리 잡기 없이 한 번만 읽는다([`SELF_SEQ`]).
                KillTimer(hwnd, YIELD_TIMER_ID);
                YIELD_ARMED.with(|c| c.set(false));
                deliver_or_retry(hwnd, false);
            } else if !YIELD_ARMED.with(|c| c.replace(true)) {
                // ★ 남의 복사는 **바로 읽지 않고 잠깐 양보**한다(12-25) — 통지 직후에는 복사한 앱·원격
                //   클립보드 중계(rdpclip)·붙여넣으려는 앱이 클립보드를 열 차례다. 우리가 먼저 열어 전
                //   포맷을 청하면 그들이 기다린다(원격 세션에서는 세션의 복사·붙여넣기가 멎는다).
                //   타이머가 걸린 동안 또 오는 통지는 그 한 번에 합친다(다시 걸지 않으므로 상한 = YIELD_MS).
                SetTimer(hwnd, YIELD_TIMER_ID, YIELD_MS, 0);
            }
        }
        return 0;
    }
    if msg == WM_TIMER && w == YIELD_TIMER_ID {
        // SAFETY: 위와 같은 창 핸들.
        unsafe {
            KillTimer(hwnd, YIELD_TIMER_ID);
            YIELD_ARMED.with(|c| c.set(false));
            let own = is_self_write();
            // ★ 방금 받은 그림이 원격 데스크톱 클립보드로 돌아온 것은 **읽지 않는다**(12-26) — 읽으면 그림이
            //   무압축으로 원격 채널을 건너오고 그동안 세션이 멎는다. 번호만 "처리함"으로 올린다.
            //   번호는 판정 **전에** 읽는다 — 판정 뒤에 읽으면 그 사이의 새 복사까지 "처리함"이 된다.
            let seq = u64::from(GetClipboardSequenceNumber());
            if !own && rdp_echo() {
                LAST_SEQ.with(|c| c.set(seq));
                KillTimer(hwnd, RETRY_TIMER_ID);
                RETRIES_LEFT.with(|c| c.set(0));
                eprintln!(
                    "[diag {}] 원격 데스크톱 클립보드의 그림 — 방금 동기화로 받은 그림이라 읽지 않음(seq {seq})",
                    now_hms()
                );
                return 0;
            }
            deliver_or_retry(hwnd, !own);
        }
        return 0;
    }
    if msg == WM_TIMER && w == RETRY_TIMER_ID {
        let left = RETRIES_LEFT.with(|c| c.get());
        // SAFETY: 위와 같은 창 핸들.
        unsafe {
            if try_deliver(true) == Outcome::Done || left <= 1 {
                KillTimer(hwnd, RETRY_TIMER_ID);
                RETRIES_LEFT.with(|c| c.set(0));
            } else {
                RETRIES_LEFT.with(|c| c.set(left - 1));
            }
        }
        return 0;
    }
    if msg == WM_TIMER && w == POLL_TIMER_ID {
        // ★ 안전망 — 일련번호가 움직였는데 이벤트를 못 받았으면 여기서 잡는다.
        //   이벤트 경로가 이미 처리했으면 번호가 같아서 아무 일도 안 한다(중복 없음).
        //   양보·재시도 타이머가 걸려 있으면 그쪽이 읽을 차례다(겹쳐 읽지 않는다).
        // SAFETY: 인자 없는 조회 호출.
        let seq = u64::from(unsafe { GetClipboardSequenceNumber() });
        let pending = YIELD_ARMED.with(|c| c.get()) || RETRIES_LEFT.with(|c| c.get()) > 0;
        if seq != 0 && !pending && LAST_SEQ.with(|c| c.get()) != seq {
            // ★ 같은 번호를 이미 빈 것으로 읽었으면 물러서며 읽는다([`empty_hb_skip`] · 12-25) —
            //   종전에는 내용이 올라오지 않는 클립보드를 2초마다 횟수 제한 없이 다시 열었다.
            if EMPTY_SEQ.with(|c| c.get()) == seq {
                let skip = HB_SKIP.with(|c| c.get());
                if skip > 0 {
                    HB_SKIP.with(|c| c.set(skip - 1));
                    return 0;
                }
            } else {
                diag(&format!("하트비트 — 놓친 변화 감지(seq {seq})"));
            }
            // 열기 실패·빈 스냅숏이면 그냥 둔다 — 다음 하트비트가 다시 본다.
            if try_deliver(true) == Outcome::Empty {
                let streak = EMPTY_STREAK.with(|c| {
                    let n = c.get().saturating_add(1);
                    c.set(n);
                    n
                });
                HB_SKIP.with(|c| c.set(empty_hb_skip(streak)));
            }
        }
        return 0;
    }
    if msg == WM_DESTROY {
        return 0;
    }
    // SAFETY: 나머지는 OS 기본 처리로 넘긴다.
    unsafe { DefWindowProcW(hwnd, msg, w, l) }
}

/// 감시 시작 — **전용 스레드**에 메시지 전용 창을 띄우고 그 안에서 돈다.
///
/// # Errors
/// 창을 만들지 못하거나 리스너 등록이 실패하면 [`WatchError::Os`].
pub fn start(on_change: Sink) -> Result<(), WatchError> {
    // ★ 스레드 안에서 창을 만들고, **성공/실패를 여기로 되돌려 받는다**.
    //   안 그러면 "start는 Ok인데 실제로는 아무 일도 안 일어나는" 상태가 된다.
    let (tx, rx) = mpsc::channel::<Result<(), String>>();

    let spawned = std::thread::Builder::new()
        .name("nclip-clipboard".into())
        .spawn(move || {
            let cls = wide("NexaClipWatch");
            // SAFETY: 표준 창 등록·생성 순서. 실패는 0/널로 돌아온다.
            let hwnd = unsafe {
                let h_instance = GetModuleHandleW(core::ptr::null());
                let wc = WNDCLASSW {
                    style: 0,
                    lpfn_wnd_proc: Some(wnd_proc),
                    cb_cls_extra: 0,
                    cb_wnd_extra: 0,
                    h_instance,
                    h_icon: NULL_HANDLE,
                    h_cursor: NULL_HANDLE,
                    hbr_background: NULL_HANDLE,
                    lpsz_menu_name: core::ptr::null(),
                    lpsz_class_name: cls.as_ptr(),
                };
                // 이미 등록돼 있으면 0이 돌아오지만 그대로 진행해도 된다.
                RegisterClassW(&wc);
                CreateWindowExW(
                    0,
                    cls.as_ptr(),
                    cls.as_ptr(),
                    0,
                    0,
                    0,
                    0,
                    0,
                    HWND_MESSAGE, // ★ 화면에 뜨지 않는 메시지 전용 창
                    NULL_HANDLE,
                    h_instance,
                    core::ptr::null(),
                )
            };
            if hwnd == NULL_HANDLE {
                let _ = tx.send(Err("메시지 창 생성 실패".into()));
                return;
            }
            // SAFETY: 방금 만든 창에 리스너를 붙인다.
            if unsafe { AddClipboardFormatListener(hwnd) } == 0 {
                let _ = tx.send(Err("AddClipboardFormatListener 실패".into()));
                return;
            }
            // ★ 하트비트 기준점 — 지금 있는 내용을 "이미 본 것"으로 친다.
            //   안 하면 첫 하트비트가 기존 클립보드를 새 항목처럼 배달한다
            //   (`read_now`가 이미 보여 준 것의 중복).
            // SAFETY: 조회 + 타이머 등록.
            unsafe {
                LAST_SEQ.with(|c| c.set(u64::from(GetClipboardSequenceNumber())));
                SetTimer(hwnd, POLL_TIMER_ID, POLL_MS, 0);
            }
            SINK.with(|s| *s.borrow_mut() = Some(on_change));
            let _ = tx.send(Ok(()));

            // 메시지 펌프 — `GetMessageW`가 블록하므로 **유휴에서 CPU를 쓰지 않는다**.
            let mut msg = MSG {
                hwnd: NULL_HANDLE,
                message: 0,
                w_param: 0,
                l_param: 0,
                time: 0,
                pt_x: 0,
                pt_y: 0,
            };
            // SAFETY: 표준 메시지 루프. 0(WM_QUIT) 또는 -1(오류)에서 끝난다.
            unsafe {
                while GetMessageW(&mut msg, NULL_HANDLE, 0, 0) > 0 {
                    DispatchMessageW(&msg);
                }
            }
        })
        .map_err(|e| WatchError::Os(format!("감시 스레드 생성 실패: {e}")))?;
    drop(spawned);

    // 창이 실제로 서는 것을 확인하고 나서 Ok를 준다.
    match rx.recv_timeout(std::time::Duration::from_secs(3)) {
        Ok(Ok(())) => Ok(()),
        Ok(Err(e)) => Err(WatchError::Os(e)),
        Err(_) => Err(WatchError::Os("감시 스레드가 응답하지 않습니다".into())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 표준 번호에 이름이 붙는다 — ★ 없으면 **전부 "벤더"로 분류**된다.
    #[test]
    fn standard_formats_have_names() {
        assert_eq!(standard_name(13), Some("CF_UNICODETEXT"));
        assert_eq!(standard_name(15), Some("CF_HDROP"));
        assert_eq!(standard_name(8), Some("CF_DIB"));
        assert_eq!(standard_name(17), Some("CF_DIBV5"));
        assert_eq!(standard_name(49_999), None, "등록 포맷은 이름표에 없다");
    }

    /// ⚠️ 핸들 포맷을 `GlobalLock`으로 읽으면 안 된다 — 목록을 못 박는다.
    #[test]
    fn handle_formats_are_excluded_from_byte_read() {
        for f in [2, 3, 9, 14] {
            assert!(is_handle_format(f), "{f}는 핸들 포맷이다");
        }
        for f in [1, 8, 13, 15, 17] {
            assert!(!is_handle_format(f), "{f}는 HGLOBAL이다");
        }
    }

    /// 표준 이름이 [`nclip_core::capture`]의 판정과 **맞물린다**.
    ///
    /// ★ 이름표와 분류표가 따로 놀면 `CF_DIB`를 읽어 놓고도 이미지로 못 알아본다.
    #[test]
    fn names_line_up_with_classifier() {
        use nclip_core::capture::{is_bitmap_format, is_files_format};
        assert!(is_bitmap_format(standard_name(8).unwrap()));
        assert!(is_bitmap_format(standard_name(17).unwrap()));
        assert!(is_files_format(standard_name(15).unwrap()));
        assert!(nclip_core::is_plain_format(standard_name(13).unwrap()));
    }

    /// 내용 없는 클립보드의 하트비트 읽기는 2초 → 10초로 물러나고 거기서 멈춘다(12-25).
    #[test]
    fn empty_heartbeat_backs_off_to_cap() {
        assert_eq!(empty_hb_skip(0), 0);
        assert_eq!(empty_hb_skip(1), 1);
        assert_eq!(empty_hb_skip(4), 4);
        assert_eq!(empty_hb_skip(u32::MAX), 4, "상한 = 4번 건너뜀(10초 간격)");
    }

    #[test]
    fn wide_round_trips() {
        let w = wide("CF_HTML");
        assert_eq!(from_wide(&w), "CF_HTML");
        assert_eq!(*w.last().unwrap(), 0, "널 종단이 있어야 한다");
    }

    #[test]
    fn from_wide_stops_at_nul() {
        let buf = [65u16, 66, 0, 67];
        assert_eq!(from_wide(&buf), "AB");
    }
}
