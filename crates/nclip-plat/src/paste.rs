//! 포커스 복원 + 키 주입 어댑터 — ★ **K-1 스파이크**([docs/02 §7](../../../docs/02-roadmap.md)).
//!
//! 외부 crate를 쓰지 않는다(DR-8) — OS 함수를 `#[link]` + `extern`으로 직접 선언한다.
//!
//! | OS | 상태 | 구현 |
//! |---|---|---|
//! | **Windows** | ✅ 구현 | `GetForegroundWindow` → `AttachThreadInput` + `SetForegroundWindow` → `SendInput` |
//! | **macOS** | 🚧 구현(실기 미검증) | `CGEventPost`(⌘V) + `AXIsProcessTrusted` 권한 확인 |
//! | **Linux** | ✅ 구현(08-30) | **X11 `XTest`**(x11rb 순수 Rust) — X11 세션은 `GetInputFocus`→`_NET_ACTIVE_WINDOW`+주입 · **Wayland 세션은 XWayland의 XTest**(Mutter가 가상 입력 장치로 넘긴다) + 포커스 복원은 **컴포지터가 팝업을 닫을 때 돌려준다**(클라이언트는 남의 창을 활성화할 수 없다 — 그래서 **팝업을 먼저 닫는 순서**가 전부다) · `DISPLAY` 없으면 정직히 `WaylandNoInjection` |
//!
//! ## ⚠️ Windows에서 포커스를 되돌리는 건 그냥 안 된다
//!
//! `SetForegroundWindow`는 **아무 프로세스나 부를 수 없다**(포그라운드 강탈 방지).
//! 우리 스레드를 대상 창의 입력 큐에 **붙였다가**(`AttachThreadInput`) 떼는 고전 우회가 필요하다.
//! 이 트릭이 없으면 창이 **깜빡이기만 하고 포커스가 안 간다**.

use nclip_core::{PasteAs, PasteCapability, PasteError, PasteInjector, PasteUnsupported};

/// 이 타깃의 붙여넣기 어댑터.
#[derive(Debug, Default)]
pub struct PlatformPaste {
    target: Option<imp::Target>,
}

