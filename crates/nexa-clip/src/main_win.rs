//! S2 메인창 — ★ **클립보드 항목 관리**(T-18b0 · 설계 [docs/28](../../docs/28-main-window.md)).
//!
//! 퀵 팝업(S1)이 *골라 붙이는* 화면이라면, 여기는 **정리하는** 화면이다 —
//! CopyQ류의 관리 창을 우리 화법(자체 래스터 · [docs/04 §2-2] 확정 레이아웃)으로:
//! **검색 1줄 + 좌측 세로 툴바 40px + 목록(세로 최대) + 상태 1줄**.
//!
//! | 1단(지금) | 후속 |
//! |---|---|
//! | 검색 · ★핀 · 삭제 · 복사(원본/평문 재적재) · ⚙설정 | 메뉴바 · 편집(S4) · 태그 · 보기 3모드 · 가상화(T-18b) |
//!
//! 핀 항목은 **상단 구획**(최신순)이고 구분선 아래가 일반 항목이다 — 관리 화면의
//! 존재 이유("자주 쓰는 것이 안 떠내려간다"). 툴바 아이콘은 **벡터로 직접** 그린다
//! (글꼴 글리프는 두부 위험 — 09-01 `−` 교훈 · VT-1).

use crate::xfer::{ItemStatus, State as XferState, XferView};
use nclip_core::capture::decode_plain;
use nclip_core::history::History;
use nclip_core::{current_lang, tr, ClipKind, Lang, Msg, PasteAs};
use nexa_ctl::controls::{
    ContextMenu, Control as _, CtxItem, LabelSide, ScrollBars, Switch, TextBox,
};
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
use std::time::Instant;

use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseScrollDelta, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

/// 시작 논리 크기 — 리사이즈 가능(관리 창).
const MAIN_W: f64 = 560.0;
const MAIN_H: f64 = 640.0;
/// 더블클릭 판정(ms).
const DBLCLICK_MS: u128 = 400;

/// 메인창에서 셸로 되돌리는 행동.
#[derive(Debug, PartialEq, Eq)]
/// 메인창 열기 옵션(설정 스냅샷) — 인자 폭발 방지(clippy 8/7).
pub(crate) struct OpenOpts<'a> {
    /// `ui.view_mode` 코드.
    pub view_code: &'a str,
    /// `ui.always_on_top`.
    pub always_top: bool,
    /// `ui.preview_open`(09-02 K4).
    pub preview_open: bool,
    /// ★ `ui.dedup_view`(09-04) — 중복 제외 보기.
    pub dedup_view: bool,
}

/// ★ 동기화 표시 모드(09-04 사용자) — 상태줄 점 색의 근거.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum SyncMode {
    /// 동기화 미사용 — 진회색.
    #[default]
    Off,
    /// 릴레이 None(같은 네트워크만) — 파랑.
    Local,
    /// 릴레이 설정됐지만 미연결(접속 중·실패·해제) — 흐림.
    RelayDown,
    /// 릴레이 연결됨 — 녹색.
    Relay,
}

