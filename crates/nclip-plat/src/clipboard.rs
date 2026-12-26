//! 클립보드 **쓰기**(재적재) — 이력 항목의 표현 전부를 되돌린다(P-2 · 원본 붙여넣기).
//!
//! 읽기(감시)는 [`crate::watch_win`]에 있다. 여기는 반대 방향 — 트레이/팝업에서 항목을
//! 고르면 **가진 표현을 이름째 전부** 게시해 붙여넣기 판단을 받는 앱에 넘긴다
//! ([docs/27 §8](../../../docs/27-capture-cases.md)).
//!
//! ## ⚠️ 클립보드는 **실제 HWND로 연다** (beep 08-21 힙 오염 실측 이식)
//!
//! `OpenClipboard(NULL)`은 오픈 상태를 "연 창 핸들"로 대조하는데 NULL==NULL이라
//! **둘째 호출자도 성공**한다 — 그 순간 한쪽 `EmptyClipboard`가 상대가 `GlobalLock` 중인
//! HGLOBAL을 해제해 use-after-free가 된다. 호출마다 메시지 전용 창을 만들어 넘기면
//! 오픈이 진짜로 배타된다. 프로세스 안 스레드끼리는 뮤텍스로 먼저 직렬화한다.
//! (감시의 읽기 경로는 짧고 열람뿐이라 기존 유지 — 쓰기는 `EmptyClipboard`를 하므로 필수.)
//!
//! 이식 원본: `nexa-beep` `crates/nbeep-plat/src/clipboard.rs`(ClipGuard · set 경로).

use nclip_core::RawRep;

/// 표현 묶음을 클립보드에 게시한다. 성공 시 **게시한 표현 수**.
///
/// 날바이트가 없는 표현(핸들 포맷 — `CF_BITMAP` 등)은 건너뛴다(가진 게 없다).
///
/// # Errors
/// 클립보드를 열지 못했거나 게시할 표현이 하나도 없으면 사유 문자열.
pub fn set_reps(reps: &[RawRep]) -> Result<usize, String> {
    imp::set_reps(reps)
}

/// 지금 클립보드의 **평문만** 읽는다(입력란 붙여넣기 · 12-25).
///
/// 종전에는 평문 한 줄을 얻으려고 감시의 전체 읽기([`crate::watch::PlatformWatch::read_now`])를 불러
/// **표현 전부**를 받아 왔다 — 원격 데스크톱처럼 표현마다 원격 왕복이 드는 자리에서 UI 스레드가 그만큼 서 있었다.
/// Windows는 `CF_UNICODETEXT` 하나만 청하고 열기는 짧게만 재시도한다 · mac은 평문 타입 하나만 청하고
/// 감시가 읽는 중이면 잠금을 [`TEXT_LOCK_MS`]까지만 기다린다. 그 안에 못 읽으면 `None`(붙여넣기가 안 될 뿐 멈추지 않는다).
#[must_use]
pub fn get_text() -> Option<String> {
    #[cfg(windows)]
    {
        imp::get_text()
    }
    #[cfg(target_os = "macos")]
    {
        crate::watch_mac::read_text()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        crate::watch::PlatformWatch::new()
            .read_now()
            .and_then(|s| s.plain_text())
    }
}

/// 지금 클립보드에 평문이 있는가 — **내용을 읽지 않고** 표현 목록만 본다(우클릭 메뉴의 "붙여넣기" 활성 근거 · 12-25).
#[must_use]
pub fn has_text() -> bool {
    #[cfg(windows)]
    {
        imp::has_text()
    }
    #[cfg(target_os = "macos")]
    {
        crate::watch_mac::has_text()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        crate::watch::PlatformWatch::new().has_text_now()
    }
}