impl PlatformPaste {
    /// 새 어댑터.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 기억해 둔 대상의 사람이 읽을 수 있는 이름(진단·스파이크 표시용).
    #[must_use]
    pub fn target_label(&self) -> Option<String> {
        self.target.as_ref().map(imp::label)
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
// 대상 타입이 OS마다 다르다(Linux는 `Clone`만 · mac은 `Copy`) — 한 벌의 코드로 둔다.
#[allow(clippy::clone_on_copy)]
impl PlatformPaste {
    /// 같은 대상을 가리키는 사본 — 워커 스레드가 순차 붙여넣기를 돌릴 때 쓴다(10-05 · T-41 ④).
    #[must_use]
    pub fn detached(&self) -> Self {
        Self {
            target: self.target.clone(),
        }
    }

    /// ★ 포커스 복원 + 키 주입을 **워커에서** 한다(10-05 · T-41 ④ · DR-41 "UI 스레드는 기다리지 않는다").
    ///
    /// Linux의 복원은 컴포지터가 포커스를 돌려줄 때까지 150ms를 쉬고, 주입은 포털에 D-Bus 왕복을 한다 —
    /// UI 스레드에서 하면 그동안 창·트레이·단축키가 멎는다(세션이 죽어 다시 여는 경우는 더 길다).
    /// 결과는 `done`으로 알린다(워커 스레드에서 불린다).
    pub fn restore_and_paste_detached<F>(&self, as_: PasteAs, done: F)
    where
        F: FnOnce(Result<(), PasteError>) + Send + 'static,
    {
        let target = self.target.clone();
        let spawned = std::thread::Builder::new()
            .name("nclip-paste".into())
            .spawn(move || {
                let r = match target {
                    None => Err(PasteError::TargetGone),
                    Some(_) if sandboxed("붙여넣기 키") => Ok(()),
                    Some(t) => imp::restore(&t).and_then(|()| imp::send_paste(as_)),
                };
                done(r);
            });
        if let Err(e) = spawned {
            eprintln!("붙여넣기: 워커 생성 실패({e})");
        }
    }
}

/// 시험용 파스텔보드를 쓰는 중이면 키를 보내지 않는다(12-26) — 키는 실제 맨 앞 앱으로 간다.
fn sandboxed(what: &str) -> bool {
    let on = crate::clipboard::test_sandboxed();
    if on {
        println!("{what}: 보내지 않음 — 시험용 파스텔보드(NEXA_CLIP_TEST_PASTEBOARD)");
    }
    on
}

impl PasteInjector for PlatformPaste {
    fn capability(&self) -> PasteCapability {
        imp::capability()
    }

    fn capture_focus(&mut self) -> bool {
        self.target = imp::foreground();
        self.target.is_some()
    }

    fn restore_and_paste(&mut self, as_: PasteAs) -> Result<(), PasteError> {
        let Some(target) = self.target.as_ref() else {
            return Err(PasteError::TargetGone);
        };
        if sandboxed("붙여넣기 키") {
            return Ok(());
        }
        imp::restore(target)?;
        imp::send_paste(as_)
    }

    fn send_newline(&mut self) -> Result<(), PasteError> {
        if self.target.is_none() {
            return Err(PasteError::TargetGone);
        }
        if sandboxed("줄바꿈 키") {
            return Ok(());
        }
        imp::send_newline()
    }
}

// ───────────────────────────── Windows ─────────────────────────────
#[cfg(windows)]
mod imp {
    use super::{PasteAs, PasteCapability, PasteError, PasteUnsupported};

    pub(super) type Target = isize; // HWND

    const VK_SHIFT: u16 = 0x10;
    const VK_CONTROL: u16 = 0x11;
    const VK_MENU: u16 = 0x12; // Alt
    const VK_LWIN: u16 = 0x5B;
    const VK_RWIN: u16 = 0x5C;
    const VK_V: u16 = 0x56;
    const VK_RETURN: u16 = 0x0D;
    const KEYEVENTF_KEYUP: u32 = 0x0002;
    const INPUT_KEYBOARD: u32 = 1;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct KeyBdInput {
        vk: u16,
        scan: u16,
        flags: u32,
        time: u32,
        extra: usize,
    }

    /// `INPUT` — 유니온이 `MOUSEINPUT`(더 크다) 기준이라 꼬리 패딩이 필요하다.
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Input {
        kind: u32,
        ki: KeyBdInput,
        _mouse_tail: [u8; 8],
    }

    // ★ 크기가 틀리면 SendInput이 조용히 0을 돌려준다 — 컴파일 시점에 잡는다.
    #[cfg(target_pointer_width = "64")]
    const _: () = assert!(core::mem::size_of::<Input>() == 40);

    // ★ 겹치는 선언(SetForegroundWindow·CreateWindowExW)은 crate::win32 한 곳에만.
    use crate::win32::{CreateWindowExW, SetForegroundWindow};

    #[link(name = "user32")]
    extern "system" {
        fn GetForegroundWindow() -> isize;
        fn IsWindow(hwnd: isize) -> i32;
        fn IsHungAppWindow(hwnd: isize) -> i32;
        fn GetWindowThreadProcessId(hwnd: isize, pid: *mut u32) -> u32;
        fn AttachThreadInput(attach: u32, attach_to: u32, do_attach: i32) -> i32;
        fn SendInput(count: u32, inputs: *const Input, size: i32) -> u32;
        fn GetWindowTextW(hwnd: isize, buf: *mut u16, max: i32) -> i32;
        fn GetAsyncKeyState(vk: i32) -> i16;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentThreadId() -> u32;
    }

    pub(super) fn capability() -> PasteCapability {
        PasteCapability::Full {
            backend: "win32-sendinput",
        }
    }

    pub(super) fn foreground() -> Option<Target> {
        let h = unsafe { GetForegroundWindow() };
        (h != 0).then_some(h)
    }

    pub(super) fn label(t: &Target) -> String {
        let mut buf = [0u16; 128];
        let n = unsafe { GetWindowTextW(*t, buf.as_mut_ptr(), buf.len() as i32) };
        if n <= 0 {
            return format!("hwnd {t:#x}");
        }
        String::from_utf16_lossy(&buf[..n as usize])
    }

    pub(super) fn restore(target: &Target) -> Result<(), PasteError> {
        let hwnd = *target;
        if unsafe { IsWindow(hwnd) } == 0 {
            return Err(PasteError::TargetGone);
        }
        // ★ 응답 없는 창에는 붙지 않는다(12-25 · 원격 세션 멈춤 3단계) — `AttachThreadInput`은 두 스레드의 입력
        //   처리를 한데 묶는다. 대상 스레드가 메시지를 안 퍼 가는 동안 묶이면 **우리 UI 스레드의 입력도 같이 선다**
        //   (붙였다 떼는 호출 자체가 그 스레드를 기다리기도 한다). 원격 데스크톱 창이 클립보드 왕복으로 굳어 있는
        //   때가 바로 이 경우다. 주입은 포기하고 알린다 — 클립보드에는 이미 실려 있어 사용자가 직접 붙일 수 있다.
        if unsafe { IsHungAppWindow(hwnd) } != 0 {
            return Err(PasteError::Os(
                "대상 창이 응답하지 않습니다 — 주입 생략".into(),
            ));
        }
        unsafe {
            // ★ AttachThreadInput 없이 SetForegroundWindow만 부르면 깜빡이고 만다.
            let target_tid = GetWindowThreadProcessId(hwnd, core::ptr::null_mut());
            let me = GetCurrentThreadId();
            let attached = target_tid != 0 && target_tid != me;
            if attached {
                AttachThreadInput(me, target_tid, 1);
            }
            let ok = SetForegroundWindow(hwnd);
            if attached {
                AttachThreadInput(me, target_tid, 0);
            }
            if ok == 0 {
                return Err(PasteError::Os("SetForegroundWindow 실패".into()));
            }
            // ★ 포그라운드 전환은 비동기다(10-10 Windows E2E · 메모장에 글이 있을 때 Ctrl+V가 사라짐 — 복원 직후 바로
            //   SendInput을 쏘면 입력이 **아직 전 창(팝업)에 묶인 큐**로 가 버린다 · K-1 spike는 600ms 뒤라 통과).
            //   mac(SETTLE)·Linux(150ms)처럼 **대상이 실제로 포그라운드가 될 때까지** 짧게 기다린다(최대 250ms · 10ms 간격) +
            //   입력 큐가 옮겨 앉을 60ms. UI 스레드를 길게 잡지 않는다(상한 310ms · 보통 수십 ms).
            for _ in 0..25 {
                if GetForegroundWindow() == hwnd {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            std::thread::sleep(std::time::Duration::from_millis(60));
        }
        Ok(())
    }

    pub(super) fn send_paste(as_: PasteAs) -> Result<(), PasteError> {
        // ★ 평문도 **Ctrl+V**다(08-31 사용자 실기 "⇧Enter가 팝업만 다시 연다").
        //   재적재가 이미 평문 표현만 올렸으므로 Ctrl+V로 충분하고, Ctrl+Shift+V를 쏘면
        //   그 조합은 **우리 자신의 전역 단축키**(RegisterHotKey)라 대상 앱 대신 우리가
        //   가로채 팝업이 도로 열린다. Linux(포털 RemoteDesktop)도 같은 이유로 Ctrl+V만 쏜다.
        let _ = as_; // 방식 차이는 재적재된 클립보드 내용이 이미 담고 있다(4모드 배선은 T-15b).
        send_chord(true, VK_V)
    }

    /// ★ 줄바꿈(09-08) — Enter 한 번(수식 키 없이 · 쥐고 있는 물리 수식 키는 잠시 뗀다).
    pub(super) fn send_newline() -> Result<(), PasteError> {
        send_chord(false, VK_RETURN)
    }

    /// 키 한 번 — `with_ctrl`이면 Ctrl을 감싼다. 사용자가 쥔 물리 수식 키를 앞뒤로 뗐다 되누른다.
    fn send_chord(with_ctrl: bool, vk_main: u16) -> Result<(), PasteError> {
        let mut seq: Vec<Input> = Vec::with_capacity(12);
        let key = |vk: u16, up: bool| Input {
            kind: INPUT_KEYBOARD,
            ki: KeyBdInput {
                vk,
                scan: 0,
                flags: if up { KEYEVENTF_KEYUP } else { 0 },
                time: 0,
                extra: 0,
            },
            _mouse_tail: [0; 8],
        };
        // ★ 사용자가 아직 쥐고 있는 물리 수식 키를 먼저 뗀다(⇧Enter·⇧클릭 직후엔 Shift가,
        //   단축키 직후엔 Ctrl+Shift가 눌린 채다) — 안 떼면 주입한 Ctrl+V와 합쳐져
        //   Ctrl+Shift+V = 우리 전역 단축키가 되거나(팝업 재열림), Win+V(OS 클립보드 기록)가
        //   된다. 끝나면 되눌러 물리 상태와 재동기화한다(다음 실제 keyup이 짝을 찾게).
        //   ★ 줄바꿈(Enter)은 Ctrl 없이 쏘므로 쥐고 있는 Ctrl도 뗀다(Ctrl+Enter = 앱마다 다른 뜻).
        let mut watch = vec![VK_SHIFT, VK_MENU, VK_LWIN, VK_RWIN];
        if !with_ctrl {
            watch.push(VK_CONTROL);
        }
        let held: Vec<u16> = watch
            .into_iter()
            .filter(|&vk| (unsafe { GetAsyncKeyState(i32::from(vk)) } as u16) & 0x8000 != 0)
            .collect();
        for &vk in &held {
            seq.push(key(vk, true));
        }
        if with_ctrl {
            seq.push(key(VK_CONTROL, false));
        }
        seq.push(key(vk_main, false));
        seq.push(key(vk_main, true));
        if with_ctrl {
            seq.push(key(VK_CONTROL, true));
        }
        for &vk in &held {
            seq.push(key(vk, false));
        }

        let sent = unsafe {
            SendInput(
                seq.len() as u32,
                seq.as_ptr(),
                core::mem::size_of::<Input>() as i32,
            )
        };
        if sent as usize != seq.len() {
            return Err(PasteError::Os(format!(
                "SendInput {sent}/{} 만 주입됨",
                seq.len()
            )));
        }
        Ok(())
    }

    /// 콘솔 창 핸들 — 있으면 그걸 먼저 쓴다(가장 단순한 경로).
    fn console_window() -> Option<isize> {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetConsoleWindow() -> isize;
        }
        let h = unsafe { GetConsoleWindow() };
        (h != 0).then_some(h)
    }

    /// ★ 스파이크 전용 — **포커스를 실제로 빼앗는다**.
    ///
    /// ⚠️ Windows Terminal 같은 최신 호스트에서는 `GetConsoleWindow`가 0이거나
    /// 그 창을 포그라운드로 못 올린다. 그러면 **탈취가 실패해 대상이 계속 포그라운드로 남고,
    /// 결과적으로 복원 경로(`AttachThreadInput`)가 검증되지 않는다** — 통과처럼 보이는데
    /// 실은 아무것도 안 한 것이다.
    ///
    /// 그래서 콘솔이 안 되면 **임시 최상위 창을 잠깐 띄워** 진짜로 포커스를 가져온다.
    pub(super) fn steal_focus_to_self() -> bool {
        if let Some(h) = console_window() {
            if unsafe { SetForegroundWindow(h) } != 0 {
                return true;
            }
        }
        temp_window_steal()
    }

    /// 임시 최상위 창으로 포커스를 가져온다(만들고 → 올리고 → 지운다).
    fn temp_window_steal() -> bool {
        const WS_EX_TOPMOST: u32 = 0x0000_0008;
        const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
        const WS_POPUP: u32 = 0x8000_0000;
        const SW_SHOW: i32 = 5;

        #[link(name = "user32")]
        extern "system" {
            fn ShowWindow(hwnd: isize, cmd: i32) -> i32;
            fn DestroyWindow(hwnd: isize) -> i32;
        }

        // 미리 등록된 시스템 클래스 "STATIC"을 쓴다 — 클래스 등록·wndproc이 필요 없다.
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        let title: Vec<u16> = "nexa-clip spike\0".encode_utf16().collect();
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                class.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                0,
                0,
                1,
                1,
                0,
                0,
                0,
                core::ptr::null(),
            )
        };
        if hwnd == 0 {
            return false;
        }
        unsafe {
            ShowWindow(hwnd, SW_SHOW);
            let r = SetForegroundWindow(hwnd);
            // 짧게 붙잡았다가 지운다 — 남겨 두면 이 창이 포그라운드를 계속 쥔다.
            std::thread::sleep(std::time::Duration::from_millis(150));
            DestroyWindow(hwnd);
            r != 0
        }
    }

    // 미사용 경고 방지(다른 타깃과 시그니처를 맞추기 위한 항목).
    #[allow(dead_code)]
    fn _unused(_: PasteUnsupported) {}
}

// ───────────────────────────── macOS ─────────────────────────────
#[cfg(target_os = "macos")]
mod imp {
    use super::{PasteAs, PasteCapability, PasteError, PasteUnsupported};

