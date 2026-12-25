//! `nclip-plat` — 플랫폼 경계. **OS 의존은 전부 여기 하나에 격리**된다.
//!
//! [`nclip_core`]가 선언한 포트를 OS별로 구현한다. 나머지 크레이트는 3타깃 공통이다.
//!
//! ## ⚠️ 이 프로젝트 난이도가 여기 모인다
//!
//! | 항목 | 상태 | 근거 |
//! |---|---|---|
//! | **클립보드 감시** | 🆕 신규 — beep에는 읽기/쓰기만 있고 **watch가 없다** | [docs/20 §3-1](../../../docs/20-implementation-spec.md) |
//! | **전역 단축키** | 🆕 신규 | [docs/20 §3-3](../../../docs/20-implementation-spec.md) |
//! | **직전 포커스 창 복원 + 키 주입** | 🆕 신규 · ★ **K-1 리스크** | [docs/02 §7](../../../docs/02-roadmap.md) |
//! | 클립보드 읽기/쓰기 · 트레이 · 자동시작 | ♻ beep 이식 예정 | [docs/13 §2-5](../../../docs/13-ui-reuse-from-beep.md) |
#![forbid(unsafe_op_in_unsafe_fn)]
#![cfg_attr(test, allow(clippy::unwrap_used))]

pub mod autostart;
pub mod clipboard;
pub mod console;
/// ★ Dock 노출 제어(T-12e mac — activation policy). 다른 OS no-op.
pub mod dock;
/// ★ 호스트명(09-03 — 기기 표시 이름 기본값 원료 · beep host.rs 이식).
pub mod host;
#[cfg(target_os = "linux")]
pub mod hotkey_linux;
pub mod imgdec;
/// ★ X 서버 키 상태(포커스 잔향 게이트의 원천 · 09-27).
#[cfg(target_os = "linux")]
pub mod keystate_x11;
pub mod launch;
/// ★ 진단 로그 파일 싱크(11-08 · T-42) — `adv.log`가 켜지면 stdout·stderr를 데이터 폴더 `diag.log`로.
pub mod logfile;
/// ★ 창 투명도(11-06 · nexa-dir3 T-102 이식) — 레이어드 알파 · NSWindow alphaValue · `_NET_WM_WINDOW_OPACITY`.
pub mod opacity;
pub mod paste;
pub mod paths;
#[cfg(target_os = "linux")]
pub mod remote_input_linux;
pub mod screen;
pub mod theme;
pub mod tray;
pub mod watch;
pub mod wayland_probe;
// Linux는 순수 판정(타깃 정규화·지문)이 있어 다른 OS의 test 빌드에도 넣는다
// (autostart의 cfg 선례 — 순수부는 어디서든 검증한다).
/// EMF → RGBA(GDI 래스터화 · 09-02 — PPT 글상자 렌더 미리보기).
#[cfg(windows)]
pub mod emf;
/// Linux 클립보드 직접 구현(x11rb + XFIXES — T-14 본편 · docs/29 §6).
#[cfg(all(unix, not(target_os = "macos")))]
pub(crate) mod selection_x11;
/// ★ T-12e4 — 단일 인스턴스 가드(뮤텍스/flock · 둘째 실행 = 열기 위임).
pub mod single;
#[cfg(any(all(unix, not(target_os = "macos")), test))]
pub mod watch_linux;
#[cfg(target_os = "macos")]
pub mod watch_mac;
#[cfg(windows)]
pub mod watch_win;
#[cfg(windows)]
pub(crate) mod win32;
/// ★ GAP-042 — winit 0.30.13 `TaskbarCreated` 교착 우회(서브클래스 선처리 · 11-04 nexa-dir3 이식).
#[cfg(windows)]
pub mod wintaskbar;
pub mod wlactivate;

/// 시험용 파스텔보드 이름(mac `NEXA_CLIP_TEST_PASTEBOARD` · 12-26) — 다른 OS는 늘 `None`.
#[must_use]
pub fn watch_test_pasteboard() -> Option<&'static str> {
    #[cfg(target_os = "macos")]
    {
        watch_mac::test_pasteboard()
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}
