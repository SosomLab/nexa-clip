//! S1 퀵 팝업 1단(T-18) — ★ **전역 단축키 → 커서 위치 팝업 → 고르면 붙는다**.
//!
//! 제품의 존재 이유가 걸린 왕복(K-1)이 처음으로 실데이터와 이어지는 자리다:
//! 단축키(트레이 스레드 `RegisterHotKey`) → **포커스 기억**([`nclip_plat::paste`]) →
//! 팝업(장식 없는 최상위 창 · 커서 위치 — DR-24) → ↑↓/타이핑 검색 → Enter →
//! **재적재 + 포커스 복원 + `Ctrl+V` 주입**.
//!
//! | 키 | 동작 |
//! |---|---|
//! | 타이핑 | 검색(라벨 부분 일치 · 대소문자 무시) |
//! | `↑`/`↓` | 선택 이동(선택이 보이게 따라 내려간다) |
//! | `Enter` | ★ **원본** — 표현 전부 재적재(DR-35) |
//! | `⇧Enter` | ★ **평문** — 평문 표현만(없으면 정직하게 거절) |
//! | `Esc` · 포커스 잃음 | 닫기(아무것도 안 붙인다) |
//!
//! 목록 렌더는 [`demo`](crate::demo)의 S1 화법(간략 보기)을 실데이터로 옮긴 것이다.
//! 가변 높이 가상화·미리보기 패널은 T-18 본편에서.

use nclip_core::history::History;
use nclip_core::{current_lang, tr, ClipKind, Lang, Msg, PasteAs};
use nexa_ctl::controls::{Control as _, ScrollBars, TextBox};
use nexa_ctl::draw::{DrawCtx, FontSlot};
use nexa_ctl::event::{InputEvent as CtlEvent, Key as CtlKey};
use nexa_ctl::geom::Rect;
use nexa_ctl::raster::RasterCtx;
use nexa_ctl::theme::Theme;
use nexa_ctl::widget::{Invalidations, Widget as _};
use nexa_ctl::ViewMode;
use nexa_gfx::{Font, Surface};

use std::num::NonZeroU32;
use std::rc::Rc;

use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId, WindowLevel};

/// ★ 단축키(09-07 사용자 확정 · 09-08 설정 승격) — 표기·판정 모두 [`crate::keys::Keymap`](설정 `key.*`)에서
///   나온다. 보이는 것은 한 벌, 손에 익는 것은 그 OS(DR-2) — 기본값이 OS별(`Ctrl+n` · mac `⌘n`).
///   물리 키 **자리**로 잡는다(09-07): AZERTY처럼 숫자에 Shift가 필요한 배열, mac `⌥1`이 `¡`로 오는 경우,
///   한글 자판 전부에서 같은 자리가 같은 키다.
/// 팝업 논리 크기 — 목록 ~9행.
const POPUP_W: f64 = 380.0;
const POPUP_H: f64 = 400.0;
/// 푸터 높이(논리 px) — 힌트 1줄 · ★ 스택이 쌓이면 2줄(09-08 · 변형 4종 + 담기 키를 전부 보인다).
const FOOTER_H: f32 = 24.0;
const FOOTER_STACK_H: f32 = 40.0;