    /// 대상 앱의 PID.
    pub(super) type Target = i32;

    const KVK_ANSI_V: u16 = 0x09;
    const KVK_RETURN: u16 = 0x24;
    const FLAG_COMMAND: u64 = 1 << 20;
    const HID_EVENT_TAP: u32 = 0;

    type CFTypeRef = *mut core::ffi::c_void;

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventSourceCreate(state: i32) -> CFTypeRef;
        fn CGEventCreateKeyboardEvent(src: CFTypeRef, keycode: u16, keydown: bool) -> CFTypeRef;
        fn CGEventSetFlags(event: CFTypeRef, flags: u64);
        fn CGEventPost(tap: u32, event: CFTypeRef);
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFRelease(cf: CFTypeRef);
    }

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXIsProcessTrusted() -> bool;
    }

    /// 프런트모스트 앱 PID·활성화는 AppKit이 필요하다. objc 런타임을 직접 부른다
    /// (objc2 의존을 피한다 — DR-8).
    mod appkit {
        use super::CFTypeRef;

        #[link(name = "objc", kind = "dylib")]
        extern "C" {
            fn objc_getClass(name: *const u8) -> CFTypeRef;
            fn sel_registerName(name: *const u8) -> CFTypeRef;
        }
        // AppKit 프레임워크를 링크해야 NSWorkspace 클래스가 로드된다.
        #[link(name = "AppKit", kind = "framework")]
        extern "C" {}

        extern "C" {
            fn objc_msgSend();
        }

        // ⚠️ 크레이트가 `forbid(unsafe_op_in_unsafe_fn)` — `unsafe fn` 안에서도 블록이 필요하다.
        unsafe fn cls(name: &[u8]) -> CFTypeRef {
            unsafe { objc_getClass(name.as_ptr()) }
        }
        unsafe fn sel(name: &[u8]) -> CFTypeRef {
            unsafe { sel_registerName(name.as_ptr()) }
        }

        unsafe fn send0(recv: CFTypeRef, s: &[u8]) -> CFTypeRef {
            unsafe {
                let f: unsafe extern "C" fn(CFTypeRef, CFTypeRef) -> CFTypeRef =
                    core::mem::transmute(objc_msgSend as *const ());
                f(recv, sel(s))
            }
        }

        unsafe fn send0_i32(recv: CFTypeRef, s: &[u8]) -> i32 {
            unsafe {
                let f: unsafe extern "C" fn(CFTypeRef, CFTypeRef) -> i32 =
                    core::mem::transmute(objc_msgSend as *const ());
                f(recv, sel(s))
            }
        }

        unsafe fn send1_bool(recv: CFTypeRef, s: &[u8], arg: u64) -> bool {
            unsafe {
                let f: unsafe extern "C" fn(CFTypeRef, CFTypeRef, u64) -> bool =
                    core::mem::transmute(objc_msgSend as *const ());
                f(recv, sel(s), arg)
            }
        }

        /// 지금 프런트모스트 앱의 PID.
        pub(super) fn frontmost_pid() -> Option<i32> {
            unsafe {
                let ws = send0(cls(b"NSWorkspace\0"), b"sharedWorkspace\0");
                if ws.is_null() {
                    return None;
                }
                let app = send0(ws, b"frontmostApplication\0");
                if app.is_null() {
                    return None;
                }
                let pid = send0_i32(app, b"processIdentifier\0");
                (pid > 0).then_some(pid)
            }
        }

        /// PID로 앱을 활성화한다(`NSRunningApplication` · `activateAllWindows`).
        pub(super) fn activate_pid(pid: i32) -> bool {
            unsafe {
                let f: unsafe extern "C" fn(CFTypeRef, CFTypeRef, i32) -> CFTypeRef =
                    core::mem::transmute(objc_msgSend as *const ());
                let app = f(
                    cls(b"NSRunningApplication\0"),
                    sel(b"runningApplicationWithProcessIdentifier:\0"),
                    pid,
                );
                if app.is_null() {
                    return false;
                }
                // NSApplicationActivateAllWindows | IgnoringOtherApps
                send1_bool(app, b"activateWithOptions:\0", 0b11)
            }
        }
    }

    /// ★ 손쉬운 사용 권한 요청 대화상자(09-04 실기 — 재서명마다 권한이 풀려 사용자가 설정을
    /// 뒤지던 것): 미허용이면 **OS 표준 대화상자**가 뜨고 항목이 목록에 등록/갱신된다
    /// (`AXIsProcessTrustedWithOptions` + `kAXTrustedCheckOptionPrompt`). 반환 = 지금 허용 여부.
    pub(super) fn prompt_trust() -> bool {
        use std::ffi::c_void;
        #[link(name = "CoreFoundation", kind = "framework")]
        extern "C" {
            static kCFTypeDictionaryKeyCallBacks: [usize; 6];
            static kCFTypeDictionaryValueCallBacks: [usize; 5];
            static kCFBooleanTrue: CFTypeRef;
            fn CFDictionaryCreate(
                alloc: CFTypeRef,
                keys: *const CFTypeRef,
                values: *const CFTypeRef,
                count: isize,
                key_cb: *const c_void,
                value_cb: *const c_void,
            ) -> CFTypeRef;
        }
        #[link(name = "ApplicationServices", kind = "framework")]
        extern "C" {
            static kAXTrustedCheckOptionPrompt: CFTypeRef;
            fn AXIsProcessTrustedWithOptions(options: CFTypeRef) -> bool;
        }
        // SAFETY: CF 상수는 프레임워크가 소유한 불변 전역 · 만든 사전은 짝 맞춰 해제.
        unsafe {
            if AXIsProcessTrusted() {
                return true;
            }
            let keys = [kAXTrustedCheckOptionPrompt];
            let vals = [kCFBooleanTrue];
            let dict = CFDictionaryCreate(
                std::ptr::null_mut(),
                keys.as_ptr(),
                vals.as_ptr(),
                1,
                (&raw const kCFTypeDictionaryKeyCallBacks).cast(),
                (&raw const kCFTypeDictionaryValueCallBacks).cast(),
            );
            if dict.is_null() {
                return false;
            }
            let ok = AXIsProcessTrustedWithOptions(dict);
            CFRelease(dict);
            ok
        }
    }

    /// 지금 손쉬운 사용이 허용돼 있는가(대화상자 없음).
    pub(super) fn is_trusted() -> bool {
        unsafe { AXIsProcessTrusted() }
    }

    /// ★ 낡은 TCC 항목 정리(09-07 사용자 실기 — `brew upgrade` 뒤 토글이 **ON인데 붙여넣기 불가**,
    /// 껐다 켜고 재시작해도 그대로 · 항목을 `−`로 지우고 다시 켜야 통했다):
    /// TCC는 앱을 번들 ID + **코드 서명 요구사항**으로 기억한다. 애드혹 서명은 요구사항이 바이너리
    /// 해시(`designated => cdhash H"…"`)라 업그레이드로 바이너리가 바뀌면 이전 항목이 새 앱과 맞지
    /// 않는다 — 토글은 `auth_value`만 바꾸고 요구사항은 옛것이라 무효. 처방은 항목 **삭제**뿐이므로
    /// 대화상자를 띄우기 **전에** 우리 번들 ID로 `tccutil reset`을 돌린다(sudo 불요 · 항목이 없어도
    /// 무해 · 거부 상태였다면 사라졌다가 대화상자가 같은 OFF로 다시 만든다 = 오늘과 같은 UX).
    /// Cask `postflight`도 같은 일을 하지만(업그레이드 시점) `.dmg` 직접 설치·수동 교체는 여기서만
    /// 잡힌다. 번들 밖(`cargo run`)은 번들 ID가 없어 건너뛴다. 반환 = 리셋한 번들 ID.
    /// 근본 처방은 안정 서명 신원(요구사항이 인증서가 된다 — T-48).
    pub(super) fn reset_stale_trust() -> Option<String> {
        let id = bundle_id()?;
        let out = std::process::Command::new("/usr/bin/tccutil")
            .args(["reset", "Accessibility", &id])
            .output()
            .ok()?;
        out.status.success().then_some(id)
    }

    /// 실행 중인 번들의 `CFBundleIdentifier` — 번들 밖(테스트·`cargo run`)이면 `None`.
    pub(super) fn bundle_id() -> Option<String> {
        const UTF8: u32 = 0x0800_0100; // kCFStringEncodingUTF8
        #[link(name = "CoreFoundation", kind = "framework")]
        extern "C" {
            fn CFBundleGetMainBundle() -> CFTypeRef;
            fn CFBundleGetIdentifier(bundle: CFTypeRef) -> CFTypeRef;
            fn CFStringGetCString(
                s: CFTypeRef,
                buf: *mut core::ffi::c_char,
                size: isize,
                enc: u32,
            ) -> bool;
        }
        // SAFETY: Get 계열은 소유권을 넘기지 않는다(해제 없음) · 반환은 전부 nil 관용 검사.
        unsafe {
            let bundle = CFBundleGetMainBundle();
            if bundle.is_null() {
                return None;
            }
            let s = CFBundleGetIdentifier(bundle);
            if s.is_null() {
                return None;
            }
            let mut buf = [0 as core::ffi::c_char; 256];
            if !CFStringGetCString(s, buf.as_mut_ptr(), buf.len() as isize, UTF8) {
                return None;
            }
            let id = core::ffi::CStr::from_ptr(buf.as_ptr())
                .to_string_lossy()
                .into_owned();
            (!id.is_empty()).then_some(id)
        }
    }

    pub(super) fn capability() -> PasteCapability {
        if unsafe { AXIsProcessTrusted() } {
            PasteCapability::Full {
                backend: "mac-cgevent",
            }
        } else {
            PasteCapability::NeedsPermission {
                backend: "mac-cgevent",
                hint:
                    "시스템 설정 → 개인정보 보호 및 보안 → 손쉬운 사용에서 Nexa Clip을 허용하세요",
            }
        }
    }

    pub(super) fn foreground() -> Option<Target> {
        appkit::frontmost_pid()
    }

    pub(super) fn label(t: &Target) -> String {
        format!("pid {t}")
    }

    pub(super) fn restore(target: &Target) -> Result<(), PasteError> {
        if appkit::activate_pid(*target) {
            Ok(())
        } else {
            Err(PasteError::TargetGone)
        }
    }

    pub(super) fn send_paste(as_: PasteAs) -> Result<(), PasteError> {
        if !unsafe { AXIsProcessTrusted() } {
            return Err(PasteError::PermissionDenied {
                hint: "시스템 설정 → 개인정보 보호 및 보안 → 손쉬운 사용",
            });
        }
        // ★ 평문도 **⌘V**다(09-04 mac 실기 "⇧Enter·⇧⌥X 미동작" — Windows 08-31과 같은 결론):
        //   재적재가 이미 평문 표현만 올렸으므로 ⌘V로 충분하고, ⌘⇧V는 앱마다 다른 기능
        //   (TextEdit "스타일 일치"는 ⌥⇧⌘V · 터미널은 없음)이라 어디서도 보장되지 않는다.
        //   방식 차이는 클립보드 내용이 담는다(T-15b · 4모드 = 내용 선별). 플래그를 명시로
        //   박으므로 사용자가 아직 쥔 물리 ⇧/⌥(⇧Enter · ⇧⌥X 직후)는 합성 이벤트에 섞이지 않는다.
        let _ = as_;
        tap(KVK_ANSI_V, FLAG_COMMAND)
    }

    /// ★ 줄바꿈(09-08) — Return 한 번(수식 플래그 0 = 사용자가 쥔 ⇧/⌥와 섞이지 않는다).
    pub(super) fn send_newline() -> Result<(), PasteError> {
        if !unsafe { AXIsProcessTrusted() } {
            return Err(PasteError::PermissionDenied {
                hint: "시스템 설정 → 개인정보 보호 및 보안 → 손쉬운 사용",
            });
        }
        tap(KVK_RETURN, 0)
    }

    /// 키 한 번(누름+뗌) — 플래그를 명시로 박는다.
    fn tap(keycode: u16, flags: u64) -> Result<(), PasteError> {
        unsafe {
            let src = CGEventSourceCreate(1); // kCGEventSourceStateHIDSystemState
            for down in [true, false] {
                let ev = CGEventCreateKeyboardEvent(src, keycode, down);
                if ev.is_null() {
                    return Err(PasteError::Os("CGEvent 생성 실패".into()));
                }
                CGEventSetFlags(ev, flags);
                CGEventPost(HID_EVENT_TAP, ev);
                CFRelease(ev);
            }
            if !src.is_null() {
                CFRelease(src);
            }
        }
        Ok(())
    }

    /// 스파이크 전용 — 우리 프로세스가 포커스를 가져간다.
    pub(super) fn steal_focus_to_self() -> bool {
        appkit::activate_pid(std::process::id() as i32)
    }

    #[allow(dead_code)]
    fn _unused(_: PasteUnsupported) {}

    #[cfg(test)]
    mod tests {
        /// 테스트 실행 파일은 번들이 아니다 — `None`이어야 `reset_stale_trust`가 `tccutil`을 부르지 않는다
        /// (개발 PC의 진짜 권한 항목을 건드리지 않게).
        #[test]
        fn bundle_id_outside_bundle_is_none() {
            assert_eq!(super::bundle_id(), None);
        }
    }
}