pub(crate) enum MainAction {
    /// 내부 처리 완료.
    None,
    /// 창 닫기 요청(X·Esc) — 숨김/종료 판단은 셸 몫(`ui.close_to_tray`).
    Close,
    /// ★ 항목을 클립보드로(원본/평문) — 주입 없음(관리 화면).
    Copy {
        /// 항목 id.
        id: u64,
        /// ★ 붙여넣기 방식(4모드 — T-15b · 클립보드 내용 선별).
        as_: PasteAs,
    },
    /// ★ 삭제 — 이력 + 저장소.
    Delete(u64),
    /// ★ 핀 토글.
    TogglePin(u64),
    /// 설정 창 열기(⚙).
    OpenSettings,
    /// ★ 최상위 고정 토글(09-02) — 셸이 `ui.always_on_top` 영속 + 창 레벨 적용.
    ToggleAlwaysTop,
    /// ★ 미리보기 패널 토글(09-02 K4) — 셸이 `ui.preview_open` 영속.
    TogglePreview,
    /// ★ 고정 제외 전부 비우기(11-08 · T-47 잔여 · `key.clear_all` 2단계 통과) — 셸이 설정 창 [기록 모두 삭제]와 같은 길로.
    ClearAll,
    /// ★ 감시 끄기 토글(09-04) — 셸이 캡처를 버린다(세션 한정 · 영속 없음).
    ToggleWatch,
    /// ★ 검색 방식 선택(09-04 드롭다운) — 셸이 `find.mode`에 쓴다(적용은 박동 동기).
    SearchMode(&'static str),
    /// ★ 중복 제외 보기 토글(09-04) — 셸이 `ui.dedup_view` 영속 + refresh.
    DedupView(bool),
    /// ★ 이미지로 복사(09-03 — 렌더 비트맵을 PNG+DIB로 게시 · "PPT에 이미지처럼").
    CopyImage(u64),
    /// ★ 보기 모드 변경(Ctrl+1/2/3) — 셸이 `ui.view_mode`에 영속한다.
    SetViewMode(&'static str),
    /// ★ 편집 저장(S4 평문화 · 09-01 확정).
    SaveEdit {
        /// 항목 id.
        id: u64,
        /// 새 평문 내용.
        text: String,
    },
    /// 검색어가 바뀌었다 — 셸이 이력으로 `refresh`를 다시 불러줘야 한다
    /// (창은 이력을 빌리지 않고 스냅샷만 든다).
    QueryChanged,
    /// ★ 전송 패널(09-12 · DR-30) — 파일 단위 중지.
    XferStop(u32),
    /// 파일 단위 재시도(이어 받기).
    XferRetry(u32),
    /// 끝난 행 지우기.
    XferClear,
    /// 전부 중지.
    XferStopAll,
    /// ★ 전송 패널 열기/닫기(09-13) — 창 안 상태(영속 없음).
    ToggleXfer,
}

/// 전송 패널 버튼 히트(페인트가 기록 · 클릭이 읽는다).
#[derive(Clone, Copy)]
enum XferHit {
    Stop(u32),
    Retry(u32),
    Clear,
    StopAll,
}

/// ★ 원격 파일 배지(09-12) — 글자·색. 글리프는 글꼴에 없을 수 있어 **글자만** 쓴다.
fn files_badge(th: &Theme, st: ItemStatus) -> (String, nexa_ctl::theme::Color) {
    let lang = current_lang();
    match st {
        ItemStatus::Cached => (format!("[{}]", tr(lang, Msg::BadgeCached)), th.ok),
        ItemStatus::Fetching(p) => (format!("[{} {p}%]", tr(lang, Msg::XferActive)), th.accent),
        ItemStatus::Offline => (format!("[{}]", tr(lang, Msg::XferOffline)), th.warn),
        ItemStatus::Failed => (format!("[{}]", tr(lang, Msg::XferFailed)), th.danger),
        ItemStatus::Remote => (format!("[{}]", tr(lang, Msg::BadgeRemote)), th.text_dim),
    }
}

/// 바이트 → 사람 단위(KB/MB/GB · 소수 1자리).
fn human_bytes(b: u64) -> String {
    const K: f64 = 1024.0;
    let f = b as f64;
    if f >= K * K * K {
        format!("{:.1} GB", f / (K * K * K))
    } else if f >= K * K {
        format!("{:.1} MB", f / (K * K))
    } else if f >= K {
        format!("{:.0} KB", f / K)
    } else {
        format!("{b} B")
    }
}

/// 목록 한 행(그리기용 사본 — 이력을 빌리지 않는다).
struct Row {
    id: u64,
    pinned: bool,
    kind: ClipKind,
    label: String,
    source: String,
    /// ★ 다른 기기에서 받은 항목(출처 `⇄ 기기명` · 09-04) — 목록 점 표시·출처 표기.
    remote: bool,
    /// 내용 열쇠(중복 제외 보기 묶음).
    key: u64,
    /// ★ 메타(09-04 사용자 "내용과 메타 분리") — 이 내용을 만든 출처들(로컬 앱 · ⇄ 기기). 합친 행은 여럿.
    origins: Vec<String>,
    copies: u32,
    /// ★ 섬네일 치수(09-04 · 30 §4) — 화소는 공유 캐시(`thumbs`)에서 그릴 때 꺼낸다(없으면 요청만 남긴다).
    thumb_dims: Option<(u32, u32)>,
    /// 원본 화소 치수(라벨 "W×H" 파싱 · 09-02 가변 행 — 섬네일은 축소본이라 절대 크기를 모른다).
    img_dims: Option<(u32, u32)>,
    /// ★ 리치 런(색·굵기 — T-18d 1단 · 09-03): HTML 표현이 서식을 품을 때만 Some.
    ///   09-04(30 §4): 파싱 결과는 `rich_cache`(id + 내용 열쇠)에 두고 여기선 공유 — refresh마다 재파싱하지 않는다.
    rich: Option<std::rc::Rc<Vec<Vec<nclip_core::richtext::Run>>>>,
    /// 첫 평문 표현(편집 시드 · Rich 보기 둘째 줄) — 없으면 None.
    plain: Option<String>,
    /// ★ 원격 파일 약속 상태(09-12 · DR-30) — 배지(캐시됨/받는 중/오프라인/실패/원격). `None` = 약속 없음.
    files: Option<ItemStatus>,
}

/// 세로 툴바 버튼.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tool {
    Pin,
    Delete,
    Copy,
    CopyPlain,
    /// ★ 이미지로 복사(09-04 사용자 — 툴바 좌측 Copy · Plain · Image 순). 텍스트 계열 항목만 활성.
    CopyImage,
    /// ★ 중복 제외 보기(09-04 사용자 — Material `compress` 아이콘 · 미리보기 위). 켜짐 = accent.
    Dedup,
    /// ★ 미리보기 패널 토글(09-02 K4 — CopyQ식 하단 패널). 켜짐 = accent.
    Preview,
    /// ★ 최상위 고정(09-02 사용자 요청) — 모든 창 위에 표시. 09-04: 토글 그룹(중복제외·미리보기·최상위)으로 이동.
    AlwaysTop,
    /// ★ 감시 토글(09-04 사용자) — 2상: 감시 중 = `stop_circle` 벽돌색(누르면 중지) · 중지됨 = `play_circle`
    ///   초록(누르면 재개). 아이콘·색·툴팁이 현재 상태와 다음 동작을 함께 말한다. 세션 한정(영속 없음).
    WatchOff,
    /// ★ 전송 패널 토글(09-13 사용자 — 툴바 바닥, 연결 아이콘·⚙ 위). 켜짐 = accent ·
    ///   닫힌 채 진행 중인 전송이 있으면 accent 점(트레이 점과 같은 뜻).
    Xfer,
    Settings,
}

/// 툴바 배치(위에서부터) — `None` = 구분선. ⚙는 바닥 고정(VT-4).
const TOOLS_TOP: [Option<Tool>; 12] = [
    Some(Tool::Pin),
    Some(Tool::Delete),
    None,
    Some(Tool::Copy),
    Some(Tool::CopyPlain),
    Some(Tool::CopyImage),
    None,
    // ★ 토글 그룹(09-04 사용자): 중복 제외 · 미리보기 · 최상위 — 그 아래 감시 끄기.
    Some(Tool::Dedup),
    Some(Tool::Preview),
    Some(Tool::AlwaysTop),
    None,
    Some(Tool::WatchOff),
];

pub(crate) struct MainWin {
    window: Option<Rc<Window>>,
    ctx: Option<softbuffer::Context<Rc<Window>>>,
    surface: Option<softbuffer::Surface<Rc<Window>, Rc<Window>>>,
    font: Font,
    /// ★ 고정폭 글꼴(09-04 — `ui.font_mono` · 터미널/코드 리치 런의 Mono 슬롯). 없으면 기본 글꼴.
    font_mono: Option<Font>,
    /// ★ 섬네일 공유 캐시(09-04 · 30 §4).
    thumbs: Option<crate::thumbs::Thumbs>,
    /// ★ 검색 색인(09-04) — id → 소문자 검색문(셸이 채운다 · 없으면 라벨로).
    search_idx: Option<crate::search_index::SearchIndex>,
    /// ★ 검색 방식(09-04 · 설정 `find.mode`) — 셸이 박동마다 동기.
    search_mode: nclip_core::search::Mode,
    /// ★ 리치 런 파싱 캐시(09-04 · 30 §4) — id → (내용 열쇠, 런). 내용이 바뀌면(열쇠 다름) 다시 파싱.
    rich_cache: std::collections::HashMap<u64, (u64, RichRuns)>,
    theme: Theme,
    scale: f32,
    /// ★ 검색 입력(09-01 — 사용자 요청 "캐럿·복사/붙여넣기·드래그 선택") — 이식 `TextBox`
    ///   정식 편집기. 항상 포커스(키보드 기본 캡처)·IME preedit 인라인 표시.
    search: TextBox,
    /// 검색 자리글을 넣은 언어(T-89 · 11-14) — 실행 중 언어 변경을 그리기 때 따라간다.
    search_lang: Lang,
    /// ★ 검색 방식 드롭다운(09-04 사용자) — 검색바 앞 정사각(Aa · ≈ · .*).
    mode_drop: nexa_ctl::controls::IconDropdown,
    /// 캐럿 깜빡임 위상(셸 500ms 타이머).
    caret_phase: bool,
    /// ★ 최상위 고정 상태(`ui.always_on_top` 영속 — 셸이 넘겨준다).
    always_top: bool,
    /// 우리 창 묶음(메인·설정·팝업)에 포커스가 있는가(12-12 · macOS 최상위 층 전환 · `on_top_level`).
    group_focused: bool,
    /// ★ 감시 끄기(09-04) — 셸이 캡처를 버린다. 툴바 토글 표시용.
    watch_off: bool,
    rows: Vec<Row>,
    sel: usize,
    /// ★ 목록 세로 스크롤(**픽셀** · 09-02 실기 — 행 단위는 터치패드에서 뚝뚝 끊겼다).
    scroll: i32,
    /// 휠 소수 델타 누적기 — 패드의 0.1노치도 쌓여서 움직인다(절단 0 방지).
    wheel_frac: f32,
    /// ★ 고속 스크롤 가속기(11-03 · `scroll.fast` · nexa-ctl 전역 설정을 그때그때 읽는다).
    accel: nexa_ctl::ScrollAccel,
    /// ★ 행 시작 y 누적합(len = rows+1 · 마지막 = 총 높이) — Rich 가변 행(09-02 CopyQ 화법).
    row_offs: Vec<i32>,
    /// ★ 목록 오버레이 스크롤바(설정창과 동일 부품 · 자동 숨김 — 09-02 사용자 요청).
    bars: ScrollBars,
    cursor: (i32, i32),
    shift: bool,
    primary: bool,
    alt: bool,
    /// ★ 창 안 키맵 판정용 물리 수식 키(09-08) — `primary`는 OS별 주 수식 키(⌘/Ctrl)로 편집 키에 남긴다.
    ctrl: bool,
    meta: bool,
    /// ★ 창 안 키맵(09-08 · 설정 `key.*`) — 셸이 바뀔 때마다 넘긴다.
    keymap: crate::keys::Keymap,
    /// 더블클릭 판정 — (시각, 행).
    last_click: Option<(Instant, usize)>,
    /// ★ 활성 대상 따라가기(09-04 사용자 — "선택이 아니라 **활성 대상**을 바꾸는 것"): 더블클릭/Enter로
    ///   승격한 항목이 최상위로 옮겨가면 선택도 따라간다. 미리보기는 id 키라 그대로, 목록은 새 자리가 보이게
    ///   스크롤. (id, 내용 열쇠 — 새 로컬 항목으로 다시 잡힌 경우 대비, 시각 — 5초 시효).
    follow: Option<(u64, u64, Instant)>,
    /// refresh가 선택을 옮겼다 — 다음 paint에서 스크롤을 새 자리로.
    follow_scroll: bool,
    /// ★ 새 항목 따라가기(09-04 사용자 — "Copy as Image는 1번에 새 항목이 생기니 거기로"): (arm 시점 최대 id, 시각).
    ///   그보다 큰 id의 첫 비고정 행이 나타나면 선택·미리보기·스크롤을 그리로(5초 시효).
    follow_new: Option<(u64, Instant)>,
    /// 툴바 hover — 머티리얼 상태 레이어 + 툴팁(09-01 사용자 요청).
    hovered: Option<Tool>,
    /// ★ 전체 비우기 무장(11-08 · T-47 잔여 · DR-31 모달 없음) — `key.clear_all` 첫 누름 시각 · 2초 안 재누름 = 실행 ·
    ///   지나면 풀린다(상태줄 안내가 그동안 보인다 · 설정 창 [기록 모두 삭제]의 2단계와 같은 박자).
    clear_arm: Option<Instant>,
    /// ★ 툴바 hover 페이드(09-04 사용자 — "설정 창처럼 서서히 진해지게"): 공용 `HoverFade`(켜지는 것·꺼지는 것 둘).
    tool_fade: nexa_ctl::tokens::HoverFade,
    /// ★ 상태줄 점 툴팁 페이드(09-04) — 툴바 툴팁과 같은 곡선.
    dot_fade: nexa_ctl::tokens::Fade,
    /// ★ 목록 행 hover 페이드(09-04 사용자 — "기본색보다 조금 진하게 서서히"): Material 상태 레이어(본문색 6%).
    row_fade: nexa_ctl::tokens::HoverFade,
    /// ★ hover 의도 코얼레싱(09-04 · 28 §hover): 사건은 의도만 덮어쓰고, 수행(`row_fade.set`·툴팁)은
    ///   `tick_ui`가 70ms 뒤 1회 — 빠르게 지나간 행·버튼은 페이드를 시작조차 하지 않는다.
    row_intent: nexa_ctl::tokens::HoverIntent<usize>,
    tool_intent: nexa_ctl::tokens::HoverIntent<Tool>,
    /// 커서가 창 안에 있나(CursorMoved = 안 · CursorLeft = 밖) — 행이 재배열된 뒤 **가만히 있는 커서** 아래 행을 다시 재려면 필요.
    cursor_in: bool,
    /// ★ 행 재배열 뒤 재hover(09-04 사용자 — "더블클릭으로 순서가 바뀐 뒤 마우스를 안 움직이면 진해지지 않는다"):
    ///   refresh가 세운다 → 다음 paint가 새 오프셋으로 커서 아래 행을 의도로 등록.
    rehover_pending: bool,
    /// ★ 보기 모드(Ctrl+1/2/3 · `ui.view_mode` 영속).
    view: ViewMode,
    /// ★ 우클릭 컨텍스트 메뉴(VT-5).
    menu: ContextMenu,
    /// ★ 인라인 편집(S4 평문화) — (항목 id, 멀티라인 입력).
    editor: Option<(u64, TextBox)>,
    /// ★ 편집 시트 우상단 줄 바꿈 스위치(09-02 M4 — Alt+Z와 동기).
    wrap_sw: Option<Switch>,
    /// 상태줄에 보일 전체 개수(필터 전).
    total: usize,
    /// ★ 동기화 연결 상태(09-03) — None = 꺼짐 · Some(on) = 릴레이 연결 여부.
    sync_on: Option<bool>,
    /// ★ 상태줄 점 모드(09-04) — 툴바 아이콘(`sync_on` = 릴레이 연결)과 별도.
    sync_mode: SyncMode,
    /// 상태줄 점의 hover 판정 영역(페인트가 기록 · 09-04 툴팁) + hover 여부.
    sync_dot_rect: std::cell::Cell<Rect>,
    sync_dot_hover: bool,
    /// 연결 아이콘 틴트 캐시 — (연결 여부, 색) 키(96² 재틴트를 매 프레임 안 하게).
    sync_icon: std::cell::RefCell<Option<(bool, u32, nexa_ctl::theme::IconImage)>>,
    /// 미리보기 아이콘 틴트 캐시(색 키 · 09-03 사용자 지정 아이콘).
    preview_icon: std::cell::RefCell<Option<(u32, nexa_ctl::theme::IconImage)>>,
    /// 중복 제외 아이콘 틴트 캐시(색 키 · 09-04 사용자 지정 Material `compress`).
    dedup_icon: std::cell::RefCell<Option<(u32, nexa_ctl::theme::IconImage)>>,
    /// ★ 감시 끄기 아이콘 캐시(09-04 사용자 지정 `stop_circle`) — 색별 틴트 1장.
    watch_icon: std::cell::RefCell<Option<(u32, nexa_ctl::theme::IconImage)>>,
    /// ★ 설정 아이콘 캐시(09-04 사용자 지정 Material `settings`).
    settings_icon: std::cell::RefCell<Option<(u32, nexa_ctl::theme::IconImage)>>,
    /// ★ 미리보기 패널 열림(09-02 K4 · `ui.preview_open` 영속 — 기본 접힘).
    preview_open: bool,
    /// ★ 전송 패널(09-12 · DR-30) — 펌프 스냅숏(비면 패널 없음) · 버튼 히트(페인트가 기록).
    xfers: Vec<XferView>,
    /// ★ 전송 패널 열림(09-13) — 버튼으로 토글 · 전송이 새로 생기면 자동으로 열리고(`xfer_auto`),
    ///   자동으로 열린 것은 목록이 비면 자동으로 닫힌다. 사용자가 직접 연 것은 그대로.
    xfer_open: bool,
    xfer_auto: bool,
    xfer_hits: std::cell::RefCell<Vec<(Rect, XferHit)>>,
    /// ★ 중복 제외 보기(09-04 사용자) — 같은 내용은 **로컬 1건**, 로컬이 없으면 **가장 최근 수신 1건**만.
    dedup_view: bool,
    /// 미리보기 텍스트 — (항목 id, 읽기용 멀티라인 · wrap · 휠 스크롤만 라우팅).
    preview_tb: Option<(u64, TextBox)>,
    /// ★ 리치 미리보기 세로 스크롤(px · 09-03 — 스크롤바와 짝).
    preview_scroll: i32,
    /// 리치 미리보기 가로 스크롤(px).
    preview_hs: i32,
    /// ★ 미리보기 오버레이 스크롤바(횡/종 · 09-03 사용자 요청).
    preview_bars: ScrollBars,
    /// 콘텐츠 크기 캐시(w,h px) — draw(&self)가 재서 넣고 사건 처리가 읽는다.
    preview_content: std::cell::Cell<(i32, i32)>,
    /// 리치 미리보기 대상 id — 선택이 바뀌면 스크롤을 되돌린다.
    preview_rich_id: Option<u64>,
    /// ★ 리치 미리보기의 인라인 이미지(09-04 — Outlook 표 = `data:` PNG): (줄, 런) → 디코드본.
    ///   미리보기 항목이 바뀔 때 한 번 격리 워커로 디코드(8장 · 변 1600 상한).
    preview_rich_imgs: Vec<((usize, usize), nexa_ctl::theme::IconImage)>,
    /// 미리보기 이미지 원본 — (항목 id, 셸이 지연 디코드해 넘긴 RGBA ·
    /// `None` = 디코드 실패 → 텍스트 폴백 · 09-02 실기 P).
    preview_img: Option<(u64, Option<nexa_ctl::theme::IconImage>)>,
}

impl MainWin {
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
            rich_cache: std::collections::HashMap::new(),
            search_mode: nclip_core::search::Mode::Fuzzy,
            search_idx: None,
            theme: Theme::dark(),
            scale: 1.0,
            search: {
                let mut t = TextBox::new(tr(current_lang(), Msg::SearchHint)).with_clearable();
                t.set_focused(true);
                t
            },
            search_lang: current_lang(),
            caret_phase: true,
            always_top: false,
            group_focused: false,
            rows: Vec::new(),
            sel: 0,
            scroll: 0,
            wheel_frac: 0.0,
            accel: nexa_ctl::ScrollAccel::new(),
            row_offs: Vec::new(),
            bars: ScrollBars::new(),
            cursor: (0, 0),
            shift: false,
            primary: false,
            alt: false,
            ctrl: false,
            meta: false,
            keymap: crate::keys::Keymap::default(),
            last_click: None,
            follow: None,
            follow_scroll: false,
            follow_new: None,
            watch_off: false,
            hovered: None,
            clear_arm: None,
            tool_fade: nexa_ctl::tokens::HoverFade::default(),
            dot_fade: nexa_ctl::tokens::Fade::hover(),
            row_fade: nexa_ctl::tokens::HoverFade::default(),
            row_intent: nexa_ctl::tokens::HoverIntent::default(),
            tool_intent: nexa_ctl::tokens::HoverIntent::default(),
            cursor_in: false,
            rehover_pending: false,
            view: ViewMode::Compact,
            menu: ContextMenu::new(),
            editor: None,
            wrap_sw: None,
            total: 0,
            sync_on: None,
            sync_mode: SyncMode::Off,
            sync_dot_rect: std::cell::Cell::new(Rect::default()),
            sync_dot_hover: false,
            sync_icon: std::cell::RefCell::new(None),
            preview_icon: std::cell::RefCell::new(None),
            dedup_icon: std::cell::RefCell::new(None),
            watch_icon: std::cell::RefCell::new(None),
            settings_icon: std::cell::RefCell::new(None),
            preview_open: false,
            xfers: Vec::new(),
            xfer_open: false,
            xfer_auto: false,
            xfer_hits: std::cell::RefCell::new(Vec::new()),
            preview_tb: None,
            preview_scroll: 0,
            dedup_view: false,
            preview_hs: 0,
            preview_bars: ScrollBars::new(),
            preview_content: std::cell::Cell::new((0, 0)),
            preview_rich_id: None,
            preview_rich_imgs: Vec::new(),
            preview_img: None,
        }
    }

    pub(crate) fn window_id(&self) -> Option<WindowId> {
        self.window.as_ref().map(|w| w.id())
    }

    /// 창(투명도 적용 · 11-06) — 셸이 `transparency::apply_pct`에 넘긴다.
    pub(crate) fn window(&self) -> Option<&Window> {
        self.window.as_deref()
    }

    /// Alt가 눌린 채인가 — winit 수식 상태를 에디터 경로에서도 쓰기 위한 도우미.
    #[allow(clippy::unused_self)]
    fn alt_down(&self, _kev: &winit::event::KeyEvent) -> bool {
        self.alt
    }

    /// 검색 우클릭 편집 메뉴의 선택을 실행한다(복사/잘라내기/붙여넣기).
    fn drain_search_edit_ctx(&mut self) {
        if let Some(act) = self.search.take_edit_ctx() {
            use nexa_ctl::controls::EditCtxAction as A;
            let mut inv = Invalidations::default();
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
    }

    /// 캐럿 깜빡임 위상(셸 타이머) — 바뀌면 다시 그린다.
    pub(crate) fn set_caret_phase(&mut self, on: bool) {
        if self.caret_phase != on {
            self.caret_phase = on;
            self.redraw();
        }
    }

    /// ★ 최상위 고정 적용(09-02) — 토글 즉시 창 레벨 반영.
    /// ★ 고정폭 글꼴 주입(09-04) — 셸이 `ui.font_mono`로 만든 것.
    /// ★ 창 안 키맵 교체(09-08) — 설정이 바뀌면 셸이 준다(배지·상태줄·툴팁·판정이 같이 바뀐다).
    pub(crate) fn set_keymap(&mut self, km: crate::keys::Keymap) {
        self.keymap = km;
        self.redraw();
    }

    pub(crate) fn set_mono_font(&mut self, font: Option<Font>) {
        self.font_mono = font;
    }

    /// 리치 런 — 캐시 적중이면 공유, 아니면 파싱(400줄 상한 — 행은 5줄 · 미리보기가 전문).
    fn rich_of(
        &mut self,
        id: u64,
        key: u64,
        reps: &[nclip_core::RawRep],
    ) -> Option<std::rc::Rc<Vec<Vec<nclip_core::richtext::Run>>>> {
        if let Some((k, runs)) = self.rich_cache.get(&id) {
            if *k == key {
                return Some(runs.clone());
            }
        }
        let parsed = nclip_core::richtext::html_runs_of(reps, 400).map(std::rc::Rc::new);
        match &parsed {
            Some(r) => {
                self.rich_cache.insert(id, (key, r.clone()));
            }
            None => {
                self.rich_cache.remove(&id);
            }
        }
        parsed
    }

    /// ★ 섬네일 캐시 주입(09-04 · 30 §4).
    pub(crate) fn set_thumbs(&mut self, thumbs: crate::thumbs::Thumbs) {
        self.thumbs = Some(thumbs);
    }

    /// ★ 검색 색인 주입(09-04).
    pub(crate) fn set_search_index(&mut self, idx: crate::search_index::SearchIndex) {
        self.search_idx = Some(idx);
    }

    /// ★ 검색 방식 동기(09-04) — 바뀌었을 때만 true(호출자가 refresh).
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
        self.redraw();
    }

    /// 행의 섬네일 — 캐시에 있으면 그것, 없으면 **요청만**(DR-41 요청/수행 분리) 남기고 None.
    fn thumb_for(&self, row: &Row) -> Option<std::rc::Rc<nexa_ctl::theme::IconImage>> {
        row.thumb_dims?;
        let cache = self.thumbs.as_ref()?;
        let mut c = cache.borrow_mut();
        c.get(row.id).or_else(|| {
            c.want(row.id);
            None
        })
    }

    /// ★ 감시 끄기 토글 표시(09-04) — 값은 셸이 갖는다(캡처 차단).
    pub(crate) fn apply_watch_off(&mut self, on: bool) {
        self.watch_off = on;
        self.redraw();
    }

    pub(crate) fn apply_always_top(&mut self, on: bool) {
        self.always_top = on;
        self.apply_level();
        self.redraw();
    }

    fn apply_level(&self) {
        if let Some(w) = &self.window {
            w.set_window_level(crate::settings_win::on_top_level(
                self.always_top,
                self.group_focused,
            ));
        }
    }

    /// ★ 우리 창 묶음의 포커스(12-12) — macOS 최상위 창은 포커스 동안 일반 층(창 캡처 대상) · 바뀔 때만 다시 건다.
    pub(crate) fn set_group_focus(&mut self, on: bool) {
        if self.group_focused != on {
            self.group_focused = on;
            self.apply_level();
        }
    }

    pub(crate) fn set_theme(&mut self, t: Theme) {
        if t.is_dark != self.theme.is_dark {
            self.theme = t;
            self.redraw();
        }
    }

    /// 창을 열거나 앞으로 가져온다(트레이 좌클릭·"열기").
    /// `geom` = 지난번 닫을 때 저장한 (x, y, w, h) 물리 좌표 — 같은 자리에 다시 연다(09-01).
    pub(crate) fn open(
        &mut self,
        el: &ActiveEventLoop,
        hist: &History,
        theme: Theme,
        geom: Option<(i32, i32, u32, u32)>,
        opts: OpenOpts<'_>,
    ) {
        self.theme = theme;
        self.always_top = opts.always_top;
        self.preview_open = opts.preview_open;
        self.dedup_view = opts.dedup_view;
        self.view = ViewMode::from_code(opts.view_code).unwrap_or_default();
        if let Some(w) = &self.window {
            w.set_visible(true);
            // ★ Wayland 네이티브 창은 셸이 준 활성화 토큰으로만 앞으로 온다(10-05 · T-41 ① —
            //   설정 창에만 있던 경로를 메인창에도). X11 창은 아래 `bring_to_front`가 올린다.
            #[cfg(target_os = "linux")]
            if let Some(tok) = nclip_plat::tray::take_activation_token() {
                let _ = crate::settings_win::wayland_activate(w, &tok);
            }
            w.focus_window();
            crate::settings_win::bring_to_front(w);
            self.refresh(hist);
            self.redraw();
            return;
        }
        self.search.set_text("");
        self.search.set_focused(true);
        self.sel = 0;
        self.scroll = 0;
        self.refresh(hist);
        let attrs = crate::settings_win::win_name(crate::icon::with_icon(
            Window::default_attributes()
                .with_title(if cfg!(target_os = "linux") {
                    "Nexa Clip".to_string()
                } else {
                    format!("Nexa Clip — {}", tr(current_lang(), Msg::MainTitleSuffix))
                })
                .with_inner_size(LogicalSize::new(MAIN_W, MAIN_H)),
        ));
        // ★ 마지막 위치·크기 복원 — 모니터 밖 좌표는 OS가 알아서 끌어온다(fail-soft).
        let attrs = match geom {
            Some((x, y, w, h)) => attrs
                .with_position(winit::dpi::PhysicalPosition::new(x, y))
                .with_inner_size(winit::dpi::PhysicalSize::new(w.max(200), h.max(200))),
            None => attrs,
        };
        // ★ 새 창도 토큰이 있으면 그것으로 활성화한다(트레이 → 열기 · 10-05 · T-41 ①).
        #[cfg(target_os = "linux")]
        let attrs = {
            use winit::platform::startup_notify::WindowAttributesExtStartupNotify as _;
            match nclip_plat::tray::take_activation_token() {
                Some(tok) => {
                    attrs.with_activation_token(winit::window::ActivationToken::from_raw(tok))
                }
                None => attrs,
            }
        };
        let Ok(win) = el.create_window(attrs) else {
            eprintln!("메인창 생성 실패");
            return;
        };
        let win = Rc::new(win);
        // ★ GAP-042: winit 0.30.13 TaskbarCreated 교착 우회 — 창 생성 직후(정적 가드 시험이 건수를 대조).
        let _ = crate::taskbar_guard::guard_taskbar_created(&win);
        // ★ 창 투명도(11-06) — 새 창은 포커스 값(`ui.transparency`)으로 시작한다.
        let _ = crate::transparency::apply(&win);
        crate::settings_win::bring_to_front(&win);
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
        win.set_ime_allowed(true); // 한글 조합 중 검색(Preedit)
        win.set_window_level(crate::settings_win::on_top_level(
            self.always_top,
            self.group_focused,
        ));
        win.focus_window();
        self.window = Some(win);
    }

    /// 현재 창 기하(x, y, w, h 물리) — 닫기 전에 저장해 다음 열기가 이어받는다.
    pub(crate) fn geometry(&self) -> Option<(i32, i32, u32, u32)> {
        let w = self.window.as_ref()?;
        let pos = w.outer_position().ok()?;
        let size = w.inner_size();
        Some((pos.x, pos.y, size.width, size.height))
    }

    /// 창만 걷는다(상주 유지) — 다음 open이 다시 만든다. ★ 뷰 캐시(행 · 섬네일 복제 · 리치 런 · 미리보기 디코드)도
    /// 비운다(09-04 · 30 §2 V) — 다음 open의 refresh가 다시 만든다.
    pub(crate) fn close(&mut self) {
        self.surface = None;
        self.ctx = None;
        self.window = None;
        self.rows = Vec::new();
        self.row_offs = Vec::new();
        self.preview_rich_imgs = Vec::new();
        self.preview_img = None;
        self.preview_tb = None;
        self.preview_rich_id = None;
        self.rich_cache = std::collections::HashMap::new();
    }

    /// ★ 미리보기 중인 항목(09-04 GC 제외 대상) — 패널이 열려 있을 때의 선택 행.
    pub(crate) fn preview_id(&self) -> Option<u64> {
        if !self.preview_open {
            return None;
        }
        self.rows.get(self.sel).map(|r| r.id)
    }

    /// 이력 → 행 스냅숏. ★ **핀 먼저(각 구획 최신순)** — 관리 화면의 정렬 계약.
    /// ★ 중복 제외(09-04 사용자) — 내용 열쇠가 같은 행들 중 **로컬 1건**(가장 최근), 로컬이 없으면
    ///   **가장 최근 수신 1건**만 남긴다(입력 순서 = 최신순 유지).
    fn dedup_rows(rows: Vec<Row>) -> Vec<Row> {
        // 공용 병합(crate::dedup) — 팝업과 같은 규칙.
        let entries: Vec<crate::dedup::Entry> = rows
            .iter()
            .map(|r| crate::dedup::Entry {
                key: r.key,
                remote: r.remote,
                pinned: r.pinned,
                rich: r.kind == ClipKind::RichText,
                origin: r.origins.first().cloned(),
                copies: r.copies,
            })
            .collect();
        let kept = crate::dedup::merge(&entries);
        let mut rows: Vec<Option<Row>> = rows.into_iter().map(Some).collect();
        kept.into_iter()
            .filter_map(|k| {
                let mut r = rows.get_mut(k.keep)?.take()?;
                r.origins = k.origins;
                r.copies = k.copies;
                r.remote = k.remote;
                Some(r)
            })
            .collect()
    }

    pub(crate) fn refresh(&mut self, hist: &History) {
        // ★ 검색(09-04 사용자 — "nexa-app을 치면 4·5번이 빠진다"): 라벨(첫 줄 44자)만 보던 것을 **라벨 + 본문 전체**로,
        //   방식은 설정 `find.mode`(정확히/유사/정규식 — 자체 엔진 `nclip_core::search`).
        let matcher =
            nclip_core::search::Matcher::new(&self.search.display_text(), self.search_mode);
        self.total = hist.len();
        let mut pinned = Vec::new();
        let mut normal = Vec::new();
        let mut live: std::collections::HashSet<u64> = std::collections::HashSet::new();
        let mut i = 0usize;
        while let Some(item) = hist.get(i) {
            i += 1;
            // ★ 색인만 훑는다(09-04 — 파일 I/O 0 · 소문자 변환 0) · 색인 전이면 라벨로.
            if !matcher.is_empty() {
                let hit = match self
                    .search_idx
                    .as_ref()
                    .and_then(|ix| ix.borrow().get(&item.id).cloned())
                {
                    Some(t) => matcher.matches_lower(&t),
                    None => matcher.matches(&item.label),
                };
                if !hit {
                    continue;
                }
            }
            let plain = plain_of(&item.reps).or_else(|| svg_text(&item.reps));
            let key = crate::dedup::content_key_of(item, plain.as_deref());
            let rich = self.rich_of(item.id, key, &item.reps);
            live.insert(item.id);
            let row = Row {
                id: item.id,
                pinned: item.pinned,
                kind: item.kind,
                label: item.label.clone(),
                source: item.source_app.clone().unwrap_or_default(),
                remote: item
                    .source_app
                    .as_deref()
                    .is_some_and(|s| s.starts_with("⇄ ")),
                key,
                origins: item.source_app.iter().cloned().collect(),
                copies: item.copies,
                thumb_dims: item.thumb_dims(),
                img_dims: display_dims(&item.reps).or_else(|| parse_dims(&item.label)),
                plain,
                rich,
                // ★ 원격 파일 약속(09-12) — 캐시 stat은 열쇠당 한 번(관리자가 기억).
                files: nclip_core::RemoteFiles::of_reps(&item.reps).map(|m| {
                    crate::xfer::with(|x| x.item_status(&m)).unwrap_or(ItemStatus::Remote)
                }),
            };
            if row.pinned {
                pinned.push(row);
            } else {
                normal.push(row);
            }
        }
        // 사라진 항목의 파싱 캐시는 놓아준다.
        self.rich_cache.retain(|id, _| live.contains(id));
        self.rows = pinned;
        self.rows.extend(normal);
        if self.dedup_view {
            self.rows = Self::dedup_rows(std::mem::take(&mut self.rows));
        }
        if self.sel >= self.rows.len() {
            self.sel = self.rows.len().saturating_sub(1);
        }
        // ★ 세대 가드(28 §hover) — 행 인덱스가 바뀌었으니 낡은 hover 의도·페이드는 버린다.
        //   커서가 창 안에 있으면 다음 paint(새 오프셋)에서 커서 아래 행을 다시 의도로 잰다.
        self.row_intent.clear();
        self.row_fade.set(None);
        self.rehover_pending = self.cursor_in;
        // ★ 활성 대상 따라가기(09-04) — 승격으로 옮겨간 자리를 찾아 선택을 옮긴다(id → 내용 열쇠 · 5초 시효).
        if let Some((id, key, t)) = self.follow {
            if t.elapsed().as_secs() >= 5 {
                self.follow = None;
            } else if let Some(ix) = self
                .rows
                .iter()
                .position(|r| r.id == id)
                .or_else(|| self.rows.iter().position(|r| r.key == key))
            {
                if ix != self.sel {
                    self.sel = ix;
                    self.follow_scroll = true;
                }
            }
        }
        if let Some((max_id, t)) = self.follow_new {
            if t.elapsed().as_secs() >= 5 {
                self.follow_new = None;
            } else if let Some(ix) = self.rows.iter().position(|r| !r.pinned && r.id > max_id) {
                self.sel = ix;
                self.follow_scroll = true;
                self.follow_new = None;
                self.follow = None;
            }
        }
        // 스크롤은 paint에서 최대값으로만 죄인다 — 휠 위치를 존중(09-02).
    }

    /// 새 항목이 생길 동작(이미지로 복사) 직후 — 다음 갱신에서 새 항목을 선택한다.
    fn arm_follow_new(&mut self) {
        let max_id = self.rows.iter().map(|r| r.id).max().unwrap_or(0);
        self.follow_new = Some((max_id, Instant::now()));
    }

    /// 활성화(더블클릭·Enter) 직후 — 승격으로 자리가 바뀌어도 이 항목을 계속 선택한다.
    fn arm_follow(&mut self) {
        self.follow = self
            .rows
            .get(self.sel)
            .map(|r| (r.id, r.key, Instant::now()));
    }

    /// 이력이 바뀌었다(캡처·핀·삭제) — 열려 있으면 다시 채우고 그린다.
    pub(crate) fn on_history_changed(&mut self, hist: &History) {
        if self.window.is_some() {
            self.refresh(hist);
            self.redraw();
        }
    }

    fn redraw(&self) {
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }

    fn px(&self, v: f32) -> i32 {
        (v * self.scale).round() as i32
    }

    // ── 기하 ──

    fn toolbar_w(&self) -> i32 {
        self.px(40.0)
    }

    fn header_h(&self) -> i32 {
        self.px(38.0)
    }

    fn status_h(&self) -> i32 {
        self.px(22.0)
    }

    fn row_h(&self) -> i32 {
        match self.view {
            ViewMode::Rich => self.px(76.0).max(1),
            ViewMode::Compact => self.px(30.0).max(1),
            ViewMode::Plain => self.px(22.0).max(1),
        }
    }

    fn list_rect(&self, w: i32, h: i32) -> Rect {
        Rect::new(
            self.toolbar_w(),
            self.header_h(),
            (w - self.toolbar_w()).max(0),
            (h - self.header_h() - self.status_h() - self.preview_h_of(h) - self.xfer_h_of(h))
                .max(0),
        )
    }

    /// ★ 미리보기 패널 높이(09-02 K4) — 목록 영역의 35% · 최소 80px(전송 패널 몫은 뺀다).
    fn preview_h_of(&self, h: i32) -> i32 {
        if !self.preview_open {
            return 0;
        }
        let avail = (h - self.header_h() - self.status_h() - self.xfer_h_of(h)).max(0);
        (avail * 35 / 100).max(self.px(80.0)).min(avail)
    }

    /// 미리보기 패널 사각형 — 상태줄(과 전송 패널) 위 · 툴바 오른쪽.
    fn preview_rect(&self, w: i32, h: i32) -> Rect {
        let ph = self.preview_h_of(h);
        Rect::new(
            self.toolbar_w(),
            h - self.status_h() - self.xfer_h_of(h) - ph,
            (w - self.toolbar_w()).max(0),
            ph,
        )
    }

    fn tool_rect(&self, slot: usize) -> Rect {
        let side = self.px(28.0);
        let x = (self.toolbar_w() - side) / 2;
        let mut y = self.px(6.0); // ★ 전고 툴바(09-02) — 헤더와 무관하게 맨 위부터.
        for (k, t) in TOOLS_TOP.iter().enumerate() {
            if k == slot {
                break;
            }
            y += if t.is_some() {
                side + self.px(4.0)
            } else {
                self.px(9.0)
            };
        }
        Rect::new(x, y, side, side)
    }

    /// ★ 연결 아이콘 자리(09-03) — 표시 전용(버튼 아님). 09-04: 바닥 구역 = 연결 · ⚙ 둘뿐(최상위는 위 그룹으로).
    fn sync_icon_rect(&self, h: i32) -> Rect {
        let side = self.px(28.0);
        Rect::new(
            (self.toolbar_w() - side) / 2,
            h - self.status_h() - side * 2 - self.px(12.0),
            side,
            side,
        )
    }

    /// ★ 전송 패널 토글 자리(09-13) — 바닥 구역 맨 위(연결 아이콘 위).
    fn xfer_btn_rect(&self, h: i32) -> Rect {
        let side = self.px(28.0);
        Rect::new(
            (self.toolbar_w() - side) / 2,
            h - self.status_h() - side * 3 - self.px(18.0),
            side,
            side,
        )
    }

    /// ⚙ — 바닥 고정(VT-4).
    fn settings_rect(&self, h: i32) -> Rect {
        let side = self.px(28.0);
        Rect::new(
            (self.toolbar_w() - side) / 2,
            h - self.status_h() - side - self.px(6.0),
            side,
            side,
        )
    }

    fn tool_at(&self, x: i32, y: i32, h: i32) -> Option<Tool> {
        if self.settings_rect(h).contains_xy(x, y) {
            return Some(Tool::Settings);
        }
        if self.xfer_btn_rect(h).contains_xy(x, y) {
            return Some(Tool::Xfer);
        }
        for (k, t) in TOOLS_TOP.iter().enumerate() {
            if let Some(t) = t {
                if self.tool_rect(k).contains_xy(x, y) {
                    return Some(*t);
                }
            }
        }
        None
    }

    /// Rich 이미지 표시 크기 — 원본 크기 그대로(확대 없음) · 폭·최대 높이에 맞춰
    /// **비율 축소**(09-02 사용자 — 복사본마다 확대율이 제각각이던 문제).
    fn rich_fit(&self, ow: i32, oh: i32, content_w: i32) -> (i32, i32) {
        let max_h = self.px(200.0);
        // ★ 기본 배율 64%(09-02 사용자 — 80%에서 "80% 수준으로 더" = 0.8×0.8) —
        //   목록은 훑기용이라 실물보다 작은 쪽이 보기 좋다.
        let (ow, oh) = ((ow * 16 / 25).max(1), (oh * 16 / 25).max(1));
        let mut dw = ow.max(1).min(content_w.max(40));
        let mut dh = (oh.max(1) * dw / ow.max(1)).max(1);
        if dh > max_h {
            dw = (dw * max_h / dh).max(1);
            dh = max_h;
        }
        (dw, dh)
    }

    /// 콘텐츠 폭(거터·여백 제외) — 높이 계산과 그리기가 같은 값을 쓴다.
    fn content_w_of(&self, list_w: i32) -> i32 {
        (list_w - self.px(10.0) * 2 - self.px(30.0)).max(40)
    }

    /// 행 높이 — Compact·Plain은 고정, ★ Rich는 내용 기반 가변(이미지 = 실치수 비율
    /// 최대 200px · 텍스트 = 본문 줄 수 ≤5).
    fn row_height_of(&self, row: &Row, content_w: i32) -> i32 {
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
            dh + self.px(12.0)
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
            self.px(12.0) + self.px(22.0) * n
        }
    }

    /// 누적합 재계산 — 매 paint(폭 의존) · O(n) 단순 산술.
    fn rebuild_offsets(&mut self, list_w: i32) {
        let cw = self.content_w_of(list_w);
        let mut offs = Vec::with_capacity(self.rows.len() + 1);
        offs.push(0i32);
        let mut acc = 0i32;
        for row in &self.rows {
            acc += self.row_height_of(row, cw);
            offs.push(acc);
        }
        self.row_offs = offs;
    }

    fn row_at(&self, x: i32, y: i32, w: i32, h: i32) -> Option<usize> {
        let l = self.list_rect(w, h);
        if x < l.x || x >= l.x + l.w || y < l.y || y >= l.y + l.h {
            return None;
        }
        let ly = y - l.y + self.scroll.max(0);
        if self.row_offs.len() < 2 || ly >= *self.row_offs.last().unwrap_or(&0) {
            return None;
        }
        let vi = self
            .row_offs
            .partition_point(|&o| o <= ly)
            .saturating_sub(1);
        (vi < self.rows.len()).then_some(vi)
    }

    /// 전체 비우기 무장이 아직 유효한가(2초).
    fn clear_arm_active(&self, now: Instant) -> bool {
        self.clear_arm
            .is_some_and(|t| now.duration_since(t) < std::time::Duration::from_secs(2))
    }

    fn selected_id(&self) -> Option<u64> {
        self.rows.get(self.sel).map(|r| r.id)
    }

    /// ★ 툴바 버튼 활성 규칙(09-04 사용자 — 우클릭 메뉴와 같은 규칙): 토글은 항상 · 복사/고정/삭제는 선택이 있을 때 ·
    ///   **평문 복사** = 서식 있는 글(`PasteAs::applicable`에 Plain) · **이미지로 복사** = [`can_copy_as_image`].
    fn tool_enabled(&self, t: Tool) -> bool {
        match t {
            Tool::Preview
            | Tool::Dedup
            | Tool::AlwaysTop
            | Tool::WatchOff
            | Tool::Xfer
            | Tool::Settings => true,
            Tool::CopyPlain => self
                .rows
                .get(self.sel)
                .is_some_and(|r| nclip_core::PasteAs::applicable(r.kind).contains(&PasteAs::Plain)),
            Tool::CopyImage => self
                .rows
                .get(self.sel)
                .is_some_and(|r| can_copy_as_image(r.kind)),
            Tool::Pin | Tool::Delete | Tool::Copy => !self.rows.is_empty(),
        }
    }

    fn act(&self, tool: Tool) -> MainAction {
        if !self.tool_enabled(tool) {
            return MainAction::None;
        }
        match (tool, self.selected_id()) {
            (Tool::Settings, _) => MainAction::OpenSettings,
            (Tool::AlwaysTop, _) => MainAction::ToggleAlwaysTop,
            (Tool::Preview, _) => MainAction::TogglePreview,
            (Tool::Xfer, _) => MainAction::ToggleXfer,
            (Tool::WatchOff, _) => MainAction::ToggleWatch,
            // 값 적용은 셸 왕복(`apply_dedup`) — 영속과 화면이 한 곳에서 맞는다(미리보기 토글과 같은 문법).
            (Tool::Dedup, _) => MainAction::DedupView(!self.dedup_view),
            (_, None) => MainAction::None, // VT-3: 선택 없으면 비활성
            (Tool::Pin, Some(id)) => MainAction::TogglePin(id),
            (Tool::Delete, Some(id)) => MainAction::Delete(id),
            (Tool::Copy, Some(id)) => MainAction::Copy {
                id,
                as_: PasteAs::Original,
            },
            (Tool::CopyPlain, Some(id)) => MainAction::Copy {
                id,
                as_: PasteAs::Plain,
            },
            (Tool::CopyImage, Some(id)) => MainAction::CopyImage(id),
        }
    }

    /// ★ 스크롤바에 마우스 사건을 먼저 준다(썸 드래그 · 09-02) — 소비되면 true.
    fn feed_bars(&mut self, event: &WindowEvent) -> bool {
        let Some(win) = &self.window else {
            return false;
        };
        let Some(ev) = to_ctl_event(event, self.cursor) else {
            return false;
        };
        if !matches!(
            ev,
            CtlEvent::MouseDown { .. } | CtlEvent::MouseMove { .. } | CtlEvent::MouseUp { .. }
        ) {
            return false;
        }
        let sz = win.inner_size();
        let list = self.list_rect(sz.width as i32, sz.height as i32);
        let total = *self.row_offs.last().unwrap_or(&0);
        let (_, oy, consumed) =
            self.bars
                .on_event(&ev, list, list.w, total, 0, self.scroll, self.scale);
        if oy != self.scroll {
            self.scroll = oy;
            self.redraw();
        } else if consumed {
            self.redraw();
        }
        consumed
    }

    /// ★ 미리보기 스크롤바에 마우스 사건 — 썸 드래그(09-03). 소비되면 true.
    fn feed_preview_bars(&mut self, event: &WindowEvent) -> bool {
        if !self.preview_open {
            return false;
        }
        let Some(win) = &self.window else {
            return false;
        };
        if self
            .rows
            .get(self.sel)
            .and_then(|r| r.rich.as_ref())
            .is_none()
        {
            return false;
        }
        let Some(ev) = to_ctl_event(event, self.cursor) else {
            return false;
        };
        if !matches!(
            ev,
            CtlEvent::MouseDown { .. } | CtlEvent::MouseMove { .. } | CtlEvent::MouseUp { .. }
        ) {
            return false;
        }
        let sz = win.inner_size();
        let pr = self.preview_rect(sz.width as i32, sz.height as i32);
        let pad2 = (self.scale * 8.0).round() as i32;
        let inner = nexa_ctl::geom::Rect::new(
            pr.x + pad2,
            pr.y + pad2,
            (pr.w - pad2 * 2).max(1),
            (pr.h - pad2 * 2).max(1),
        );
        let (cw, ch) = self.preview_content.get();
        let (ox, oy, consumed) = self.preview_bars.on_event(
            &ev,
            inner,
            (inner.w + cw).max(inner.w),
            (inner.h + ch).max(inner.h),
            self.preview_hs,
            self.preview_scroll,
            self.scale,
        );
        if ox != self.preview_hs || oy != self.preview_scroll {
            self.preview_hs = ox.clamp(0, cw.max(0));
            self.preview_scroll = oy.clamp(0, ch.max(0));
            self.redraw();
        } else if consumed {
            self.redraw();
        }
        consumed
    }

    /// 스크롤바 자동 숨김 페이드 틱(셸 500ms 심장 박동).
    /// 반환 = 아직 움직이는 중(셸이 16ms 박동으로 올린다 — hover 페이드 · 의도 대기).
    pub(crate) fn tick_ui(&mut self, now_ms: u64) -> bool {
        // ★ 의도 수행 지점(28 §hover) — 여기서만 페이드가 시작되고 툴팁이 뜬다.
        if let Some(r) = self.row_intent.take_due(now_ms) {
            if self.row_fade.current() != Some(r) {
                self.row_fade.set(Some(r));
                self.redraw();
            }
        }
        if let Some(t) = self.tool_intent.take_due(now_ms) {
            if self.hovered != Some(t) {
                self.hovered = Some(t);
                self.tool_fade.set(Some(t as usize));
                self.redraw();
            }
        }
        if self.bars.tick(now_ms)
            | self.preview_bars.tick(now_ms)
            | self.tool_fade.tick(now_ms)
            | self.dot_fade.tick(now_ms)
            | self.row_fade.tick(now_ms)
        {
            self.redraw();
        }
        // ★ 전체 비우기 무장 시효(11-08) — 지나면 상태줄 안내를 지운다 · 유효한 동안은 박동을 유지.
        if self.clear_arm.is_some() && !self.clear_arm_active(Instant::now()) {
            self.clear_arm = None;
            self.redraw();
        }
        self.tool_fade.is_animating()
            || self.dot_fade.is_animating()
            || self.row_fade.is_animating()
            || self.row_intent.is_waiting(now_ms)
            || self.tool_intent.is_waiting(now_ms)
            || self.clear_arm.is_some()
    }

    /// ★ 미리보기 내용을 현재 선택과 동기(09-02 K4) — id 비교만이라 매 사건 호출해도 값싸다.
    fn sync_preview(&mut self) {
        if !self.preview_open {
            self.preview_tb = None;
            self.preview_img = None;
            return;
        }
        let Some(row) = self.rows.get(self.sel) else {
            self.preview_tb = None;
            self.preview_img = None;
            return;
        };
        // ★ Object(PPT 글상자 등)도 이미지 표현이 있으면 그려 보인다(09-02 실기 P —
        //   SVG 마크업 원문이 텍스트로 떴다). 셸 디코드 실패만 텍스트로 폴백.
        if matches!(row.kind, ClipKind::Image | ClipKind::Object) {
            match &self.preview_img {
                // 디코드 성공 — 이미지가 그려진다.
                Some((id, Some(_))) if *id == row.id => {
                    self.preview_tb = None;
                    return;
                }
                // 디코드 실패 판정 — 아래 텍스트 폴백으로 흐른다.
                Some((id, None)) if *id == row.id => {}
                // 아직 디코드 대기(셸 펌프가 곧 채운다).
                _ => {
                    self.preview_tb = None;
                    return;
                }
            }
        } else {
            self.preview_img = None;
        }
        // ★ 리치 항목(09-03 ②) — 런을 직접 그린다: TextBox 없이 줄 스크롤만.
        if let Some(rich) = &row.rich {
            self.preview_tb = None;
            if self.preview_rich_id != Some(row.id) {
                self.preview_rich_id = Some(row.id);
                self.preview_scroll = 0;
                self.preview_hs = 0;
                self.preview_rich_imgs = decode_inline_images(rich);
            }
            return;
        }
        self.preview_rich_id = None;
        if self.preview_tb.as_ref().map(|(id, _)| *id) != Some(row.id) {
            let mut text = row.plain.clone().unwrap_or_else(|| row.label.clone());
            // ★ 출처 메타(09-04 사용자 — "어디서 받은 건지"): 수신 항목 또는 합친 행(출처 여럿)은 첫 줄에.
            if row.remote || row.origins.len() > 1 {
                let origin =
                    tr(current_lang(), Msg::MenuOrigin).replacen("{}", &row.origins.join(" · "), 1);
                text = format!("{origin}\n{text}");
            }
            let mut tb = TextBox::new("").with_multiline().with_text(&text);
            tb.set_wrap(true);
            tb.set_scale(self.scale);
            self.preview_tb = Some((row.id, tb));
        }
    }

    /// ★ 셸에 묻는다 — 원본 이미지 디코드가 필요한 항목 id(미리보기 열림 + 이미지 선택 + 미보유).
    pub(crate) fn take_preview_request(&self) -> Option<u64> {
        if !self.preview_open || self.window.is_none() {
            return None;
        }
        let row = self.rows.get(self.sel)?;
        if !matches!(row.kind, ClipKind::Image | ClipKind::Object) {
            return None;
        }
        if self.preview_img.as_ref().map(|(id, _)| *id) == Some(row.id) {
            return None;
        }
        Some(row.id)
    }

    /// 셸이 디코드한 원본 이미지를 받는다.
    pub(crate) fn set_preview_image(&mut self, id: u64, iw: u32, ih: u32, rgba: Vec<u8>) {
        self.preview_img = Some((
            id,
            Some(nexa_ctl::theme::IconImage::from_rgba(iw, ih, rgba)),
        ));
        self.redraw();
    }

    /// 셸의 디코드 실패 통보 — 텍스트 폴백으로 전환하고 재요청 루프를 끊는다.
    pub(crate) fn set_preview_failed(&mut self, id: u64) {
        self.preview_img = Some((id, None));
        self.redraw();
    }

    /// ★ 동기화 연결 상태(09-03) — 셸이 릴레이 스레드 신호를 전달한다.
    pub(crate) fn set_sync_state(&mut self, on: Option<bool>) {
        if self.sync_on != on {
            self.sync_on = on;
            self.redraw();
        }
    }

    /// ★ 상태줄 점 모드(09-04) — 녹(릴레이 연결) · 파랑(None 로컬) · 진회색(미사용) · 흐림(릴레이 미연결).
    /// ★ 전송 스냅숏 교체(09-12 · 펌프 250ms) — 같으면 그리지 않는다.
    pub(crate) fn set_xfers(&mut self, v: Vec<XferView>) {
        if v == self.xfers {
            return;
        }
        let was_empty = self.xfers.is_empty();
        self.xfers = v;
        // ★ 자동 표시/접힘(09-13) — 새 전송이 생기면 열고, 자동으로 열린 패널은 비면 닫는다.
        //   사용자가 버튼으로 연 패널은 비어도 그대로(닫는 것도 사용자 몫).
        if was_empty && !self.xfers.is_empty() && !self.xfer_open {
            self.xfer_open = true;
            self.xfer_auto = true;
        } else if self.xfers.is_empty() && self.xfer_auto {
            self.xfer_open = false;
            self.xfer_auto = false;
        }
        self.redraw();
    }

    /// ★ 전송 패널 토글(09-13 사용자 — 툴바 버튼). 직접 연 것은 자동으로 닫히지 않는다.
    pub(crate) fn toggle_xfer(&mut self) {
        self.xfer_open = !self.xfer_open;
        self.xfer_auto = false;
        self.sync_preview();
        self.redraw();
    }

    /// 닫힌 패널의 버튼 점 — 진행 중(대기·받는 중·오프라인 대기) 전송이 있는가.
    fn xfer_active(&self) -> bool {
        self.xfers.iter().any(|v| {
            matches!(
                v.state,
                XferState::Queued | XferState::Active | XferState::Offline
            )
        })
    }

    /// 전송 패널 높이 — 머리 24 + 행 24×n(목록 영역의 35% 상한 · 닫혀 있으면 0 · 비어 있으면 안내 1행).
    fn xfer_h_of(&self, h: i32) -> i32 {
        if !self.xfer_open {
            return 0;
        }
        let avail = (h - self.header_h() - self.status_h()).max(0);
        let rows = self.xfers.len().max(1) as i32;
        let want = self.px(24.0) + self.px(24.0) * rows + self.px(4.0);
        want.min(avail * 35 / 100).max(self.px(52.0)).min(avail)
    }

    /// 전송 패널 사각형 — 상태줄 바로 위 · 툴바 오른쪽(미리보기 패널은 그 위).
    fn xfer_rect(&self, w: i32, h: i32) -> Rect {
        let xh = self.xfer_h_of(h);
        Rect::new(
            self.toolbar_w(),
            h - self.status_h() - xh,
            (w - self.toolbar_w()).max(0),
            xh,
        )
    }

    pub(crate) fn set_sync_mode(&mut self, mode: SyncMode) {
        if self.sync_mode != mode {
            self.sync_mode = mode;
            self.redraw();
        }
    }

    /// ★ 중복 제외 보기 적용(토글 셸 왕복 · 09-04) — 행 재구성은 셸이 `on_history_changed`로.
    pub(crate) fn apply_dedup(&mut self, on: bool) {
        if self.dedup_view != on {
            self.dedup_view = on;
            self.redraw();
        }
    }

    /// ★ 미리보기 열림 상태 적용(토글 셸 왕복 · 09-02 K4).
    pub(crate) fn apply_preview(&mut self, on: bool) {
        self.preview_open = on;
        self.sync_preview();
        self.redraw();
    }

    /// 창 이벤트 처리 — 행동은 셸로 되돌린다.
    pub(crate) fn handle_event(&mut self, event: &WindowEvent) -> MainAction {
        self.sync_preview();
        let (w, h) = match &self.window {
            Some(win) => {
                let s = win.inner_size();
                (s.width as i32, s.height as i32)
            }
            None => return MainAction::None,
        };
        // ★ 커서는 드롭다운 분기보다 먼저 갱신한다(09-04 실기 — 열린 동안 분기가 이벤트를 삼켜 좌표가 멈췄고,
        //   클릭(MouseInput)은 좌표가 없어 옛 좌표로 행을 판정했다).
        if let WindowEvent::CursorMoved { position, .. } = event {
            self.cursor = (position.x as i32, position.y as i32);
        }
        // ★ 검색 방식 드롭다운(09-04) — 열려 있거나 그 자리를 눌렀으면 먼저 먹는다(메뉴와 같은 z순서 계약).
        if let Some(ev) = to_ctl_event(event, self.cursor) {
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
                    return MainAction::SearchMode(v);
                }
                return MainAction::None;
            }
        }
        // ★ 열린 컨텍스트 메뉴가 있으면 먼저 먹는다(바깥 클릭 = 닫기 — 메뉴 계약).
        if self.menu.is_open() {
            if let Some(ev) = to_ctl_event(event, self.cursor) {
                let changed = self.menu.on_event(&ev);
                if changed {
                    self.redraw();
                }
                if let Some(id) = self.menu.take_picked() {
                    return self.menu_action(&id);
                }
                // 메뉴가 열려 있는 동안 메인 입력은 전부 메뉴 몸.
                if matches!(
                    ev,
                    CtlEvent::MouseDown { .. }
                        | CtlEvent::MouseUp { .. }
                        | CtlEvent::Key { .. }
                        | CtlEvent::Wheel { .. }
                ) {
                    return MainAction::None;
                }
            }
            if matches!(event, WindowEvent::RedrawRequested) {
                self.paint();
            }
            if let WindowEvent::CursorMoved { position, .. } = event {
                self.cursor = (position.x as i32, position.y as i32);
            }
            return MainAction::None;
        }
        // ★ 인라인 편집 중 — Esc 취소 · Ctrl+Enter 저장 · 나머지는 입력 상자로.
        if self.editor.is_some() {
            return self.handle_editor_event(event);
        }
        match event {
            WindowEvent::CloseRequested => return MainAction::Close,
            WindowEvent::RedrawRequested => self.paint(),
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                self.scale = *scale_factor as f32;
                self.redraw();
            }
            WindowEvent::Resized(_) => self.redraw(),
            WindowEvent::Ime(ime) => {
                use winit::event::Ime;
                let mut inv = Invalidations::default();
                let changed = match ime {
                    Ime::Preedit(t, _) => {
                        self.search.set_preedit(t, &mut inv);
                        true
                    }
                    Ime::Commit(t) => {
                        self.search.set_preedit("", &mut inv);
                        for c in t.chars().filter(|c| !c.is_control()) {
                            self.search
                                .on_event(&CtlEvent::Char { c, now_ms: 0 }, &mut inv);
                        }
                        true
                    }
                    _ => false,
                };
                if changed {
                    return MainAction::QueryChanged;
                }
            }
            WindowEvent::ModifiersChanged(m) => {
                self.shift = m.state().shift_key();
                self.alt = m.state().alt_key();
                self.ctrl = m.state().control_key();
                self.meta = m.state().super_key();
                self.primary = if cfg!(target_os = "macos") {
                    self.meta
                } else {
                    self.ctrl
                };
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = (position.x as i32, position.y as i32);
                if self.feed_bars(event) || self.feed_preview_bars(event) {
                    return MainAction::None;
                }
                // 드래그 선택 추적 — 캡처 없이 흘려도 TextBox가 자기 상태로 판단한다.
                let mut inv = Invalidations::default();
                self.search.on_event(
                    &CtlEvent::MouseMove {
                        x: self.cursor.0,
                        y: self.cursor.1,
                    },
                    &mut inv,
                );
                if !inv.is_empty() {
                    self.redraw();
                }
                // ★ 행·툴바 hover = **의도만 등록**(09-04 · 28 §hover) — 수행은 tick_ui가 70ms 뒤 1회.
                //   목록/툴바를 벗어나면 즉시 끈다(꺼짐은 기다릴 이유가 없다).
                let now = now_ms();
                self.cursor_in = true;
                match self.row_at(self.cursor.0, self.cursor.1, w, h) {
                    Some(r) => self.row_intent.set(r, now),
                    None => {
                        self.row_intent.clear();
                        if self.row_fade.current().is_some() {
                            self.row_fade.set(None);
                            self.redraw();
                        }
                    }
                }
                match self.tool_at(self.cursor.0, self.cursor.1, h) {
                    Some(t) => self.tool_intent.set(t, now),
                    None => {
                        self.tool_intent.clear();
                        if self.hovered.take().is_some() {
                            self.tool_fade.set(None);
                            self.redraw();
                        }
                    }
                }
                // ★ 상태줄 점 hover(09-04) — 색의 뜻을 툴팁으로.
                let dot_hover = self.sync_dot_rect.get().contains(nexa_ctl::geom::Point {
                    x: self.cursor.0,
                    y: self.cursor.1,
                });
                if dot_hover != self.sync_dot_hover {
                    self.sync_dot_hover = dot_hover;
                    self.dot_fade.set(dot_hover);
                    self.redraw();
                }
            }
            WindowEvent::CursorLeft { .. } => {
                self.cursor_in = false;
                self.rehover_pending = false;
                self.tool_intent.clear();
                self.row_intent.clear();
                if self.hovered.take().is_some() {
                    self.tool_fade.set(None);
                    self.redraw();
                }
                if self.row_fade.current().is_some() {
                    self.row_fade.set(None);
                    self.redraw();
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                // ★ 스크롤 안정 대기(28 §hover) — 멈춘 뒤 커서 아래 행만 의도로.
                let now = now_ms();
                self.row_intent.settle(now);
                if let Some(r) = self.row_at(self.cursor.0, self.cursor.1, w, h) {
                    self.row_intent.set(r, now);
                }
                // ★ 패널 위 휠 = 미리보기 전문 스크롤(09-02 K4) — 목록은 건드리지 않는다.
                if self.preview_open {
                    if let Some(win) = &self.window {
                        let sz = win.inner_size();
                        let pr = self.preview_rect(sz.width as i32, sz.height as i32);
                        let (cx, cy) = self.cursor;
                        if pr.contains(nexa_ctl::geom::Point { x: cx, y: cy }) {
                            // ★ 리치 미리보기 — 픽셀 스크롤(횡/종 · 스크롤바와 짝 · 09-03).
                            if self
                                .rows
                                .get(self.sel)
                                .and_then(|r| r.rich.as_ref())
                                .is_some()
                            {
                                let (dx, dy) = match delta {
                                    MouseScrollDelta::LineDelta(x, y) => {
                                        (-*x as i32 * 66, -*y as i32 * 66)
                                    }
                                    MouseScrollDelta::PixelDelta(p) => {
                                        (-(p.x as i32), -(p.y as i32))
                                    }
                                };
                                let (cw, ch) = self.preview_content.get();
                                let ns = (self.preview_scroll + dy).clamp(0, ch.max(0));
                                let nh = (self.preview_hs + dx).clamp(0, cw.max(0));
                                if ns != self.preview_scroll || nh != self.preview_hs {
                                    self.preview_scroll = ns;
                                    self.preview_hs = nh;
                                    self.preview_bars.show();
                                    self.redraw();
                                }
                                return MainAction::None;
                            }
                            if let (Some((_, tb)), Some(ev)) =
                                (self.preview_tb.as_mut(), to_ctl_event(event, self.cursor))
                            {
                                let mut inv = Invalidations::default();
                                tb.on_event(&ev, &mut inv);
                                if !inv.is_empty() {
                                    self.redraw();
                                }
                            }
                            return MainAction::None;
                        }
                    }
                }
                // ★ 픽셀 스크롤(09-02 실기) — 노치 1 = 3행 상당 · 패드 픽셀 델타는 그대로.
                let dy = match delta {
                    MouseScrollDelta::LineDelta(_, y) => -y * (self.row_h() * 3) as f32,
                    MouseScrollDelta::PixelDelta(p) => -(p.y as f32),
                };
                self.wheel_frac += dy;
                #[allow(clippy::cast_possible_truncation)]
                let d = self.wheel_frac as i32;
                if d != 0 && !self.rows.is_empty() {
                    self.wheel_frac -= d as f32;
                    // ★ 고속 스크롤(11-03 · scroll.fast) — 같은 방향 틱이 빨리 이어지면 배수 · ×N HUD는 스크롤바가 그린다.
                    let k = self.accel.factor_cfg(d.signum(), &self.bars.fast_cfg());
                    self.bars.note_fast(k);
                    self.scroll += d * k; // 상한은 paint에서 죈다(rows 길이×행 높이).
                    self.bars.show();
                    self.redraw();
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                if self.feed_bars(event) || self.feed_preview_bars(event) {
                    return MainAction::None;
                }
                let (sx, sy) = self.cursor;
                // ★ 검색 우클릭 = 편집 메뉴(09-02) · 메뉴 열림 동안은 전부 검색 몫.
                if *state == ElementState::Pressed
                    && *button == winit::event::MouseButton::Right
                    && self
                        .search
                        .bounds()
                        .contains(nexa_ctl::geom::Point { x: sx, y: sy })
                {
                    self.search
                        .set_clipboard_has_text(crate::cliptext::has_text());
                    let mut inv = Invalidations::default();
                    self.search
                        .on_event(&CtlEvent::RightDown { x: sx, y: sy }, &mut inv);
                    self.redraw();
                    return MainAction::None;
                }
                if self.search.popup_open() {
                    let ev = match (state, button) {
                        (ElementState::Pressed, winit::event::MouseButton::Left) => {
                            Some(CtlEvent::MouseDown {
                                x: sx,
                                y: sy,
                                shift: self.shift,
                                primary: self.primary,
                            })
                        }
                        (ElementState::Released, winit::event::MouseButton::Left) => {
                            Some(CtlEvent::MouseUp { x: sx, y: sy })
                        }
                        _ => None,
                    };
                    if let Some(ev) = ev {
                        let mut inv = Invalidations::default();
                        self.search.on_event(&ev, &mut inv);
                        self.drain_search_edit_ctx();
                        self.redraw();
                        return MainAction::QueryChanged;
                    }
                    return MainAction::None;
                }
                if *state == ElementState::Pressed && *button == winit::event::MouseButton::Right {
                    let (x, y) = self.cursor;
                    if let Some(vi) = self.row_at(x, y, w, h) {
                        self.sel = vi;
                        self.follow = None;
                        self.open_menu(x, y, w, h);
                        self.redraw();
                    }
                    return MainAction::None;
                }
                if *state == ElementState::Released && *button == winit::event::MouseButton::Left {
                    let (x, y) = self.cursor;
                    let before = self.search.display_text();
                    let mut inv = Invalidations::default();
                    self.search.on_event(&CtlEvent::MouseUp { x, y }, &mut inv);
                    // ×(지우기) 클릭 등으로 값이 바뀌었으면 필터 재적용.
                    if self.search.display_text() != before {
                        return MainAction::QueryChanged;
                    }
                }
                if *state == ElementState::Pressed && *button == winit::event::MouseButton::Left {
                    let (x, y) = self.cursor;
                    if self
                        .search
                        .bounds()
                        .contains(nexa_ctl::geom::Point { x, y })
                    {
                        // ★ ×(지우기)는 MouseDown에서 값이 바뀐다(09-02 실기 — 빈 결과
                        //   상태에서 × 눌러도 목록이 안 돌아오던 원인) → 변화 감지해 재필터.
                        let before = self.search.display_text();
                        let mut inv = Invalidations::default();
                        self.search.on_event(
                            &CtlEvent::MouseDown {
                                x,
                                y,
                                shift: self.shift,
                                primary: self.primary,
                            },
                            &mut inv,
                        );
                        self.redraw();
                        if self.search.display_text() != before {
                            return MainAction::QueryChanged;
                        }
                        return MainAction::None;
                    }
                    // ★ 전송 패널 버튼(09-12) — 페인트가 기록한 히트 영역.
                    let xhit = self
                        .xfer_hits
                        .borrow()
                        .iter()
                        .find(|(r, _)| r.contains(nexa_ctl::geom::Point { x, y }))
                        .map(|(_, h)| *h);
                    if let Some(hit) = xhit {
                        return match hit {
                            XferHit::Stop(r) => MainAction::XferStop(r),
                            XferHit::Retry(r) => MainAction::XferRetry(r),
                            XferHit::Clear => MainAction::XferClear,
                            XferHit::StopAll => MainAction::XferStopAll,
                        };
                    }
                    if let Some(t) = self.tool_at(x, y, h) {
                        return self.act(t);
                    }
                    if let Some(vi) = self.row_at(x, y, w, h) {
                        let now = Instant::now();
                        let dbl = self
                            .last_click
                            .is_some_and(|(t, r)| r == vi && t.elapsed().as_millis() < DBLCLICK_MS);
                        self.last_click = Some((now, vi));
                        self.sel = vi;
                        self.follow = None;
                        self.follow_new = None;
                        self.redraw();
                        if dbl {
                            if let Some(id) = self.selected_id() {
                                self.arm_follow();
                                return MainAction::Copy {
                                    id,
                                    as_: if self.shift {
                                        PasteAs::Plain
                                    } else {
                                        PasteAs::Original
                                    },
                                };
                            }
                        }
                    }
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state != ElementState::Pressed {
                    return MainAction::None;
                }
                // ★ 창 안 키맵(09-07 사용자 확정 · 09-08 설정 승격 — `key.*` · 물리 키 자리 · 수식 키 정확 일치):
                //   ① `key.pick_n`(기본 `Ctrl+1~9` · mac `⌘`) = **보이는 순서 N번째 선택**(FR-P-8 · Maccy·CopyQ·Ditto
                //      관례) → Enter와 같은 길(원본 복사 + 따라가기). ② `key.view_*`(기본 `Alt+1/2/3`) = 보기 3모드.
                //   ③ 고정·삭제·설정·복사(원본/평문). `Ctrl+Alt` 동시 = AltGr → 정확 일치라 자연히 배제.
                if let Some(c) = crate::keys::Chord::of(
                    &event.physical_key,
                    self.ctrl,
                    self.shift,
                    self.alt,
                    self.meta,
                ) {
                    if self.keymap.is("key.settings", c) {
                        return MainAction::OpenSettings;
                    }
                    if let Some(n) = self.keymap.pick_n(c) {
                        if let Some(row) = self.rows.get(n - 1) {
                            let id = row.id;
                            self.sel = n - 1;
                            self.follow = None;
                            self.ensure_visible(h);
                            self.arm_follow();
                            self.redraw();
                            return MainAction::Copy {
                                id,
                                as_: PasteAs::Original,
                            };
                        }
                        return MainAction::None;
                    }
                    const VIEWS: [(&str, ViewMode, &str); 3] = [
                        ("key.view_rich", ViewMode::Rich, "rich"),
                        ("key.view_compact", ViewMode::Compact, "compact"),
                        ("key.view_plain", ViewMode::Plain, "plain"),
                    ];
                    if let Some((_, v, code)) =
                        VIEWS.iter().copied().find(|(k, _, _)| self.keymap.is(k, c))
                    {
                        if self.view != v {
                            self.view = v;
                            self.redraw();
                            return MainAction::SetViewMode(code);
                        }
                        return MainAction::None;
                    }
                    if self.keymap.is("key.pin", c) {
                        if let Some(id) = self.selected_id() {
                            return MainAction::TogglePin(id);
                        }
                        return MainAction::None;
                    }
                    if self.keymap.is("key.delete", c) {
                        if let Some(id) = self.selected_id() {
                            return MainAction::Delete(id);
                        }
                        return MainAction::None;
                    }
                    // ★ T-47 잔여(11-08) — 미리보기 토글 · 전체 비우기(2단계: 첫 누름 무장 → 2초 안 재누름).
                    if self.keymap.is("key.preview", c) {
                        return MainAction::TogglePreview;
                    }
                    if self.keymap.is("key.clear_all", c) {
                        let now = Instant::now();
                        if self.clear_arm_active(now) {
                            self.clear_arm = None;
                            self.redraw();
                            return MainAction::ClearAll;
                        }
                        self.clear_arm = Some(now);
                        self.redraw();
                        return MainAction::None;
                    }
                    let plain = self.keymap.is("key.pick_plain", c);
                    if plain || self.keymap.is("key.pick", c) {
                        if let Some(id) = self.selected_id() {
                            self.arm_follow();
                            return MainAction::Copy {
                                id,
                                as_: if plain {
                                    PasteAs::Plain
                                } else {
                                    PasteAs::Original
                                },
                            };
                        }
                        return MainAction::None;
                    }
                }
                match event.logical_key.as_ref() {
                    Key::Named(NamedKey::Escape) => return MainAction::Close,
                    Key::Named(NamedKey::ArrowUp) => {
                        self.sel = self.sel.saturating_sub(1);
                        self.follow = None;
                        self.ensure_visible(h);
                        self.redraw();
                    }
                    Key::Named(NamedKey::ArrowDown) => {
                        if self.sel + 1 < self.rows.len() {
                            self.sel += 1;
                        }
                        self.follow = None;
                        self.ensure_visible(h);
                        self.redraw();
                    }
                    // (Enter·Delete·Ctrl+P·Ctrl+, 는 위 키맵이 맡는다 — 09-08 설정 승격)
                    Key::Named(NamedKey::Backspace) => {
                        let mut inv = Invalidations::default();
                        self.search.on_event(
                            &CtlEvent::Char {
                                c: '\u{8}',
                                now_ms: 0,
                            },
                            &mut inv,
                        );
                        return MainAction::QueryChanged;
                    }
                    // ★ 캐럿 이동·범위 선택(⇧) — 검색 입력의 표준 편집 키(09-01).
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
                        let mut inv = Invalidations::default();
                        self.search.on_event(
                            &CtlEvent::Key {
                                key,
                                shift: self.shift,
                                primary: self.primary,
                            },
                            &mut inv,
                        );
                        if !inv.is_empty() {
                            self.redraw();
                        }
                    }
                    // ★ 클립보드 단축(09-01) — 전체 선택·복사·잘라내기·붙여넣기.
                    Key::Character("a" | "A") if self.primary => {
                        let mut inv = Invalidations::default();
                        self.search.on_event(&CtlEvent::SelectAll, &mut inv);
                        self.redraw();
                    }
                    Key::Character("c" | "C") if self.primary => {
                        if let Some(t) = self.search.copy_selection() {
                            crate::cliptext::set_text(&t);
                        }
                    }
                    Key::Character("x" | "X") if self.primary => {
                        let mut inv = Invalidations::default();
                        if let Some(t) = self.search.cut_selection(&mut inv) {
                            crate::cliptext::set_text(&t);
                            return MainAction::QueryChanged;
                        }
                    }
                    Key::Character("v" | "V") if self.primary => {
                        if let Some(t) = crate::cliptext::get_text() {
                            let mut inv = Invalidations::default();
                            self.search.paste(t.trim_end_matches('\n'), &mut inv);
                            return MainAction::QueryChanged;
                        }
                    }
                    Key::Character(t) if !self.primary => {
                        let mut changed = false;
                        let mut inv = Invalidations::default();
                        for c in t.chars().filter(|c| !c.is_control()) {
                            self.search
                                .on_event(&CtlEvent::Char { c, now_ms: 0 }, &mut inv);
                            changed = true;
                        }
                        if changed {
                            return MainAction::QueryChanged;
                        }
                    }
                    // ★ Space(09-04 사용자 "검색어에 space 입력이 안 됨") — winit은 공백을 `Character(" ")`가 아니라
                    //   `Named(Space)`로 준다. 팝업은 `event.text`를 써서 됐고 메인만 빠져 있었다.
                    Key::Named(NamedKey::Space) if !self.primary => {
                        let mut inv = Invalidations::default();
                        self.search
                            .on_event(&CtlEvent::Char { c: ' ', now_ms: 0 }, &mut inv);
                        return MainAction::QueryChanged;
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        MainAction::None
    }

    fn ensure_visible(&mut self, h: i32) {
        let l_h =
            (h - self.header_h() - self.status_h() - self.preview_h_of(h) - self.xfer_h_of(h))
                .max(1);
        if self.sel + 1 >= self.row_offs.len() {
            return; // 오프셋 미생성(첫 paint 전) — 다음 paint가 재계산.
        }
        let (top, bot) = (self.row_offs[self.sel], self.row_offs[self.sel + 1]);
        if top < self.scroll {
            self.scroll = top;
        } else if bot > self.scroll + l_h {
            self.scroll = bot - l_h;
        }
    }

    fn paint(&mut self) {
        let Some(win) = self.window.clone() else {
            return;
        };
        let size = win.inner_size();
        let (Some(nw), Some(nh)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
        else {
            return;
        };
        let (w, h) = (size.width as i32, size.height as i32);
        // ★ 검색 자리글 = 현재 언어(T-89 · 11-14) — 상태줄처럼 실행 중 언어 변경을 따라간다(바뀐 때만 다시 넣음).
        let lang = current_lang();
        if lang != self.search_lang {
            self.search_lang = lang;
            self.search.set_placeholder(tr(lang, Msg::SearchHint));
        }
        {
            let l = self.list_rect(w, h);
            self.rebuild_offsets(l.w);
            // ★ 재배열 뒤 재hover — 새 오프셋이 생긴 지금, 가만히 있는 커서 아래 행을 의도로(70ms 뒤 서서히).
            if self.rehover_pending {
                self.rehover_pending = false;
                if let Some(r) = self.row_at(self.cursor.0, self.cursor.1, w, h) {
                    self.row_intent.set(r, now_ms());
                }
            }
            let total = *self.row_offs.last().unwrap_or(&0);
            self.scroll = self.scroll.clamp(0, (total - l.h).max(0));
            if self.follow_scroll {
                self.follow_scroll = false;
                // 새 자리가 첫 화면 안이면 맨 위(1·2번이 보이게), 아니면 그 행을 위에 붙인다.
                if let Some(&top) = self.row_offs.get(self.sel) {
                    self.scroll = if top < l.h {
                        0
                    } else {
                        top.min((total - l.h).max(0))
                    };
                }
            }
        }
        {
            let pad = (self.scale * 10.0).round() as i32;
            let mut inv = Invalidations::default();
            self.search.set_scale(self.scale);
            let tbw = self.toolbar_w();
            // ★ 검색 방식 드롭다운 = 검색창 높이의 정사각형(09-04) · 그 오른쪽부터 검색창.
            let side = (self.scale * 24.0).round() as i32;
            let gap = (self.scale * 6.0).round() as i32;
            let top = (self.scale * 7.0).round() as i32;
            self.mode_drop.set_scale(self.scale);
            self.mode_drop
                .set_bounds(Rect::new(tbw + pad, top, side, side), &mut inv);
            self.search.set_bounds(
                Rect::new(
                    tbw + pad + side + gap,
                    top,
                    (w - tbw - pad * 2 - side - gap).max(40),
                    side,
                ),
                &mut inv,
            );
        }
        if let Some((_, tb)) = self.editor.as_mut() {
            let tbw = (self.scale * 40.0).round() as i32;
            let hh = (self.scale * 38.0).round() as i32;
            let sh = (self.scale * 22.0).round() as i32;
            let pad = (self.scale * 10.0).round() as i32;
            let bar = (self.scale * 26.0).round() as i32; // 줄 바꿈 스위치 줄(09-02 M4)
            let list = Rect::new(
                tbw + pad,
                hh + pad + bar,
                (w - tbw - pad * 2).max(60),
                (h - hh - sh - pad * 2 - bar - (self.scale * 20.0) as i32).max(60),
            );
            let mut inv = Invalidations::default();
            tb.set_bounds(list, &mut inv);
            if let Some(sw) = self.wrap_sw.as_mut() {
                let sww = (self.scale * 40.0).round() as i32;
                sw.set_bounds(Rect::new(w - pad - sww, hh + pad, sww, bar - 4), &mut inv);
            }
        }
        let pr = self.preview_rect(w, h);
        if let Some((_, tb)) = self.preview_tb.as_mut() {
            let pad2 = (self.scale * 8.0).round() as i32;
            let mut inv = Invalidations::default();
            tb.set_scale(self.scale);
            tb.set_bounds(
                Rect::new(
                    pr.x + pad2,
                    pr.y + pad2,
                    (pr.w - pad2 * 2).max(20),
                    (pr.h - pad2 * 2).max(20),
                ),
                &mut inv,
            );
        }
        // ★ surface를 잠시 꺼내 빌림을 끕는다 — draw(&self)가 전체 상태를 읽기 때문.
        let Some(mut surface) = self.surface.take() else {
            return;
        };
        if surface.resize(nw, nh).is_ok() {
            if let Ok(mut buf) = surface.buffer_mut() {
                {
                    let mut gfx = Surface::new(&mut buf, size.width as usize, size.height as usize);
                    let mut fonts = nexa_ctl::raster::FontSet::single(&self.font);
                    fonts.mono = self.font_mono.as_ref();
                    let mut dc = RasterCtx::with_font_set(&mut gfx, fonts, self.scale)
                        .with_caret_on(self.caret_phase);
                    self.draw(&mut dc, w, h);
                }
                let _ = buf.present();
            }
        }
        self.surface = Some(surface);
    }

    #[allow(clippy::too_many_lines)]
    fn draw(&self, dc: &mut RasterCtx<'_, '_, '_>, w: i32, h: i32) {
        let th = self.theme;
        let px = |v: f32| (v * self.scale).round() as i32;
        let full = Rect::new(0, 0, w, h);
        dc.select_font(FontSlot::Base, false);
        dc.fill_rect(full, th.window_bg);

        // ── ② 좌측 세로 툴바 — ★ 전고(09-02 사용자 — 툴바가 먼저 서고
        //    검색은 우측 영역 상단만 차지) ──
        let header_h = self.header_h();
        let pad = px(10.0);
        let tb_w = self.toolbar_w();
        dc.fill_rect(Rect::new(0, 0, tb_w, h - self.status_h()), th.chrome_bg);
        dc.fill_rect(Rect::new(tb_w - 1, 0, 1, h - self.status_h()), th.border);

        // ── ① 검색 1줄 — 툴바 오른쪽(정식 TextBox · 09-01) ──
        dc.fill_rect(Rect::new(tb_w, 0, w - tb_w, header_h), th.chrome_bg);
        self.search.paint(dc, &th);
        self.mode_drop.paint(dc, &th);
        dc.fill_rect(Rect::new(tb_w, header_h - 1, w - tb_w, 1), th.border);
        for (k, t) in TOOLS_TOP.iter().enumerate() {
            match t {
                Some(t) => self.draw_tool(dc, self.tool_rect(k), *t, self.tool_enabled(*t)),
                None => {
                    let r = self.tool_rect(k);
                    dc.fill_rect(
                        Rect::new(r.x + px(4.0), r.y + px(3.0), r.w - px(8.0), 1),
                        th.border,
                    );
                }
            }
        }
        self.draw_tool(dc, self.settings_rect(h), Tool::Settings, true);
        self.draw_tool(dc, self.xfer_btn_rect(h), Tool::Xfer, true);
        // ★ 동기화 연결 아이콘(09-03 — beep Lucide 자산 동일: cable=연결 · unplug=끊김).
        if let Some(on) = self.sync_on {
            let col = if on {
                nexa_ctl::theme::Color::from_rgb(46, 204, 64)
            } else {
                th.text_dim
            };
            let need = (on, col.0);
            let mut cache = self.sync_icon.borrow_mut();
            let fresh = !matches!(cache.as_ref(), Some((o, c, _)) if (*o, *c) == need);
            if fresh {
                let alpha: &[u8] = if on {
                    LINK_CABLE_ALPHA
                } else {
                    LINK_UNPLUG_ALPHA
                };
                let (r, g, b) = ((col.0 >> 16) as u8, (col.0 >> 8) as u8, col.0 as u8);
                let mut rgba = Vec::with_capacity(alpha.len() * 4);
                for &a in alpha {
                    rgba.extend_from_slice(&[r, g, b, a]);
                }
                *cache = Some((
                    on,
                    col.0,
                    nexa_ctl::theme::IconImage::from_rgba(LINK_ICON_SIDE, LINK_ICON_SIDE, rgba),
                ));
            }
            if let Some((_, _, img)) = cache.as_ref() {
                let r0 = self.sync_icon_rect(h);
                let ins = px(4.0);
                let dst = Rect::new(r0.x + ins, r0.y + ins, r0.w - ins * 2, r0.h - ins * 2);
                dc.image_scaled(dst, img, r0);
            }
        }

        // ── ③ 목록(핀 구획 먼저) ──
        let list = self.list_rect(w, h);
        let row_h = self.row_h();
        if self.rows.is_empty() {
            let lang = current_lang();
            let msg = if self.search.display_text().is_empty() {
                tr(lang, Msg::MainNoItems)
            } else {
                tr(lang, Msg::MainNoMatch)
            };
            dc.text(list.x + pad, list.y + px(12.0), full, msg, th.text_dim);
        }
        let mut pin_divider_done = false;
        // ★ 가변 행(누적합) — 첫 행은 이분 탐색, 밑으로 나가면 중단(09-02).
        let first = self
            .row_offs
            .partition_point(|&o| o <= self.scroll)
            .saturating_sub(1);
        for (vi, row) in self.rows.iter().enumerate().skip(first) {
            // ★ 섬네일은 캐시에서(09-04 · 30 §4) — 없으면 요청만 남기고 이번엔 텍스트 폴백.
            let thumb = self.thumb_for(row);
            let y = list.y - self.scroll + self.row_offs[vi];
            if y >= list.y + list.h {
                break;
            }
            let rh = self
                .row_offs
                .get(vi + 1)
                .map_or(row_h, |e| e - self.row_offs[vi]);
            let cy0 = y.max(list.y);
            let clip = Rect::new(
                list.x,
                cy0,
                list.w,
                ((y + rh).min(list.y + list.h) - cy0).max(0),
            );
            if vi == self.sel {
                dc.fill_rect(clip, th.sel_bg);
            } else if vi % 2 == 1 {
                dc.fill_rect(clip, th.panel_bg_alt);
            }
            // ★ hover 상태 레이어(09-04) — 선택 행은 제외 · 본문색 6% × 페이드 진행도(라이트 = 진해짐 · 다크 = 밝아짐).
            let g = self.row_fade.value(vi);
            if vi != self.sel && g > 0.0 {
                dc.fill_rect_alpha(clip, th.text, 0.06 * g);
            }
            // 핀 구획 경계 — **윗 행이 고정이고 이 행이 비고정일 때만** 한 줄.
            //   ⚠️ 10-04 실기: 종전 조건(`vi > 0`)은 고정 행이 하나도 없어도 둘째 행 위에 선을 그어
            //   첫 행이 고정 구획처럼 보였다(스크롤하면 맨 위 보이는 행 위에도 그어졌다).
            if !pin_divider_done
                && !row.pinned
                && vi > 0
                && self.rows.get(vi - 1).is_some_and(|p| p.pinned)
            {
                // ★ 부분 행이면 경계선은 화면 밖 — 옮겨 그리지 않는다(09-02 실기).
                if y >= list.y {
                    dc.fill_rect(Rect::new(list.x, y, list.w, 1), th.accent);
                }
                pin_divider_done = true;
            }
            let tx = list.x + pad;
            // ★ Rich = CopyQ 화법 전면(09-02 사용자 — "CopyQ처럼 보이게"):
            //   거터(번호·핀·×n)만 남기고 행 = **내용 그 자체**.
            //   이미지/EMF는 렌더 결과를 행 높이로 · 텍스트는 본문 3줄(본문 색).
            //   라벨·출처 줄은 접는다(서식 렌더러는 T-18d).
            if self.view == ViewMode::Rich {
                dc.select_font(FontSlot::Status, false);
                let no = format!("{}", vi + 1);
                dc.text(tx, y + px(6.0), clip, &no, th.text_dim);
                dc.select_font(FontSlot::Base, false);
                if row.pinned {
                    let dot_y = y + px(22.0);
                    if dot_y >= clip.y && dot_y + px(6.0) <= clip.y + clip.h {
                        dc.fill_round_rect(
                            Rect::new(tx, dot_y, px(6.0), px(6.0)),
                            px(3.0),
                            th.accent,
                        );
                    }
                }
                // ★ 수신 표식(09-04 사용자) — 상태줄 릴레이 점과 같은 녹색 · 핀 점 **옆**(핀 없으면 같은 자리).
                if row.remote {
                    let dot_y = y + px(22.0);
                    let dot_x = if row.pinned { tx + px(8.0) } else { tx }; // 점 6 + 간격 2
                    if dot_y >= clip.y && dot_y + px(6.0) <= clip.y + clip.h {
                        dc.fill_round_rect(
                            Rect::new(dot_x, dot_y, px(6.0), px(6.0)),
                            px(3.0),
                            nexa_ctl::theme::Color::from_rgb(46, 204, 64),
                        );
                    }
                }
                let mut right = list.x + list.w - pad;
                // ★ 종류 아이콘(10-04 사용자 — "저장된 것이 파일·이미지·서식 글·일반 글인지 그림으로") —
                //   Rich 보기는 왼쪽 거터에 자리가 없어 **우측 끝**에 둔다(다른 보기는 섬네일 자리).
                {
                    let side = px(14.0);
                    let iy = y + px(6.0);
                    right -= side;
                    if iy >= clip.y && iy + side <= clip.y + clip.h {
                        crate::kind_icon::draw(dc, right, iy, side, row.kind, th.text_dim);
                    }
                    right -= px(8.0);
                }
                // ★ 원격 파일 배지(09-12) — 캐시됨/받는 중/오프라인/실패/원격.
                if let Some(st) = row.files {
                    let (btxt, bcol) = files_badge(&th, st);
                    dc.select_font(FontSlot::Status, false);
                    let tw = dc.text_width(&btxt);
                    right -= tw;
                    dc.text(right, y + px(6.0), clip, &btxt, bcol);
                    dc.select_font(FontSlot::Base, false);
                    right -= px(8.0);
                }
                // ★ 번호 단축키 배지(09-07) — 1~9번째 행 우측 끝(팝업과 같은 화법) · 설정값(09-08).
                let tag = self.keymap.number_badge(vi + 1);
                if vi < 9 && !tag.is_empty() {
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
                let cx0 = tx + px(30.0);
                let content_clip = Rect::new(cx0, clip.y, (right - cx0).max(0), clip.h);
                if let Some(img) = &thumb {
                    // ★ 원본 치수 기준 — 복사본마다 확대율이 같다(최대 높이만 비율 축소).
                    #[allow(clippy::cast_possible_wrap)]
                    let (ow, oh) = row
                        .img_dims
                        .map_or((img.w.max(1) as i32, img.h.max(1) as i32), |(a, b)| {
                            (a as i32, b as i32)
                        });
                    let (dw, dh) = self.rich_fit(ow, oh, self.content_w_of(list.w));
                    let dst = Rect::new(cx0, y + px(6.0), dw, dh);
                    dc.image_scaled(dst, img, content_clip);
                } else if let Some((tw, tht)) = row.thumb_dims {
                    // ★ 디코드 대기 자리표시(09-04 · 30 §4) — 같은 크기의 흐린 상자(도착하면 이미지 · 행 높이 불변).
                    #[allow(clippy::cast_possible_wrap)]
                    let (ow, oh) = row
                        .img_dims
                        .map_or((tw.max(1) as i32, tht.max(1) as i32), |(a, b)| {
                            (a as i32, b as i32)
                        });
                    let (dw, dh) = self.rich_fit(ow, oh, self.content_w_of(list.w));
                    dc.fill_round_rect(
                        clip_to(Rect::new(cx0, y + px(6.0), dw, dh), content_clip),
                        px(4.0),
                        th.panel_bg_alt,
                    );
                } else if let Some(rich) = &row.rich {
                    // ★ T-18d 1단(09-03) — 원본 편집기의 색·굵기 그대로 + ★ 탭 스톱
                    //   열맞춤(공백 4칸 격자 — CopyQ 비교 실기의 "열이 안 맞는다" 해소).
                    let tab_w = dc.text_width("    ").max(8);
                    // ★ 2단: em(전각 폭) — 들여쓰기·배율의 자.
                    let em = dc.text_width("한").max(8);
                    // ★ 표(10-05 · T-63) — 보이는 줄들로 열 폭을 맞춘다(칸 채움 · 테두리 · 런 자리).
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
                            let col = run_color(run, th.text, th.panel_bg);
                            for (ti, seg) in run.text.split('\t').enumerate() {
                                if ti > 0 {
                                    xoff = (xoff / tab_w + 1) * tab_w;
                                }
                                if !seg.is_empty() {
                                    let sw = dc.text_width(seg);
                                    // ★ 런 배경(09-04 터미널) — 글자 폭만큼 · 줄 높이.
                                    if let Some(b) = run.bg {
                                        dc.fill_rect(
                                            clip_to(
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
            // 보기 3모드(docs/04 §2-2) — Plain은 글리프도 접어 밀도 최우선.
            let show_glyph = self.view != ViewMode::Plain;
            if show_glyph {
                if let Some(img) = &thumb {
                    let box_side = px(24.0);
                    let (iw, ih) = (img.w.max(1) as i32, img.h.max(1) as i32);
                    let (dw, dh) = if iw >= ih {
                        (box_side, (box_side * ih / iw).max(1))
                    } else {
                        ((box_side * iw / ih).max(1), box_side)
                    };
                    let dst = Rect::new(tx + (box_side - dw) / 2, y + (row_h - dh) / 2, dw, dh);
                    dc.image_scaled(dst, img, clip);
                } else {
                    // ★ 종류 아이콘(10-04) — 섬네일 자리(24px 상자) 가운데에 도형으로.
                    //   도형은 자르기가 없어, 부분 행(목록 경계에 걸친 행)에서는 그리지 않는다.
                    let side = px(16.0);
                    let iy = y + (row_h - side) / 2;
                    if iy >= clip.y && iy + side <= clip.y + clip.h {
                        crate::kind_icon::draw(dc, tx + px(4.0), iy, side, row.kind, th.accent);
                    }
                }
            }
            // 핀 표식 — 라벨 앞 작은 점.
            let text_y = if self.view == ViewMode::Plain {
                y + px(3.0)
            } else {
                y + px(7.0)
            };
            let mut lx = tx
                + if self.view == ViewMode::Plain {
                    px(0.0)
                } else {
                    px(30.0)
                };
            if row.pinned {
                // ★ fill_round_rect는 clip을 모른다 — 부분 행에서 검색바 위로 샐던
                //   하늘색 점(09-02 실기) → 점 전체가 행 clip 안일 때만 그린다.
                let dot_y = text_y + px(4.0);
                if dot_y >= clip.y && dot_y + px(6.0) <= clip.y + clip.h {
                    dc.fill_round_rect(Rect::new(lx, dot_y, px(6.0), px(6.0)), px(3.0), th.accent);
                }
                // 수신 점이 이어지면 2px만 띄운다(09-04 사용자) · 아니면 종전 간격.
                lx += if row.remote { px(8.0) } else { px(12.0) };
            }
            // ★ 수신 표식(09-04 사용자) — 다른 기기에서 받은 항목 = 녹색 점(상태줄 연결 점과 같은 색).
            if row.remote {
                let dot_y = text_y + px(4.0);
                if dot_y >= clip.y && dot_y + px(6.0) <= clip.y + clip.h {
                    dc.fill_round_rect(
                        Rect::new(lx, dot_y, px(6.0), px(6.0)),
                        px(3.0),
                        nexa_ctl::theme::Color::from_rgb(46, 204, 64),
                    );
                }
                lx += px(12.0);
            }
            // 우측 메타(출처 · ×n) 먼저 재서 라벨 clip을 줄인다.
            let mut right = list.x + list.w - pad;
            // ★ 원격 파일 배지(09-12) — 캐시됨/받는 중/오프라인/실패/원격.
            if let Some(st) = row.files {
                let (btxt, bcol) = files_badge(&th, st);
                dc.select_font(FontSlot::Status, false);
                let tw = dc.text_width(&btxt);
                right -= tw;
                dc.text(right, text_y, clip, &btxt, bcol);
                dc.select_font(FontSlot::Base, false);
                right -= px(8.0);
            }
            // ★ 번호 단축키 배지(09-07) — 1~9번째 행 우측 끝 · 설정값(09-08).
            let tag = self.keymap.number_badge(vi + 1);
            if vi < 9 && !tag.is_empty() {
                dc.select_font(FontSlot::Status, false);
                let tw = dc.text_width(&tag);
                right -= tw;
                dc.text(right, text_y, clip, &tag, th.text_dim);
                dc.select_font(FontSlot::Base, false);
                right -= px(8.0);
            }
            if row.copies > 1 {
                let tag = format!("×{}", row.copies);
                let tw = dc.text_width(&tag);
                right -= tw;
                dc.text(right, text_y, clip, &tag, th.text_dim);
                right -= px(8.0);
            }
            if !row.source.is_empty() {
                let tw = dc.text_width(&row.source);
                right -= tw;
                dc.text(right, text_y, clip, &row.source, th.text_dim);
                right -= px(8.0);
            }
            // ★ 세로는 행 clip을 따른다 — 부분 행이 검색바/패널을 침범하지 않게(09-02).
            let label_clip = Rect::new(lx, clip.y, (right - lx).max(0), clip.h);
            dc.text(lx, text_y, label_clip, &row.label, th.text);
            // ★ 이미지·개체 항목 식별 보조(09-02 Ctrl+2 — "[이미지] W×H"만으로는 무엇을
            //   복사했는지 모른다) — 라벨 뒤에 본문 첫 줄을 흐릿하게 이어 붙인다.
            if matches!(row.kind, ClipKind::Image | ClipKind::Object) {
                if let Some(first) = row.plain.as_deref().and_then(|pl| pl.lines().next()) {
                    if !first.trim().is_empty() {
                        let snippet: String = first.chars().take(120).collect();
                        let sx = lx + dc.text_width(&row.label) + px(8.0);
                        dc.text(sx, text_y, label_clip, &snippet, th.text_dim);
                    }
                }
            }
        }

        // 목록 오버레이 스크롤바(자동 숨김 · 설정창과 동일 화법).
        self.bars.paint(
            dc,
            &th,
            list,
            list.w,
            *self.row_offs.last().unwrap_or(&0),
            0,
            self.scroll,
            self.scale,
        );

        // ── ③b 미리보기 패널(09-02 K4) — 텍스트 전문(wrap·휠) / 이미지 원본(비율 유지) ──
        if self.preview_open {
            let pr = self.preview_rect(w, h);
            dc.fill_rect(pr, th.panel_bg);
            dc.fill_rect(Rect::new(pr.x, pr.y, pr.w, 1), th.border);
            let sel_id = self.rows.get(self.sel).map(|r| r.id);
            if let Some((id, Some(img))) = &self.preview_img {
                if Some(*id) == sel_id {
                    let pad2 = px(8.0);
                    let inner = Rect::new(
                        pr.x + pad2,
                        pr.y + pad2,
                        (pr.w - pad2 * 2).max(1),
                        (pr.h - pad2 * 2).max(1),
                    );
                    let (iw, ih) = (img.w.max(1) as i32, img.h.max(1) as i32);
                    // 축소만 — 원본보다 키우면 계단이 진다.
                    let (dw, dh) = if iw <= inner.w && ih <= inner.h {
                        (iw, ih)
                    } else if iw * inner.h >= ih * inner.w {
                        (inner.w, (inner.w * ih / iw).max(1))
                    } else {
                        ((inner.h * iw / ih).max(1), inner.h)
                    };
                    let dst = Rect::new(
                        inner.x + (inner.w - dw) / 2,
                        inner.y + (inner.h - dh) / 2,
                        dw,
                        dh,
                    );
                    dc.image_scaled(dst, img, inner);
                }
            } else if let Some(rich) = self.rows.get(self.sel).and_then(|r| r.rich.as_ref()) {
                // ★ 리치 미리보기(09-03 ② — 행과 같은 화법: 색·굵기·탭 스톱).
                let pad2 = px(8.0);
                let inner = Rect::new(
                    pr.x + pad2,
                    pr.y + pad2,
                    (pr.w - pad2 * 2).max(1),
                    (pr.h - pad2 * 2).max(1),
                );
                let line_h = px(22.0);
                let tab_w = dc.text_width("    ").max(8);
                let em = dc.text_width("한").max(8);
                // ★ 인라인 이미지(09-04) = 가변 줄 높이 — 줄 오프셋(누적합)으로 픽셀 스크롤. 이미지는 패널 폭에
                //   맞춰 비율 축소(확대 없음).
                let imgs = &self.preview_rich_imgs;
                let img_at = |li: usize, ri: usize| {
                    imgs.iter().find(|(k, _)| *k == (li, ri)).map(|(_, im)| im)
                };
                let fit = |im: &nexa_ctl::theme::IconImage, avail: i32| -> (i32, i32) {
                    #[allow(clippy::cast_possible_wrap)]
                    let (iw, ih) = (im.w.max(1) as i32, im.h.max(1) as i32);
                    let dw = iw.min(avail.max(40));
                    (dw, (ih * dw / iw).max(1))
                };
                let img_gap = px(6.0);
                let mut offs: Vec<i32> = Vec::with_capacity(rich.len() + 1);
                offs.push(0);
                for (li, line) in rich.iter().enumerate() {
                    let mut lh = line_h;
                    for (ri, run) in line.iter().enumerate() {
                        if let Some(im) = img_at(li, ri) {
                            let ind = nclip_core::richtext::em_px(em, run.indent);
                            lh = lh.max(fit(im, inner.w - ind).1 + img_gap);
                        }
                    }
                    offs.push(offs.last().copied().unwrap_or(0) + lh);
                }
                let content_h = offs.last().copied().unwrap_or(0);
                // ★ 표(10-05 · T-63) — 전문의 줄들로 열 폭을 맞춘다. 칸 안 그림은 패널 폭 기준으로 잰다.
                let table = crate::rich_table::layout(rich, em, px(6.0), |li, ri, run| {
                    if let Some(im) = img_at(li, ri) {
                        return fit(im, inner.w).0;
                    }
                    dc.select_font_sized(
                        FontSlot::Base,
                        run.bold,
                        nclip_core::richtext::size_delta(em, run.scale),
                    );
                    dc.text_width(&run.text)
                });
                let border_w = px(1.0).max(1);
                let mut max_w = 0i32;
                for (li, line) in rich.iter().enumerate() {
                    let mut xoff = 0i32;
                    let top = offs[li] - self.preview_scroll;
                    let in_view = offs[li + 1] - self.preview_scroll > 0 && top < inner.h;
                    let ly = inner.y + top;
                    let trow = table.get(li).and_then(Option::as_ref);
                    if let Some(t) = trow {
                        if in_view {
                            crate::rich_table::paint_frame(
                                dc,
                                t,
                                (inner.x - self.preview_hs, ly),
                                offs[li + 1] - offs[li],
                                inner,
                                th.border,
                                border_w,
                            );
                        }
                        max_w = max_w.max(t.x + t.w + border_w);
                    }
                    for (ri, run) in line.iter().enumerate() {
                        dc.select_font_sized(
                            FontSlot::Base,
                            run.bold,
                            nclip_core::richtext::size_delta(em, run.scale),
                        );
                        xoff = trow.map_or_else(
                            || xoff + nclip_core::richtext::em_px(em, run.indent),
                            |t| t.run_x[ri],
                        );
                        if let Some(im) = img_at(li, ri) {
                            let avail = if trow.is_some() {
                                inner.w
                            } else {
                                inner.w - xoff
                            };
                            let (dw, dh) = fit(im, avail);
                            if in_view {
                                let dst = Rect::new(
                                    inner.x - self.preview_hs + xoff,
                                    ly + img_gap / 2,
                                    dw,
                                    dh,
                                );
                                dc.image_scaled(dst, im, inner);
                            }
                            xoff += dw;
                            continue;
                        }
                        let col = run_color(run, th.text, th.panel_bg);
                        for (ti, seg) in run.text.split('\t').enumerate() {
                            if ti > 0 {
                                xoff = (xoff / tab_w + 1) * tab_w;
                            }
                            if !seg.is_empty() {
                                let sw = dc.text_width(seg);
                                if in_view {
                                    if let Some(b) = run.bg {
                                        dc.fill_rect(
                                            clip_to(
                                                Rect::new(
                                                    inner.x - self.preview_hs + xoff,
                                                    ly,
                                                    sw,
                                                    line_h,
                                                ),
                                                inner,
                                            ),
                                            nexa_ctl::theme::Color::from_rgb(b[0], b[1], b[2]),
                                        );
                                    }
                                    dc.text(inner.x - self.preview_hs + xoff, ly, inner, seg, col);
                                }
                                xoff += sw;
                            }
                        }
                    }
                    max_w = max_w.max(xoff);
                }
                dc.select_font(FontSlot::Base, false);
                // 스크롤 여유(콘텐츠 − 뷰포트) 캐시 + ★ 오버레이 스크롤바(횡/종).
                self.preview_content
                    .set(((max_w - inner.w).max(0), (content_h - inner.h).max(0)));
                self.preview_bars.paint(
                    dc,
                    &th,
                    inner,
                    max_w.max(inner.w),
                    content_h.max(inner.h),
                    self.preview_hs,
                    self.preview_scroll,
                    self.scale,
                );
            } else if let Some((_, tb)) = &self.preview_tb {
                tb.paint(dc, &th);
            }
        }

        // ── ④ 상태 1줄 ──
        // ── ③c 전송 패널(09-12 · DR-30 · beep 화법) — 파일 단위: 이름 · 받은/전체 · 막대 · % · 속도 · 상태 · [중지/재시도].
        {
            let mut hits = self.xfer_hits.borrow_mut();
            hits.clear();
            if self.xfer_open {
                let xr = self.xfer_rect(w, h);
                dc.fill_rect(xr, th.panel_bg_alt);
                dc.fill_rect(Rect::new(xr.x, xr.y, xr.w, 1), th.border);
                let lang = current_lang();
                let row_h = px(24.0);
                let head_h = px(24.0);
                let ty = |y: i32| y + px(5.0);
                // 머리 — 제목 · 개수 + 우측 [모두 중지] [지우기].
                dc.select_font(FontSlot::Status, true);
                let title = format!("{} · {}", tr(lang, Msg::XferPanel), self.xfers.len());
                dc.text(xr.x + pad, ty(xr.y), xr, &title, th.text);
                dc.select_font(FontSlot::Status, false);
                let mut bx = xr.x + xr.w - pad;
                for (label, hit) in [
                    (Msg::XferClear, XferHit::Clear),
                    (Msg::XferStopAll, XferHit::StopAll),
                ] {
                    let t = tr(lang, label);
                    let bw = dc.text_width(t) + px(12.0);
                    bx -= bw;
                    let br = Rect::new(bx, xr.y + px(3.0), bw, head_h - px(6.0));
                    dc.stroke_round_rect(br, px(4.0), th.border, 1.0);
                    dc.text(br.x + px(6.0), br.y + px(2.0), br, t, th.text_dim);
                    hits.push((br, hit));
                    bx -= px(6.0);
                }
                // 행 — 오른쪽부터 고정 폭(버튼 · 상태 · % · 막대 · 바이트), 이름이 나머지.
                let mut y = xr.y + head_h;
                let max_rows = ((xr.h - head_h) / row_h).max(0) as usize;
                let bar_w = px(110.0);
                for v in self.xfers.iter().take(max_rows) {
                    let rr = Rect::new(xr.x, y, xr.w, row_h);
                    let mut right = xr.x + xr.w - pad;
                    // [중지] / [재시도] — 완료 행은 버튼 없음.
                    let btn = match v.state {
                        XferState::Queued | XferState::Active | XferState::Offline => {
                            Some((Msg::XferStop, XferHit::Stop(v.req)))
                        }
                        XferState::Failed(_) | XferState::Stopped => {
                            Some((Msg::XferRetry, XferHit::Retry(v.req)))
                        }
                        XferState::Done => None,
                    };
                    let bslot = px(64.0);
                    if let Some((label, hit)) = btn {
                        let t = tr(lang, label);
                        let bw = (dc.text_width(t) + px(12.0)).min(bslot);
                        let br = Rect::new(right - bw, y + px(3.0), bw, row_h - px(6.0));
                        dc.stroke_round_rect(br, px(4.0), th.border, 1.0);
                        dc.text(br.x + px(6.0), br.y + px(2.0), br, t, th.text);
                        hits.push((br, hit));
                    }
                    right -= bslot + px(8.0);
                    // 상태(+속도).
                    let (state_txt, col) = match &v.state {
                        XferState::Queued => (tr(lang, Msg::XferQueued).to_string(), th.text_dim),
                        XferState::Active => (
                            if v.rate > 0.0 {
                                format!(
                                    "{} · {}/s",
                                    tr(lang, Msg::XferActive),
                                    human_bytes(v.rate as u64)
                                )
                            } else {
                                tr(lang, Msg::XferActive).to_string()
                            },
                            th.accent,
                        ),
                        XferState::Offline => (tr(lang, Msg::XferOffline).to_string(), th.warn),
                        XferState::Done => (tr(lang, Msg::XferDone).to_string(), th.ok),
                        XferState::Failed(_) => (tr(lang, Msg::XferFailed).to_string(), th.danger),
                        XferState::Stopped => (tr(lang, Msg::XferStopped).to_string(), th.text_dim),
                    };
                    let sw = px(150.0);
                    right -= sw;
                    dc.text(
                        right,
                        ty(y),
                        Rect::new(right, y, sw, row_h),
                        &state_txt,
                        col,
                    );
                    right -= px(8.0);
                    // %.
                    let pct = format!("{}%", v.pct());
                    let pw = px(36.0);
                    right -= pw;
                    dc.text(right, ty(y), rr, &pct, th.text);
                    right -= px(6.0);
                    // 진행 막대.
                    right -= bar_w;
                    let bar = Rect::new(right, y + px(9.0), bar_w, px(6.0));
                    dc.fill_round_rect(bar, px(3.0), th.border);
                    let fill_w = (bar_w * i32::from(v.pct()) / 100).max(if v.received > 0 {
                        px(3.0)
                    } else {
                        0
                    });
                    if fill_w > 0 {
                        dc.fill_round_rect(Rect::new(bar.x, bar.y, fill_w, bar.h), px(3.0), col);
                    }
                    right -= px(8.0);
                    // 받은/전체.
                    let bytes = format!("{} / {}", human_bytes(v.received), human_bytes(v.size));
                    let bw2 = px(130.0);
                    right -= bw2;
                    dc.text(
                        right,
                        ty(y),
                        Rect::new(right, y, bw2, row_h),
                        &bytes,
                        th.text_dim,
                    );
                    right -= px(8.0);
                    // 이름 · 출처(나머지 폭 · clip).
                    let name = if v.origin_name.is_empty() {
                        v.name.clone()
                    } else {
                        format!("{} — {}", v.name, v.origin_name)
                    };
                    let name_clip = Rect::new(xr.x + pad, y, (right - xr.x - pad).max(0), row_h);
                    dc.text(xr.x + pad, ty(y), name_clip, &name, th.text);
                    y += row_h;
                }
                if self.xfers.is_empty() {
                    dc.text(
                        xr.x + pad,
                        ty(xr.y + head_h),
                        xr,
                        tr(lang, Msg::XferNone),
                        th.text_dim,
                    );
                }
                if self.xfers.len() > max_rows {
                    let more = format!("+{}", self.xfers.len() - max_rows);
                    dc.text(
                        xr.x + pad,
                        ty(y).min(xr.y + xr.h - px(16.0)),
                        xr,
                        &more,
                        th.text_dim,
                    );
                }
                dc.select_font(FontSlot::Base, false);
            }
        }

        let sy = h - self.status_h();
        dc.fill_rect(Rect::new(0, sy, w, self.status_h()), th.chrome_bg);
        dc.fill_rect(Rect::new(0, sy, w, 1), th.border);
        let lang = current_lang();
        // ★ 전체 비우기 무장 중(11-08 · T-47 잔여)이면 안내가 개수 자리를 대신한다(warn 색).
        let armed = self.clear_arm_active(Instant::now());
        let status = if armed {
            tr(lang, Msg::StatusClearArm).replacen("{}", &self.keymap.label("key.clear_all"), 1)
        } else if self.search.display_text().is_empty() {
            tr(lang, Msg::StatusLine).replacen("{}", &self.total.to_string(), 1)
        } else {
            tr(lang, Msg::StatusLineFiltered)
                .replacen("{}", &self.rows.len().to_string(), 1)
                .replacen("{}", &self.total.to_string(), 1)
        };
        dc.select_font(FontSlot::Status, false);
        dc.text(
            pad,
            sy + px(4.0),
            full,
            &status,
            if armed { th.warn } else { th.text_dim },
        );
        // ★ 보기 모드 + 전환 단축키(09-07 사용자 "적용된 단축키가 보이게") — 상태줄 우측(동기화 점 왼쪽).
        {
            let name = tr(
                lang,
                match self.view {
                    ViewMode::Rich => Msg::ViewRich,
                    ViewMode::Compact => Msg::ViewCompact,
                    ViewMode::Plain => Msg::ViewPlain,
                },
            );
            // ★ 전환 키 표기는 설정값(09-08) — 셋 다 지웠으면 이름만.
            let view_key = self.keymap.view_label();
            let s = tr(lang, Msg::StatusView).replacen("{}", name, 1);
            let s = if view_key.is_empty() {
                s.replace(" · {}", "")
            } else {
                s.replacen("{}", &view_key, 1)
            };
            let tw = dc.text_width(&s);
            dc.text(w - pad - px(18.0) - tw, sy + px(4.0), full, &s, th.text_dim);
        }
        dc.select_font(FontSlot::Base, false);
        // ★ 동기화 인디케이터(09-03 · 09-04 사용자 3색) — 상태줄 우측 점:
        //   녹 = 릴레이 연결 · 파랑 = None(같은 네트워크만) · 진회색 = 동기화 미사용 · 흐림 = 릴레이 미연결.
        {
            let r = px(4.0);
            let cxp = w - pad - r;
            let cyp = sy + self.status_h() / 2;
            let col = match self.sync_mode {
                SyncMode::Relay => nexa_ctl::theme::Color::from_rgb(46, 204, 64),
                SyncMode::Local => nexa_ctl::theme::Color::from_rgb(52, 120, 246),
                SyncMode::Off => nexa_ctl::theme::Color::from_rgb(96, 96, 96),
                SyncMode::RelayDown => th.text_dim,
            };
            dc.fill_ellipse(Rect::new(cxp - r, cyp - r, r * 2, r * 2), col);
            // hover 영역은 점보다 넉넉히(4px 점은 맞추기 어렵다).
            let m = px(6.0);
            self.sync_dot_rect.set(Rect::new(
                cxp - r - m,
                cyp - r - m,
                (r + m) * 2,
                (r + m) * 2,
            ));
        }

        // ★ 툴팁 — **반드시 맨 끝**(09-01 실기 "일부만 보임" = 목록이 덤어버렸다).
        //   글자는 본문 크기(Base) — Status는 작다는 사용자 피드백.
        //   ★ 서서히 진해진다(09-04 사용자 — 설정 창과 같은 `Fade::hover` 곡선): 바탕은 알파, 글자·테두리는
        //   바탕색에서 본색으로 보간(글자 알파 API가 없어 같은 체감을 색으로 낸다).
        if let Some(t) = self.hovered {
            let g = self.tool_fade.value(t as usize).clamp(0.0, 1.0);
            let r = self.tool_rect_of(t, h);
            let label = self.tool_label(t);
            let tw = dc.text_width(&label);
            let (tip_h, pad_x) = (px(26.0), px(10.0));
            let tip = Rect::new(
                r.x + r.w + px(6.0),
                r.y + (r.h - tip_h) / 2,
                tw + pad_x * 2,
                tip_h,
            );
            draw_tooltip(dc, &th, tip, px(5.0), pad_x, px(5.0), full, &label, g);
        }
        // ★ 상태줄 점 툴팁(09-04 사용자) — 점 위쪽·오른쪽 끝 정렬(창 밖으로 안 나가게).
        if self.sync_dot_hover {
            let lang = current_lang();
            let label = match self.sync_mode {
                SyncMode::Relay => tr(lang, Msg::TipSyncRelay),
                SyncMode::Local => tr(lang, Msg::TipSyncLocal),
                SyncMode::Off => tr(lang, Msg::TipSyncOff),
                SyncMode::RelayDown => tr(lang, Msg::TipSyncDown),
            };
            let tw = dc.text_width(label);
            let (tip_h, pad_x) = (px(26.0), px(10.0));
            let dot = self.sync_dot_rect.get();
            let tip_w = tw + pad_x * 2;
            let tip = Rect::new(
                (dot.x + dot.w - tip_w).max(px(4.0)),
                dot.y - tip_h - px(4.0),
                tip_w,
                tip_h,
            );
            let g = self.dot_fade.value().clamp(0.0, 1.0);
            draw_tooltip(dc, &th, tip, px(5.0), pad_x, px(5.0), full, label, g);
        }

        // ★ 인라인 에디터(S4 평문화) — 목록 영역을 덮는 시트 + 안내 줄.
        if let Some((_, tb)) = &self.editor {
            let list = self.list_rect(w, h);
            dc.fill_rect(list, th.panel_bg);
            tb.paint(dc, &th);
            if let Some(sw) = &self.wrap_sw {
                let r = sw.bounds();
                dc.select_font(FontSlot::Status, false);
                let label = tr(current_lang(), Msg::WrapLabel);
                let tw = dc.text_width(label);
                dc.text(r.x - tw - px(8.0), r.y + px(5.0), full, label, th.text_dim);
                dc.select_font(FontSlot::Base, false);
                sw.paint(dc, &th);
            }
            dc.select_font(FontSlot::Status, false);
            dc.text(
                list.x + px(10.0),
                list.y + list.h - px(18.0),
                full,
                tr(current_lang(), Msg::EditorHint),
                th.text_dim,
            );
            dc.select_font(FontSlot::Base, false);
        }
        // 검색 우클릭 편집 메뉴 — 맨 위 레이어.
        self.search.paint_popup(dc, &th);
        self.mode_drop.paint_popup(dc, &th);
        // ★ 컨텍스트 메뉴 — 언제나 맨 위(툴팁 교훈).
        if self.menu.is_open() {
            self.menu.paint(dc, &th);
        }
    }

    /// 툴바 버튼의 rect — hover 툴팁이 자리를 되찾는다.
    fn tool_rect_of(&self, tool: Tool, h: i32) -> Rect {
        if tool == Tool::Settings {
            return self.settings_rect(h);
        }
        if tool == Tool::Xfer {
            return self.xfer_btn_rect(h);
        }
        for (k, t) in TOOLS_TOP.iter().enumerate() {
            if *t == Some(tool) {
                return self.tool_rect(k);
            }
        }
        Rect::default()
    }

    /// 툴바 아이콘 — 전부 벡터(사각·원 조합 · 구글 머티리얼 아이콘 버튼 문법:
    /// hover = 원형 상태 레이어 · 아이콘은 2px 선). `enabled=false`면 흐리게(VT-3).
    fn draw_tool(&self, dc: &mut RasterCtx<'_, '_, '_>, r: Rect, tool: Tool, enabled: bool) {
        let th = self.theme;
        // ★ 상태 레이어(Material 3) — hover한 활성 버튼에 은은한 원, ★ 페이드로 서서히(09-04 — 설정 창과 같은 `Fade::hover`).
        let g = self.tool_fade.value(tool as usize);
        if enabled && g > 0.0 {
            dc.fill_round_rect_alpha(r, r.w / 2, th.text, 0.10 * g);
        }
        let ink = if enabled { th.text } else { th.text_dim };
        let px = |v: f32| (v * self.scale).round() as i32;
        let (cx, cy) = (r.x + r.w / 2, r.y + r.h / 2);
        // ★ 20px 박스(사용자 확정 09-01) · Material Symbols 형상을 사각/원 조합으로 근사 —
        //   글꼴 링크 없이 단일 바이너리 유지(DR-8). 선 굵기 ≈ 1.7px(Material 400 가중).
        let w2 = 1.7f32 * self.scale;
        match tool {
            Tool::Pin => {
                // Material `keep`(push pin) — 위 깔땏기 몸통 + 받침 널판 + 바늘.
                dc.fill_round_rect(
                    Rect::new(cx - px(3.5), cy - px(9.0), px(7.0), px(9.0)),
                    px(1.5),
                    ink,
                );
                dc.fill_round_rect(
                    Rect::new(cx - px(6.0), cy - px(1.0), px(12.0), px(2.5)),
                    px(1.0),
                    ink,
                );
                dc.fill_rect(
                    Rect::new(cx - 1, cy + px(1.5), px(2.0).max(2), px(7.0)),
                    ink,
                );
            }
            Tool::Delete => {
                // Material `delete` — 손잡이·둪꺼워·몸통(세로줄 2).
                dc.fill_round_rect(
                    Rect::new(cx - px(2.5), cy - px(9.5), px(5.0), px(2.0)),
                    px(1.0),
                    ink,
                );
                dc.fill_round_rect(
                    Rect::new(cx - px(7.0), cy - px(8.0), px(14.0), px(2.0)),
                    px(1.0),
                    ink,
                );
                dc.stroke_round_rect(
                    Rect::new(cx - px(5.5), cy - px(5.0), px(11.0), px(14.0)),
                    px(2.0),
                    ink,
                    w2,
                );
                dc.fill_rect(
                    Rect::new(cx - px(2.0), cy - px(2.0), px(1.5).max(2), px(8.0)),
                    ink,
                );
                dc.fill_rect(
                    Rect::new(cx + px(1.0), cy - px(2.0), px(1.5).max(2), px(8.0)),
                    ink,
                );
            }
            Tool::Copy => {
                // Material `content_copy` — 뒤장(왼위) + 앞장(오른아래 · 속을 바닥색으로 가려 겹침 표현).
                dc.stroke_round_rect(
                    Rect::new(cx - px(9.0), cy - px(9.0), px(12.0), px(14.0)),
                    px(2.0),
                    ink,
                    w2,
                );
                let front = Rect::new(cx - px(4.0), cy - px(4.5), px(12.0), px(14.0));
                dc.fill_round_rect(front, px(2.0), th.chrome_bg);
                dc.stroke_round_rect(front, px(2.0), ink, w2);
            }
            Tool::CopyPlain => {
                // Material `text_snippet` — 문서 테두리 + 글줄 3(마지막은 짧게).
                dc.stroke_round_rect(
                    Rect::new(cx - px(8.0), cy - px(8.0), px(16.0), px(16.0)),
                    px(2.5),
                    ink,
                    w2,
                );
                dc.fill_rect(
                    Rect::new(cx - px(4.5), cy - px(4.0), px(9.0), px(1.8).max(2)),
                    ink,
                );
                dc.fill_rect(
                    Rect::new(cx - px(4.5), cy - px(0.9), px(9.0), px(1.8).max(2)),
                    ink,
                );
                dc.fill_rect(
                    Rect::new(cx - px(4.5), cy + px(2.2), px(5.0), px(1.8).max(2)),
                    ink,
                );
            }
            Tool::CopyImage => {
                // Material `image` 근사 — 액자(둥근 사각 윤곽) + 해(작은 원) + 산(삼각형 2).
                dc.stroke_round_rect(
                    Rect::new(cx - px(8.5), cy - px(8.5), px(17.0), px(17.0)),
                    px(2.5),
                    ink,
                    w2,
                );
                dc.fill_ellipse(Rect::new(cx - px(5.0), cy - px(5.5), px(3.5), px(3.5)), ink);
                dc.fill_triangle(
                    (cx - px(6.5), cy + px(6.0)),
                    (cx - px(1.0), cy - px(1.5)),
                    (cx + px(3.0), cy + px(6.0)),
                    ink,
                );
                dc.fill_triangle(
                    (cx + px(0.5), cy + px(6.0)),
                    (cx + px(3.5), cy + px(1.5)),
                    (cx + px(6.5), cy + px(6.0)),
                    ink,
                );
            }
            Tool::Preview => {
                // ★ Material `preview`(09-03 사용자 지정 SVG를 구운 알파) — 켜짐 = accent.
                let c = if self.preview_open { th.accent } else { ink };
                let mut cache = self.preview_icon.borrow_mut();
                let stale = !matches!(cache.as_ref(), Some((k, _)) if *k == c.0);
                if stale {
                    let (r0, g0, b0) = ((c.0 >> 16) as u8, (c.0 >> 8) as u8, c.0 as u8);
                    let mut rgba = Vec::with_capacity(PREVIEW_ALPHA.len() * 4);
                    for &a in PREVIEW_ALPHA {
                        rgba.extend_from_slice(&[r0, g0, b0, a]);
                    }
                    *cache = Some((
                        c.0,
                        nexa_ctl::theme::IconImage::from_rgba(PREVIEW_SIDE, PREVIEW_SIDE, rgba),
                    ));
                }
                if let Some((_, img)) = cache.as_ref() {
                    let half = px(10.0);
                    let dst = Rect::new(cx - half, cy - half, half * 2, half * 2);
                    dc.image_scaled(dst, img, r);
                }
            }
            Tool::Dedup => {
                // ★ Material `compress`(09-04 사용자 지정 SVG) — 켜짐(중복 제외 보기) = accent.
                let c = if self.dedup_view { th.accent } else { ink };
                let mut cache = self.dedup_icon.borrow_mut();
                let stale = !matches!(cache.as_ref(), Some((k, _)) if *k == c.0);
                if stale {
                    let (r0, g0, b0) = ((c.0 >> 16) as u8, (c.0 >> 8) as u8, c.0 as u8);
                    let mut rgba = Vec::with_capacity(DEDUP_ALPHA.len() * 4);
                    for &a in DEDUP_ALPHA {
                        rgba.extend_from_slice(&[r0, g0, b0, a]);
                    }
                    *cache = Some((
                        c.0,
                        nexa_ctl::theme::IconImage::from_rgba(PREVIEW_SIDE, PREVIEW_SIDE, rgba),
                    ));
                }
                if let Some((_, img)) = cache.as_ref() {
                    let half = px(10.0);
                    let dst = Rect::new(cx - half, cy - half, half * 2, half * 2);
                    dc.image_scaled(dst, img, r);
                }
            }
            Tool::AlwaysTop => {
                // ★ Material `layers`(09-02 사용자 시안) — 꺼짐 = 윗장 윤곽선 + 밴드 1,
                //   켜짐 = accent 적층 3장. 마름모 = 삼각형 2장 합성.
                let on = self.always_top;
                let c = if on { th.accent } else { ink };
                let (w2, h2) = (px(8.0), px(4.5));
                let mut rhombus = |dy: f32, col: nexa_ctl::theme::Color| {
                    let yc = cy + px(dy);
                    dc.fill_triangle((cx, yc - h2), (cx - w2, yc), (cx + w2, yc), col);
                    dc.fill_triangle((cx - w2, yc), (cx + w2, yc), (cx, yc + h2), col);
                };
                if on {
                    // 아래서부터 밴드 2장(아래 V만 남기고 바탕으로 뒸어냄) + 윗장 꽉 채움.
                    rhombus(5.0, c);
                    rhombus(3.0, th.chrome_bg);
                    rhombus(2.0, c);
                    rhombus(0.0, th.chrome_bg);
                    rhombus(-3.0, c);
                } else {
                    rhombus(2.5, c);
                    rhombus(0.5, th.chrome_bg);
                    rhombus(-3.0, c);
                    // 윗장 속을 바탕색으로 비워 윤곽선만 남긴다.
                    let yc = cy + px(-3.0);
                    let (iw, ih2) = (px(5.2), px(2.9));
                    dc.fill_triangle((cx, yc - ih2), (cx - iw, yc), (cx + iw, yc), th.chrome_bg);
                    dc.fill_triangle((cx - iw, yc), (cx + iw, yc), (cx, yc + ih2), th.chrome_bg);
                }
            }
            Tool::WatchOff => {
                // ★ 2상 아이콘(09-04 사용자 지정 Material SVG 2종) — 감시 중: `stop_circle` **벽돌색**(누르면 멈춘다),
                //   중지됨: `play_circle` **초록**(누르면 다시 잡는다). 색 = 다음 동작의 성격(멈춤 = 경고 계열 ·
                //   재개 = 진행 계열). 비활성(enabled=false)은 없다 — 항상 누를 수 있다.
                let stopped = self.watch_off;
                let (alpha, c): (&[u8], nexa_ctl::theme::Color) = if stopped {
                    (WATCH_PLAY_ALPHA, WATCH_RESUME_COLOR)
                } else {
                    (WATCH_ALPHA, WATCH_STOP_COLOR)
                };
                let key = c.0 | if stopped { 0x8000_0000 } else { 0 };
                let mut cache = self.watch_icon.borrow_mut();
                let stale = !matches!(cache.as_ref(), Some((k, _)) if *k == key);
                if stale {
                    let (r0, g0, b0) = ((c.0 >> 16) as u8, (c.0 >> 8) as u8, c.0 as u8);
                    let mut rgba = Vec::with_capacity(alpha.len() * 4);
                    for &a in alpha {
                        rgba.extend_from_slice(&[r0, g0, b0, a]);
                    }
                    *cache = Some((
                        key,
                        nexa_ctl::theme::IconImage::from_rgba(PREVIEW_SIDE, PREVIEW_SIDE, rgba),
                    ));
                }
                if let Some((_, img)) = cache.as_ref() {
                    let half = px(10.0);
                    let dst = Rect::new(cx - half, cy - half, half * 2, half * 2);
                    dc.image_scaled(dst, img, r);
                }
            }
            Tool::Xfer => {
                // ★ Material `download`(09-13) — 아래 화살표(막대 + 삼각 머리) + 받침. 열림 = accent.
                //   닫힌 채 진행 중 전송이 있으면 우상단 accent 점(트레이 점과 같은 뜻).
                let c = if self.xfer_open { th.accent } else { ink };
                let shaft_w = px(2.0).max(2);
                dc.fill_rect(
                    Rect::new(cx - shaft_w / 2, cy - px(8.0), shaft_w, px(8.0)),
                    c,
                );
                dc.fill_triangle(
                    (cx - px(5.5), cy - px(1.0)),
                    (cx + px(5.5), cy - px(1.0)),
                    (cx, cy + px(4.5)),
                    c,
                );
                dc.fill_round_rect(
                    Rect::new(cx - px(7.0), cy + px(6.5), px(14.0), px(2.0).max(2)),
                    px(1.0),
                    c,
                );
                if !self.xfer_open && self.xfer_active() {
                    let d = px(6.0);
                    dc.fill_round_rect(
                        Rect::new(r.x + r.w - d - px(2.0), r.y + px(2.0), d, d),
                        d / 2,
                        th.accent,
                    );
                }
            }
            Tool::Settings => {
                // ★ Material `settings`(09-04 사용자 지정 SVG를 구운 알파 — 톱니 벡터 근사 대체).
                let c = ink;
                let mut cache = self.settings_icon.borrow_mut();
                let stale = !matches!(cache.as_ref(), Some((k, _)) if *k == c.0);
                if stale {
                    let (r0, g0, b0) = ((c.0 >> 16) as u8, (c.0 >> 8) as u8, c.0 as u8);
                    let mut rgba = Vec::with_capacity(SETTINGS_ALPHA.len() * 4);
                    for &a in SETTINGS_ALPHA {
                        rgba.extend_from_slice(&[r0, g0, b0, a]);
                    }
                    *cache = Some((
                        c.0,
                        nexa_ctl::theme::IconImage::from_rgba(PREVIEW_SIDE, PREVIEW_SIDE, rgba),
                    ));
                }
                if let Some((_, img)) = cache.as_ref() {
                    let half = px(10.0);
                    let dst = Rect::new(cx - half, cy - half, half * 2, half * 2);
                    dc.image_scaled(dst, img, r);
                }
            }
        }
    }
}

impl MainWin {
    /// 우클릭 메뉴 — 툴바와 같은 항목 전부(VT-5) + 파일은 개체/경로(4모드).
    fn open_menu(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let Some(row) = self.rows.get(self.sel) else {
            return;
        };
        let lang = current_lang();
        let mut items = vec![
            CtxItem::item("copy", tr(lang, Msg::MenuCopy)),
            CtxItem::item("plain", tr(lang, Msg::MenuCopyPlain)),
        ];
        // ★ 출처 메타 — 수신 항목/합친 행은 출처들을 맨 위에(정보 항목 · 클릭 없음 · 09-04).
        if row.remote || row.origins.len() > 1 {
            items.insert(
                0,
                CtxItem::maybe(
                    "origin",
                    tr(lang, Msg::MenuOrigin).replacen("{}", &row.origins.join(" · "), 1),
                    false,
                ),
            );
        }
        if row.kind == ClipKind::Files {
            items.push(CtxItem::item("object", tr(lang, Msg::MenuCopyObject)));
            items.push(CtxItem::item("path", tr(lang, Msg::MenuCopyPath)));
        }
        items.push(CtxItem::item(
            "pin",
            if row.pinned {
                tr(lang, Msg::MenuUnpin)
            } else {
                tr(lang, Msg::MenuPin)
            },
        ));
        let editable = matches!(row.kind, ClipKind::Text | ClipKind::RichText);
        items.push(CtxItem::maybe("edit", tr(lang, Msg::MenuEdit), editable));
        // ★ 이미지로 복사(09-03) — 텍스트 계열만(이미지 항목은 이미 이미지).
        items.push(CtxItem::maybe(
            "image",
            tr(lang, Msg::MenuCopyImage),
            can_copy_as_image(row.kind),
        ));
        items.push(CtxItem::item("delete", tr(lang, Msg::MenuDelete)));
        self.menu.set_scale(self.scale);
        // 라벨 폭 추정 — 페인트 전이라 실측 불가(한글 13px 기준 넉넉하게).
        let text_w = self.px(13.0) * 8;
        self.menu
            .open_at(x, y, items, Rect::new(0, 0, w, h), text_w);
    }

    /// 메뉴 선택 id → 셸 행동.
    fn menu_action(&mut self, id: &str) -> MainAction {
        let Some(item_id) = self.selected_id() else {
            return MainAction::None;
        };
        match id {
            // 복사 4종 = 승격 → 활성 대상 따라가기 · 이미지로 복사 = 새 항목 따라가기(09-04).
            "copy" | "plain" | "object" | "path" => {
                self.arm_follow();
                MainAction::Copy {
                    id: item_id,
                    as_: match id {
                        "plain" => PasteAs::Plain,
                        "object" => PasteAs::Object,
                        "path" => PasteAs::PathOnly,
                        _ => PasteAs::Original,
                    },
                }
            }
            "image" => {
                self.arm_follow_new();
                MainAction::CopyImage(item_id)
            }
            "pin" => MainAction::TogglePin(item_id),
            "delete" => MainAction::Delete(item_id),
            "edit" => {
                self.begin_edit(item_id);
                MainAction::None
            }
            _ => MainAction::None,
        }
    }

    /// ★ 편집 시작(S4 평문화) — 첫 평문 표현을 멀티라인 입력으로.
    fn begin_edit(&mut self, id: u64) {
        let Some(row) = self.rows.iter().find(|r| r.id == id) else {
            return;
        };
        let text = row.plain.clone().unwrap_or_default();
        let mut tb = TextBox::new("").with_multiline().with_text(&text);
        tb.set_wrap(true); // ★ 기본 줄 바꿈(09-02) — Alt+Z 또는 우상단 스위치.
        tb.set_scale(self.scale);
        tb.set_focused(true);
        let mut sw = Switch::new("", true).with_label_side(LabelSide::None);
        sw.set_scale(self.scale);
        self.wrap_sw = Some(sw);
        self.editor = Some((id, tb));
        self.redraw();
    }

    /// 편집 중 이벤트 — Esc 취소 · Ctrl+Enter 저장 · 나머지는 입력 상자로.
    fn handle_editor_event(&mut self, event: &WindowEvent) -> MainAction {
        match event {
            WindowEvent::CloseRequested => {
                self.editor = None;
                self.wrap_sw = None;
                return MainAction::Close;
            }
            WindowEvent::RedrawRequested => {
                self.paint();
                return MainAction::None;
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                self.scale = *scale_factor as f32;
                self.redraw();
                return MainAction::None;
            }
            WindowEvent::ModifiersChanged(m) => {
                self.shift = m.state().shift_key();
                self.alt = m.state().alt_key();
                self.primary = if cfg!(target_os = "macos") {
                    m.state().super_key()
                } else {
                    m.state().control_key()
                };
                return MainAction::None;
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = (position.x as i32, position.y as i32);
            }
            // ★ 한글 입력(09-01 J5) — IME 조합은 Char가 아니라 Ime 이벤트로 온다.
            WindowEvent::Ime(ime) => {
                use winit::event::Ime;
                if let Some((_, tb)) = self.editor.as_mut() {
                    let mut inv = Invalidations::default();
                    match ime {
                        Ime::Preedit(t, _) => tb.set_preedit(t, &mut inv),
                        Ime::Commit(t) => {
                            tb.set_preedit("", &mut inv);
                            for c in t.chars().filter(|c| !c.is_control()) {
                                tb.on_event(&CtlEvent::Char { c, now_ms: 0 }, &mut inv);
                            }
                        }
                        _ => {}
                    }
                    self.redraw();
                }
                return MainAction::None;
            }
            WindowEvent::KeyboardInput { event: kev, .. } if kev.state == ElementState::Pressed => {
                match kev.logical_key.as_ref() {
                    Key::Named(NamedKey::Escape) => {
                        self.editor = None;
                        self.wrap_sw = None;
                        self.redraw();
                        return MainAction::None;
                    }
                    Key::Named(NamedKey::Enter) if self.primary => {
                        if let Some((id, tb)) = self.editor.take() {
                            self.wrap_sw = None;
                            self.redraw();
                            return MainAction::SaveEdit {
                                id,
                                text: tb.text(),
                            };
                        }
                        return MainAction::None;
                    }
                    // ★ Alt+Z = 줄 바꿈 토글(09-02 · VS Code 관례).
                    Key::Character("z" | "Z") if self.alt_down(kev) => {
                        if let Some((_, tb)) = self.editor.as_mut() {
                            let on = !tb.wrap();
                            tb.set_wrap(on);
                            if let Some(sw) = self.wrap_sw.as_mut() {
                                sw.set_on(on);
                            }
                            self.redraw();
                        }
                        return MainAction::None;
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        // 우상단 줄 바꿈 스위치 — 마우스 사건을 먼저 준다(놓음으로 확정 · Button 계약).
        if let Some(ev) = to_ctl_event(event, self.cursor) {
            if matches!(
                ev,
                CtlEvent::MouseDown { .. } | CtlEvent::MouseUp { .. } | CtlEvent::MouseMove { .. }
            ) {
                if let Some(sw) = self.wrap_sw.as_mut() {
                    let mut inv = Invalidations::default();
                    sw.on_event(&ev, &mut inv);
                    if let Some(on) = sw.take_toggled() {
                        if let Some((_, tb)) = self.editor.as_mut() {
                            tb.set_wrap(on);
                        }
                        self.redraw();
                        return MainAction::None;
                    }
                    if !inv.is_empty() {
                        self.redraw();
                    }
                }
            }
        }
        // 나머지 입력은 입력 상자로(변환 가능한 것만).
        if let Some(ev) = to_ctl_event(event, self.cursor) {
            if let Some((_, tb)) = self.editor.as_mut() {
                let mut inv = Invalidations::default();
                tb.on_event(&ev, &mut inv);
                if !inv.is_empty() {
                    self.redraw();
                }
            }
        }
        MainAction::None
    }
}

/// winit 이벤트 → nclip-ctl [`CtlEvent`] 최소 변환(메뉴·입력 상자용) —
/// 메인창은 winit을 직접 다루지만 이식 컨트롤은 ctl 이벤트를 말한다.
pub(crate) fn to_ctl_event(event: &WindowEvent, cursor: (i32, i32)) -> Option<CtlEvent> {
    let (x, y) = cursor;
    let key = |key: CtlKey| CtlEvent::Key {
        key,
        shift: false,
        primary: false,
    };
    Some(match event {
        WindowEvent::CursorMoved { position, .. } => CtlEvent::MouseMove {
            x: position.x as i32,
            y: position.y as i32,
        },
        WindowEvent::MouseInput { state, button, .. } => match (state, button) {
            (ElementState::Pressed, winit::event::MouseButton::Left) => CtlEvent::MouseDown {
                x,
                y,
                shift: false,
                primary: false,
            },
            (ElementState::Released, winit::event::MouseButton::Left) => CtlEvent::MouseUp { x, y },
            (ElementState::Pressed, winit::event::MouseButton::Right) => {
                CtlEvent::RightDown { x, y }
            }
            _ => return None,
        },
        WindowEvent::MouseWheel { delta, .. } => CtlEvent::Wheel {
            delta: match delta {
                MouseScrollDelta::LineDelta(_, dy) => (*dy * 120.0) as i32,
                MouseScrollDelta::PixelDelta(p) => p.y as i32,
            },
        },
        WindowEvent::KeyboardInput { event: kev, .. } if kev.state == ElementState::Pressed => {
            match kev.logical_key.as_ref() {
                Key::Named(NamedKey::Enter) => key(CtlKey::Enter),
                Key::Named(NamedKey::Escape) => key(CtlKey::Escape),
                Key::Named(NamedKey::ArrowUp) => key(CtlKey::Up),
                Key::Named(NamedKey::ArrowDown) => key(CtlKey::Down),
                Key::Named(NamedKey::ArrowLeft) => key(CtlKey::Left),
                Key::Named(NamedKey::ArrowRight) => key(CtlKey::Right),
                Key::Named(NamedKey::Home) => key(CtlKey::Home),
                Key::Named(NamedKey::End) => key(CtlKey::End),
                Key::Named(NamedKey::Delete) => key(CtlKey::Delete),
                Key::Named(NamedKey::Backspace) => CtlEvent::Char {
                    c: '\u{8}',
                    now_ms: 0,
                },
                Key::Named(NamedKey::Space) => CtlEvent::Char { c: ' ', now_ms: 0 },
                Key::Character(t) => {
                    let c = t.chars().next()?;
                    if c.is_control() {
                        return None;
                    }
                    CtlEvent::Char { c, now_ms: 0 }
                }
                _ => return None,
            }
        }
        _ => return None,
    })
}

/// 툴팁 라벨 — 한글(현재 창 문안과 동일 언어 · i18n 스윙은 T-23).
/// 평문 표현을 순위대로 고른다(스냅숏 `plain_text`와 같은 계약 · 09-02 실기 P —
/// "첫 디코드 성공"이 CF_HTML 헤더·벤더 바이트를 물어 목록/미리보기에 깨진 글이 떴다).
/// ★ 인라인 이미지 디코드(09-04 — Outlook은 표를 `data:` PNG로 넣는다): 리치 런의 원본 바이트를 격리 워커로
/// 풀어 (줄, 런) → 그림. 8장 · 변 1600 상한 — 미리보기로 바뀔 때·"이미지로 복사" 때 한 번씩.
pub(crate) fn decode_inline_images(
    rich: &[Vec<nclip_core::richtext::Run>],
) -> Vec<((usize, usize), nexa_ctl::theme::IconImage)> {
    let mut out = Vec::new();
    for (li, line) in rich.iter().enumerate() {
        for (ri, run) in line.iter().enumerate() {
            let Some(bytes) = &run.image else {
                continue;
            };
            if out.len() >= 8 {
                return out;
            }
            if let Some((w, h, rgba)) = nclip_plat::imgdec::decode_isolated(bytes, 1600) {
                out.push(((li, ri), nexa_ctl::theme::IconImage::from_rgba(w, h, rgba)));
            }
        }
    }
    out
}

/// ★ 런의 글자색을 **읽히게** 고른다(10-05 · T-63) — 문서에서 온 글자색(검정·남색)은 어두운 테마
/// 바탕에서 안 보인다. 런에 바탕색이 따로 없고 글자색이 창 바탕과 밝기 차가 작으면 테마 글자색을 쓴다.
/// 바탕색이 있는 런(셀 채움·형광펜)은 문서가 정한 조합이라 그대로 둔다.
pub(crate) fn run_color(
    run: &nclip_core::richtext::Run,
    text: nexa_ctl::theme::Color,
    panel: nexa_ctl::theme::Color,
) -> nexa_ctl::theme::Color {
    let luma = |c: nexa_ctl::theme::Color| {
        let (r, g, b) = c.rgb();
        (u32::from(r) * 299 + u32::from(g) * 587 + u32::from(b) * 114) / 1000
    };
    let Some(c) = run.color else {
        // ★ 바탕색만 있는 런(표 칸 채움 · T-63) — 테마 글자색이 그 바탕에서 안 읽히면 검정/흰색 중 읽히는 쪽.
        if let Some(b) = run.bg {
            let bg = luma(nexa_ctl::theme::Color::from_rgb(b[0], b[1], b[2]));
            if luma(text).abs_diff(bg) < 60 {
                return if bg >= 128 {
                    nexa_ctl::theme::Color::from_rgb(20, 20, 20)
                } else {
                    nexa_ctl::theme::Color::from_rgb(240, 240, 240)
                };
            }
        }
        return text;
    };
    let col = nexa_ctl::theme::Color::from_rgb(c[0], c[1], c[2]);
    if run.bg.is_some() {
        return col;
    }
    if luma(col).abs_diff(luma(panel)) < 60 {
        text
    } else {
        col
    }
}

/// "이미지로 복사"가 되는 종류 — 글 계열 + ★ 개체(10-04 — 그림만 든 HTML · PPT 도형처럼
/// 클립보드에 그림 표현 없이 올라온 것을 그림으로 바꿔 다른 앱에 붙일 수 있게). 이미지는 이미 이미지다.
pub(crate) fn can_copy_as_image(kind: ClipKind) -> bool {
    matches!(kind, ClipKind::Text | ClipKind::RichText | ClipKind::Object)
}

pub(crate) fn plain_of(reps: &[nclip_core::RawRep]) -> Option<String> {
    let mut best: Option<(u8, &nclip_core::RawRep)> = None;
    for r in reps {
        if let Some(rank) = nclip_core::capture::plain_rank(&r.format) {
            if best.is_none_or(|(b, _)| rank < b) {
                best = Some((rank, r));
            }
        }
    }
    let (_, r) = best?;
    decode_plain(&r.format, &r.data)
}

/// ★ 표시 치수 = **문서 논리 크기**(09-02 사용자 — "CopyQ 배율 차용"):
/// PPT 래스터(PNG/DIB)는 ~150dpi 렌더라 화소 수 그대로 그리면 실물보다 ~1.56배
/// 크다. CopyQ(Qt)는 SVG **선언 크기**(예: 447×51)로 그려 실물과 비슷하다.
/// 우선순위: SVG width/height → EMF 프레임(0.01mm→96dpi) → 없음(래스터 화소 폴백).
pub(crate) fn display_dims(reps: &[nclip_core::RawRep]) -> Option<(u32, u32)> {
    if let Some(r) = reps.iter().find(|r| r.format.starts_with("image/svg")) {
        if let Ok(xml) = std::str::from_utf8(&r.data) {
            if let (Some(w), Some(h)) = (svg_attr(xml, "width"), svg_attr(xml, "height")) {
                return Some((w, h));
            }
        }
    }
    if let Some(r) = reps
        .iter()
        .find(|r| r.format == "CF_ENHMETAFILE" && r.data.len() >= 40)
    {
        let g = |o: usize| i32::from_le_bytes(r.data[o..o + 4].try_into().unwrap_or_default());
        let (w01, h01) = (i64::from(g(32) - g(24)), i64::from(g(36) - g(28)));
        let (w, h) = (
            (w01 * 96 / 2540).max(0) as u32,
            (h01 * 96 / 2540).max(0) as u32,
        );
        if w > 0 && h > 0 {
            return Some((w, h));
        }
    }
    None
}

/// 첫 `<svg>` 태그의 수치 속성(px 단위 가정 · `"100%"` 등은 실패 = 폴백).
fn svg_attr(xml: &str, name: &str) -> Option<u32> {
    let i = xml.find("<svg")?;
    let tag = &xml[i..i + xml[i..].find('>')?];
    let pat = format!("{name}=\"");
    let j = tag.find(&pat)? + pat.len();
    let v: f32 = tag[j..j + tag[j..].find('"')?]
        .trim_end_matches("px")
        .parse()
        .ok()?;
    (v >= 1.0).then(|| v.round() as u32)
}

/// ★ 미리보기 툴바 아이콘(09-03 사용자 지정 — Material `preview` 96² 알파).
const PREVIEW_ALPHA: &[u8] = include_bytes!("../assets/icon-preview-96.alpha");
/// ★ 중복 제외 툴바 아이콘(09-04 사용자 지정 — Material `compress` 96² 알파).
const DEDUP_ALPHA: &[u8] = include_bytes!("../assets/icon-dedup-96.alpha");
/// ★ 감시 토글 아이콘(09-04 사용자 지정 — Material `stop_circle` 96² 알파 · 감시 중 = 누르면 중지).
const WATCH_ALPHA: &[u8] = include_bytes!("../assets/icon-watch-96.alpha");
/// ★ 설정 아이콘(09-04 사용자 지정 — Material `settings` 96² 알파).
const SETTINGS_ALPHA: &[u8] = include_bytes!("../assets/icon-settings-96.alpha");
/// 중지됨 = `play_circle`(누르면 재개).
const WATCH_PLAY_ALPHA: &[u8] = include_bytes!("../assets/icon-watch-play-96.alpha");
/// 멈춤 동작 = 벽돌색(사용자 09-04 "붉은 계열") — 라이트·다크 양쪽에서 읽히는 채도.
const WATCH_STOP_COLOR: nexa_ctl::theme::Color = nexa_ctl::theme::Color(0x00B2_4C34);
/// 재개 동작 = Material Green 600(#43A047) — 상태줄 연결 녹색(46,204,64)보다 한 톤 가라앉혀 "진행" 신호로.
const WATCH_RESUME_COLOR: nexa_ctl::theme::Color = nexa_ctl::theme::Color(0x0043_A047);
/// 미리보기 자산 변(px).
const PREVIEW_SIDE: u32 = 96;

/// ★ 연결 아이콘 자산(09-03) — beep과 동일(Lucide · ISC · 96² 알파 마스크 사본).
const LINK_CABLE_ALPHA: &[u8] = include_bytes!("../assets/icon-cable-96.alpha");
/// 끓김 = 뽑힌 두 플러그(beep Lost 동일).
const LINK_UNPLUG_ALPHA: &[u8] = include_bytes!("../assets/icon-unplug-96.alpha");
/// 자산 변 크기(px).
const LINK_ICON_SIDE: u32 = 96;

/// 라벨의 "W×H" 치수 파싱(언어 무관 — × 양쪽 숫자만 본다) — 논리 크기를 못 얻는
/// 항목(순수 래스터)의 폴백(09-02 가변 행).
pub(crate) fn parse_dims(label: &str) -> Option<(u32, u32)> {
    let x = label.find('×')?;
    let w: u32 = label[..x]
        .chars()
        .rev()
        .take_while(char::is_ascii_digit)
        .collect::<String>()
        .chars()
        .rev()
        .collect::<String>()
        .parse()
        .ok()?;
    let h: u32 = label[x + '×'.len_utf8()..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect::<String>()
        .parse()
        .ok()?;
    (w > 0 && h > 0).then_some((w, h))
}

use nclip_core::capture::svg_text;
impl MainWin {
    /// 툴바 툴팁 — ★ 감시 토글은 상태 의존(현재 상태 + 누르면 바뀌는 상태 · 09-04).
    fn tool_label(&self, t: Tool) -> String {
        let lang = current_lang();
        // ★ 단축키를 함께(09-07 ⚙ · 09-08 전부 설정값 — 지운 키는 괄호째 뺀다).
        use crate::keys::with_key;
        let keyed = match t {
            Tool::Settings => Some((Msg::TipSettings, "key.settings")),
            Tool::Pin => Some((Msg::TipPin, "key.pin")),
            Tool::Delete => Some((Msg::TipDelete, "key.delete")),
            Tool::Copy => Some((Msg::TipCopy, "key.pick")),
            Tool::CopyPlain => Some((Msg::TipCopyPlain, "key.pick_plain")),
            Tool::Preview => Some((Msg::TipPreview, "key.preview")), // ★ 11-08 T-47 잔여
            _ => None,
        };
        if let Some((m, key)) = keyed {
            return with_key(tr(lang, m), &self.keymap.label(key));
        }
        let s = match t {
            // 위에서 이미 돌려줬다 — match 완전성 몫.
            Tool::Pin | Tool::Delete | Tool::Copy | Tool::CopyPlain | Tool::Preview => "",
            Tool::CopyImage => tr(lang, Msg::MenuCopyImage),
            Tool::Dedup => tr(lang, Msg::DedupLabel),
            Tool::AlwaysTop => tr(lang, Msg::TipAlwaysTop),
            Tool::Xfer => tr(lang, Msg::TipXfer),
            Tool::WatchOff => tr(
                lang,
                if self.watch_off {
                    Msg::TipCaptureResume
                } else {
                    Msg::TipCaptureStop
                },
            ),
            Tool::Settings => tr(lang, Msg::TraySettings),
        };
        s.to_string()
    }
}

/// 툴팁 한 장 — 진행도 `g`(0~1)로 서서히 진해진다: 바탕 알파 · 테두리/글자 = 바탕색→본색 보간.
#[allow(clippy::too_many_arguments)]
fn draw_tooltip(
    dc: &mut RasterCtx<'_, '_, '_>,
    th: &nexa_ctl::theme::Theme,
    tip: Rect,
    radius: i32,
    pad_x: i32,
    pad_y: i32,
    clip: Rect,
    label: &str,
    g: f32,
) {
    if g <= 0.0 {
        return;
    }
    dc.fill_round_rect_alpha(tip, radius, th.chrome_bg, g);
    dc.stroke_round_rect(tip, radius, th.chrome_bg.lerp(th.border, g), 1.0);
    dc.text(
        tip.x + pad_x,
        tip.y + pad_y,
        clip,
        label,
        th.chrome_bg.lerp(th.text, g),
    );
}

/// 사각형을 클립에 맞춘다(배경 채우기용 — `fill_rect`는 클립 인자가 없다).
pub(crate) fn clip_to(r: Rect, c: Rect) -> Rect {
    let x0 = r.x.max(c.x);
    let y0 = r.y.max(c.y);
    let x1 = (r.x + r.w).min(c.x + c.w);
    let y1 = (r.y + r.h).min(c.y + c.h);
    Rect::new(x0, y0, (x1 - x0).max(0), (y1 - y0).max(0))
}

/// 공유 리치 런(파싱 캐시 단위).
pub(crate) type RichRuns = std::rc::Rc<Vec<Vec<nclip_core::richtext::Run>>>;

/// 벽시계 ms — hover 의도의 시계(셸 박동과 같은 원천).
pub(crate) fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// `Rect`에 (x,y) 포함 판정이 없어 로컬 확장.
trait ContainsXy {
    fn contains_xy(&self, x: i32, y: i32) -> bool;
}
impl ContainsXy for Rect {
    fn contains_xy(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}