/// 이 프로세스가 **시험용 파스텔보드**를 쓰는 중인가(mac `NEXA_CLIP_TEST_PASTEBOARD` · 12-26).
/// 켜져 있으면 시스템 클립보드를 읽지도 쓰지도 않고, 붙여넣기 키도 보내지 않는다. 다른 OS는 늘 `false`.
#[must_use]
pub fn test_sandboxed() -> bool {
    #[cfg(target_os = "macos")]
    {
        crate::watch_mac::test_pasteboard().is_some()
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

/// mac: UI 스레드의 평문 읽기가 파스텔보드 잠금을 기다리는 상한(ms).
#[cfg(target_os = "macos")]
pub(crate) const TEXT_LOCK_MS: u64 = 300;

/// ★ 평문 항목의 표준 표현(S4 편집 저장 · 09-01) — OS가 재게시·붙여넣기에 쓰는 모양 그대로.
/// Windows는 CF_UNICODETEXT(UTF-16LE + NUL — 나머지는 OS가 합성) · 그 외는 UTF-8 text/plain.
#[must_use]
pub fn plain_text_reps(text: &str) -> Vec<RawRep> {
    #[cfg(windows)]
    {
        let mut data = Vec::with_capacity((text.len() + 1) * 2);
        for u in text.encode_utf16().chain(std::iter::once(0)) {
            data.extend_from_slice(&u.to_le_bytes());
        }
        vec![RawRep {
            format: "CF_UNICODETEXT".into(),
            data,
        }]
    }
    #[cfg(not(windows))]
    {
        let fmt = if cfg!(target_os = "macos") {
            "public.utf8-plain-text"
        } else {
            "text/plain;charset=utf-8"
        };
        vec![RawRep {
            format: fmt.into(),
            data: text.as_bytes().to_vec(),
        }]
    }
}

/// ★ **경로 목록 → 이 OS의 파일 표현**(09-12 · 기기 간 파일 경로 전파 수신측 ·
/// [docs/08 §3-2](../../../docs/08-clipboard-propagation.md) P-2).
///
/// 받은 항목을 **파일 객체로** 올릴 때 쓴다 — 경로가 전부 실재할 때만 호출된다(P-1·P-3은
/// 호출자가 판정한다). 붙여넣을 텍스트 폴백은 [`plain_text_reps`]가 따로 만든다.
///
/// | OS | 만드는 표현 |
/// |---|---|
/// | Windows | `CF_HDROP`(DROPFILES + UTF-16 경로) + `Preferred DropEffect`(복사) |
/// | macOS | `NSFilenamesPboardType`(XML plist) + `public.file-url`(첫 경로) |
/// | Linux | `x-special/gnome-copied-files`(`copy\n` + URI) + `text/uri-list` |
///
/// ⚠️ **Linux는 한 표현만 게시된다**(`wl-copy`/`xclip`이 `--type` 하나 — [`imp::pick_rep`]).
/// 파일 관리자 붙여넣기가 실제로 파일을 만드는 것은 `x-special/gnome-copied-files` 쪽이라
/// 그것을 1순위로 둔다.
///
/// ⚠️ **macOS 다중 파일은 실기 미확인**이다(Windows 자리에서 작성 — T-51). `public.file-url`은
/// 타입 하나에 URL 하나라 여러 개를 담을 수 없어 legacy `NSFilenamesPboardType`을 함께 낸다.
/// 둘 다 상대 앱이 못 읽어도 **경로 텍스트는 항상 함께 게시**되므로 조용히 실패하지 않는다(P-4).
#[must_use]
pub fn file_reps(paths: &[String]) -> Vec<RawRep> {
    if paths.is_empty() {
        return Vec::new();
    }
    #[cfg(windows)]
    {
        // DROPFILES(20B) ‖ UTF-16LE 경로(각 NUL 종료) ‖ 끝 NUL.
        let mut data =
            Vec::with_capacity(20 + paths.iter().map(|p| p.len() * 2 + 2).sum::<usize>());
        data.extend_from_slice(&20u32.to_le_bytes()); // pFiles = 헤더 크기
        data.extend_from_slice(&0i32.to_le_bytes()); // pt.x
        data.extend_from_slice(&0i32.to_le_bytes()); // pt.y
        data.extend_from_slice(&0i32.to_le_bytes()); // fNC
        data.extend_from_slice(&1i32.to_le_bytes()); // fWide = UTF-16
        for p in paths {
            for u in p.encode_utf16().chain(std::iter::once(0)) {
                data.extend_from_slice(&u.to_le_bytes());
            }
        }
        data.extend_from_slice(&0u16.to_le_bytes()); // 목록 끝
        vec![
            RawRep {
                format: "CF_HDROP".into(),
                data,
            },
            // 탐색기가 **복사**로 받게 못 박는다(`DROPEFFECT_COPY` = 1 · 없으면 받는 쪽 기본에 맡겨진다).
            RawRep {
                format: "Preferred DropEffect".into(),
                data: 1u32.to_le_bytes().to_vec(),
            },
        ]
    }
    #[cfg(target_os = "macos")]
    {
        let mut plist = String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<plist version=\"1.0\">\n<array>\n",
        );
        for p in paths {
            plist.push_str("<string>");
            plist.push_str(
                &p.replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;"),
            );
            plist.push_str("</string>\n");
        }
        plist.push_str("</array>\n</plist>\n");
        vec![
            RawRep {
                format: "NSFilenamesPboardType".into(),
                data: plist.into_bytes(),
            },
            RawRep {
                format: "public.file-url".into(),
                data: nclip_core::file_uri(&paths[0]).into_bytes(),
            },
        ]
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let uris: Vec<String> = paths.iter().map(|p| nclip_core::file_uri(p)).collect();
        vec![
            RawRep {
                format: "x-special/gnome-copied-files".into(),
                data: format!("copy\n{}", uris.join("\n")).into_bytes(),
            },
            RawRep {
                format: "text/uri-list".into(),
                data: format!("{}\r\n", uris.join("\r\n")).into_bytes(),
            },
        ]
    }
}

/// ★ mac 파스텔보드 접근 직렬화(09-04 실측 — 병렬 set/read = SIGSEGV · beep의
/// "동시 clearContents/set = SIGABRT" 실측의 확장): 쓰기(`set_reps`)와 감시 읽기
/// (`watch_mac::read_snapshot`)가 **같은 잠금**을 쓴다. 프로세스 밖(다른 앱)과의
/// 동시성은 파스텔보드 서버가 중재하므로 프로세스 안만 직렬화하면 된다.
#[cfg(target_os = "macos")]
pub(crate) fn clip_serial() -> std::sync::MutexGuard<'static, ()> {
    MAC_SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[cfg(target_os = "macos")]
static MAC_SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// ★ 같은 잠금을 **시한을 두고** 기다린다(12-25) — 감시 읽기는 지연 제공 타입에서 주인 앱이 답할 때까지
/// 잠금을 쥐고 있을 수 있다. UI 스레드가 그 끝을 무기한 기다리지 않게, `ms` 안에 못 잡으면 `None`.
#[cfg(target_os = "macos")]
pub(crate) fn clip_serial_within(ms: u64) -> Option<std::sync::MutexGuard<'static, ()>> {
    let until = std::time::Instant::now() + std::time::Duration::from_millis(ms);
    loop {
        match MAC_SERIAL.try_lock() {
            Ok(g) => return Some(g),
            Err(std::sync::TryLockError::Poisoned(p)) => return Some(p.into_inner()),
            Err(std::sync::TryLockError::WouldBlock) => {}
        }
        if std::time::Instant::now() >= until {
            return None;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

/// ★ 파스텔보드 **읽기끼리**의 직렬화(12-26 · T-111) — [`clip_serial`]과 별개의 잠금이다.
///
/// `NSPasteboard`는 두 스레드가 동시에 읽으면 죽는다: 타입 목록·데이터를 청할 때마다 객체 안의 타입
/// 캐시를 고치는데(`-[NSPasteboard _updateTypeCacheIfNeeded]`) 그 캐시에 잠금이 없다. 실측(전용 파스텔보드 ·
/// 읽는 스레드 둘 + 쓰는 스레드 하나 · 30초 × 4벌): 4벌 모두 SIGABRT/SIGILL.
///
/// 감시 읽기가 데이터를 [`clip_serial`] 밖에서 청하게 된 뒤로(79df2d8 — 쓰기가 읽기 뒤에 줄 서지 않게),
/// 입력란의 평문 읽기와 감시 읽기가 겹칠 틈이 있었다. 읽는 쪽은 전부 이 잠금을 먼저 쥔다(순서: 이 잠금 →
/// `clip_serial`). **쓰는 쪽은 쥐지 않는다** — 주인을 기다리는 읽기 뒤에 게시가 줄 서지 않게 하려는 것이고,
/// 쓰기 하나 + 읽기 하나의 겹침은 같은 시험에서 죽지 않았다(30초 × 6벌).
#[cfg(target_os = "macos")]
static MAC_READ: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// 읽기 잠금 — 끝까지 기다린다(감시 스레드용).
#[cfg(target_os = "macos")]
pub(crate) fn read_serial() -> std::sync::MutexGuard<'static, ()> {
    MAC_READ
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// 읽기 잠금 — `ms`까지만 기다린다(화면 쪽 읽기용 · 감시가 주인을 기다리는 중이면 `None`).
#[cfg(target_os = "macos")]
pub(crate) fn read_serial_within(ms: u64) -> Option<std::sync::MutexGuard<'static, ()>> {
    let until = std::time::Instant::now() + std::time::Duration::from_millis(ms);
    loop {
        match MAC_READ.try_lock() {
            Ok(g) => return Some(g),
            Err(std::sync::TryLockError::Poisoned(p)) => return Some(p.into_inner()),
            Err(std::sync::TryLockError::WouldBlock) => {}
        }
        if std::time::Instant::now() >= until {
            return None;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

#[cfg(windows)]
// Win32 타입 이름은 원문 그대로(MSDN 대조) — FFI 선언부에 한해 린트를 끈다.
#[allow(clippy::upper_case_acronyms)]
mod imp {
    use super::RawRep;
    use crate::win32::CreateWindowExW;

    type HANDLE = isize;
    const GMEM_MOVEABLE: u32 = 0x0002;

    #[link(name = "user32")]
    extern "system" {
        fn OpenClipboard(hwnd: isize) -> i32;
        fn CloseClipboard() -> i32;
        fn EmptyClipboard() -> i32;
        fn SetClipboardData(format: u32, mem: HANDLE) -> HANDLE;
        fn GetClipboardData(format: u32) -> HANDLE;
        fn IsClipboardFormatAvailable(format: u32) -> i32;
        fn RegisterClipboardFormatW(name: *const u16) -> u32;
        fn DestroyWindow(hwnd: isize) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalAlloc(flags: u32, bytes: usize) -> HANDLE;
        fn GlobalLock(h: HANDLE) -> *mut core::ffi::c_void;
        fn GlobalUnlock(h: HANDLE) -> i32;
        fn GlobalFree(h: HANDLE) -> HANDLE;
        fn GlobalSize(h: HANDLE) -> usize;
    }

    const CF_TEXT: u32 = 1;
    const CF_UNICODETEXT: u32 = 13;
    /// 열기 시도 횟수 — 사이에 5·10·…·35ms를 쉰다(합 140ms). 감시가 방금 통지를 받고 읽는 중이거나
    /// 원격 데스크톱 클립보드 프로세스가 쥐고 있는 짧은 구간을 넘기기 위한 것(12-25). 종전 = 1회 → 그 순간에
    /// 걸린 재적재·붙여넣기가 조용히 사라졌다.
    const OPEN_TRIES: u32 = 8;

    /// 평문이 있는가 — 클립보드를 열지 않는다(표현 목록 조회뿐).
    pub(super) fn has_text() -> bool {
        // SAFETY: 인자 없는 조회 — 열려 있지 않아도 된다.
        unsafe {
            IsClipboardFormatAvailable(CF_UNICODETEXT) != 0
                || IsClipboardFormatAvailable(CF_TEXT) != 0
        }
    }

    /// `CF_UNICODETEXT` 하나만 읽는다(CF_TEXT뿐이어도 OS가 합성해 준다).
    pub(super) fn get_text() -> Option<String> {
        if !has_text() {
            return None;
        }
        let _guard = open_clipboard()?;
        // SAFETY: guard가 배타로 열었다. 핸들은 시스템 소유 — 잠가서 복사만 하고 해제하지 않는다.
        let bytes = unsafe {
            let h = GetClipboardData(CF_UNICODETEXT);
            if h == 0 {
                return None;
            }
            let p = GlobalLock(h);
            if p.is_null() {
                return None;
            }
            let bytes = std::slice::from_raw_parts(p.cast::<u8>(), GlobalSize(h)).to_vec();
            GlobalUnlock(h);
            bytes
        };
        // 할당이 글보다 클 수 있다 — 첫 NUL에서 끊는다.
        let end = bytes
            .chunks_exact(2)
            .position(|c| c == [0, 0])
            .map_or(bytes.len(), |i| i * 2);
        nclip_core::capture::decode_plain("CF_UNICODETEXT", &bytes[..end])
    }

    /// 표준 포맷 **이름 → 번호**([`crate::watch_win`] 이름표의 역방향 — 같은 17개).
    fn standard_id(name: &str) -> Option<u32> {
        Some(match name {
            "CF_TEXT" => 1,
            "CF_BITMAP" => 2,
            "CF_METAFILEPICT" => 3,
            "CF_SYLK" => 4,
            "CF_DIF" => 5,
            "CF_TIFF" => 6,
            "CF_OEMTEXT" => 7,
            "CF_DIB" => 8,
            "CF_PALETTE" => 9,
            "CF_PENDATA" => 10,
            "CF_RIFF" => 11,
            "CF_WAVE" => 12,
            "CF_UNICODETEXT" => 13,
            "CF_ENHMETAFILE" => 14,
            "CF_HDROP" => 15,
            "CF_LOCALE" => 16,
            "CF_DIBV5" => 17,
            _ => return None,
        })
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// 배타 오픈 가드 — 실제(메시지 전용) 창 + 프로세스 내 직렬화.
    struct ClipGuard {
        hwnd: isize,
        _serial: std::sync::MutexGuard<'static, ()>,
    }

    fn open_clipboard() -> Option<ClipGuard> {
        static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let serial = SERIAL
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let class = wide("STATIC");
        const HWND_MESSAGE: isize = -3;
        // SAFETY: 사전 정의 클래스("STATIC")의 메시지 전용 창 — 표시되지 않고
        // 이 스레드가 만들었다가 Drop에서 같은 스레드로 부순다.
        unsafe {
            let hwnd = CreateWindowExW(
                0,
                class.as_ptr(),
                core::ptr::null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                0,
                0,
                core::ptr::null(),
            );
            if hwnd == 0 {
                return None;
            }
            let mut opened = OpenClipboard(hwnd) != 0;
            for attempt in 1..OPEN_TRIES {
                if opened {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(u64::from(5 * attempt)));
                opened = OpenClipboard(hwnd) != 0;
            }
            if !opened {
                DestroyWindow(hwnd);
                return None;
            }
            Some(ClipGuard {
                hwnd,
                _serial: serial,
            })
        }
    }

    impl Drop for ClipGuard {
        fn drop(&mut self) {
            // SAFETY: open_clipboard에서 연 클립보드/만든 창을 닫는다(짝 보장).
            unsafe {
                CloseClipboard();
                DestroyWindow(self.hwnd);
            }
        }
    }

    /// 바이트를 HGLOBAL에 담아 올린다. 성공하면 메모리는 **시스템 소유**(해제 금지),
    /// 실패한 것만 되돌려 해제한다.
    ///
    /// # Safety
    /// 클립보드가 이 스레드에서 열려 있어야 한다.
    unsafe fn post_bytes(fmt: u32, data: &[u8]) -> bool {
        unsafe {
            let h = GlobalAlloc(GMEM_MOVEABLE, data.len());
            if h == 0 {
                return false;
            }
            let p = GlobalLock(h);
            if p.is_null() {
                GlobalFree(h);
                return false;
            }
            core::ptr::copy_nonoverlapping(data.as_ptr(), p.cast::<u8>(), data.len());
            GlobalUnlock(h);
            if SetClipboardData(fmt, h) == 0 {
                GlobalFree(h);
                return false;
            }
            true
        }
    }

    pub(super) fn set_reps(reps: &[RawRep]) -> Result<usize, String> {
        let postable: Vec<&RawRep> = reps.iter().filter(|r| !r.data.is_empty()).collect();
        if postable.is_empty() {
            return Err("게시할 표현이 없습니다(핸들 포맷뿐)".into());
        }
        // ★ 셀 범위 항목의 비트맵(10-04 사용자 — "이력에서 골라 그림판에 붙여도 그림으로") —
        //   감시는 Excel 범위의 비트맵을 받지 않는다(범위가 조금만 커도 수백 MB). 대신 함께 받아 둔
        //   벡터 그림에서 **게시하는 순간에** `CF_DIB`를 만들어 얹는다(보관 0). 되읽을 때 감시는
        //   셀 범위의 비트맵을 다시 건너뛰므로 에코 판정(부분집합 = 원본 승격)이 그대로 맞는다.
        let cell_dib: Option<Vec<u8>> = (reps
            .iter()
            .any(|r| nclip_core::capture::is_cell_range_format(&r.format))
            && !postable
                .iter()
                .any(|r| matches!(r.format.as_str(), "CF_DIB" | "CF_DIBV5")))
        .then(|| {
            postable
                .iter()
                .find(|r| r.format == "CF_ENHMETAFILE")
                .and_then(|r| crate::emf::dib_from_bytes(&r.data, 4096))
        })
        .flatten();
        let guard = open_clipboard().ok_or("클립보드를 열지 못했습니다")?;
        let mut posted = 0usize;
        // SAFETY: guard가 배타로 열었다. 각 HGLOBAL은 SetClipboardData 성공 시
        // **시스템 소유**가 된다(해제 금지) — 실패한 것만 우리가 되돌려 해제한다.
        unsafe {
            EmptyClipboard();
            for r in postable {
                let fmt = standard_id(&r.format)
                    .unwrap_or_else(|| RegisterClipboardFormatW(wide(&r.format).as_ptr()));
                if fmt == 0 {
                    continue;
                }
                // ⚠️ `CF_ENHMETAFILE`은 **핸들 포맷** — 바이트를 HGLOBAL에 담으면 받는 앱이
                //   메타파일로 못 쓴다(10-04 — 종전에는 그렇게 올라가고 있었다). 진짜 핸들로 만든다.
                if fmt == 14 {
                    if let Some(hemf) = crate::emf::handle_from_bytes(&r.data) {
                        if SetClipboardData(fmt, hemf) == 0 {
                            crate::emf::delete_handle(hemf);
                        } else {
                            posted += 1;
                        }
                    }
                    continue;
                }
                if post_bytes(fmt, &r.data) {
                    posted += 1;
                }
            }
            if let Some(dib) = &cell_dib {
                if post_bytes(8, dib) {
                    posted += 1;
                }
            }
        }
        // ★ 닫기 직전·직후의 번호를 "우리가 쓴 것"으로 적는다(12-25) — 감시가 이 번호의 통지는 양보·자리 잡기
        //   없이 한 번만 읽는다(붙여넣기 주입보다 먼저 끝나야 한다 · [`crate::watch_win::note_self_write`]).
        crate::watch_win::note_self_write();
        drop(guard);
        crate::watch_win::note_self_write();
        if posted == 0 {
            return Err("표현 게시에 전부 실패했습니다".into());
        }
        Ok(posted)
    }
}

/// Linux — **도구 파이프 1단**(08-30): `wl-copy`(Wayland) / `xclip`(X11)에 stdin으로 넘긴다.
/// 읽기([`crate::watch_linux`])와 같은 도구·같은 판별(`WAYLAND_DISPLAY` 우선 · PATH 확인).
///
/// ⚠️ **표현 한 개만 게시한다** — 두 도구 모두 `--type`/`-t` 하나뿐이다(Wayland에서
/// 다중 표현은 자체 `wl_data_source`가 필요하고, 그건 **입력 시리얼을 가진 표면**이 있어야
/// `set_selection`이 받아들여진다 — 팝업 창의 시리얼을 빌리는 후속 과제). 대표 표현은
/// [`pick_rep`]가 고른다: 파일 관리자 표현(`x-special/*-copied-files`) > `text/uri-list` >
/// 이미지(`image/png`) > 평문 > HTML > 첫 것.
/// 게시 수는 그래서 최대 1이다 — 호스트가 "표현 N개"라고 찍는 값이 곧 사실이다.
#[cfg(target_os = "linux")]
mod imp {
    use super::RawRep;
    use std::io::Write as _;
    use std::process::{Command, Stdio};

    /// 표현 우선순위 — 붙여넣기 판단이 가장 잘 되는 것부터.
    fn rank(format: &str) -> u8 {
        match format {
            // ★ 파일 관리자 붙여넣기가 **실제로 파일을 만드는** 표현이 먼저다(09-12) —
            //   Nautilus·Nemo·Caja는 이 이름을 보고 복사/이동을 정한다. `text/uri-list`만
            //   올리면 경로를 아는 앱은 받지만 붙여넣기로 파일이 생기지는 않는다.
            "x-special/gnome-copied-files" | "x-special/KDE-copied-files" => 0,
            "text/uri-list" => 1,
            "image/png" => 2,
            "text/plain" | "text/plain;charset=utf-8" => 3,
            "text/html" => 4,
            "image/jpeg" | "image/bmp" => 5,
            _ => 9,
        }
    }

    /// 게시할 대표 표현 하나(날바이트가 있는 것 중 우선순위 최상) — 없으면 None.
    pub(super) fn pick_rep(reps: &[RawRep]) -> Option<&RawRep> {
        reps.iter()
            .filter(|r| !r.data.is_empty())
            .min_by_key(|r| (rank(&r.format), r.format.len()))
    }

    /// 도구에 넘길 MIME — 판정 어휘의 `text/plain`은 UTF-8을 명시해 준다(GTK가 charset
    /// 없는 `text/plain`을 Latin-1로 읽는 사고 방지).
    fn wire_type(format: &str) -> String {
        if format == "text/plain" {
            "text/plain;charset=utf-8".into()
        } else {
            format.to_string()
        }
    }

    fn tool_exists(cmd: &str) -> bool {
        Command::new(cmd)
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok()
    }

    pub(super) fn set_reps(reps: &[RawRep]) -> Result<usize, String> {
        let rep = pick_rep(reps).ok_or_else(|| "게시할 표현이 없습니다".to_string())?;
        let ty = wire_type(&rep.format);
        let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
        let x11 = std::env::var_os("DISPLAY").is_some();
        // 읽기와 같은 규칙(08-30): data-control 없는 Wayland(GNOME)는 wl-copy가 숨은 창으로
        // 포커스를 뺏는다 → XWayland xclip(Mutter가 Wayland 쪽으로 동기화).
        let data_control = wayland && crate::wayland_probe::has_data_control();
        // ★ 직접 구현(T-14 본편 09-02) — X11/XWayland면 도구 없이 **표현 전부** 게시
        //   (1단의 "표현 1개" 제약 해소). data-control 있는 Wayland(KWin·Sway)만
        //   wl-copy를 계속 쓴다(P3에서 내재화 예정 · docs/29 §6).
        if !(data_control && tool_exists("wl-copy")) && x11 && crate::selection_x11::available() {
            return crate::selection_x11::set_reps(reps);
        }
        let (cmd, args): (&str, Vec<&str>) = if data_control && tool_exists("wl-copy") {
            ("wl-copy", vec!["--type", &ty])
        } else if x11 && tool_exists("xclip") {
            ("xclip", vec!["-selection", "clipboard", "-t", &ty, "-i"])
        } else if !wayland && !x11 {
            return Err("표시 서버가 없습니다(WAYLAND_DISPLAY/DISPLAY 없음)".into());
        } else {
            // 읽기(`watch_linux`)와 같은 도구라 안내도 같다 — 설치 명령은 `nexa-clip watch`가 배포판별로.
            return Err(format!(
                "클립보드 쓰기 도구가 없습니다 — {} (감시와 같은 도구 · `nexa-clip watch`의 조치 안내 참조)",
                if wayland { "wl-clipboard (wl-copy)" } else { "xclip" }
            ));
        };
        // 두 도구 모두 셀렉션 서빙을 위해 스스로 분리(fork)된다 — 우리는 stdin을 닫고
        // 상위 프로세스 종료만 기다린다(블로킹 없음).
        let mut child = Command::new(cmd)
            .args(&args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("{cmd} 실행 실패: {e}"))?;
        if let Some(mut stdin) = child.stdin.take() {
            if let Err(e) = stdin.write_all(&rep.data) {
                // ★ 거두고 나간다(12-11) — 종전에는 여기서 바로 빠져 자식이 좀비로 남았다.
                drop(stdin);
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("{cmd} 입력 실패: {e}"));
            }
        }
        let st = child.wait().map_err(|e| format!("{cmd} 대기 실패: {e}"))?;
        if !st.success() {
            return Err(format!("{cmd} 종료 코드 {st}"));
        }
        Ok(1)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn rep(f: &str, d: &[u8]) -> RawRep {
            RawRep {
                format: f.into(),
                data: d.to_vec(),
            }
        }

        /// 파일 > 이미지 > 평문 > HTML — 빈 바이트는 후보가 아니다.
        #[test]
        fn pick_rep_prefers_files_then_image_then_plain() {
            let reps = [
                rep("text/html", b"<b>x</b>"),
                rep("text/plain", b"x"),
                rep("image/png", b""),
            ];
            assert_eq!(
                pick_rep(&reps).map(|r| r.format.as_str()),
                Some("text/plain")
            );
            let reps = [rep("text/plain", b"p"), rep("text/uri-list", b"file:///a")];
            assert_eq!(
                pick_rep(&reps).map(|r| r.format.as_str()),
                Some("text/uri-list")
            );
            assert!(pick_rep(&[rep("image/png", b"")]).is_none());
            // ★ 파일 관리자 표현이 `text/uri-list`보다 먼저다(09-12) — 하나만 게시되는
            //   Linux에서 이 순서가 곧 "붙여넣으면 파일이 생기는가"를 정한다.
            let reps = [
                rep("text/uri-list", b"file:///a"),
                rep(
                    "x-special/gnome-copied-files",
                    b"copy
file:///a",
                ),
            ];
            assert_eq!(
                pick_rep(&reps).map(|r| r.format.as_str()),
                Some("x-special/gnome-copied-files")
            );
        }

        #[test]
        fn wire_type_adds_utf8_to_plain() {
            assert_eq!(wire_type("text/plain"), "text/plain;charset=utf-8");
            assert_eq!(wire_type("image/png"), "image/png");
        }
    }
}

#[cfg(target_os = "macos")]
mod imp {
    //! macOS — `NSPasteboard` 직접 게시(09-04 — mac 더블클릭 승격·수신 게시 불능의 근인).
    //! 이식 원본: `nexa-beep` `nbeep-plat/src/macclip.rs`(set 경로 · 08-30) +
    //! **다중 표현 확장** — `clearContents` 뒤 표현마다 `setData:forType:`(이름 = UTI 그대로 —
    //! 감시(`watch_mac`)가 읽는 이름과 같아 에코 승격 판정이 맞물린다).
    //!
    //! ⚠ **프로세스 안 직렬화**(beep 08-30 실측): 동시 `clearContents`/`set…`은 AppKit
    //! abort(SIGABRT). 호출마다 `autoreleasepool` — 메인 루프 밖 스레드에서도 누수 없음.
    use super::RawRep;
    use objc2::rc::autoreleasepool;
    use objc2_app_kit::NSPasteboard;
    use objc2_foundation::{NSData, NSString};

    pub(super) fn set_reps(reps: &[RawRep]) -> Result<usize, String> {
        let postable: Vec<&RawRep> = reps.iter().filter(|r| !r.data.is_empty()).collect();
        if postable.is_empty() {
            return Err("게시할 표현이 없습니다(핸들 포맷뿐)".into());
        }
        let _g = super::clip_serial();
        // SAFETY: generalPasteboard는 프로세스 전역 싱글턴 — 접근은 위 뮤텍스로 직렬화.
        // clear 없이 set하면 소유권 미확보로 실패한다(짝 필수 · beep 실측).
        let posted = autoreleasepool(|_| unsafe {
            // 시험 스위치가 켜져 있으면 전용 파스텔보드로([`crate::watch_mac::test_pasteboard`]).
            let pb = match crate::watch_mac::test_pasteboard() {
                Some(name) => NSPasteboard::pasteboardWithName(&NSString::from_str(name)),
                None => NSPasteboard::generalPasteboard(),
            };
            pb.clearContents();
            let mut n = 0usize;
            for r in postable {
                let data = NSData::with_bytes(&r.data);
                let ty = NSString::from_str(&r.format);
                if pb.setData_forType(Some(&data), &ty) {
                    n += 1;
                }
            }
            // ★ 쓴 직후의 번호를 "우리가 쓴 것"으로 적는다(12-25) — 감시가 이 번호의 변화는 양보·자리 잡기
            //   없이 한 번만 읽는다([`crate::watch_mac::note_self_write`]). 잠금을 쥔 채라 감시와 엇갈리지 않는다.
            crate::watch_mac::note_self_write(pb.changeCount() as u64);
            n
        });
        if posted == 0 {
            return Err("표현 게시에 전부 실패했습니다".into());
        }
        Ok(posted)
    }
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
mod imp {
    use super::RawRep;

    pub(super) fn set_reps(_reps: &[RawRep]) -> Result<usize, String> {
        // 미이식 타깃 — 정직하게 알린다(조용한 무시 금지).
        Err("이 OS의 클립보드 쓰기는 아직 미이식입니다".into())
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    /// ★ 왕복 — 게시한 표현(표준 + 등록 포맷)이 감시 읽기로 그대로 돌아온다.
    ///
    /// 실제 클립보드를 만지므로 기본 실행에서는 건너뛴다(CI·병렬 테스트 오염 방지).
    /// 수동: `cargo test -p nclip-plat -- --ignored clipboard`
    #[test]
    #[ignore = "실제 클립보드를 사용(수동 실행 전용)"]
    fn set_reps_round_trips_through_read() {
        let reps = vec![
            RawRep {
                format: "CF_UNICODETEXT".into(),
                data: "왕복\0".encode_utf16().flat_map(u16::to_le_bytes).collect(),
            },
            RawRep {
                format: "NexaClipTest".into(),
                data: b"vendor-bytes".to_vec(),
            },
        ];
        let n = set_reps(&reps).expect("게시");
        assert_eq!(n, 2);
        let snap = crate::watch_win::read_snapshot().expect("읽기");
        let get = |f: &str| {
            snap.reps
                .iter()
                .find(|r| r.format == f)
                .unwrap_or_else(|| panic!("{f}가 되돌아와야 한다"))
        };
        assert_eq!(snap.plain_text().as_deref(), Some("왕복"));
        assert_eq!(get("NexaClipTest").data, b"vendor-bytes");
    }
}

/// ★ mac 실 파스텔보드 왕복(09-04 — "Windows 기준 동작이 mac에서도 도는지 자동 검사").
///
/// ★ 12-26: **전용 파스텔보드**에서 돈다([`crate::watch_mac::test_pasteboard`] — 시험 빌드는 늘 전용 이름) —
/// 사용자의 클립보드를 읽지도 덮지도 않으므로 기본 실행에 다시 넣었다(T-101).
/// 핵심 단언 = **에코 부분집합 성질**: `set_reps`로 게시한 표현 전부가 감시(`watch_mac`)
/// 읽기에서 **같은 이름·같은 바이트**로 돌아온다 — 이력의 에코 승격(`is_subset`)과
/// 재적재 붙여넣기(P-2)가 서는 토대다.
#[cfg(all(test, target_os = "macos"))]
mod mac_tests {
    use super::*;
    use crate::watch_mac;

    /// 게시한 표현 전부가 같은 이름·같은 바이트로 스냅숏에 있는가(history::is_subset과 동일 판정).
    fn echo_subset(posted: &[RawRep], snap: &[RawRep]) -> bool {
        posted.iter().all(|r| {
            snap.iter()
                .any(|s| s.format == r.format && s.data == r.data)
        })
    }

    use crate::watch_mac::test_serial;

    /// 텍스트(한글·이모지) — `plain_text_reps` 이름 그대로 왕복.
    #[test]
    fn text_roundtrip_echoes_identically() {
        let _t = test_serial();
        let reps = plain_text_reps("nexa-clip mac 왕복 ✓ 한글·이모지 📋");
        assert_eq!(set_reps(&reps).expect("게시"), 1);
        let snap = watch_mac::read_snapshot().expect("읽기");
        assert!(
            echo_subset(&reps, &snap.reps),
            "게시본이 그대로 돌아와야 에코 승격이 선다 — 읽힌 표현: {:?}",
            snap.reps.iter().map(|r| &r.format).collect::<Vec<_>>()
        );
    }

    /// ★ 다중 표현(표준 UTI + 앱 사설 타입) — Windows 등록 포맷과 같은 계약.
    #[test]
    fn multi_rep_roundtrip_keeps_both() {
        let _t = test_serial();
        let reps = vec![
            RawRep {
                format: "public.utf8-plain-text".into(),
                data: "multi".into(),
            },
            RawRep {
                format: "com.sosomlab.nexa-clip.test".into(),
                data: vec![1, 2, 3, 250],
            },
        ];
        assert_eq!(set_reps(&reps).expect("게시"), 2);
        let snap = watch_mac::read_snapshot().expect("읽기");
        assert!(
            echo_subset(&reps, &snap.reps),
            "사설 타입까지 이름째 돌아와야 원본 붙여넣기(P-2)가 선다 — 읽힌 표현: {:?}",
            snap.reps.iter().map(|r| &r.format).collect::<Vec<_>>()
        );
    }

    /// 이미지(public.png) — 동기화 수신 게시(T-27)와 같은 표현.
    #[test]
    fn png_roundtrip_echoes_identically() {
        let _t = test_serial();
        // 1×1 투명 PNG(최소 유효 서명 + IHDR/IDAT/IEND).
        let png: Vec<u8> = vec![
            0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0x0D, b'I', b'H', b'D', b'R',
            0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 0x1F, 0x15, 0xC4, 0x89, 0, 0, 0, 0x0D, b'I',
            b'D', b'A', b'T', 0x78, 0x9C, 0x62, 0, 1, 0, 0, 5, 0, 1, 0x0D, 0x0A, 0x2D, 0xB4, 0, 0,
            0, 0, b'I', b'E', b'N', b'D', 0xAE, 0x42, 0x60, 0x82,
        ];
        let reps = vec![RawRep {
            format: "public.png".into(),
            data: png,
        }];
        assert_eq!(set_reps(&reps).expect("게시"), 1);
        let snap = watch_mac::read_snapshot().expect("읽기");
        assert!(
            echo_subset(&reps, &snap.reps),
            "PNG가 그대로 돌아와야 이미지 전파 수신 게시가 선다 — 읽힌 표현: {:?}",
            snap.reps.iter().map(|r| &r.format).collect::<Vec<_>>()
        );
    }
}

/// ★ 경로 → 파일 표현 → 경로 **왕복**(09-12) — OS 호출이 없는 순수 검사라 3-OS 모두에서 돈다.
///
/// 이 왕복이 깨지면 받은 파일 항목의 **에코 지문**이 어긋나 되돌려 보내기가 새고
/// (`from_reps`가 같은 바이트를 못 만든다), 목록의 이름 표시도 함께 무너진다.
#[cfg(test)]
mod file_rep_tests {
    use super::*;

    #[test]
    fn file_reps_round_trip_to_paths() {
        let paths = vec![
            "/tmp/보고서 초안.xlsx".to_string(),
            "/tmp/a#b%c.md".to_string(),
        ];
        let reps = file_reps(&paths);
        assert!(!reps.is_empty(), "3-OS 전부 파일 표현을 만든다");
        assert_eq!(
            nclip_core::paths_of(&reps),
            paths,
            "공백·#·% 가 든 이름도 그대로 돌아온다"
        );
    }

    #[test]
    fn empty_paths_make_no_reps() {
        assert!(
            file_reps(&[]).is_empty(),
            "빈 목록으로 표현을 지어내지 않는다"
        );
    }

    /// Windows `CF_HDROP`은 **wide 플래그와 이중 NUL**이 맞아야 탐색기가 읽는다.
    #[cfg(windows)]
    #[test]
    fn hdrop_header_is_wide_and_double_nul_terminated() {
        let reps = file_reps(&["C:\\x.txt".to_string()]);
        let h = reps
            .iter()
            .find(|r| r.format == "CF_HDROP")
            .expect("CF_HDROP");
        assert_eq!(
            u32::from_le_bytes(h.data[..4].try_into().expect("헤더 4B")),
            20
        );
        assert_eq!(
            u32::from_le_bytes(h.data[16..20].try_into().expect("wide 플래그 4B")),
            1
        );
        assert_eq!(
            &h.data[h.data.len() - 4..],
            &[0, 0, 0, 0],
            "경로 NUL + 목록 끝 NUL"
        );
        assert!(
            reps.iter().any(|r| r.format == "Preferred DropEffect"),
            "복사 의도를 못 박는다"
        );
    }
}