// ───────────────────────────── 그 외(Linux 등) ─────────────────────────────
// ───────────────────────────── Linux ─────────────────────────────
/// Linux — X11 `XTest` 키 주입(x11rb · 순수 Rust · 원장 docs/10 §3).
///
/// 두 세션이 갈린다:
/// - **X11 세션**: `GetInputFocus`로 대상 창을 기억 → 팝업이 닫힌 뒤 `_NET_ACTIVE_WINDOW`
///   클라이언트 메시지(EWMH — WM이 포커스·스택 정리) + `SetInputFocus` → XTest `Ctrl+V`.
/// - **Wayland 세션**: 클라이언트는 남의 창을 활성화할 수 없다(xdg-shell 한계). 대신
///   **팝업이 닫히면 컴포지터가 직전 창에 포커스를 돌려준다** — `restore`는 그 정착만
///   기다린다. 주입은 **XWayland의 XTest**(`DISPLAY=:0`) — Mutter는 XTest를 가상 입력
///   장치로 받아 Wayland 네이티브 앱에도 배달한다. `DISPLAY`가 없으면(순수 Wayland) 표준이
///   없으므로 `WaylandNoInjection`.
///
/// 평문(`PasteAs::Plain`)도 `Ctrl+V` — 호스트가 클립보드에 평문 표현만 올린다(Windows
/// 어댑터의 `Ctrl+Shift+V` 관례는 Linux에선 우리 전역 단축키와 겹쳐 쓰지 않는다).
#[cfg(target_os = "linux")]
mod imp {
    use super::{PasteAs, PasteCapability, PasteError, PasteUnsupported};
    use x11rb::connection::Connection as _;
    use x11rb::protocol::xproto::{
        self, ClientMessageEvent, ConnectionExt as _, EventMask, InputFocus,
    };
    use x11rb::protocol::xtest::ConnectionExt as _;
    use x11rb::rust_connection::RustConnection;