/// 팝업에서 셸로 되돌리는 행동.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum PopupAction {
    /// 아무 일 없음(내부 처리 완료).
    None,
    /// 닫아 달라(Esc·포커스 잃음·X) — 붙여넣기 없음.
    Close,
    /// ★ 검색 방식 선택(09-04 드롭다운) — 셸이 `find.mode`에 쓴다.
    SearchMode(&'static str),
    /// ★ 설정 창 열기(09-07 사용자 — `Ctrl+,` · mac `⌘,` · docs/04 §2-1 키맵) — 셸이 팝업을 닫고 설정 창을 띄운다.
    OpenSettings,
    /// ★ 핀 지정/해제(10-17 사용자 — "붙여넣기 팝업 상태에서 Pin 지정/해제") — 값 = 항목 id. `key.pin`(Ctrl+P ·
    ///   mac ⌘P) 또는 거터(핀 점 자리) 클릭. 셸이 이력·저장소에 반영하고 팝업은 **열린 채** 같은 항목을 다시 고른다.
    TogglePin(u64),
    /// ★ 선택 항목 삭제(11-08 · T-47 잔여 · `key.delete` 공용 · CopyQ/Maccy 관례) — 셸이 이력·저장소에서 지우고 팝업은
    ///   **열린 채** 같은 자리(다음 행)를 고른다(`on_item_removed`).
    Delete(u64),
    /// ★ 보기 전환(12-12 · `key.view_*`) — 팝업은 이미 바꿨다 · 셸이 `ui.popup_view`에 저장한다(값 = 보기 코드).
    SetViewMode(&'static str),
    /// ★ 메인창 열기(11-08 · T-47 잔여 · `key.main_window`) — 셸이 팝업을 닫고(포커스 복원 · 붙여넣기 없음) 메인창을 띄운다.
    OpenMain,
    /// ★ 붙여넣기 스택(09-03 ③ — Ditto 화법): 담은 순서대로 **순차** 붙여넣기.
    ///   09-08 사용자: 원본/평문 × 항목 사이 줄바꿈(`Alt+Enter` · `Shift+Alt+Enter`).
    PickStack {
        /// 담은 순서의 항목 id.
        ids: Vec<u64>,
        /// 원본 또는 평문.
        as_: PasteAs,
        /// 항목 사이에 Enter 한 번.
        newline: bool,
    },
    /// ★ 항목 선택 — `index`는 **이력 인덱스**(필터를 통과해 되돌린 값).
    Pick {
        /// 이력 인덱스(0 = 최신).
        index: usize,
        /// ★ 붙여넣기 방식(T-15b · 09-01 확정: ⇧=평문 · Ctrl=개체 · Alt=경로).
        as_: PasteAs,
    },
}

/// 목록 한 행(그리기용 사본) — 이력을 빌리지 않고 스냅숏으로 들어 수명을 끊는다.
struct Row {
    hist_index: usize,
    /// 항목 id — ★ 스택 표시가 인덱스 흔들림 없이 붙게(09-03 ③).
    id: u64,
    /// ★ 핀 — 메인창과 같은 구획·표시(09-02 사용자 "메인과 동일하게").
    pinned: bool,
    kind: ClipKind,
    label: String,
    copies: u32,
    /// ★ 다른 기기에서 받은 항목(09-04) — 번호 아래 녹색 점(메인창과 동일).
    remote: bool,
    /// 내용 열쇠(병합) · 출처(메타).
    key: u64,
    origin: Option<String>,
    /// ★ 섬네일 치수(09-04 · 30 §4) — 화소는 공유 캐시에서 그릴 때 꺼낸다.
    thumb_dims: Option<(u32, u32)>,
    /// 본문(평문 순위 → SVG 추출) — Rich 본문·이미지 라벨 뒤 식별 보조(09-02).
    plain: Option<String>,
    /// 표시 치수(문서 논리 크기 · 09-02 — 메인과 같은 배율 규약).
    img_dims: Option<(u32, u32)>,
    /// ★ 리치 런(T-18d 1단 · 메인과 동일).
    rich: Option<Vec<Vec<nclip_core::richtext::Run>>>,
}

pub(crate) struct Popup {
    window: Option<Rc<Window>>,
    ctx: Option<softbuffer::Context<Rc<Window>>>,
    surface: Option<softbuffer::Surface<Rc<Window>, Rc<Window>>>,
    font: Font,
    /// ★ 고정폭 글꼴(09-04) — 리치 런 Mono 슬롯.
    font_mono: Option<Font>,
    /// ★ 섬네일 공유 캐시(09-04 · 30 §4).
    thumbs: Option<crate::thumbs::Thumbs>,
    theme: Theme,
    scale: f32,
    /// ★ 검색 입력(09-02 — "메인 검색창의 모든 기능을 팝업에도") — 이식 `TextBox`
    ///   정식 편집기: 캐럿·드래그 선택·×지우기·우클릭 편집 메뉴·IME preedit.
    search: TextBox,
    /// 검색 자리글을 넣은 언어(T-89 · 11-14) — 실행 중 언어 변경을 그리기 때 따라간다.
    search_lang: Lang,
    /// ★ 검색 방식 드롭다운(09-04) — 메인과 동일.
    mode_drop: nexa_ctl::controls::IconDropdown,
    /// 캐럿 깜박임 위상(셸이 500ms마다 돌린다).
    caret_phase: bool,
    /// 필터 통과 행(최신이 위).
    rows: Vec<Row>,
    /// ★ 병합 보기(09-04) — 메인창 설정과 동일.
    dedup: bool,
    /// 선택(rows 인덱스).
    sel: usize,
    /// ★ 목록 세로 스크롤(**픽셀** · 09-02 실기 — 메인과 동일 규약).
    scroll: i32,
    /// 휠 소수 델타 누적기(터치패드).
    wheel_frac: f32,
    /// ★ 고속 스크롤 가속기(11-03 · `scroll.fast` · nexa-ctl 전역 설정을 그때그때 읽는다).
    accel: nexa_ctl::ScrollAccel,
    /// ★ 목록 오버레이 스크롤바(자동 숨김 · 09-02).
    bars: ScrollBars,
    /// ★ 보기 모드(`ui.popup_view` · 기본 Rich — 09-02 사용자 확정).
    view: ViewMode,
    /// ★ 스택 선택(id · 선택 순서 유지 — 09-03 ③): Enter = 순서대로 붙여넣기.
    marked: Vec<u64>,
    /// ★ 열 때 쓸 크기(**논리 px** · `ui.popup_w/h` — 09-02 "마지막 크기 기억" · 09-04 mac 실기
    ///   "열 때마다 커진다" = 물리 px 저장이 Retina/외장 배율 차이에 곱해지던 것 → 배율 독립으로).
    pref_size: Option<(u32, u32)>,
    /// 마지막 실측 크기(Resized에서 갱신) — 닫을 때 셸이 저장.
    last_size: Option<(u32, u32)>,
    /// 행 시작 y 누적합(len = rows+1) — Rich 가변 행(메인과 같은 규약).
    row_offs: Vec<i32>,
    shift: bool,
    ctrl: bool,
    alt: bool,
    /// ⌘(mac)/Win — 창 안 키맵 판정용(09-07·09-08): 붙여넣기 수식 변형은 여전히 ⇧/Ctrl/Alt(09-01 확정).
    meta: bool,
    /// ★ 창 안 키맵(09-08 · 설정 `key.*`) — 셸이 바뀔 때마다 넘긴다.
    keymap: crate::keys::Keymap,
    /// ★ 한 번이라도 포커스를 받았는가 — **생성 직후의 `Focused(false)`로 닫히지 않게**.
    ///   (잠금 화면·창 관리자에 따라 초기 이벤트 순서가 다르다 — 08-28 실기.)
    was_focused: bool,
    /// 연 시각 — ★ **단축키의 `v`가 검색창으로 새는 것**을 막는 유예 기준(08-28 실기).
    ///   ★ 09-05(T-15d): `Focused(true)`에서 **다시 찍는다** — Linux(XWayland)는 창 맵→포커스 왕복이
    ///   150ms를 쉽게 넘겨 유예가 포커스 전에 끝나 있었다.
    opened_at: std::time::Instant,
    /// ★ 열린 뒤 **오토리피트가 아닌** 키 누름을 봤는가(09-05 T-15d) — 그 전의 repeat는 단축키 손이
    ///   아직 안 떨어진 X 서버 오토리피트(`v`/`c` 연속 입력)라 버린다.
    fresh_press: bool,
    /// ★ 포커스 잔향 게이트(09-27) — 포커스 때 이미 눌려 있던 키는 해제까지 입력이 아니다([`crate::keys::FocusResidue`]).
    ///   `fresh_press`만으로는 GNOME/XWayland의 **고착 키**(해제가 영영 안 옴 · 첫 리피트가 `repeat: false`)를 못 막았다.
    residue: crate::keys::FocusResidue,
    /// ★ 잔향 프로브 창(09-27) — 포커스 뒤 이 시각까지 틱·비(非)누름 이벤트마다 X 서버 키 상태를 물어 잔향을 묶는다.
    ///   첫 진짜 입력(admitted Pressed)이 오면 닫는다. `None` = 안 묻는다.
    probe_until: Option<std::time::Instant>,
    /// 마지막 프로브 시각(틱이 16ms라 30ms 간격으로 죈다).
    probe_last: Option<std::time::Instant>,
    /// ★ 고착 풀기 창(10-04) — 잔향에 글자 키가 남아 있는 동안 이 시각까지 X 서버를 되물어, 수식키가 다 떼어졌는데
    ///   글자 키만 남아 있으면 **누름 + 뗌을 한 번 주입**해 푼다(창이 열릴 때마다 한 번).
    unstick_until: Option<std::time::Instant>,
    /// 이번 열림에서 고착 풀기를 이미 시도했는가.
    unstick_done: bool,
    /// 고착 모양(수식키는 떼어졌는데 글자 키만 남음)이 처음 보인 시각 — [`STUCK_CONFIRM`] 동안 이어져야 푼다.
    stuck_since: Option<std::time::Instant>,
    /// ★ 잔향 때문에 IME 이벤트를 버린 적이 있는가(10-04) — 잔향이 풀리면 입력기 조합 상태를 비운다.
    ime_gated: bool,
    /// 이번 열림에서 잔향에 글자 키가 있었는가 — 풀리는 순간을 알아채기 위한 표식.
    had_letters: bool,
    /// 잔향이 풀린 뒤에도 IME 이벤트를 잠깐 더 버리는 시한([`IME_GRACE`]).
    ime_grace_until: Option<std::time::Instant>,
    /// 마지막 커서 위치(winit은 클릭 이벤트에 좌표를 싣지 않는다).
    cursor: (i32, i32),
    /// ★ 검색 색인(09-04) — id → 소문자 검색문(셸이 채운다 · 없으면 라벨로).
    search_idx: Option<crate::search_index::SearchIndex>,
    /// ★ 검색 방식(09-04 · 설정 `find.mode`).
    search_mode: nclip_core::search::Mode,
    /// ★ 행 hover 페이드(09-04 사용자 — 메인과 동일): 의도 코얼레싱(70ms · 휠 안정 120ms) + 상태 레이어 6%.
    row_fade: nexa_ctl::tokens::HoverFade,
    row_intent: nexa_ctl::tokens::HoverIntent<usize>,
    /// ★ 사용자가 선택·화면을 직접 옮겼다(11-16 · ↑/↓ · 휠 · 거터/Ctrl 클릭) — 이 뒤로는 이력 변경 통지가 와도
    ///   **선택을 맨 위로 되돌리지 않고** 같은 항목(id)을 지킨다. 열 때 false.
    nav_moved: bool,
    /// ★ 이력 변경으로 행 배열이 실제로 바뀐 시각(11-16) — 직후 [`ROW_SHIFT_GUARD`] 동안의 행 클릭은 버린다
    ///   (사용자가 보고 누른 프레임과 판정 행이 한 칸 어긋나 **옆 항목이 붙여넣어지던** 틈).
    rows_shifted_at: Option<std::time::Instant>,
    /// ★ 마지막 명령 뒤로 한 번 그렸는가(11-16 · 기동 명령 순차 실행의 동기점 — 설정 창 `painted`와 같은 뜻).
    painted: bool,
    /// ★ 자동 시험 중(11-16 · 기동 명령 `popup.open`) — 포커스를 잃어도 닫지 않는다(시험이 포커스를 쥐지 않는다).
    hold_open: bool,
}

/// 행이 밀린 직후 클릭을 버리는 시간 — 사람의 반응 지연(보고 → 누름)보다 조금 길게.
const ROW_SHIFT_GUARD: std::time::Duration = std::time::Duration::from_millis(350);

/// ★ 이력 변경 뒤 선택할 행(11-16) — `keep`(지킬 항목 id)이 남아 있으면 그 행, 없으면 최신 항목(이력 0번), 그것도
///   없으면 0. `rows` = (id, 이력 인덱스) 순서열.
fn reselect(rows: impl Iterator<Item = (u64, usize)> + Clone, keep: Option<u64>) -> usize {
    keep.and_then(|id| rows.clone().position(|(rid, _)| rid == id))
        .or_else(|| rows.clone().position(|(_, hi)| hi == 0))
        .unwrap_or(0)
}

/// 열림 직후 문자 입력 유예 — 단축키(Ctrl+Shift+V)를 누른 손이 떨어지기 전의
/// 오토리피트·해제 순서 차이로 `v`가 새 창에 배달된다. 사람이 검색을 시작하는
/// 속도보다 짧고, 키 해제보다 길게.
const TYPE_GRACE: std::time::Duration = std::time::Duration::from_millis(150);

/// ★ 잔향 프로브 창(09-27) — 포커스 뒤 이 동안 X 서버 키 상태를 되묻는다. 컴포지터가 단축키 키를 서버에 올리는
/// 시점(실측 포커스 +50~300ms)과 오토리피트 지연(GNOME 최소 100ms · 기본 500ms) 사이를 넉넉히 덮는다.
const PROBE_WINDOW: std::time::Duration = std::time::Duration::from_millis(800);

/// 고착으로 확정하기까지 그 모양이 이어져야 하는 시간(10-05) — 사람이 수식키와 글자 키를 떼는 시차보다 길게.
const STUCK_CONFIRM: std::time::Duration = std::time::Duration::from_millis(200);

/// 잔향이 풀린 뒤 IME 이벤트를 더 버리는 유예(10-04) — 입력기는 비동기라 주입한 누름의 조합이 해제보다 늦게 온다.
const IME_GRACE: std::time::Duration = std::time::Duration::from_millis(150);

/// 포털로 키 누름/뗌을 주입한다(evdev 코드 · 누름 여부 · 뒤 쉼 ms) — UI 스레드는 기다리지 않는다(DR-41).
/// Linux 전용 — 다른 OS는 고착이 생기지 않아 부를 일이 없다(무동작).
fn inject_keys(steps: Vec<(i32, bool, u64)>) {
    #[cfg(target_os = "linux")]
    {
        let _ = std::thread::Builder::new()
            .name("nclip-unstick".into())
            .spawn(move || {
                if let Err(e) = nclip_plat::remote_input_linux::key_seq(&steps) {
                    eprintln!("팝업: 키 주입 실패({e})");
                }
            });
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = steps;
    }
}

/// ★ 고착 풀기 창(10-04) — 포커스 뒤 이 동안 고착된 글자 키를 지켜보다 수식키가 다 떼어지면 푼다.
/// 단축키를 길게 쥐는 손까지 덮되, 끝없이 박동하지 않게 상한을 둔다.
const UNSTICK_WINDOW: std::time::Duration = std::time::Duration::from_secs(5);

/// 좌상단 (x, y)를 **커서가 든 모니터** 안으로 되민다 — 팝업 전체가 화면에 보이게.
///
/// 물리 좌표 기준. 팝업 크기는 논리 상수 × 그 모니터의 배율(창 생성 전이라 창 배율을
/// 모른다 — 모니터 배율이 곧 그 값이다). 커서를 품은 모니터가 없으면(순간적 좌표 이상)
/// 주 모니터, 그것도 없으면 그대로 둔다(fail-soft — 안 뜨는 것보다 낫다).
fn clamp_to_monitor(el: &ActiveEventLoop, x: i32, y: i32, pref: Option<(u32, u32)>) -> (i32, i32) {
    let contains = |m: &winit::monitor::MonitorHandle| {
        let p = m.position();
        let s = m.size();
        x >= p.x
            && y >= p.y
            && x < p.x + i32::try_from(s.width).unwrap_or(i32::MAX)
            && y < p.y + i32::try_from(s.height).unwrap_or(i32::MAX)
    };
    let Some(mon) = el
        .available_monitors()
        .find(contains)
        .or_else(|| el.primary_monitor())
    else {
        return (x, y);
    };
    let scale = mon.scale_factor();
    // ★ 저장된 크기가 있으면 그걸로 클램프(09-02 — 리사이즈 기억과 짝).
    #[allow(clippy::cast_possible_wrap)]
    let (pw, ph) = pref.map_or_else(
        || {
            (
                (POPUP_W * scale).ceil() as i32,
                (POPUP_H * scale).ceil() as i32,
            )
        },
        // 저장값은 논리 px — 이 모니터 배율로 물리 px 환산(클램프는 물리 좌표계).
        |(w, h)| {
            (
                (f64::from(w) * scale).ceil() as i32,
                (f64::from(h) * scale).ceil() as i32,
            )
        },
    );
    // ★ 작업 영역 우선(09-01 사용자 실기 "작업표시줄에 가린다") — Windows는 rcWork,
    //   없으면 모니터 전체로 폴백. 가장자리 5px(논리) 여유도 사용자 요청.
    let (ax, ay, aw, ah) = nclip_plat::screen::work_area_at(x, y).unwrap_or_else(|| {
        let (mp, ms) = (mon.position(), mon.size());
        (
            mp.x,
            mp.y,
            i32::try_from(ms.width).unwrap_or(i32::MAX),
            i32::try_from(ms.height).unwrap_or(i32::MAX),
        )
    });
    let margin = (5.0 * scale).round() as i32;
    let max_x = ax + aw - pw - margin;
    let max_y = ay + ah - ph - margin;
    // 작업 영역보다 팝업이 크면(극단) 좌상단 고정이 최선이다.
    (x.min(max_x).max(ax + margin), y.min(max_y).max(ay + margin))
}

impl Popup {
    /// ★ 고정폭 글꼴 주입(09-04).
    pub(crate) fn set_mono_font(&mut self, font: Option<Font>) {
        self.font_mono = font;
    }

    /// ★ 섬네일 캐시 주입(09-04 · 30 §4).
    pub(crate) fn set_thumbs(&mut self, thumbs: crate::thumbs::Thumbs) {
        self.thumbs = Some(thumbs);
    }

    /// ★ 검색 색인 주입(09-04).
    pub(crate) fn set_search_index(&mut self, idx: crate::search_index::SearchIndex) {
        self.search_idx = Some(idx);
    }

    /// ★ 검색 방식 동기(09-04) — 바뀌었을 때만 true.
    pub(crate) fn set_search_mode(&mut self, mode: nclip_core::search::Mode) -> bool {
        if self.search_mode == mode {
            return false;
        }
        self.search_mode = mode;
        let mut inv = Invalidations::default();
        self.mode_drop.set_value(mode.code(), &mut inv);
        self.redraw();
        true
    }

    /// 셸이 캐시를 채운 뒤 — 창이 있으면 다시 그린다.
    pub(crate) fn redraw_now(&self) {
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }

    pub(crate) fn new(font: Font) -> Self {
        let mode_drop = crate::mode_drop::build(&font, "fuzzy");
        Self {
            mode_drop,
            window: None,
            ctx: None,
            surface: None,
            font,
            font_mono: None,
            thumbs: None,
            theme: Theme::dark(),
            scale: 1.0,
            search: {
                let mut t = TextBox::new(tr(current_lang(), Msg::SearchHint)).with_clearable();
                t.set_focused(true);
                t
            },
            search_lang: current_lang(),
            caret_phase: true,
            rows: Vec::new(),
            dedup: true,
            sel: 0,
            scroll: 0,
            wheel_frac: 0.0,
            accel: nexa_ctl::ScrollAccel::new(),
            bars: ScrollBars::new(),
            view: ViewMode::Rich,
            marked: Vec::new(),
            pref_size: None,
            last_size: None,
            row_offs: Vec::new(),
            shift: false,
            ctrl: false,
            alt: false,
            meta: false,
            keymap: crate::keys::Keymap::default(),
            was_focused: false,
            opened_at: std::time::Instant::now(),
            fresh_press: false,
            residue: crate::keys::FocusResidue::default(),
            probe_until: None,
            probe_last: None,
            unstick_until: None,
            unstick_done: false,
            stuck_since: None,
            ime_gated: false,
            had_letters: false,
            ime_grace_until: None,
            cursor: (0, 0),
            search_mode: nclip_core::search::Mode::Fuzzy,
            search_idx: None,
            row_fade: nexa_ctl::tokens::HoverFade::default(),
            row_intent: nexa_ctl::tokens::HoverIntent::default(),
            nav_moved: false,
            rows_shifted_at: None,
            painted: false,
            hold_open: false,
        }
    }

    /// ★ ↑/↓ 한 칸(11-16) — 키 처리와 기동 명령(`popup.key:up|down`)이 **같은 본문**을 쓴다(시험이 실제 경로를 탄다).
    pub(crate) fn nav_step(&mut self, down: bool) {
        self.nav_moved = true;
        if down {
            if self.sel + 1 < self.rows.len() {
                self.sel += 1;
            }
        } else {
            self.sel = self.sel.saturating_sub(1);
        }
        self.ensure_visible();
        self.redraw();
    }

    /// 자동 시험용 — 포커스를 잃어도 닫지 않게(기동 명령으로 연 팝업만 · 닫을 때 풀린다).
    pub(crate) fn set_hold_open(&mut self, on: bool) {
        self.hold_open = on;
    }

    /// 마지막 [`Self::clear_painted`] 뒤로 그렸는가 · 다시 그리기 요청(기동 명령 틱).
    pub(crate) fn painted(&self) -> bool {
        self.painted
    }
    pub(crate) fn clear_painted(&mut self) {
        self.painted = false;
        self.redraw();
    }

    /// ★ 자체 시험용 덤프(11-16 · 기동 명령 `popup.dump:<파일>` · 설정 창 `dump_text`와 같은 `이름=값` 줄):
    ///   `open` · `rows` · `sel` · `sel_id` · `sel_hist` · `sel_label` · `scroll` · `max_scroll` · `nav_moved` · `query`,
    ///   이어서 행마다 `row<순번>=<id>:<이력 인덱스>:<라벨 앞 40자>`. 입력 주입 없이 선택 상태를 판정하기 위한 것.
    pub(crate) fn dump_text(&self) -> String {
        let clean = |t: &str| -> String {
            t.chars()
                .take(40)
                .map(|c| if c.is_whitespace() { '_' } else { c })
                .collect()
        };
        let sel = self.rows.get(self.sel);
        let mut out = format!(
            "open={}\nfocused={}\nview={}\nrows={}\nsel={}\nsel_id={}\nsel_hist={}\nsel_label={}\nscroll={}\nmax_scroll={}\nnav_moved={}\nquery={}\n",
            self.is_open(),
            self.window.as_ref().is_some_and(|w| w.has_focus()),
            self.view.code(),
            self.rows.len(),
            self.sel,
            sel.map_or(0, |r| r.id),
            sel.map_or_else(|| "-".to_string(), |r| r.hist_index.to_string()),
            sel.map_or_else(String::new, |r| clean(&r.label)),
            self.scroll,
            self.max_scroll(),
            self.nav_moved,
            self.search.display_text(),
        );
        for (i, r) in self.rows.iter().enumerate() {
            out.push_str(&format!(
                "row{i}={}:{}:{}\n",
                r.id,
                r.hist_index,
                clean(&r.label)
            ));
        }
        out
    }

    /// ★ 행 오프셋을 **지금 rows에 맞춘다**(11-16) — 예전에는 paint에서만 다시 만들어, `refresh` 뒤 다음 프레임
    ///   전까지 클릭 판정(`row_at`)·`ensure_visible`이 낡은 오프셋에 새 rows를 맞췄다. 창이 없으면(열기 전) 건너뛴다.
    fn sync_offsets(&mut self) {
        if let Some(w) = self.window.as_ref().map(|w| w.inner_size().width as i32) {
            self.rebuild_offsets(w);
        }
    }

    /// 스크롤 상한(px) — 전체 높이 − 목록 높이.
    fn max_scroll(&self) -> i32 {
        let Some(vp) = self.list_vp() else { return 0 };
        (*self.row_offs.last().unwrap_or(&0) - vp.h).max(0)
    }

    /// 좌표 → 목록 행(rows 인덱스) — 그리기와 같은 자(scale 기반)를 쓴다.
    fn row_at(&self, x: i32, y: i32) -> Option<usize> {
        let Some(win) = &self.window else { return None };
        let size = win.inner_size();
        let px = |v: f32| (v * self.scale).round() as i32;
        let (header_h, footer_h) = (px(38.0), self.footer_h());
        let list_bot = size.height as i32 - footer_h;
        if x < 0 || x >= size.width as i32 || y < header_h || y >= list_bot {
            return None;
        }
        let ly = y - header_h + self.scroll.max(0);
        if self.row_offs.len() < 2 || ly >= *self.row_offs.last().unwrap_or(&0) {
            return None;
        }
        let vi = self
            .row_offs
            .partition_point(|&o| o <= ly)
            .saturating_sub(1);
        (vi < self.rows.len()).then_some(vi)
    }

    /// 행 높이(px) — 모드별 명목치(Compact·Plain은 그대로 행 높이 · Rich는 휠 노치 기준).
    fn row_h(&self) -> i32 {
        let pt = match self.view {
            ViewMode::Rich => 76.0,
            ViewMode::Compact => 30.0,
            ViewMode::Plain => 22.0,
        };
        ((self.scale * pt).round() as i32).max(1)
    }

    /// ★ 보기 모드 적용(`ui.popup_view` — 열 때마다 셸이 읽어 넘긴다 · 09-02).
    /// 선택 행을 화면 안으로 — 키 이동 몷(09-02 · paint 스냅 제거의 짝).
    /// ★ 스택 표시 토글(09-03 ③) — 이미 있으면 빼고, 없으면 **선택 순서대로** 뒤에 붙인다.
    fn toggle_mark(&mut self, vi: usize) {
        let Some(row) = self.rows.get(vi) else { return };
        let id = row.id;
        if let Some(pos) = self.marked.iter().position(|&m| m == id) {
            self.marked.remove(pos);
        } else {
            self.marked.push(id);
        }
        self.redraw();
    }

    fn ensure_visible(&mut self) {
        let Some(win) = &self.window else { return };
        if self.sel + 1 >= self.row_offs.len() {
            return;
        }
        let px = |v: f32| (v * self.scale).round() as i32;
        let list_h = ((win.inner_size().height as i32 - self.footer_h()) - px(38.0)).max(1);
        let (top, bot) = (self.row_offs[self.sel], self.row_offs[self.sel + 1]);
        if top < self.scroll {
            self.scroll = top;
        } else if bot > self.scroll + list_h {
            self.scroll = bot - list_h;
        }
    }

    /// ★ 병합(중복 제외) 보기 — 메인창 설정(`ui.dedup_view`)을 그대로 따른다(09-04).
    pub(crate) fn set_dedup(&mut self, on: bool) {
        self.dedup = on;
    }

    pub(crate) fn set_view_code(&mut self, code: &str) {
        self.view = ViewMode::from_code(code).unwrap_or(ViewMode::Rich);
    }

    /// ★ 열린 채 보기 전환(12-12 사용자 — 메인창과 같은 `key.view_*`) — 행 높이가 바뀌니 오프셋을 다시 만들고
    ///   선택 행을 화면 안에 둔다. 같은 보기면 `false`(저장 생략).
    pub(crate) fn switch_view(&mut self, v: ViewMode) -> bool {
        if self.view == v {
            return false;
        }
        self.view = v;
        self.row_intent.clear();
        self.row_fade.set(None);
        self.sync_offsets();
        self.scroll = self.scroll.min(self.max_scroll());
        self.ensure_visible();
        self.redraw();
        true
    }

    /// ★ 저장된 크기(물리 px) — 열기 전에 셸이 넣는다(09-02 "마지막 크기 기억").
    pub(crate) fn set_pref_size(&mut self, wh: Option<(u32, u32)>) {
        self.pref_size = wh;
    }

    /// 마지막 실측 크기 — 닫을 때 셸이 저장한다.
    pub(crate) fn last_size(&self) -> Option<(u32, u32)> {
        self.last_size
    }

    /// Rich 이미지 표시 크기 — 메인과 같은 규약(논리 크기 64% · 폭/최대 200px 비율 축소).
    fn rich_fit(&self, ow: i32, oh: i32, content_w: i32) -> (i32, i32) {
        let px = |v: f32| (v * self.scale).round() as i32;
        let max_h = px(200.0);
        let (ow, oh) = ((ow * 16 / 25).max(1), (oh * 16 / 25).max(1));
        let mut dw = ow.min(content_w.max(40));
        let mut dh = (oh * dw / ow).max(1);
        if dh > max_h {
            dw = (dw * max_h / dh).max(1);
            dh = max_h;
        }
        (dw, dh)
    }

    fn content_w_of(&self, w: i32) -> i32 {
        let px = |v: f32| (v * self.scale).round() as i32;
        (w - px(10.0) * 2 - px(30.0)).max(40)
    }

    fn row_height_of(&self, row: &Row, content_w: i32) -> i32 {
        let px = |v: f32| (v * self.scale).round() as i32;
        if self.view != ViewMode::Rich {
            return self.row_h();
        }
        if let Some((tw, th)) = row.thumb_dims {
            #[allow(clippy::cast_possible_wrap)]
            let (ow, oh) = row
                .img_dims
                .map_or((tw.max(1) as i32, th.max(1) as i32), |(a, b)| {
                    (a as i32, b as i32)
                });
            let (_, dh) = self.rich_fit(ow, oh, content_w);
            dh + px(12.0)
        } else {
            let n = row.rich.as_ref().map_or_else(
                || {
                    row.plain
                        .as_deref()
                        .unwrap_or(row.label.as_str())
                        .lines()
                        .take(5)
                        .count()
                },
                |r| r.len().min(5),
            );
            #[allow(clippy::cast_possible_wrap)]
            let n = n.max(1) as i32;
            px(12.0) + px(22.0) * n
        }
    }

    fn rebuild_offsets(&mut self, w: i32) {
        let cw = self.content_w_of(w);
        let mut offs = Vec::with_capacity(self.rows.len() + 1);
        offs.push(0i32);
        let mut acc = 0i32;
        for row in &self.rows {
            acc += self.row_height_of(row, cw);
            offs.push(acc);
        }
        self.row_offs = offs;
    }

    /// 목록 사각형(검색바 아래 · 힌트 줄 위).
    fn list_vp(&self) -> Option<nexa_ctl::geom::Rect> {
        let win = self.window.as_ref()?;
        let sz = win.inner_size();
        let px = |v: f32| (v * self.scale).round() as i32;
        Some(nexa_ctl::geom::Rect::new(
            0,
            px(38.0),
            sz.width as i32,
            (sz.height as i32 - self.footer_h() - px(38.0)).max(1),
        ))
    }

    /// ★ 스크롤바 우선 라우팅(썸 드래그) — 소비되면 true(09-02).
    fn feed_bars(&mut self, event: &WindowEvent) -> bool {
        let Some(vp) = self.list_vp() else {
            return false;
        };
        let Some(ev) = crate::main_win::to_ctl_event(event, self.cursor) else {
            return false;
        };
        if !matches!(
            ev,
            CtlEvent::MouseDown { .. } | CtlEvent::MouseMove { .. } | CtlEvent::MouseUp { .. }
        ) {
            return false;
        }
        let total = *self.row_offs.last().unwrap_or(&0);
        let (_, oy, consumed) =
            self.bars
                .on_event(&ev, vp, vp.w, total, 0, self.scroll, self.scale);
        if oy != self.scroll {
            self.scroll = oy;
            self.redraw();
        } else if consumed {
            self.redraw();
        }
        consumed
    }

    /// 스크롤바 페이드 틱 + ★ 행 hover 의도 수행·페이드(09-04). 반환 = 아직 움직이는 중(셸이 16ms 박동).
    pub(crate) fn tick_ui(&mut self, now_ms: u64) -> bool {
        let probing = self.probe_residue();
        if let Some(r) = self.row_intent.take_due(now_ms) {
            if self.row_fade.current() != Some(r) {
                self.row_fade.set(Some(r));
                self.redraw();
            }
        }
        if self.bars.tick(now_ms) | self.row_fade.tick(now_ms) {
            self.redraw();
        }
        self.row_fade.is_animating() || self.row_intent.is_waiting(now_ms) || probing
    }

    /// ★ 고착 풀기(10-04 사용자 재신고 — "간혹 ㅊ(c) 키가 잡혀 안 떨어진다") — 잔향에 글자 키가 남아 있는 동안
    ///   X 서버를 되물어 ① 서버가 이미 뗐다고 아는 키는 잔향에서 빼고 ② 수식키는 다 떼어졌는데 글자 키만 서버에
    ///   남아 있으면(mutter가 해제를 삼킨 고착) 포털로 **누름 + 뗌**을 한 번 주입해 푼다(뗌만으로는 안 풀린다 ·
    ///   09-27 실측). 잔향이 풀리면 입력기 조합 상태를 비운다. 반환 = 아직 지켜보는 중(16ms 박동 유지).
    fn unstick_tick(&mut self) -> bool {
        let now = std::time::Instant::now();
        // 잔향이 풀린 직후의 짧은 유예 — 주입한 누름의 IME 조합이 뒤늦게 도착한다(입력기는 비동기).
        if let Some(t) = self.ime_grace_until {
            if now < t {
                return true;
            }
            self.ime_grace_until = None;
            self.reset_ime_if_gated();
            return false;
        }
        let Some(until) = self.unstick_until else {
            return false;
        };
        if !self.residue.has_letters() {
            if self.had_letters {
                self.had_letters = false;
                self.ime_grace_until = Some(now + IME_GRACE);
                return true;
            }
            // 프로브 창이 아직 열려 있으면 뒤늦게 잔향이 묶일 수 있다 — 그동안은 창을 유지한다.
            if self.probe_until.is_none() {
                self.unstick_until = None;
            }
            return false;
        }
        self.had_letters = true;
        if now >= until {
            self.unstick_until = None;
            return false;
        }
        if self.residue.sync_released_x11() > 0 && !self.residue.has_letters() {
            return true; // 다음 틱이 유예로 넘긴다
        }
        if !self.unstick_done {
            let stuck = self.residue.stuck_letters_x11();
            if stuck.is_empty() {
                self.stuck_since = None;
            } else if self.stuck_since.get_or_insert(now).elapsed() >= STUCK_CONFIRM {
                // ★ 잠깐 본 것으로는 풀지 않는다(10-05) — 수식키를 먼저 떼고 글자 키를 곧이어 떼는
                //   정상 순서에서도 한순간 같은 모양이 보인다. 그 모양이 이어질 때만 고착이다.
                self.unstick_done = true;
                println!(
                    "팝업: 단축키 글자 키 고착 — 풀기 주입(키 {}개)",
                    stuck.len()
                );
                let steps: Vec<(i32, bool, u64)> = stuck
                    .iter()
                    .flat_map(|c| [(*c, true, 15), (*c, false, 15)])
                    .collect();
                inject_keys(steps);
            }
        }
        true
    }

    /// 잔향 때문에 IME 이벤트를 버렸다면 입력기에 남은 조합 글자를 지운다(버린 "ㅊ"가 다음 글자와 합쳐지지 않게).
    ///
    /// 입력기를 껐다 켜서 비우면 한/영 상태까지 초기화돼(실측 10-04) 사용자가 다시 한글로 바꿔야 한다 —
    /// 그래서 **BackSpace 한 번**을 주입한다: 조합 중인 자모는 입력기가 받아 지우고 창에는 오지 않는다.
    /// IME 이벤트를 버린 적이 없으면(영문 상태) 아무것도 하지 않는다 — 검색창의 글자를 건드리지 않는다.
    fn reset_ime_if_gated(&mut self) {
        if !self.ime_gated {
            return;
        }
        self.ime_gated = false;
        const KEY_BACKSPACE: i32 = 14;
        inject_keys(vec![(KEY_BACKSPACE, true, 15), (KEY_BACKSPACE, false, 15)]);
        let mut inv = Invalidations::default();
        self.search.set_preedit("", &mut inv);
        self.redraw();
    }

    /// ★ 잔향 프로브(09-27) — 창이 열려 있으면 X 서버 키 상태를 물어 눌린 키를 잔향으로 묶는다(30ms 간격).
    ///   반환 = 창이 아직 열려 있음(셸이 16ms 박동을 유지하도록).
    fn probe_residue(&mut self) -> bool {
        let unsticking = self.unstick_tick();
        let Some(until) = self.probe_until else {
            return unsticking;
        };
        let now = std::time::Instant::now();
        if now >= until {
            self.probe_until = None;
            return unsticking;
        }
        if self
            .probe_last
            .is_some_and(|t| now.duration_since(t) < std::time::Duration::from_millis(30))
        {
            return true;
        }
        self.probe_last = Some(now);
        let added = self.residue.probe_x11();
        if added > 0 && crate::keys::diag() {
            println!(
                "키진단 팝업 프로브: 잔향 +{added} (총 {}) t+{}ms",
                self.residue.len(),
                self.opened_at.elapsed().as_millis()
            );
        }
        true
    }

    /// 캐럿 깜빡임 위상(셸 타이머) — 바뀌면 다시 그린다.
    /// 다시 그리기(셸 공개 — 언어 등 전역 변경 반영).
    pub(crate) fn redraw_public(&self) {
        self.redraw();
    }

    pub(crate) fn set_caret_phase(&mut self, on: bool) {
        if self.caret_phase != on {
            self.caret_phase = on;
            self.redraw();
        }
    }

    /// 검색 입력에 ctl 이벤트를 넣고, 편집 메뉴 액션·질의 변화를 수확한다.
    /// 질의가 바뀌었으면 true(호출측이 refresh).
    fn feed_search(&mut self, ev: &CtlEvent) -> bool {
        let before = self.search.display_text();
        let mut inv = Invalidations::default();
        self.search.on_event(ev, &mut inv);
        if let Some(act) = self.search.take_edit_ctx() {
            use nexa_ctl::controls::EditCtxAction as A;
            match act {
                // nexa-ctl 10-10: 호스트 추가 메뉴 항목(`set_menu_extras`)은 clip이 쓰지 않는다.
                A::Custom(_) => {}
                A::Copy => {
                    if let Some(t) = self.search.copy_selection() {
                        crate::cliptext::set_text(&t);
                    }
                }
                A::Cut => {
                    if let Some(t) = self.search.cut_selection(&mut inv) {
                        crate::cliptext::set_text(&t);
                    }
                }
                A::Paste => {
                    if let Some(t) = crate::cliptext::get_text() {
                        self.search.paste(t.trim_end_matches('\n'), &mut inv);
                    }
                }
            }
        }
        if !inv.is_empty() {
            self.redraw();
        }
        self.search.display_text() != before
    }

    /// 푸터 높이(물리 px) — 스택이 쌓이면 2줄(09-08).
    fn footer_h(&self) -> i32 {
        let v = if self.marked.is_empty() {
            FOOTER_H
        } else {
            FOOTER_STACK_H
        };
        (v * self.scale).round() as i32
    }

    /// ★ 창 안 키맵 교체(09-08) — 설정이 바뀌면 셸이 준다(표시·판정이 같이 바뀐다).
    pub(crate) fn set_keymap(&mut self, km: crate::keys::Keymap) {
        self.keymap = km;
        self.redraw();
    }

    /// 눌린 수식 키 → 붙여넣기 모드(09-01 확정: ⇧ 평문 · Ctrl 개체 · Alt 경로 · 기본 원본).
    fn paste_mode(&self) -> PasteAs {
        if self.shift {
            PasteAs::Plain
        } else if self.ctrl {
            PasteAs::Object
        } else if self.alt {
            PasteAs::PathOnly
        } else {
            PasteAs::Original
        }
    }

    pub(crate) fn is_open(&self) -> bool {
        self.window.is_some()
    }

    pub(crate) fn window_id(&self) -> Option<WindowId> {
        self.window.as_ref().map(|w| w.id())
    }

    /// 창(투명도 적용 · 11-06) — 셸이 `transparency::apply_pct`에 넘긴다.
    pub(crate) fn window(&self) -> Option<&Window> {
        self.window.as_deref()
    }

    /// 커서 위치(주면)에서 연다 — 검색·선택은 초기화.
    /// 테마 교체(설정 창과 같은 실효값 — `ui.theme` · OS 선호).
    pub(crate) fn set_theme(&mut self, t: Theme) {
        if t.is_dark != self.theme.is_dark {
            self.theme = t;
            self.redraw();
        }
    }

    pub(crate) fn open(&mut self, el: &ActiveEventLoop, at: Option<(i32, i32)>, hist: &History) {
        if self.window.is_some() {
            return;
        }
        self.search.set_text("");
        self.clear_preedit();
        self.search.set_focused(true);
        self.scroll = 0;
        self.marked.clear();
        self.was_focused = false;
        self.opened_at = std::time::Instant::now();
        self.fresh_press = false;
        self.residue.clear();
        self.probe_until = None;
        self.probe_last = None;
        self.unstick_until = None;
        self.unstick_done = false;
        self.stuck_since = None;
        self.ime_gated = false;
        self.had_letters = false;
        self.ime_grace_until = None;
        self.nav_moved = false;
        self.rows_shifted_at = None;
        // ★ 커서 좌표 초기화(11-16) — 지난 세션의 마지막 좌표로 첫 클릭 행을 판정하지 않는다(CursorMoved가 오면 채워진다).
        self.cursor = (-1, -1);
        self.refresh(hist);
        // ★ 열 때 선택 = 최신 항목(핀 구획 뒤에 있어도 · 09-02).
        self.sel = self
            .rows
            .iter()
            .position(|r| r.hist_index == 0)
            .unwrap_or(0);
        let mut attrs = crate::settings_win::win_name(crate::icon::with_icon(
            Window::default_attributes()
                .with_title("Nexa Clip")
                // ★ 타이틀바 표시(09-02 사용자) — 리사이즈도 OS 테두리가 맡는다.
                .with_resizable(true)
                .with_min_inner_size(LogicalSize::new(260.0, 200.0))
                .with_window_level(WindowLevel::AlwaysOnTop)
                // ★ 숨긴 채 만든다(12-12 사용자 — Windows에서 팝업 앞에 빈 창이 떴다 사라짐) — 투명도 적용 ·
                //   첫 그리기를 끝낸 뒤에 보인다(아래). 보이는 창에 레이어드 알파를 거는 순간 내용이 비던 구간 제거.
                .with_visible(false)
                .with_inner_size(LogicalSize::new(POPUP_W, POPUP_H)),
        ));
        // ★ 마지막 크기 복원(논리 px · 09-02 · 09-04 배율 독립) — 기본 크기보다 우선.
        if let Some((pw, ph)) = self.pref_size {
            attrs = attrs.with_inner_size(LogicalSize::new(
                f64::from(pw.max(200)),
                f64::from(ph.max(160)),
            ));
        }
        if let Some((x, y)) = at {
            // 커서 위치(DR-24 기본) — 물리 좌표 그대로(커서가 곧 물리 좌표다).
            // ★ 화면 경계 클램프(08-31 사용자 실기 "우측 하단이면 팝업이 잘린다") —
            //   커서가 든 모니터 안에 **전체가 들어가도록** 좌상단을 되민다.
            let (x, y) = clamp_to_monitor(el, x, y, self.pref_size);
            attrs = attrs.with_position(PhysicalPosition::new(x, y));
        }
        let Ok(win) = el.create_window(attrs) else {
            eprintln!("팝업 창 생성 실패");
            return;
        };
        let win = Rc::new(win);
        // ★ GAP-042: winit 0.30.13 TaskbarCreated 교착 우회 — 창 생성 직후(정적 가드 시험이 건수를 대조).
        let _ = crate::taskbar_guard::guard_taskbar_created(&win);
        // ★ 창 투명도(11-06) — 새 창은 포커스 값(`ui.transparency`)으로 시작한다.
        let _ = crate::transparency::apply(&win);
        self.scale = win.scale_factor() as f32;
        match softbuffer::Context::new(win.clone()) {
            Ok(ctx) => {
                match softbuffer::Surface::new(&ctx, win.clone()) {
                    Ok(s) => self.surface = Some(s),
                    Err(e) => eprintln!("softbuffer surface 실패: {e}"),
                }
                self.ctx = Some(ctx);
            }
            Err(e) => eprintln!("softbuffer context 실패: {e}"),
        }
        win.set_ime_allowed(true); // 한글 조합 이벤트(Ime::Preedit)를 받는다
        self.window = Some(win.clone());
        // ★ 첫 프레임을 그린 뒤에 보인다(12-12) — 숨긴 창에 그린 내용이 남는 백엔드(macOS 레이어 · X11)는 완성된
        //   채로 나타난다. Windows는 숨긴 창의 그리기가 남지 않을 수 있어 보인 직후 같은 차례에 한 번 더 그린다.
        //   Wayland는 `with_visible`·`set_visible`이 no-op(늘 보임)이라 종전과 같다.
        self.paint();
        win.set_visible(true);
        #[cfg(windows)]
        self.paint();
        win.focus_window();
    }

    /// ★ 조합 중 글자 비움(10-17 사용자 신고 — 다른 Windows PC에서 **검색어에 한글 1글자가 닫았다 열어도 남음**):
    ///   조합(preedit) 중에 팝업이 닫히면 입력기가 `Ime::Preedit("")`를 주지 않을 수 있고, `set_text("")`는 본문만
    ///   갈아 끼워 `preedit`가 그대로 남는다 → `display_text()`에 그 글자가 살아 필터까지 걸었다. 열 때·닫을 때 비운다.
    fn clear_preedit(&mut self) {
        let mut inv = Invalidations::default();
        self.search.set_preedit("", &mut inv);
    }

    /// ★ 이력 변경 뒤 **같은 항목을 다시 고른다**(10-17 — 팝업 핀 토글: 핀 구획으로 옮겨 가도 선택이 따라간다).
    pub(crate) fn on_history_changed_keep(&mut self, hist: &History, id: u64) {
        self.refresh(hist);
        self.sel = self
            .rows
            .iter()
            .position(|r| r.id == id)
            .or_else(|| self.rows.iter().position(|r| r.hist_index == 0))
            .unwrap_or(0);
        self.ensure_visible();
        self.redraw();
    }

    /// ★ 항목이 지워진 뒤 갱신(11-08 · T-47 잔여) — 같은 자리(= 다음 행)를 고른다 · 끝이었으면 마지막 행.
    pub(crate) fn on_item_removed(&mut self, hist: &History) {
        let keep = self.sel;
        self.refresh(hist);
        self.sel = keep.min(self.rows.len().saturating_sub(1));
        self.ensure_visible();
        self.redraw();
    }

    /// 거터 폭(핀·수신 점 자리) — 이 안의 클릭은 붙여넣기가 아니라 핀 토글(10-17).
    fn gutter_w(&self) -> i32 {
        (18.0 * self.scale).round() as i32
    }

    pub(crate) fn close(&mut self) {
        self.clear_preedit();
        self.surface = None;
        self.ctx = None;
        self.window = None;
        self.hold_open = false;
        // ★ 뷰 캐시 비움(09-04 · 30 §2 V) — 다음 open이 다시 만든다.
        self.rows = Vec::new();
    }

    /// 이력 → 필터 통과 행 재구성(검색어 변경·이력 변경 시).
    pub(crate) fn refresh(&mut self, hist: &History) {
        // ★ 세대 가드(28 §hover) — 행 인덱스가 바뀌니 낡은 hover 의도·페이드는 버린다.
        self.row_intent.clear();
        self.row_fade.set(None);
        // ★ 검색 = 라벨 + 본문 전체 · `find.mode`(메인과 동일 · 09-04).
        let matcher =
            nclip_core::search::Matcher::new(&self.search.display_text(), self.search_mode);
        self.rows.clear();
        let mut normal = Vec::new();
        let mut i = 0usize;
        while let Some(item) = hist.get(i) {
            let hit = matcher.is_empty()
                || match self
                    .search_idx
                    .as_ref()
                    .and_then(|ix| ix.borrow().get(&item.id).cloned())
                {
                    Some(t) => matcher.matches_lower(&t),
                    None => matcher.matches(&item.label),
                };
            if hit {
                let plain = crate::main_win::plain_of(&item.reps)
                    .or_else(|| nclip_core::capture::svg_text(&item.reps));
                let row = Row {
                    hist_index: i,
                    id: item.id,
                    pinned: item.pinned,
                    kind: item.kind,
                    label: item.label.clone(),
                    copies: item.copies,
                    remote: item
                        .source_app
                        .as_deref()
                        .is_some_and(|s| s.starts_with(crate::dedup::REMOTE_MARK)),
                    key: crate::dedup::content_key_of(item, plain.as_deref()),
                    origin: item.source_app.clone(),
                    thumb_dims: item.thumb_dims(),
                    plain,
                    img_dims: crate::main_win::display_dims(&item.reps)
                        .or_else(|| crate::main_win::parse_dims(&item.label)),
                    rich: nclip_core::richtext::html_runs_of(&item.reps, 6),
                };
                // ★ 핀 먼저(각 구획 최신순) — 메인창의 정렬 계약과 동일(09-02).
                if row.pinned {
                    self.rows.push(row);
                } else {
                    normal.push(row);
                }
            }
            i += 1;
        }
        self.rows.extend(normal);
        // ★ 병합(09-04 사용자 "메인창의 설정대로") — 같은 내용 한 행(로컬 우선 · 복사 수 합).
        if self.dedup {
            let entries: Vec<crate::dedup::Entry> = self
                .rows
                .iter()
                .map(|r| crate::dedup::Entry {
                    key: r.key,
                    remote: r.remote,
                    pinned: r.pinned,
                    rich: r.kind == ClipKind::RichText,
                    origin: r.origin.clone(),
                    copies: r.copies,
                })
                .collect();
            let kept = crate::dedup::merge(&entries);
            let mut rows: Vec<Option<Row>> = std::mem::take(&mut self.rows)
                .into_iter()
                .map(Some)
                .collect();
            self.rows = kept
                .into_iter()
                .filter_map(|k| {
                    let mut r = rows.get_mut(k.keep)?.take()?;
                    r.copies = k.copies;
                    r.remote = k.remote;
                    Some(r)
                })
                .collect();
        }
        if self.sel >= self.rows.len() {
            self.sel = self.rows.len().saturating_sub(1);
        }
        self.sync_offsets();
        self.scroll = self
            .scroll
            .min(self.row_offs.get(self.sel).copied().unwrap_or(0));
    }

    /// ★ 이력이 바뀌었다(새 복사·승격) — **커서를 맨 위로**(방금 것이 첫 줄이고
    /// 선택도 그걸 가리킨다 — 08-28 사용자 요청) + 다시 그린다.
    ///
    /// ★ 11-16 사용자 신고("↑/↓로 옮기면 원래 자리로 돌아가거나 맨 위로 튄다 · 옆 항목이 붙여넣어졌다"):
    ///   이 통지는 새 복사뿐 아니라 **같은 내용 재복사(승격) · 동기화 수신 · 파일 전송 완료(사전 캐시)** 마다 온다.
    ///   사용자가 이미 선택·화면을 옮긴 뒤(`nav_moved`)에는 맨 위로 되돌리지 않고 **같은 항목(id)과 그 화면 위치**를
    ///   지킨다 — 손대지 않았을 때만 예전 계약(최신 항목 선택 · 맨 위)을 따른다.
    pub(crate) fn on_history_changed(&mut self, hist: &History) {
        let before: Vec<u64> = self.rows.iter().map(|r| r.id).collect();
        let keep = self
            .nav_moved
            .then(|| self.rows.get(self.sel).map(|r| r.id))
            .flatten();
        // 선택 행의 화면 위치(행 위쪽 − 스크롤)를 기억했다가 그대로 돌려놓는다.
        let (old_scroll, old_top) = (
            self.scroll,
            self.row_offs.get(self.sel).copied().unwrap_or(0),
        );
        if keep.is_none() {
            self.scroll = 0;
        }
        self.refresh(hist);
        self.sel = reselect(self.rows.iter().map(|r| (r.id, r.hist_index)), keep);
        let kept = keep.is_some_and(|id| self.rows.get(self.sel).is_some_and(|r| r.id == id));
        if kept {
            let new_top = self.row_offs.get(self.sel).copied().unwrap_or(0);
            self.scroll = (old_scroll + (new_top - old_top)).clamp(0, self.max_scroll());
        } else {
            if keep.is_some() {
                self.scroll = 0; // 지키던 항목이 사라졌다 — 최신 항목으로.
            }
            self.ensure_visible();
        }
        // 행 배열이 실제로 바뀌었으면 직후 클릭을 잠깐 버린다(보고 누른 행과 판정 행의 어긋남).
        if !self.rows.iter().map(|r| r.id).eq(before.iter().copied()) {
            self.rows_shifted_at = Some(std::time::Instant::now());
        }
        self.redraw();
    }

    fn redraw(&self) {
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }

    /// 창 이벤트 처리 — 셸이 [`PopupAction`]에 따라 후속(닫기·재적재)을 한다.
    pub(crate) fn handle_event(&mut self, event: &WindowEvent, hist: &History) -> PopupAction {
        // ★ 커서는 드롭다운 분기보다 먼저 갱신한다(09-04 실기 — 열린 동안 분기가 이벤트를 삼켜 좌표가 멈췄고,
        //   클릭(MouseInput)은 좌표가 없어 옛 좌표로 행을 판정했다).
        if let WindowEvent::CursorMoved { position, .. } = event {
            self.cursor = (position.x as i32, position.y as i32);
        }
        // ★ 검색 방식 드롭다운(09-04) — 열려 있거나 그 자리를 눌렀으면 먼저 먹는다(메뉴와 같은 z순서 계약).
        if let Some(ev) = crate::main_win::to_ctl_event(event, self.cursor) {
            let was_open = self.mode_drop.is_open();
            let inside = matches!(
                ev,
                CtlEvent::MouseDown { x, y, .. }
                    if self.mode_drop.bounds().contains(nexa_ctl::geom::Point { x, y })
            );
            if was_open || inside {
                let mut inv = Invalidations::default();
                self.mode_drop.on_event(&ev, &mut inv);
                self.redraw();
                if let Some(v) = self.mode_drop.take_changed() {
                    return PopupAction::SearchMode(v);
                }
                return PopupAction::None;
            }
        }
        match event {
            WindowEvent::CloseRequested => return PopupAction::Close,
            WindowEvent::Focused(true) => {
                if !self.was_focused {
                    // ★ 유예는 "포커스를 받은 때"부터(09-05 T-15d) — 그 전엔 키가 오지도 않는다.
                    self.opened_at = std::time::Instant::now();
                }
                self.was_focused = true;
                // ★ 잔향 프로브 시작(09-27) — 지금 한 번 + 창이 닫힐 때까지 틱마다.
                self.probe_until = Some(std::time::Instant::now() + PROBE_WINDOW);
                self.unstick_until = Some(std::time::Instant::now() + UNSTICK_WINDOW);
                self.probe_residue();
            }
            // ★ 포커스 상실 = 닫기(Maccy 관례) — 단, **받아 본 적이 있을 때만**.
            //   생성 직후 `Focused(false)`가 먼저 오는 환경(잠금·일부 WM)에서
            //   열리자마자 닫히는 것을 막는다(08-28 실기).
            WindowEvent::Focused(false) if self.was_focused && !self.hold_open => {
                return PopupAction::Close
            }
            WindowEvent::Focused(false) => {
                self.residue.clear();
                self.probe_until = None;
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                self.scale = *scale_factor as f32;
                self.redraw();
            }
            WindowEvent::RedrawRequested => self.paint(),
            WindowEvent::ModifiersChanged(m) => {
                self.probe_residue();
                self.shift = m.state().shift_key();
                self.ctrl = m.state().control_key();
                self.alt = m.state().alt_key();
                self.meta = m.state().super_key();
            }
            // ★ 한글 조합 중 검색(T-17/T-18 · FR-F-2) — Preedit가 올 때마다 실시간 필터,
            //   Commit은 버퍼에 확정. (winit `set_ime_allowed(true)` — open에서 켜 둔다.)
            WindowEvent::Ime(ime) => {
                use winit::event::Ime;
                self.probe_residue();
                if crate::keys::diag() {
                    println!(
                        "키진단 팝업 IME: {ime:?} t+{}ms",
                        self.opened_at.elapsed().as_millis()
                    );
                }
                // ★ 잔향 글자 키가 남아 있는 동안의 IME 입력은 그 키의 오토리피트다(10-04) — 한글 입력 상태에서는
                //   고착된 `c`가 `KeyboardInput`이 아니라 Preedit/Commit "ㅊ"로 와 키 게이트를 그대로 지나갔다.
                if (self.residue.has_letters() || self.ime_grace_until.is_some())
                    && matches!(ime, Ime::Preedit(..) | Ime::Commit(..))
                {
                    self.ime_gated = true;
                    return PopupAction::None;
                }
                let mut inv = Invalidations::default();
                // ★ 글이 **실제로 바뀐 때만** 선택을 맨 위로(11-16) — 조합이 끝날 때 오는 빈 Preedit/Commit이
                //   글을 바꾸지 않고도 선택·스크롤을 0으로 되돌렸다(다른 입력 경로는 이미 변화를 비교한다).
                let before = self.search.display_text();
                match ime {
                    Ime::Preedit(t, _) => {
                        self.search.set_preedit(t, &mut inv);
                    }
                    Ime::Commit(t) => {
                        self.search.set_preedit("", &mut inv);
                        for c in t.chars().filter(|c| !c.is_control()) {
                            self.search
                                .on_event(&CtlEvent::Char { c, now_ms: 0 }, &mut inv);
                        }
                    }
                    _ => {}
                }
                let changed = self.search.display_text() != before;
                if !changed {
                    self.redraw(); // 캐럿·조합 밑줄만 바뀌었을 수 있다.
                }
                // ★ 검색창에 **실제로 들어 있는 글**을 남긴다(10-05 · T-58 — 검색창이 `*`로 가득 찼던 회차의
                //   원인 추적용 · 코드에는 `*`를 그리는 경로가 없다). 진단 모드에서만.
                if changed && crate::keys::diag() {
                    println!(
                        "키진단 검색창: 글={:?} (코드점 {:?})",
                        self.search.display_text(),
                        self.search
                            .display_text()
                            .chars()
                            .take(8)
                            .map(|c| c as u32)
                            .collect::<Vec<_>>()
                    );
                }
                if changed {
                    self.sel = 0;
                    self.scroll = 0;
                    self.refresh(hist);
                    self.redraw();
                }
            }
            WindowEvent::Resized(sz) => {
                // ★ 마지막 크기 기억(09-02) — 닫을 때 셸이 ui.popup_w/h로 저장.
                //   ★ 논리 px로(09-04) — 물리 px는 모니터를 옮기거나 Retina에서 배율만큼 불어난다.
                if sz.width > 0 && sz.height > 0 {
                    let s = f64::from(self.scale.max(1.0));
                    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                    let logical = (
                        (f64::from(sz.width) / s).round() as u32,
                        (f64::from(sz.height) / s).round() as u32,
                    );
                    self.last_size = Some(logical);
                }
                self.redraw();
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = (position.x as i32, position.y as i32);
                if self.feed_bars(event) {
                    return PopupAction::None;
                }
                let (x, y) = self.cursor;
                // ★ 행 hover = 의도만 등록(09-04 · 28 §hover) — 벗어나면 즉시 끔.
                match self.row_at(x, y) {
                    Some(r) => self.row_intent.set(r, crate::main_win::now_ms()),
                    None => {
                        self.row_intent.clear();
                        if self.row_fade.current().is_some() {
                            self.row_fade.set(None);
                            self.redraw();
                        }
                    }
                }
                if self.feed_search(&CtlEvent::MouseMove { x, y }) {
                    self.sel = 0;
                    self.scroll = 0;
                    self.refresh(hist);
                }
            }
            WindowEvent::CursorLeft { .. } => {
                self.row_intent.clear();
                if self.row_fade.current().is_some() {
                    self.row_fade.set(None);
                    self.redraw();
                }
            }
            // ★ 클릭 = 선택 + 붙여넣기(Maccy 관례 — 08-28 사용자 실기 "클릭 선택 안 됨").
            //   `⇧` 클릭 = 평문. 목록 밖 클릭은 무시(닫기는 Esc·바깥 포커스가 담당).
            WindowEvent::MouseInput { state, button, .. } => {
                if self.feed_bars(event) {
                    return PopupAction::None;
                }
                let (x, y) = self.cursor;
                // 우클릭 = 검색창 편집 메뉴(09-02) — 메뉴가 열려 있는 동안은 전부 검색 몫.
                if *state == ElementState::Pressed
                    && *button == winit::event::MouseButton::Right
                    && self
                        .search
                        .bounds()
                        .contains(nexa_ctl::geom::Point { x, y })
                {
                    self.search
                        .set_clipboard_has_text(crate::cliptext::has_text());
                    let _ = self.feed_search(&CtlEvent::RightDown { x, y });
                    return PopupAction::None;
                }
                if self.search.popup_open() {
                    let ev = match (state, button) {
                        (ElementState::Pressed, winit::event::MouseButton::Left) => {
                            Some(CtlEvent::MouseDown {
                                x,
                                y,
                                shift: self.shift,
                                primary: self.ctrl,
                            })
                        }
                        (ElementState::Released, winit::event::MouseButton::Left) => {
                            Some(CtlEvent::MouseUp { x, y })
                        }
                        _ => None,
                    };
                    if let Some(ev) = ev {
                        if self.feed_search(&ev) {
                            self.sel = 0;
                            self.scroll = 0;
                            self.refresh(hist);
                        }
                    }
                    return PopupAction::None;
                }
                if *state == ElementState::Released && *button == winit::event::MouseButton::Left {
                    let _ = self.feed_search(&CtlEvent::MouseUp { x, y });
                }
                if *state == ElementState::Pressed && *button == winit::event::MouseButton::Left {
                    if self
                        .search
                        .bounds()
                        .contains(nexa_ctl::geom::Point { x, y })
                    {
                        if self.feed_search(&CtlEvent::MouseDown {
                            x,
                            y,
                            shift: self.shift,
                            primary: self.ctrl,
                        }) {
                            self.sel = 0;
                            self.scroll = 0;
                            self.refresh(hist);
                        }
                        self.redraw();
                        return PopupAction::None;
                    }
                    if let Some(vi) = self.row_at(x, y) {
                        // ★ 행이 방금 밀렸다(11-16) — 사용자가 본 프레임의 행이 아닐 수 있으니 이 클릭은 버린다.
                        if self
                            .rows_shifted_at
                            .is_some_and(|t| t.elapsed() < ROW_SHIFT_GUARD)
                        {
                            return PopupAction::None;
                        }
                        // ★ 거터(핀 점 자리) 클릭 = 핀 지정/해제(10-17 사용자) — 붙여넣기와 구분되는 좁은 띠.
                        if x < self.gutter_w() && !self.ctrl {
                            self.nav_moved = true;
                            self.sel = vi;
                            self.redraw();
                            return match self.rows.get(vi) {
                                Some(row) => PopupAction::TogglePin(row.id),
                                None => PopupAction::None,
                            };
                        }
                        // ★ Ctrl+클릭 = 스택 토글(09-03 ③ — 즉시 붙여넣기 대신 선택만).
                        if self.ctrl {
                            self.nav_moved = true;
                            self.sel = vi;
                            self.toggle_mark(vi);
                            return PopupAction::None;
                        }
                        self.sel = vi;
                        self.redraw();
                        if let Some(row) = self.rows.get(vi) {
                            return PopupAction::Pick {
                                index: row.hist_index,
                                as_: self.paste_mode(),
                            };
                        }
                    }
                }
            }
            // ★ 휠 = 픽셀 스크롤(09-02 실기 — 행 단위·정수 절단이 패드에서 뚝뚝 끊겼다).
            //   선택은 그대로 두고 화면만 움직인다.
            WindowEvent::MouseWheel { delta, .. } => {
                // ★ 스크롤 안정 대기(28 §hover) — 멈춘 뒤 커서 아래 행만.
                let now = crate::main_win::now_ms();
                self.row_intent.settle(now);
                if let Some(r) = self.row_at(self.cursor.0, self.cursor.1) {
                    self.row_intent.set(r, now);
                }
                let dy = match delta {
                    winit::event::MouseScrollDelta::LineDelta(_, y) => {
                        -y * (self.row_h() * 3) as f32
                    }
                    winit::event::MouseScrollDelta::PixelDelta(p) => -(p.y as f32),
                };
                self.wheel_frac += dy;
                #[allow(clippy::cast_possible_truncation)]
                let d = self.wheel_frac as i32;
                if d != 0 {
                    self.wheel_frac -= d as f32;
                    // ★ 고속 스크롤(11-03 · scroll.fast) — 같은 방향 틱이 빨리 이어지면 배수 · ×N HUD는 스크롤바가 그린다.
                    let k = self.accel.factor_cfg(d.signum(), &self.bars.fast_cfg());
                    self.bars.note_fast(k);
                    // ★ 상한을 **여기서** 죈다(11-16) — paint까지 미루면 그 사이 클릭이 화면보다 아래 행을 골랐다.
                    self.scroll = (self.scroll + d * k).clamp(0, self.max_scroll());
                    self.nav_moved = true;
                    self.bars.show();
                    self.redraw();
                }
            }
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } => {
                // ★ 포커스 잔향 게이트(09-27 · T-15d 근인 확정): 포커스 때 이미 눌려 있던 키(합성 Pressed 집합)는
                //   그 키의 **해제가 올 때까지** 통째로 버린다 — GNOME/XWayland는 단축키 글자의 해제를 삼켜
                //   X 서버에 키가 고착되고(오토리피트 무한 `cccc…`), 첫 리피트는 winit에 `repeat: false`로 온다.
                //   Released는 집합만 갱신한다(팝업은 Released로 아무것도 하지 않는다).
                if event.state != ElementState::Pressed {
                    // 뗌은 안전한 프로브 시점(지금 이벤트가 누름이 아니라 "지금 눌린 키"가 곧 잔향이다).
                    self.probe_residue();
                }
                let admitted = self.residue.admit(
                    &event.physical_key,
                    event.state == ElementState::Pressed,
                    *is_synthetic,
                );
                if admitted && event.state == ElementState::Pressed && !*is_synthetic {
                    // 첫 진짜 입력 — 이후 프로브는 사용자가 치는 키를 잔향으로 오인할 수 있어 닫는다.
                    self.probe_until = None;
                }
                if crate::keys::diag() {
                    println!(
                        "키진단 팝업: {:?} phys={:?} logical={:?} text={:?} repeat={} synthetic={} admitted={} t+{}ms",
                        event.state,
                        event.physical_key,
                        event.logical_key,
                        event.text,
                        event.repeat,
                        is_synthetic,
                        admitted,
                        self.opened_at.elapsed().as_millis()
                    );
                }
                if !admitted {
                    return PopupAction::None;
                }
                if event.state != ElementState::Pressed {
                    return PopupAction::None;
                }
                // ★ T-15d(09-05): 진짜 새 누름을 보기 전의 repeat는 단축키 잔향이다(위 게이트의 2차 방어).
                if event.repeat && !self.fresh_press {
                    return PopupAction::None;
                }
                self.fresh_press = true;
                // ★ 창 안 키맵(09-08 사용자 — 설정 `key.*` · 물리 키 자리 · 수식 키 넷 정확 일치). 검색창 편집
                //   (Ctrl+A/C/X/V · 캐럿 이동)과 글자 입력은 아래 논리 키 분기가 맡는다.
                if let Some(c) = crate::keys::Chord::of(
                    &event.physical_key,
                    self.ctrl,
                    self.shift,
                    self.alt,
                    self.meta,
                ) {
                    if self.keymap.is("key.settings", c) {
                        return PopupAction::OpenSettings;
                    }
                    // ★ 핀 지정/해제(10-17 사용자) — 선택 행 · 창은 열린 채(셸이 반영 뒤 같은 항목을 다시 고른다).
                    if self.keymap.is("key.pin", c) {
                        return match self.rows.get(self.sel) {
                            Some(row) => PopupAction::TogglePin(row.id),
                            None => PopupAction::None,
                        };
                    }
                    // ★ 삭제 · 메인창 열기(11-08 · T-47 잔여) — 검색어 편집보다 앞(팝업 Delete = 항목 삭제 관례).
                    if self.keymap.is("key.delete", c) {
                        return match self.rows.get(self.sel) {
                            Some(row) => PopupAction::Delete(row.id),
                            None => PopupAction::None,
                        };
                    }
                    if self.keymap.is("key.main_window", c) {
                        return PopupAction::OpenMain;
                    }
                    // ★ 보기 전환(12-12 사용자 — 메인창과 같은 키 · 기본 Alt+1/2/3) — 글자 입력 분기보다 앞이라
                    //   숫자가 검색어로 새지 않는다. 바뀐 보기는 셸이 `ui.popup_view`에 저장한다.
                    const VIEWS: [(&str, ViewMode); 3] = [
                        ("key.view_rich", ViewMode::Rich),
                        ("key.view_compact", ViewMode::Compact),
                        ("key.view_plain", ViewMode::Plain),
                    ];
                    if let Some((_, v)) = VIEWS.iter().copied().find(|(k, _)| self.keymap.is(k, c))
                    {
                        return if self.switch_view(v) {
                            PopupAction::SetViewMode(v.code())
                        } else {
                            PopupAction::None
                        };
                    }
                    // ★ 번호 선택(09-07 사용자 확정 · FR-P-8) — **보이는 순서** N번째(필터 후 · 핀 구획 포함)를
                    //   **원본 그대로**. 수식 키를 쥔 채 치므로 "Ctrl = 개체" 변형은 적용하지 않는다(Maccy `⌘n`).
                    if let Some(n) = self.keymap.pick_n(c) {
                        if let Some(row) = self.rows.get(n - 1) {
                            return PopupAction::Pick {
                                index: row.hist_index,
                                as_: PasteAs::Original,
                            };
                        }
                        return PopupAction::None;
                    }
                    if self.keymap.is("key.stack_toggle", c) {
                        self.toggle_mark(self.sel);
                        return PopupAction::None;
                    }
                    if self.marked.is_empty() {
                        let plain = self.keymap.is("key.pick_plain", c);
                        if plain || self.keymap.is("key.pick", c) {
                            if let Some(row) = self.rows.get(self.sel) {
                                return PopupAction::Pick {
                                    index: row.hist_index,
                                    as_: if plain {
                                        PasteAs::Plain
                                    } else {
                                        PasteAs::Original
                                    },
                                };
                            }
                            return PopupAction::Close;
                        }
                    } else {
                        // ★ 스택이 쌓여 있으면 순차 붙여넣기 4변형(09-03 ③ · 09-08 사용자: 원본/평문 × 줄바꿈).
                        const STACK: [(&str, PasteAs, bool); 4] = [
                            ("key.stack_paste", PasteAs::Original, false),
                            ("key.stack_paste_nl", PasteAs::Original, true),
                            ("key.stack_paste_plain", PasteAs::Plain, false),
                            ("key.stack_paste_plain_nl", PasteAs::Plain, true),
                        ];
                        if let Some((_, as_, newline)) =
                            STACK.iter().copied().find(|(k, _, _)| self.keymap.is(k, c))
                        {
                            return PopupAction::PickStack {
                                ids: std::mem::take(&mut self.marked),
                                as_,
                                newline,
                            };
                        }
                    }
                }
                match event.logical_key.as_ref() {
                    Key::Named(NamedKey::Escape) => return PopupAction::Close,
                    Key::Named(NamedKey::ArrowUp) => self.nav_step(false),
                    Key::Named(NamedKey::ArrowDown) => self.nav_step(true),
                    // ★ 키맵에 없는 Ctrl/Alt+Enter = D-38 수식 키 변형(Ctrl=개체 · Alt=경로 · 09-01 확정) —
                    //   단일 항목일 때만. 스택 중 미지정 조합은 무시(09-08).
                    Key::Named(NamedKey::Enter)
                        if self.marked.is_empty() && (self.ctrl || self.alt) =>
                    {
                        if let Some(row) = self.rows.get(self.sel) {
                            return PopupAction::Pick {
                                index: row.hist_index,
                                as_: self.paste_mode(),
                            };
                        }
                        return PopupAction::Close;
                    }
                    Key::Named(NamedKey::Backspace) => {
                        if self.feed_search(&CtlEvent::Char {
                            c: '\u{8}',
                            now_ms: 0,
                        }) {
                            self.sel = 0;
                            self.scroll = 0;
                            self.refresh(hist);
                        }
                        self.redraw();
                    }
                    // ★ 캐럿 이동·범위 선택(⇧) — 메인 검색과 동일(09-02).
                    Key::Named(
                        k @ (NamedKey::ArrowLeft
                        | NamedKey::ArrowRight
                        | NamedKey::Home
                        | NamedKey::End),
                    ) => {
                        let key = match k {
                            NamedKey::ArrowLeft => CtlKey::Left,
                            NamedKey::ArrowRight => CtlKey::Right,
                            NamedKey::Home => CtlKey::Home,
                            _ => CtlKey::End,
                        };
                        let _ = self.feed_search(&CtlEvent::Key {
                            key,
                            shift: self.shift,
                            primary: self.ctrl,
                        });
                        self.redraw();
                    }
                    // ★ 클립보드 단축(09-02 — 메인과 동일). Ctrl+V는 유예와 무관.
                    Key::Character("a" | "A") if self.ctrl => {
                        let _ = self.feed_search(&CtlEvent::SelectAll);
                        self.redraw();
                    }
                    Key::Character("c" | "C") if self.ctrl => {
                        if let Some(t) = self.search.copy_selection() {
                            crate::cliptext::set_text(&t);
                        }
                    }
                    Key::Character("x" | "X") if self.ctrl => {
                        let mut inv = Invalidations::default();
                        if let Some(t) = self.search.cut_selection(&mut inv) {
                            crate::cliptext::set_text(&t);
                            self.sel = 0;
                            self.scroll = 0;
                            self.refresh(hist);
                            self.redraw();
                        }
                    }
                    Key::Character("v" | "V")
                        if self.ctrl && self.opened_at.elapsed() >= TYPE_GRACE =>
                    {
                        if let Some(t) = crate::cliptext::get_text() {
                            let mut inv = Invalidations::default();
                            self.search.paste(t.trim_end_matches('\n'), &mut inv);
                            self.sel = 0;
                            self.scroll = 0;
                            self.refresh(hist);
                            self.redraw();
                        }
                    }
                    _ => {
                        // ★ 단축키 잔향 차단(08-28 실기) — 열림 직후 유예 동안과
                        //   Ctrl이 눌린 동안의 문자는 검색어가 아니다(`v` 유출).
                        if self.ctrl || self.opened_at.elapsed() < TYPE_GRACE {
                            return PopupAction::None;
                        }
                        if let Some(txt) = event.text.as_ref() {
                            let mut changed = false;
                            for c in txt.chars().filter(|c| !c.is_control()) {
                                if self.feed_search(&CtlEvent::Char { c, now_ms: 0 }) {
                                    changed = true;
                                }
                            }
                            if changed {
                                self.sel = 0;
                                self.scroll = 0;
                                self.refresh(hist);
                                self.redraw();
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        PopupAction::None
    }

    fn paint(&mut self) {
        // 검색창 배치 — 그리기 전에(빌림 분리).
        if let Some(win) = &self.window {
            let size = win.inner_size();
            let px = |v: f32| (v * self.scale).round() as i32;
            let mut inv = Invalidations::default();
            // ★ 검색 자리글 = 현재 언어(T-89 · 11-14) — 메인과 같다(바뀐 때만 다시 넣음).
            let lang = current_lang();
            if lang != self.search_lang {
                self.search_lang = lang;
                self.search.set_placeholder(tr(lang, Msg::SearchHint));
            }
            self.search.set_scale(self.scale);
            // ★ 검색 방식 드롭다운(09-04) — 정사각 · 검색창은 그 오른쪽부터.
            let (side, gap) = (px(24.0), px(6.0));
            self.mode_drop.set_scale(self.scale);
            self.mode_drop
                .set_bounds(Rect::new(px(10.0), px(7.0), side, side), &mut inv);
            self.search.set_bounds(
                Rect::new(
                    px(10.0) + side + gap,
                    px(7.0),
                    (size.width as i32 - px(20.0) - side - gap).max(40),
                    side,
                ),
                &mut inv,
            );
        }
        let Some(win) = self.window.clone() else {
            return;
        };
        let size = win.inner_size();
        let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else {
            return;
        };
        // ★ 선택 가시화 스크롤·오프셋은 **surface 빌림 전에** 계산한다(필드 분리 빌림).
        let (iw, ih) = (size.width as i32, size.height as i32);
        let sc = self.scale;
        let px = move |v: f32| (v * sc).round() as i32;
        let footer_h = self.footer_h();
        let list_h = ((ih - footer_h) - px(38.0)).max(1);
        self.rebuild_offsets(iw);
        self.painted = true; // 오프셋이 지금 rows와 맞았다 — 기동 명령 틱의 동기점(11-16).
        let Some(surface) = self.surface.as_mut() else {
            return;
        };
        if surface.resize(w, h).is_err() {
            return;
        }
        {
            // ★ 상한 클램프만 — 매 프레임 선택 추종은 휠이 옮긴 위치를 되돌려
            //   "선택 아래로 스크롤 불가"가 된다(09-02 실기 — 메인 4차와 같은 결함).
            //   추종은 키 이동 몷(ensure_visible).
            let total = *self.row_offs.last().unwrap_or(&0);
            self.scroll = self.scroll.clamp(0, (total - list_h).max(0));
        }
        let Ok(mut buf) = surface.buffer_mut() else {
            return;
        };
        {
            let mut gfx = Surface::new(&mut buf, size.width as usize, size.height as usize);
            // ★ 배율은 레이아웃과 같은 값(08-27 macOS 회귀의 교훈).
            let mut fonts = nexa_ctl::raster::FontSet::single(&self.font);
            fonts.mono = self.font_mono.as_ref();
            let mut dc = RasterCtx::with_font_set(&mut gfx, fonts, self.scale)
                .with_caret_on(self.caret_phase);
            draw(
                &mut dc,
                iw,
                ih,
                self.scale,
                self.theme,
                &self.search,
                &self.mode_drop,
                &self.rows,
                self.sel,
                self.scroll,
                self.view,
                &self.row_offs,
                &self.marked,
                &self.keymap,
                self.thumbs.as_ref(),
                &self.row_fade,
            );
            let total = *self.row_offs.last().unwrap_or(&0);
            let vp = nexa_ctl::geom::Rect::new(0, px(38.0), iw, (ih - footer_h - px(38.0)).max(1));
            self.bars.paint(
                &mut dc,
                &self.theme,
                vp,
                vp.w,
                total,
                0,
                self.scroll,
                self.scale,
            );
        }
        let _ = buf.present();
    }
}

/// 팝업 화면 — [`demo`](crate::demo)의 간략 보기 화법을 실데이터로.
#[allow(clippy::too_many_arguments)]
/// 행의 섬네일 — 캐시에 있으면 그것, 없으면 요청만 남기고 None(메인과 같은 규칙).
fn thumb_for(
    thumbs: Option<&crate::thumbs::Thumbs>,
    row: &Row,
) -> Option<std::rc::Rc<nexa_ctl::theme::IconImage>> {
    row.thumb_dims?;
    let mut c = thumbs?.borrow_mut();
    c.get(row.id).or_else(|| {
        c.want(row.id);
        None
    })
}

#[allow(clippy::too_many_arguments)]
fn draw(
    dc: &mut RasterCtx<'_, '_, '_>,
    w: i32,
    h: i32,
    s: f32,
    th: Theme,
    search: &TextBox,
    mode_drop: &nexa_ctl::controls::IconDropdown,
    rows: &[Row],
    sel: usize,
    scroll: i32,
    view: ViewMode,
    offs: &[i32],
    marked: &[u64],
    km: &crate::keys::Keymap,
    thumbs: Option<&crate::thumbs::Thumbs>,
    row_fade: &nexa_ctl::tokens::HoverFade,
) {
    let px = |v: f32| (v * s).round() as i32;
    let full = Rect::new(0, 0, w, h);
    dc.select_font(FontSlot::Base, false);

    let header_h = px(38.0);
    let footer_h = px(if marked.is_empty() {
        FOOTER_H
    } else {
        FOOTER_STACK_H
    });
    let pad = px(10.0);
    let row_h = match view {
        ViewMode::Rich => px(76.0),
        ViewMode::Compact => px(30.0),
        ViewMode::Plain => px(22.0),
    }
    .max(1);

    dc.fill_rect(full, th.window_bg);

    // ── 헤더: 검색 필드(정식 TextBox — 캐럿·선택·×· 09-02) ──
    dc.fill_rect(Rect::new(0, 0, w, header_h), th.chrome_bg);
    search.paint(dc, &th);
    mode_drop.paint(dc, &th);
    dc.fill_rect(Rect::new(0, header_h - 1, w, 1), th.border);

    // ── 목록 — ★ 보기 3모드(`ui.popup_view` · 09-02) · 가변 행은 누적합.
    let list_top = header_h;
    let list_bot = h - footer_h;
    let first = offs.partition_point(|&o| o <= scroll).saturating_sub(1);
    if rows.is_empty() {
        let lang = current_lang();
        let msg = if search.display_text().is_empty() {
            tr(lang, Msg::PopupNoItems)
        } else {
            tr(lang, Msg::MainNoMatch)
        };
        dc.text(pad, list_top + px(12.0), full, msg, th.text_dim);
    }
    let mut pin_divider_done = false;
    for (vi, row) in rows.iter().enumerate().skip(first) {
        // ★ 섬네일은 캐시에서(09-04 · 30 §4) — 없으면 요청만.
        let thumb = thumb_for(thumbs, row);
        let y = list_top - scroll + offs.get(vi).copied().unwrap_or(0);
        if y >= list_bot {
            break;
        }
        let rh = offs
            .get(vi + 1)
            .map_or(row_h, |e| e - offs.get(vi).copied().unwrap_or(0));
        let cy0 = y.max(list_top);
        let clip = Rect::new(0, cy0, w, ((y + rh).min(list_bot) - cy0).max(0));
        if vi == sel {
            dc.fill_rect(clip, th.sel_bg);
        } else if vi % 2 == 1 {
            dc.fill_rect(clip, th.panel_bg_alt);
        }
        // ★ hover 상태 레이어(09-04 사용자 — 메인과 동일): 선택 행 제외 · 본문색 6% × 페이드.
        let g = row_fade.value(vi);
        if vi != sel && g > 0.0 {
            dc.fill_rect_alpha(clip, th.text, 0.06 * g);
        }
        // 핀 구획 경계 — 첫 비고정 행 위 한 줄(메인과 동일 · 부분 행이면 생략).
        //   ⚠️ 10-04 — 윗 행이 고정일 때만(고정 행이 없으면 선도 없다 · 메인창과 같은 수정).
        if !pin_divider_done && !row.pinned && vi > 0 && rows.get(vi - 1).is_some_and(|p| p.pinned)
        {
            if y >= list_top {
                dc.fill_rect(Rect::new(0, y, w, 1), th.accent);
            }
            pin_divider_done = true;
        }
        // ★ 핀·수신 점 자리(10-17 사용자 신고 — "수신(초록) + 핀(파랑)이 팝업 숫자를 가림"): Rich 보기는 거터 번호가
        //   같은 줄(y+6 · x=pad)에 있어 두 점이 번호를 덮었다 → 메인창 Rich와 같이 **번호 아래(y+22)** 에 · 다른 보기는 종전
        //   (좌측 3px · y+11 · 번호 없음).
        let (dot_x0, dot_y, dot_gap) = if view == ViewMode::Rich {
            (pad, y + px(22.0), px(8.0))
        } else {
            (px(3.0), y + px(11.0), px(7.0))
        };
        // 핀 점 — 좌측 거터(행 clip 안일 때만).
        if row.pinned && dot_y >= clip.y && dot_y + px(6.0) <= clip.y + clip.h {
            dc.fill_round_rect(
                Rect::new(dot_x0, dot_y, px(5.0), px(5.0)),
                px(2.5),
                th.accent,
            );
        }
        // ★ 수신 점(09-04 — 메인창과 동일): 핀 점 옆(점 5 + 간격 2) · 상태줄 릴레이 녹색.
        if row.remote {
            let dot_x = if row.pinned { dot_x0 + dot_gap } else { dot_x0 };
            if dot_y >= clip.y && dot_y + px(6.0) <= clip.y + clip.h {
                dc.fill_round_rect(
                    Rect::new(dot_x, dot_y, px(5.0), px(5.0)),
                    px(2.5),
                    nexa_ctl::theme::Color::from_rgb(46, 204, 64),
                );
            }
        }
        // ★ 스택 표시(09-03 ③) — 좌측 accent 바 + 선택 순번.
        if let Some(pos) = marked.iter().position(|&m| m == row.id) {
            dc.fill_rect(Rect::new(0, clip.y, px(3.0).max(2), clip.h), th.accent);
            dc.select_font(FontSlot::Status, false);
            let tag = format!("{}", pos + 1);
            let tw = dc.text_width(&tag);
            dc.text(w - pad - tw, y + rh - px(16.0), clip, &tag, th.accent);
            dc.select_font(FontSlot::Base, false);
        }
        // 우측 ×n — 모든 모드 공통.
        let mut right = w - pad;
        // ★ 종류 아이콘(10-04) — Rich 보기는 왼쪽에 자리가 없어 우측 끝에(메인창과 동일 ·
        //   다른 보기는 섬네일 자리에 이미 있다).
        if view == ViewMode::Rich {
            let side = px(14.0);
            let iy = y + px(6.0);
            right -= side;
            if iy >= clip.y && iy + side <= clip.y + clip.h {
                crate::kind_icon::draw(dc, right, iy, side, row.kind, th.text_dim);
            }
            right -= px(8.0);
        }
        // ★ 번호 단축키 배지(09-07) — 1~9번째 행 우측 끝(Maccy 화법 · 배지 = 누르면 이 행). 스택 순번이
        //   같은 자리를 쓰는 행은 스택 표시가 우선 · 설정에서 지웠으면(빈 표기) 안 그린다(09-08).
        let tag = km.number_badge(vi + 1);
        if vi < 9 && !tag.is_empty() && !marked.contains(&row.id) {
            dc.select_font(FontSlot::Status, false);
            let tw = dc.text_width(&tag);
            right -= tw;
            dc.text(right, y + px(6.0), clip, &tag, th.text_dim);
            dc.select_font(FontSlot::Base, false);
            right -= px(8.0);
        }
        if row.copies > 1 {
            let tag = format!("×{}", row.copies);
            let tw = dc.text_width(&tag);
            right -= tw;
            dc.text(right, y + px(6.0), clip, &tag, th.text_dim);
            right -= px(8.0);
        }
        if view == ViewMode::Rich {
            // ── Rich = CopyQ 화법(메인과 동일 · 09-02): 거터 번호 + 내용 그 자체.
            dc.select_font(FontSlot::Status, false);
            let no = format!("{}", vi + 1);
            dc.text(pad, y + px(6.0), clip, &no, th.text_dim);
            dc.select_font(FontSlot::Base, false);
            let cx0 = pad + px(30.0);
            let content_clip = Rect::new(cx0, clip.y, (right - cx0).max(0), clip.h);
            if let Some(img) = &thumb {
                #[allow(clippy::cast_possible_wrap)]
                let (ow, oh) = row
                    .img_dims
                    .map_or((img.w.max(1) as i32, img.h.max(1) as i32), |(a, b)| {
                        (a as i32, b as i32)
                    });
                // rich_fit와 같은 규약(64% · 폭·최대 200px) — 자유 함수라 여기 다시 편다.
                let max_h = px(200.0);
                let (ow, oh) = ((ow * 16 / 25).max(1), (oh * 16 / 25).max(1));
                let content_w = (w - pad * 2 - px(30.0)).max(40);
                let mut dw = ow.min(content_w);
                let mut dh = (oh * dw / ow).max(1);
                if dh > max_h {
                    dw = (dw * max_h / dh).max(1);
                    dh = max_h;
                }
                let dst = Rect::new(cx0, y + px(6.0), dw, dh);
                dc.image_scaled(dst, img, content_clip);
            } else if let Some((tw, tht)) = row.thumb_dims {
                // ★ 디코드 대기 자리표시(09-04 · 30 §4) — 메인과 같은 규약.
                #[allow(clippy::cast_possible_wrap)]
                let (ow, oh) = row
                    .img_dims
                    .map_or((tw.max(1) as i32, tht.max(1) as i32), |(a, b)| {
                        (a as i32, b as i32)
                    });
                let max_h = px(200.0);
                let (ow, oh) = ((ow * 16 / 25).max(1), (oh * 16 / 25).max(1));
                let content_w = (w - pad * 2 - px(30.0)).max(40);
                let mut dw = ow.min(content_w);
                let mut dh = (oh * dw / ow).max(1);
                if dh > max_h {
                    dw = (dw * max_h / dh).max(1);
                    dh = max_h;
                }
                dc.fill_round_rect(
                    crate::main_win::clip_to(Rect::new(cx0, y + px(6.0), dw, dh), content_clip),
                    px(4.0),
                    th.panel_bg_alt,
                );
            } else if let Some(rich) = &row.rich {
                // ★ T-18d 1단 — 메인과 동일(색·굵기 · 탭 스톱 열맞춤).
                let tab_w = dc.text_width("    ").max(8);
                let em = dc.text_width("한").max(8);
                // ★ 표(10-05 · T-63) — 메인과 같은 배치(열 폭 맞춤 · 칸 채움 · 테두리).
                let shown = &rich[..rich.len().min(5)];
                let table = crate::rich_table::layout(shown, em, px(6.0), |_, _, run| {
                    dc.select_font_sized(
                        if run.mono {
                            FontSlot::Mono
                        } else {
                            FontSlot::Base
                        },
                        run.bold,
                        nclip_core::richtext::size_delta(em, run.scale),
                    );
                    dc.text_width(&run.text)
                });
                for (k, line) in shown.iter().enumerate() {
                    #[allow(clippy::cast_precision_loss)]
                    let ly = y + px(6.0 + 22.0 * k as f32);
                    let trow = table.get(k).and_then(Option::as_ref);
                    if let Some(t) = trow {
                        crate::rich_table::paint_frame(
                            dc,
                            t,
                            (cx0, ly),
                            px(22.0),
                            content_clip,
                            th.border,
                            px(1.0).max(1),
                        );
                    }
                    let mut xoff = 0i32;
                    for (ri, run) in line.iter().enumerate() {
                        dc.select_font_sized(
                            if run.mono {
                                FontSlot::Mono
                            } else {
                                FontSlot::Base
                            },
                            run.bold,
                            nclip_core::richtext::size_delta(em, run.scale),
                        );
                        xoff = trow.map_or_else(
                            || xoff + nclip_core::richtext::em_px(em, run.indent),
                            |t| t.run_x[ri],
                        );
                        let col = crate::main_win::run_color(run, th.text, th.window_bg);
                        for (ti, seg) in run.text.split('\t').enumerate() {
                            if ti > 0 {
                                xoff = (xoff / tab_w + 1) * tab_w;
                            }
                            if !seg.is_empty() {
                                let sw = dc.text_width(seg);
                                if let Some(b) = run.bg {
                                    dc.fill_rect(
                                        crate::main_win::clip_to(
                                            Rect::new(cx0 + xoff, ly, sw, px(22.0)),
                                            content_clip,
                                        ),
                                        nexa_ctl::theme::Color::from_rgb(b[0], b[1], b[2]),
                                    );
                                }
                                dc.text(cx0 + xoff, ly, content_clip, seg, col);
                                xoff += sw;
                            }
                        }
                    }
                }
                dc.select_font(FontSlot::Base, false);
            } else {
                let text = row.plain.as_deref().unwrap_or(row.label.as_str());
                for (k, line) in text.lines().take(5).enumerate() {
                    let one: String = line.chars().take(200).collect();
                    #[allow(clippy::cast_precision_loss)]
                    dc.text(
                        cx0,
                        y + px(6.0 + 22.0 * k as f32),
                        content_clip,
                        &one,
                        th.text,
                    );
                }
            }
            continue;
        }
        let text_y = if view == ViewMode::Plain {
            y + px(3.0)
        } else {
            y + px(7.0)
        };
        let lx = if view == ViewMode::Plain {
            pad
        } else {
            // ★ 이미지 썸네일(설정 켜짐 · 디코드 성공 시) — 비율 유지로 24px 상자에.
            if let Some(img) = &thumb {
                let box_side = px(24.0);
                let (iw2, ih2) = (img.w.max(1) as i32, img.h.max(1) as i32);
                let (dw, dh) = if iw2 >= ih2 {
                    (box_side, (box_side * ih2 / iw2).max(1))
                } else {
                    ((box_side * iw2 / ih2).max(1), box_side)
                };
                let dst = Rect::new(pad + (box_side - dw) / 2, y + (rh - dh) / 2, dw, dh);
                dc.image_scaled(dst, img, clip);
            } else {
                // ★ 종류 아이콘(10-04) — 메인창과 같은 도형. 부분 행에서는 그리지 않는다(자르기 없음).
                let side = px(16.0);
                let iy = y + (rh - side) / 2;
                if iy >= clip.y && iy + side <= clip.y + clip.h {
                    crate::kind_icon::draw(dc, pad + px(4.0), iy, side, row.kind, th.accent);
                }
            }
            pad + px(30.0)
        };
        let label_clip = Rect::new(lx, clip.y, (right - lx).max(0), clip.h);
        dc.text(lx, text_y, label_clip, &row.label, th.text);
        // 이미지·개체 식별 보조 — 라벨 뒤 본문 첫 줄(메인 Ctrl+2와 동일 · 09-02).
        if matches!(row.kind, ClipKind::Image | ClipKind::Object) {
            if let Some(fst) = row.plain.as_deref().and_then(|pl| pl.lines().next()) {
                if !fst.trim().is_empty() {
                    let snippet: String = fst.chars().take(120).collect();
                    let sx = lx + dc.text_width(&row.label) + px(8.0);
                    dc.text(sx, text_y, label_clip, &snippet, th.text_dim);
                }
            }
        }
    }

    // ── 푸터: 키 힌트 1줄 ──
    let fy = h - footer_h;
    dc.fill_rect(Rect::new(0, fy, w, footer_h), th.chrome_bg);
    dc.fill_rect(Rect::new(0, fy, w, 1), th.border);
    // ★ 힌트: 스택이 쌓이면 스택 힌트 2줄(09-03 ③ · 09-08 변형 4종) · 아니면 항목 종류(DR-35).
    //   키 표기는 전부 설정값(`key.*`) — 바꾼 값이 곧 힌트다.
    let lang = current_lang();
    use crate::keys::with_key;
    if marked.is_empty() {
        let pick = km.label("key.pick");
        let hint = match rows.get(sel).map(|r| r.kind) {
            Some(ClipKind::Files) => with_key(tr(lang, Msg::HintFiles), &pick),
            Some(ClipKind::RichText) => with_key(
                &with_key(tr(lang, Msg::HintRich), &pick),
                &km.label("key.pick_plain"),
            ),
            Some(ClipKind::Image | ClipKind::Object) => with_key(tr(lang, Msg::HintImage), &pick),
            _ => with_key(tr(lang, Msg::HintDefault), &pick),
        };
        // ★ 핀 키(10-17) — 설정에서 지웠으면(빈 표기) 안 붙인다.
        let pin = km.label("key.pin");
        let hint = if pin.is_empty() {
            hint
        } else {
            format!("{hint} · {}", with_key(tr(lang, Msg::HintPin), &pin))
        };
        dc.text(pad, fy + px(5.0), full, &hint, th.text_dim);
    } else {
        let l1 = tr(lang, Msg::HintStack)
            .replacen("{}", &marked.len().to_string(), 1)
            .replacen("{}", &km.label("key.stack_paste"), 1)
            .replacen("{}", &km.label("key.stack_paste_nl"), 1);
        let l2 = tr(lang, Msg::HintStack2)
            .replacen("{}", &km.label("key.stack_paste_plain"), 1)
            .replacen("{}", &km.label("key.stack_paste_plain_nl"), 1)
            .replacen("{}", &km.label("key.stack_toggle"), 1);
        dc.select_font(FontSlot::Status, false);
        dc.text(pad, fy + px(4.0), full, &l1, th.text_dim);
        dc.text(pad, fy + px(21.0), full, &l2, th.text_dim);
        dc.select_font(FontSlot::Base, false);
    }

    // 검색 우클릭 편집 메뉴 — 맨 위 레이어(z = 그리는 순서).
    search.paint_popup(dc, &th);
    mode_drop.paint_popup(dc, &th);
}

#[cfg(test)]
mod tests {
    use super::reselect;

    /// 11-16 — 이력 변경 뒤에도 사용자가 고른 항목(id)을 따라간다(새 항목이 위에 끼어 인덱스가 밀려도).
    #[test]
    fn reselect_follows_kept_id_when_rows_shift() {
        // (id, 이력 인덱스) — 새 항목 9가 맨 위에 끼었다.
        let rows = [(9u64, 0usize), (5, 1), (4, 2), (3, 3)];
        assert_eq!(reselect(rows.iter().copied(), Some(4)), 2);
    }

    /// 지킬 항목이 없거나 사라졌으면 최신 항목(이력 0번 — 핀 구획 뒤에 있어도).
    #[test]
    fn reselect_falls_back_to_newest() {
        // 핀 항목(이력 2번)이 맨 앞 · 최신은 둘째 행.
        let rows = [(7u64, 2usize), (9, 0), (5, 1)];
        assert_eq!(reselect(rows.iter().copied(), None), 1);
        assert_eq!(reselect(rows.iter().copied(), Some(42)), 1);
        assert_eq!(reselect(std::iter::empty(), Some(1)), 0);
    }
}