    /// 붙여넣기 대상.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub(super) enum Target {
        /// X11 세션 — 포커스 창 id.
        X11 { window: u32 },
        /// Wayland 세션 — 컴포지터가 포커스를 돌려준다(창 id를 알 수 없다).
        Wayland,
    }

    const KEYSYM_V: u32 = 0x76;
    const KEYSYM_RETURN: u32 = 0xff0d;
    const KEYSYM_CONTROL_L: u32 = 0xffe3;
    const KEYSYM_SHIFT_L: u32 = 0xffe1;
    /// evdev `KEY_ENTER`(포털 RemoteDesktop 키코드).
    const EVDEV_KEY_ENTER: i32 = 28;
    const KEY_PRESS: u8 = xproto::KEY_PRESS_EVENT;
    const KEY_RELEASE: u8 = xproto::KEY_RELEASE_EVENT;
    /// Wayland 컴포지터의 포커스 반환·X11 WM의 활성화가 정착할 시간.
    const SETTLE: std::time::Duration = std::time::Duration::from_millis(150);

    fn is_wayland() -> bool {
        std::env::var_os("WAYLAND_DISPLAY").is_some()
    }

    fn has_display() -> bool {
        std::env::var_os("DISPLAY").is_some_and(|d| !d.is_empty())
    }

    fn connect() -> Result<(RustConnection, usize), PasteError> {
        RustConnection::connect(None).map_err(|e| PasteError::Os(format!("X 연결 실패: {e}")))
    }

    pub(super) fn capability() -> PasteCapability {
        if !has_display() && !(is_wayland() && crate::remote_input_linux::available()) {
            return PasteCapability::ClipboardOnly {
                reason: if is_wayland() {
                    PasteUnsupported::WaylandNoInjection
                } else {
                    PasteUnsupported::NoDisplayServer
                },
            };
        }
        // ★ Wayland 세션은 포털 RemoteDesktop이 정식(08-30 실기: ei-portal Xwayland에선
        //   XTest가 앱까지 못 간다). 포털이 없을 때만 XWayland XTest로.
        if is_wayland() && crate::remote_input_linux::available() {
            return PasteCapability::Full {
                backend: "wayland-portal-remotedesktop",
            };
        }
        let Ok((conn, _)) = connect() else {
            return PasteCapability::ClipboardOnly {
                reason: PasteUnsupported::NoDisplayServer,
            };
        };
        let has_xtest = conn
            .xtest_get_version(2, 2)
            .ok()
            .and_then(|c| c.reply().ok())
            .is_some();
        if !has_xtest {
            return PasteCapability::ClipboardOnly {
                reason: PasteUnsupported::NotImplemented,
            };
        }
        PasteCapability::Full {
            backend: if is_wayland() {
                "xwayland-xtest"
            } else {
                "x11-xtest"
            },
        }
    }

    /// ★ 직전 포커스 창이 **터미널**이었는가(10-05 · T-15c) — `foreground`가 팝업을 열기 전에 적어 둔다.
    static TARGET_IS_TERMINAL: std::sync::atomic::AtomicBool =
        std::sync::atomic::AtomicBool::new(false);

    /// `Ctrl+Shift+V`로 붙여넣는 터미널들의 `WM_CLASS`(소문자 · VTE 계열과 요즘 터미널).
    /// xterm·urxvt는 `Ctrl+Shift+V`를 안 받아(Shift+Insert = PRIMARY) 넣지 않는다 — 모르는 것은 `Ctrl+V` 그대로.
    pub(super) fn is_terminal_class(class: &str) -> bool {
        let c = class.to_ascii_lowercase();
        [
            "gnome-terminal",
            "ptyxis",
            "kgx",
            "konsole",
            "xfce4-terminal",
            "mate-terminal",
            "lxterminal",
            "qterminal",
            "tilix",
            "terminator",
            "guake",
            "alacritty",
            "kitty",
            "wezterm",
            "foot",
            "terminology",
            "deepin-terminal",
            "tabby",
            "ghostty",
        ]
        .iter()
        .any(|t| c.contains(t))
    }

    /// X 포커스 창(자식 창일 수 있어 부모를 몇 단 거슬러 오른다)의 `WM_CLASS` 클래스 이름.
    fn focus_class() -> Option<String> {
        let (conn, _) = connect().ok()?;
        let mut win = conn.get_input_focus().ok()?.reply().ok()?.focus;
        if win <= 1 {
            return None; // None(0)·PointerRoot(1) — Wayland 네이티브 앱이 포커스일 때 흔하다.
        }
        for _ in 0..5 {
            if let Some(class) = conn
                .get_property(
                    false,
                    win,
                    xproto::AtomEnum::WM_CLASS,
                    xproto::AtomEnum::STRING,
                    0,
                    256,
                )
                .ok()
                .and_then(|c| c.reply().ok())
                .and_then(|p| {
                    p.value
                        .split(|b| *b == 0)
                        .rfind(|s| !s.is_empty())
                        .map(|s| String::from_utf8_lossy(s).into_owned())
                })
            {
                return Some(class);
            }
            let tree = conn.query_tree(win).ok()?.reply().ok()?;
            if tree.parent == x11rb::NONE || tree.parent == tree.root {
                return None;
            }
            win = tree.parent;
        }
        None
    }

    pub(super) fn foreground() -> Option<Target> {
        // ★ 대상이 터미널인지 적어 둔다(T-15c) — X11·XWayland 창만 알 수 있다. Wayland 네이티브 터미널은
        //   포털이 대상 정체를 주지 않아 알 길이 없다(그때는 `Ctrl+V` 그대로 — 지어내지 않는다).
        let terminal = has_display() && focus_class().is_some_and(|c| is_terminal_class(&c));
        TARGET_IS_TERMINAL.store(terminal, std::sync::atomic::Ordering::Relaxed);
        if is_wayland() && crate::remote_input_linux::available() {
            return Some(Target::Wayland);
        }
        if !has_display() {
            return None;
        }
        if is_wayland() {
            return Some(Target::Wayland);
        }
        let (conn, _) = connect().ok()?;
        let focus = conn.get_input_focus().ok()?.reply().ok()?.focus;
        // None(0)·PointerRoot(1)은 창이 아니다.
        (focus > 1).then_some(Target::X11 { window: focus })
    }

    pub(super) fn label(t: &Target) -> String {
        match t {
            Target::X11 { window } => format!("X11 창 0x{window:x}"),
            Target::Wayland => "(Wayland — 컴포지터가 직전 창으로 되돌림)".into(),
        }
    }

    pub(super) fn restore(t: &Target) -> Result<(), PasteError> {
        match t {
            Target::Wayland => {
                std::thread::sleep(SETTLE);
                Ok(())
            }
            Target::X11 { window } => {
                let (conn, screen) = connect()?;
                let root = conn
                    .setup()
                    .roots
                    .get(screen)
                    .ok_or_else(|| PasteError::Os("X 화면 없음".into()))?
                    .root;
                // 창이 아직 있는가.
                if conn
                    .get_window_attributes(*window)
                    .ok()
                    .and_then(|c| c.reply().ok())
                    .is_none()
                {
                    return Err(PasteError::TargetGone);
                }
                // EWMH `_NET_ACTIVE_WINDOW`(source = 2: 페이저/도구) — WM이 있으면 이것이 정식.
                let atom = conn
                    .intern_atom(false, b"_NET_ACTIVE_WINDOW")
                    .ok()
                    .and_then(|c| c.reply().ok())
                    .map(|r| r.atom);
                if let Some(atom) = atom {
                    let ev = ClientMessageEvent::new(32, *window, atom, [2, 0, 0, 0, 0]);
                    let _ = conn.send_event(
                        false,
                        root,
                        EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
                        ev,
                    );
                }
                // WM이 없을 때의 폴백(둘 다 보내도 무해).
                let _ =
                    conn.set_input_focus(InputFocus::POINTER_ROOT, *window, x11rb::CURRENT_TIME);
                conn.flush()
                    .map_err(|e| PasteError::Os(format!("X flush 실패: {e}")))?;
                std::thread::sleep(SETTLE);
                Ok(())
            }
        }
    }

    pub(super) fn send_paste(_as: PasteAs) -> Result<(), PasteError> {
        let terminal = TARGET_IS_TERMINAL.load(std::sync::atomic::Ordering::Relaxed);
        if is_wayland() && crate::remote_input_linux::available() {
            return if terminal {
                crate::remote_input_linux::tap_ctrl_shift_v()
            } else {
                crate::remote_input_linux::tap_ctrl_v()
            }
            .map_err(PasteError::Os);
        }
        xtest_tap(KEYSYM_V, true, terminal)
    }

    /// ★ 줄바꿈(09-08) — Return 한 번(Ctrl 없이). 포털 세션이면 evdev 코드로, 아니면 XTest.
    pub(super) fn send_newline() -> Result<(), PasteError> {
        if is_wayland() && crate::remote_input_linux::available() {
            return crate::remote_input_linux::tap_key(EVDEV_KEY_ENTER, false)
                .map_err(PasteError::Os);
        }
        xtest_tap(KEYSYM_RETURN, false, false)
    }

    /// XTest 키 한 번 — `with_ctrl`이면 Control_L을, `with_shift`면 Shift_L까지 감싼다(터미널 · T-15c).
    fn xtest_tap(sym: u32, with_ctrl: bool, with_shift: bool) -> Result<(), PasteError> {
        if !has_display() {
            return Err(PasteError::Unsupported(if is_wayland() {
                PasteUnsupported::WaylandNoInjection
            } else {
                PasteUnsupported::NoDisplayServer
            }));
        }
        let (conn, screen) = connect()?;
        let setup = conn.setup();
        let root = setup
            .roots
            .get(screen)
            .ok_or_else(|| PasteError::Os("X 화면 없음".into()))?
            .root;
        let (min, max) = (setup.min_keycode, setup.max_keycode);
        let map = conn
            .get_keyboard_mapping(min, max - min + 1)
            .map(|c| c.reply())
            .map_err(|e| PasteError::Os(format!("키맵 조회 실패: {e}")))?
            .map_err(|e| PasteError::Os(format!("키맵 응답 실패: {e}")))?;
        let per = usize::from(map.keysyms_per_keycode);
        let kc = |sym: u32| {
            find_keycode(&map.keysyms, per, min, sym)
                .ok_or_else(|| PasteError::Os(format!("keysym 0x{sym:x}의 keycode 없음")))
        };
        let ctrl = kc(KEYSYM_CONTROL_L)?;
        let main = kc(sym)?;
        let fake = |ty: u8, code: u8| {
            conn.xtest_fake_input(ty, code, x11rb::CURRENT_TIME, root, 0, 0, 0)
                .map_err(|e| PasteError::Os(format!("XTest 실패: {e}")))
                .map(|_| ())
        };
        let shift = if with_shift {
            Some(kc(KEYSYM_SHIFT_L)?)
        } else {
            None
        };
        if with_ctrl {
            fake(KEY_PRESS, ctrl)?;
        }
        if let Some(sh) = shift {
            fake(KEY_PRESS, sh)?;
        }
        fake(KEY_PRESS, main)?;
        fake(KEY_RELEASE, main)?;
        if let Some(sh) = shift {
            fake(KEY_RELEASE, sh)?;
        }
        if with_ctrl {
            fake(KEY_RELEASE, ctrl)?;
        }
        conn.flush()
            .map_err(|e| PasteError::Os(format!("X flush 실패: {e}")))?;
        // 서버가 처리했는지 왕복 한 번(에러 이벤트는 여기서 드러난다).
        conn.get_input_focus()
            .map(|c| c.reply())
            .map_err(|e| PasteError::Os(format!("X 왕복 실패: {e}")))?
            .map_err(|e| PasteError::Os(format!("X 왕복 응답 실패: {e}")))?;
        Ok(())
    }

    /// keysym → keycode — `GetKeyboardMapping` 표(keycode마다 `per`개 keysym)에서 첫 일치.
    pub(super) fn find_keycode(keysyms: &[u32], per: usize, min: u8, sym: u32) -> Option<u8> {
        if per == 0 {
            return None;
        }
        keysyms
            .chunks(per)
            .position(|row| row.contains(&sym))
            .and_then(|i| u8::try_from(i).ok())
            .and_then(|i| min.checked_add(i))
    }

    pub(super) fn steal_focus_to_self() -> bool {
        false // 창 없는 스파이크에서 흉내 낼 방법이 없다(Wayland) — 실물 팝업으로 검증.
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// ★ X11 경로 실기(자동) — **자기 창을 만들어 포커스를 잡고** XTest로 `Ctrl+V`를
        /// 넣은 뒤 그 창이 KeyPress(Control_L · v)를 받는지 본다. Xvfb에서 사람 없이 돈다:
        /// `Xvfb :99 & DISPLAY=:99 cargo test -p nclip-plat -- --ignored x11_xtest`
        /// (XWayland `:0`에서는 컴포지터가 포커스를 주지 않아 KeyPress가 안 온다 — 그건
        /// 사람이 실제 앱으로 본다 · docs/21 §2-5).
        #[test]
        #[ignore = "X 서버가 필요(Xvfb 수동 실행 전용)"]
        fn x11_xtest_roundtrip_into_own_window() {
            use x11rb::protocol::xproto::{CreateWindowAux, WindowClass};
            use x11rb::protocol::Event;
            let (conn, screen) = connect().expect("X 연결");
            let root_info = conn.setup().roots[screen].clone();
            let win = conn.generate_id().expect("id");
            conn.create_window(
                0,
                win,
                root_info.root,
                0,
                0,
                100,
                100,
                0,
                WindowClass::INPUT_OUTPUT,
                0,
                &CreateWindowAux::new().event_mask(EventMask::KEY_PRESS | EventMask::KEY_RELEASE),
            )
            .expect("create")
            .check()
            .expect("create ok");
            conn.map_window(win).expect("map");
            conn.set_input_focus(InputFocus::POINTER_ROOT, win, x11rb::CURRENT_TIME)
                .expect("focus");
            conn.flush().expect("flush");
            std::thread::sleep(std::time::Duration::from_millis(200));
            // 대상 기억 → 복원 → 주입(어댑터 공개 경로 그대로).
            let target = foreground().expect("포커스 창");
            assert_eq!(target, Target::X11 { window: win });
            restore(&target).expect("복원");
            send_paste(PasteAs::Original).expect("주입");
            // 우리 창에 Control_L·v KeyPress가 도착해야 한다.
            let mut got = Vec::new();
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
            while std::time::Instant::now() < deadline && got.len() < 2 {
                if let Ok(Some(Event::KeyPress(k))) = conn.poll_for_event() {
                    got.push(k.detail);
                } else {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
            }
            let setup = conn.setup();
            let (min, max) = (setup.min_keycode, setup.max_keycode);
            let map = conn
                .get_keyboard_mapping(min, max - min + 1)
                .expect("map")
                .reply()
                .expect("map reply");
            let per = usize::from(map.keysyms_per_keycode);
            let ctrl = find_keycode(&map.keysyms, per, min, KEYSYM_CONTROL_L).expect("ctrl");
            let v = find_keycode(&map.keysyms, per, min, KEYSYM_V).expect("v");
            assert_eq!(got, vec![ctrl, v], "Ctrl 다음 V 순서로 눌려야 한다");
        }

        /// ★ 창 올리기 실기(09-05 · 사람 없이 · 실제 컴포지터 필요) — 관리 창 A·B를 띄우고 B를
        /// 활성화한 뒤 `raise_x11_window(A)`가 A를 `_NET_ACTIVE_WINDOW`로 만드는지 본다(페이저 소스=2가
        /// Mutter 포커스 탈취 방지를 통과함을 증명 = "설정 창이 뒤에 뜸" 수정의 근거).
        /// `DISPLAY=:0 cargo test -p nclip-plat -- --ignored raise_brings_window_to_front --nocapture`
        #[test]
        #[ignore = "실제 컴포지터(Mutter 등) 세션 필요"]
        fn raise_brings_window_to_front() {
            use x11rb::protocol::xproto::{AtomEnum, CreateWindowAux, PropMode, WindowClass};
            use x11rb::wrapper::ConnectionExt as _;
            let (conn, screen) = connect().expect("X 연결");
            let root = conn.setup().roots[screen].root;
            let net_active = conn
                .intern_atom(false, b"_NET_ACTIVE_WINDOW")
                .unwrap()
                .reply()
                .unwrap()
                .atom;
            let make = |name: &str| {
                let w = conn.generate_id().unwrap();
                conn.create_window(
                    0,
                    w,
                    root,
                    0,
                    0,
                    200,
                    150,
                    0,
                    WindowClass::INPUT_OUTPUT,
                    0,
                    &CreateWindowAux::new().event_mask(EventMask::STRUCTURE_NOTIFY),
                )
                .unwrap()
                .check()
                .unwrap();
                let _ = name;
                // WM_HINTS(flags=InputHint · input=true) — 없으면 Mutter가 _NET_ACTIVE_WINDOW로
                // 포커스를 안 준다(입력 안 받는 창으로 본다). 32bit 9워드.
                let wm_hints = conn
                    .intern_atom(false, b"WM_HINTS")
                    .unwrap()
                    .reply()
                    .unwrap()
                    .atom;
                let hints: [u32; 9] = [1, 1, 1, 0, 0, 0, 0, 0, 0];
                conn.change_property32(PropMode::REPLACE, w, wm_hints, wm_hints, &hints)
                    .unwrap();
                conn.map_window(w).unwrap();
                conn.flush().unwrap();
                w
            };
            let a = make("nclip-raise-A");
            let b = make("nclip-raise-B");
            std::thread::sleep(std::time::Duration::from_millis(700));
            // B를 활성화(A가 뒤로) — 우리 수정과 같은 페이저 소스.
            assert!(crate::paste::raise_x11_window(b), "B 올리기 전송");
            std::thread::sleep(std::time::Duration::from_millis(500));
            let active_of = || -> Option<u32> {
                let r = conn
                    .get_property(false, root, net_active, AtomEnum::WINDOW, 0, 1)
                    .ok()?
                    .reply()
                    .ok()?;
                r.value32().and_then(|mut it| it.next())
            };
            let before = active_of();
            // 이제 A를 올린다 — A가 활성이 되어야 한다.
            assert!(crate::paste::raise_x11_window(a), "A 올리기 전송");
            std::thread::sleep(std::time::Duration::from_millis(500));
            let after = active_of();
            let _ = conn.destroy_window(a);
            let _ = conn.destroy_window(b);
            let _ = conn.flush();
            eprintln!("active: before(B)={before:?} after(A)={after:?} · A={a} B={b}");
            assert_eq!(after, Some(a), "raise 뒤 A가 _NET_ACTIVE_WINDOW여야 한다");
        }

        /// keycode 표 해석 — 행 폭 `per`, 첫 일치 행의 keycode = min + 행 번호.
        #[test]
        fn keycode_lookup_reads_rows() {
            // min=8 · per=2 · keycode 8=[a,A] 9=[v,V] 10=[Control_L,0]
            let syms = [0x61, 0x41, 0x76, 0x56, 0xffe3, 0];
            assert_eq!(find_keycode(&syms, 2, 8, 0x76), Some(9));
            assert_eq!(find_keycode(&syms, 2, 8, 0xffe3), Some(10));
            assert_eq!(find_keycode(&syms, 2, 8, 0x7a), None);
            assert_eq!(find_keycode(&syms, 0, 8, 0x76), None);
        }
    }
}

// ───────────────────────────── 기타 ─────────────────────────────
#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
mod imp {
    use super::{PasteAs, PasteCapability, PasteError, PasteUnsupported};

    pub(super) type Target = ();

    pub(super) fn capability() -> PasteCapability {
        PasteCapability::ClipboardOnly {
            reason: PasteUnsupported::NotImplemented,
        }
    }

    pub(super) fn foreground() -> Option<Target> {
        None
    }

    pub(super) fn label(_: &Target) -> String {
        "(미구현)".into()
    }

    pub(super) fn restore(_: &Target) -> Result<(), PasteError> {
        Err(PasteError::Unsupported(PasteUnsupported::NotImplemented))
    }

    pub(super) fn send_paste(_: PasteAs) -> Result<(), PasteError> {
        Err(PasteError::Unsupported(PasteUnsupported::NotImplemented))
    }

    pub(super) fn send_newline() -> Result<(), PasteError> {
        Err(PasteError::Unsupported(PasteUnsupported::NotImplemented))
    }

    pub(super) fn steal_focus_to_self() -> bool {
        false
    }
}

/// Linux/Wayland — 포털 `RemoteDesktop` 세션을 **미리** 연다(첫 회 권한 대화창을 시작 때
/// 받기 위해 · `token_path` = `restore_token` 보관 파일). 다른 OS·X11 = no-op.
pub fn warm_up(token_path: Option<std::path::PathBuf>) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        if std::env::var_os("WAYLAND_DISPLAY").is_some() && crate::remote_input_linux::available() {
            if let Some(p) = token_path {
                crate::remote_input_linux::configure_token_path(p);
            }
            return crate::remote_input_linux::ensure_session();
        }
    }
    #[cfg(target_os = "macos")]
    {
        // ★ 손쉬운 사용 권한(09-04) — 없으면 OS 대화상자를 띄운다(허용하면 재시작 없이 동작).
        //   ★ 09-07: 대화상자 **전에** 낡은 TCC 항목을 지운다(brew upgrade 뒤 "토글 ON인데 안 됨" —
        //   애드혹 서명 = cdhash 요구사항이라 바이너리가 바뀌면 옛 항목이 무효 · 삭제만 통한다).
        if !imp::is_trusted() {
            let reset = imp::reset_stale_trust();
            if !imp::prompt_trust() {
                let tail = match reset {
                    Some(id) => format!(" · 낡은 권한 항목 정리함({id})"),
                    None => String::new(),
                };
                return Err(format!(
                    "손쉬운 사용 권한 미허용 — 시스템 대화상자를 띄웠습니다(허용하면 재시작 없이 붙여넣기 동작){tail}"
                ));
            }
        }
    }
    let _ = token_path;
    Ok(())
}

/// 스파이크 전용 — 팝업이 포커스를 뺏는 순간을 흉내 낸다.
///
/// 실물에서는 창이 뜨면서 자연히 일어나는 일이라, 창 없이 그 왕복을 검증하려고 둔다.
/// ★ Linux/X11 — 창을 **페이저 소스(source=2)로** 앞에 올린다(09-05 사용자 실기 "설정 창이 뒤에
/// 뜨고 준비됨 알림만"). winit `focus_window()`는 `_NET_ACTIVE_WINDOW`를 소스=1(앱)로 보내
/// Mutter 포커스 탈취 방지에 막힌다 — 창이 뒤에 깔리고 셸이 "앱이 준비되었습니다" 알림을 띄운다.
/// 페이저(=2)는 사용자 도구로 취급돼 항상 존중된다(붙여넣기 포커스 복원과 같은 EWMH 경로).
/// Wayland 네이티브 창엔 X 창 id가 없어 호출측이 거른다(토큰 경로가 맡는다).
#[cfg(target_os = "linux")]
#[must_use]
pub fn raise_x11_window(xid: u32) -> bool {
    use x11rb::connection::Connection as _;
    use x11rb::protocol::xproto::{ClientMessageEvent, ConnectionExt as _, EventMask};
    let Ok((conn, screen)) = x11rb::rust_connection::RustConnection::connect(None) else {
        return false;
    };
    let Some(root) = conn.setup().roots.get(screen).map(|s| s.root) else {
        return false;
    };
    let Some(atom) = conn
        .intern_atom(false, b"_NET_ACTIVE_WINDOW")
        .ok()
        .and_then(|c| c.reply().ok())
        .map(|r| r.atom)
    else {
        return false;
    };
    // data[0]=2(페이저 소스) · data[1]=타임스탬프(0=CURRENT_TIME) — restore와 동일.
    let ev = ClientMessageEvent::new(32, xid, atom, [2u32, 0, 0, 0, 0]);
    let ok = conn
        .send_event(
            false,
            root,
            EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
            ev,
        )
        .is_ok();
    let _ = conn.flush();
    ok
}

#[must_use]
/// ★ 창을 진짜 포그라운드로(09-01 사용자 실기 "트레이 클릭 시 창이 뒤로 숨음") —
/// Windows는 포그라운드 권한 규칙 때문에 `focus_window()`만으로는 작업표시줄만
/// 깜박인다. K-1 복원과 같은 AttachThreadInput 문법을 재사용한다.
/// 다른 OS는 no-op(컴포지터/WM이 알아서 — Linux는 wlactivate 경로가 담당).
pub fn force_foreground(hwnd: isize) -> bool {
    #[cfg(windows)]
    {
        imp::restore(&hwnd).is_ok()
    }
    #[cfg(not(windows))]
    {
        let _ = hwnd;
        false
    }
}

pub fn spike_steal_focus() -> bool {
    imp::steal_focus_to_self()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 대상을 기억하지 않고 붙여넣기를 시도하면 **조용히 성공하지 않는다**.
    #[test]
    fn paste_without_capture_fails_loudly() {
        let mut p = PlatformPaste::new();
        assert_eq!(
            p.restore_and_paste(PasteAs::Original),
            Err(PasteError::TargetGone)
        );
    }

    /// capability는 언제나 답을 준다(패닉·무응답 없음) — 온보딩 점검이 여기 의존한다.
    #[test]
    fn capability_answers() {
        let p = PlatformPaste::new();
        let c = p.capability();
        // 어느 변형이든 진단 가능한 정보를 담는다.
        match c {
            PasteCapability::Full { backend } => assert!(!backend.is_empty()),
            PasteCapability::NeedsPermission { backend, hint } => {
                assert!(!backend.is_empty());
                assert!(!hint.is_empty(), "권한 안내가 비어 있으면 사용자가 막힌다");
            }
            PasteCapability::ClipboardOnly { .. } => {}
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod terminal_tests {
    /// ★ T-15c — 터미널 클래스만 `Ctrl+Shift+V` 대상이다(모르는 것·xterm은 `Ctrl+V` 그대로).
    #[test]
    fn terminal_classes_are_recognised() {
        for c in [
            "Gnome-terminal",
            "org.gnome.Ptyxis",
            "konsole",
            "Alacritty",
            "kitty",
            "org.wezfurlong.wezterm",
        ] {
            assert!(super::imp::is_terminal_class(c), "{c}");
        }
        for c in ["XTerm", "URxvt", "Code", "DesktopEditors", "firefox", ""] {
            assert!(!super::imp::is_terminal_class(c), "{c}");
        }
    }
}
