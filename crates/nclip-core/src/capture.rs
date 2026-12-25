//! 캡처 파이프라인 — ★ **클립보드 한 벌을 항목 하나로 바꾸는 규칙**(T-14a).
//!
//! 설계 원천은 [docs/27](../../../docs/27-capture-cases.md). 여기는 그 문서의
//! **판정 규칙만** 담는다 — OS 호출도, 디코딩도, 파일 접근도 없다(순수 함수).
//! 그래서 세 OS의 실제 클립보드 없이도 **전부 테스트할 수 있다**.
//!
//! ## 하는 일 세 가지
//!
//! | # | 무엇 | 왜 여기 있나 |
//! |:--:|---|---|
//! | ① | [`classify`] — 표현 이름들 → [`ClipKind`] | ★ **순서가 전부다**([§1](#1-종류-판정)) |
//! | ② | [`primary_index`] · [`thumbnail_source`] | 붙여넣기 사다리 꼭대기 · 미리보기 원본 |
//! | ③ | [`select_reps`] — 용량 상한 적용 | Office 한 번 복사가 20MB다 |
//!
//! ## 1. 종류 판정
//!
//! ```text
//! ① 파일 목록 표현이 있다                 → Files
//! ② HTML 또는 RTF가 있다                  → RichText
//! ③ 벤더(앱 고유) 포맷이 있다
//!      ├ 평문이 함께 있다                 → RichText   (Excel 범위 · 글 있는 도형)
//!      └ 아니면                           → Object     ★ PPT 도형 · 차트
//! ④ 비트맵/메타파일이 있다                → Image      (벤더 없는 순수 그림)
//! ⑤ 그 외                                → Text
//! ```
//!
//! ⚠️ **이 순서를 뒤집으면 조용히 틀린다.**
//!
//! | 뒤집으면 | 무슨 일이 나나 |
//! |---|---|
//! | 비트맵을 벤더보다 먼저 | ★ **PPT 도형 복사에도 `CF_DIB`가 들어 있다** — 도형이 "이미지"로 분류되고 검색·필터·보관 정책이 전부 틀어진다 |
//! | 파일을 나중에 | 탐색기 복사에도 파일 이름이 담긴 평문이 붙는다 → 파일 3개가 "텍스트"가 된다 |
//! | 벤더면 무조건 리치 | ★ **글이 하나도 없는 그림도 "서식 있는 글"이 된다**(08-27 실기) |
//! | 글 없는 벤더를 그림으로 | ★ **PPT 도형이 "이미지"가 된다** — 붙여넣으면 편집 가능한 도형인데 그림이라고 말한다(08-27 2차) |
//!
//! ## 2. ★ 벤더 포맷을 **목록으로 알아보지 않는다**
//!
//! `"Art::GVML ClipFormat"` 같은 이름을 표에 적어 두면 **그 표는 영원히 늙는다**.
//! 대신 뒤집어 본다 — **우리가 아는 표준(파일·HTML·RTF·비트맵·평문)이 아니면 벤더다.**
//!
//! 클립보드의 성질이 이 규칙을 정당화한다: **모르는 포맷을 넣은 앱이 그걸 읽을 줄 아는 앱**이다.
//! 우리는 이름째로 보관했다가 그대로 돌려주기만 하면 된다(F-1 · [docs/12 §4](../../../docs/12-clipboard-formats.md)).
//!
//! ⚠️ 다만 **내용이 없는 곁다리(메타데이터)** 는 빼야 한다 — [`is_metadata_format`].
//! `CF_LOCALE`을 벤더로 세면 **Word에서 복사한 맨 텍스트가 "서식 있는 글"이 된다.**

use crate::item::{is_plain_format, ClipKind, Representation};

/// ★ **판정에 필요한 것은 이름과 크기뿐**이다.
///
/// 감시 계층이 읽어 온 [`RawRep`](crate::ports::RawRep)에는 `blob_id`가 없다 —
/// 그건 암호문 해시라 **키를 아는 저장 계층**만 만들 수 있다.
/// 이 트레이트가 없으면 감시 계층이 *"아직 모르는 값"* 을 억지로 채워야 한다.
pub trait RepInfo {
    /// OS가 준 포맷 이름.
    fn format(&self) -> &str;
    /// 바이트 크기(상한 판정용).
    fn bytes(&self) -> u64;
}

impl RepInfo for Representation {
    fn format(&self) -> &str {
        &self.format
    }
    fn bytes(&self) -> u64 {
        self.bytes
    }
}

impl RepInfo for crate::ports::RawRep {
    fn format(&self) -> &str {
        &self.format
    }
    fn bytes(&self) -> u64 {
        self.data.len() as u64
    }
}

// ─────────────────────────────────────────────── 포맷 분류(3-OS 한 곳)

/// 파일·폴더 목록 표현인가.
///
/// ★ **`Shell IDList Array`는 파일 목록의 본체다**(PIDL 묶음 · 08-27 실기 2차).
/// 탐색기 **잘라내기**는 `CF_HDROP`을 지연 렌더링으로 미루기 때문에
/// 열거 시점에는 이것만 온다 — 곁다리로 치면 잘라낸 파일이 `Object`가 된다.
#[must_use]
pub fn is_files_format(fmt: &str) -> bool {
    matches!(
        fmt,
        "CF_HDROP"
            | "FileGroupDescriptor"
            | "FileGroupDescriptorW"
            | "Shell IDList Array"
            | "public.file-url"
            | "NSFilenamesPboardType"
            | "text/uri-list"
            // ★ Linux 파일 관리자의 **잘라내기/복사** 표현(08-29) — 첫 줄이 `cut`/`copy`고
            //   그 뒤가 uri-list다. 이 이름이 없으면 잘라낸 파일이 **벤더 표현으로 새어**
            //   `Object`가 된다(Windows에서 `Preferred DropEffect`를 곁다리로 거르는 것과
            //   같은 자리). Nautilus·Thunar·Nemo·Caja·PCManFM이 gnome 이름을 함께 쓴다.
            | "x-special/gnome-copied-files"
            | "x-special/KDE-copied-files"
            | "x-special/nautilus-clipboard"
            // ★ 다른 기기의 파일 약속(09-12 · DR-30) — 내용은 붙여넣을 때 받는다.
            | crate::remote_files::FORMAT
    )
}

/// HTML 표현인가. Windows는 `CF_HTML`이 아니라 **`HTML Format`** 이라는 이름으로 온다.
#[must_use]
pub fn is_html_format(fmt: &str) -> bool {
    matches!(fmt, "CF_HTML" | "HTML Format" | "public.html" | "text/html")
}

/// RTF 표현인가.
#[must_use]
pub fn is_rtf_format(fmt: &str) -> bool {
    matches!(
        fmt,
        "Rich Text Format"
            | "Rich Text Format Without Objects"
            | "public.rtf"
            | "text/rtf"
            | "application/rtf"
    )
}

/// 래스터 이미지 표현인가(메타파일은 **아니다** — 우리가 못 그린다).
#[must_use]
pub fn is_bitmap_format(fmt: &str) -> bool {
    matches!(
        fmt,
        "CF_DIB"
            | "CF_DIBV5"
            | "CF_BITMAP"
            | "PNG"
            | "public.png"
            | "public.tiff"
            | "image/png"
            | "image/bmp"
            | "image/tiff"
            | "image/jpeg"
            // ★ 08-27 실기 — PPT가 항상 함께 올리는 것들. 목록에 없어서 **벤더로 세어졌다**.
            //   `JFIF` = JPEG, `GIF`·SVG도 그냥 그림 인코딩이다.
            | "JFIF"
            | "JPEG"
            | "GIF"
            | "image/gif"
            | "image/svg+xml"
            | "image/webp"
            | "public.jpeg"
    )
}

/// ⚠️ **내용이 아니라 곁다리**인 표현 — 종류 판정에서 **없는 셈 친다**.
///
/// 이 목록이 비면 `CF_LOCALE` 하나 때문에 맨 텍스트가 서식 글로 분류된다.
/// 실기에서 새 이름을 만나면 여기 추가한다(→ **D-75**).
#[must_use]
pub fn is_metadata_format(fmt: &str) -> bool {
    matches!(
        fmt,
        "CF_LOCALE"
            | "Preferred DropEffect"
            | "InShellDragLoop"
            | "DragContext"
            | "DragImageBits"
            | "UsingDefaultDragImage"
            | "IsShowingLayered"
            | "DragSourceHelperFlags"
            | "Object Descriptor"
            | "Link Source"
            | "Link Source Descriptor"
            | "ObjectLink"
            | "OwnerLink"
            | "Ole Private Data"
            // ★ 08-27 `watch` 실기에서 만난 것들 — 이게 없으면 **맨 텍스트가 리치로** 분류됐다.
            | "DataObject"
            | "CanIncludeInClipboardHistory"
            | "CanUploadToCloudClipboard"
            | "ExcludeClipboardContentFromMonitorProcessing"
            // Chromium 계열(Chrome·Edge)이 **스스로 붙이는 내부 표식** — 내용이 아니다.
            // ⚠️ 브라우저 입력창에서 맨 텍스트를 복사하면 이것만 딸려 오므로,
            //    빼지 않으면 **평문이 "서식 있는 글"로** 분류된다.
            | "Chromium internal source URL"
            | "Chromium internal source RFH token"
            // 원격 데스크톱(rdpclip)·CopyQ가 붙이는 자기 표식 — 내용이 아니다(08-27 실기).
            | "Terminal Services Private Data"
            | "application/x-copyq-owner"
            | "msSourceUrl"
            | "com.apple.cocoa.pasteboard.source-app-id"
            // KDE(Dolphin)는 잘라내기 여부를 **별도 표식**으로 붙인다(값 `1`) — 내용이 아니다.
            // ⚠️ GNOME `x-special/gnome-copied-files`는 **경로를 담고 있어** 곁다리가 아니다
            //    — 그쪽은 [`is_files_format`]가 파일 표현으로 받는다(08-29).
            | "application/x-kde-cutselection"
            // ★ xdg-desktop-portal **파일 전송 세션 키**(GNOME Nautilus 실기 08-29 — 사용자 확인).
            //   39B짜리 휘발 토큰이라 이력에 보관할 값이 없고, 복사마다 달라 동일성 판정도 흐린다.
            //   경로는 `text/uri-list`·`gnome-copied-files`가 따로 담는다.
            | "application/vnd.portal.files"
            | "application/vnd.portal.filetransfer"
    )
}

/// ★ **브라우저 암호 관리자 페이지에서 온 복사인가**(D-79 · 옵트인 `sec.conceal_browser_pw`).
///
/// 08-27 실기: **Edge 암호 관리자는 민감 표식을 붙이지 않는다** — 표식 존중(FR-S-1)만으로는
/// 비밀번호가 평문으로 기록된다. 다행히 Chromium 계열은 복사 **출처 페이지 URL**을
/// `Chromium internal source URL` 표현에 담아 보낸다 — 그 내용이 내장 암호 관리자 페이지면
/// 민감으로 판정한다.
///
/// ⚠️ 이 목록은 브라우저 내부 URL이라 **버전에 따라 늙을 수 있다** — 실기에서 새 경로를
/// 만나면 추가한다(곁다리 목록과 같은 운영 방식 · D-75).
/// 기본 차단 접두 목록 — ★ **설정(`sec.conceal_urls`)의 기본값이 이걸 그대로 실은다**.
/// 사용자는 설정에서 자유로이 추가/삭제/수정한다(08-28 사용자 요청).
pub const PASSWORD_MANAGER_URL_PREFIXES: &[&str] = &[
    // ★ 08-28 실기(Edge 139대) — 실제 경로는 wallet이 아니라 settings/autofill이었다.
    //   복사 시 출처가 `edge://settings/autofill/passwords/details?domain=…`으로 온다.
    "edge://settings/autofill/passwords",
    "edge://wallet/",            // 다른 Edge 버전(Microsoft 암호 관리자 단독 페이지)
    "edge://settings/passwords", // Edge 구형 경로
    "chrome://password-manager/", // Chrome — 08-28 실기로 차단 확인
    "chrome://settings/passwords", // Chrome 구형 경로
    "brave://password-manager/", // Chromium 파생 — 같은 UI를 쓴다
    "vivaldi://password-manager/",
];

#[must_use]
pub fn is_password_manager_url(url: &str) -> bool {
    url_in_prefixes(url, PASSWORD_MANAGER_URL_PREFIXES.iter().copied())
}

/// URL이 접두 목록 중 하나로 시작하는가(대소문자·앞뒤 공백 무시).
///
/// [`is_password_manager_url`]의 일반형 — 설정에서 온 **사용자 목록**으로도 판정한다.
pub fn url_in_prefixes<'a>(url: &str, prefixes: impl IntoIterator<Item = &'a str>) -> bool {
    let u = url.trim().to_ascii_lowercase();
    prefixes.into_iter().any(|p| {
        let p = p.trim().to_ascii_lowercase();
        !p.is_empty() && u.starts_with(&p)
    })
}

/// 설정 문자열(`;` 구분) → 목록. 빈 조각은 버린다.
///
/// ★ 구분자가 `;`인 이유 — URL에 `,`는 나올 수 있어도 `;`는 사실상 없고,
/// 앱 이름에도 없다. 한 줄 편집에서 항목 경계가 눈에 보이는 문자다.
#[must_use]
pub fn parse_block_list(s: &str) -> Vec<String> {
    s.split(';')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect()
}

/// 앱 이름이 제외 목록에 있는가 — **대소문자 무시 완전 일치**(FR-S-2).
///
/// ⚠️ 부분 일치로 하면 `Edge`가 `EdgeUpdater`까지 잡는다 — 일치만 받는다.
#[must_use]
pub fn app_in_list(app: &str, list: &[String]) -> bool {
    let a = app.trim().to_lowercase();
    list.iter().any(|x| x.trim().to_lowercase() == a)
}

/// 메타파일(벡터 그림) — 보관은 하지만 ★ **우리가 그리지 못한다**([docs/27 §2-3]).
#[must_use]
pub fn is_metafile_format(fmt: &str) -> bool {
    matches!(
        fmt,
        "CF_ENHMETAFILE" | "CF_METAFILEPICT" | "com.adobe.pdf" | "application/pdf"
    )
}

/// 스프레드시트 **셀 범위** 복사의 표식 — Excel이 범위를 복사할 때만 올리는 표현들.
#[must_use]
pub fn is_cell_range_format(fmt: &str) -> bool {
    matches!(fmt, "Biff12" | "Biff8" | "Biff5" | "XML Spreadsheet")
}

/// 셀 범위의 그림을 받는 상한(10-04 사용자 확정 — "추천 구현") — 화면 몇 장 분량의 표까지.
/// 넘으면 글·서식만 받는다. Excel이 오류를 띄우는 정확한 경계는 문서화돼 있지 않아 보수적으로 잡았다.
pub const CELL_PICTURE_MAX_ROWS: u32 = 200;
/// 열 상한([`CELL_PICTURE_MAX_ROWS`]와 한 벌).
pub const CELL_PICTURE_MAX_COLS: u32 = 50;
/// 셀 수 상한(행 × 열).
pub const CELL_PICTURE_MAX_CELLS: u32 = 5_000;

/// ★ 셀 범위 그림 상한(행 · 열 · 셀) — 설정에서 바꿀 수 있다(10-04 사용자 — "설정으로 추가").
/// 기본 = [`CELL_PICTURE_MAX_ROWS`] · [`CELL_PICTURE_MAX_COLS`] · [`CELL_PICTURE_MAX_CELLS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellPictureLimits {
    /// 행 상한.
    pub rows: u32,
    /// 열 상한.
    pub cols: u32,
    /// 셀 수 상한(행 × 열).
    pub cells: u32,
}

impl Default for CellPictureLimits {
    fn default() -> Self {
        Self {
            rows: CELL_PICTURE_MAX_ROWS,
            cols: CELL_PICTURE_MAX_COLS,
            cells: CELL_PICTURE_MAX_CELLS,
        }
    }
}

static CELL_LIMIT_ROWS: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(CELL_PICTURE_MAX_ROWS);
static CELL_LIMIT_COLS: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(CELL_PICTURE_MAX_COLS);
static CELL_LIMIT_CELLS: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(CELL_PICTURE_MAX_CELLS);

/// ★ 항목 용량 상한 기본값(MB · T-81 · 10-17) — [docs/12 D-34](../../../docs/12-clipboard-formats.md) 초안 "항목 32MB"를
///   그대로 기본으로 둔다(실측 뒤 확정). 설정 `cap.max_item_mb` · 0 = 무제한.
pub const ITEM_CAP_DEFAULT_MB: u64 = 32;

static ITEM_CAP_BYTES: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(ITEM_CAP_DEFAULT_MB << 20);

/// 항목 용량 상한(바이트 · 0 = 무제한)을 바꾼다 — 호스트가 설정을 읽어 넘긴다. 감시 어댑터(Windows 2단 읽기)와
/// 셸([`select_reps`] 적용)이 같은 값을 본다.
pub fn set_item_cap_bytes(bytes: u64) {
    ITEM_CAP_BYTES.store(bytes, std::sync::atomic::Ordering::Relaxed);
}

/// 지금 적용 중인 항목 용량 상한(바이트 · 0 = 무제한).
#[must_use]
pub fn item_cap_bytes() -> u64 {
    ITEM_CAP_BYTES.load(std::sync::atomic::Ordering::Relaxed)
}

/// 셀 범위 그림 상한을 바꾼다 — 호스트가 설정(`cap.cell_pic_*`)을 읽어 넘긴다. 다음 복사부터 산다.
pub fn set_cell_picture_limits(l: CellPictureLimits) {
    use std::sync::atomic::Ordering::Relaxed;
    CELL_LIMIT_ROWS.store(l.rows, Relaxed);
    CELL_LIMIT_COLS.store(l.cols, Relaxed);
    CELL_LIMIT_CELLS.store(l.cells, Relaxed);
}

/// 지금 적용 중인 셀 범위 그림 상한.
#[must_use]
pub fn cell_picture_limits() -> CellPictureLimits {
    use std::sync::atomic::Ordering::Relaxed;
    CellPictureLimits {
        rows: CELL_LIMIT_ROWS.load(Relaxed),
        cols: CELL_LIMIT_COLS.load(Relaxed),
        cells: CELL_LIMIT_CELLS.load(Relaxed),
    }
}

/// ★ Excel `Link` 표현에서 **복사한 범위의 크기**(행 수 · 열 수)를 읽는다.
///
/// `Link`(DDE 연결 정보)는 `앱\0문서·시트\0범위\0\0` 꼴의 작은 글자열이고, 범위는 R1C1 표기다
/// (`R1C1:R14C13`). 주소일 뿐이라 **청해도 Excel이 아무것도 그리지 않는다** — 그림을 청하기
/// **전에** 범위를 알 수 있는 유일한 자리다.
///
/// | 범위 글자 | 뜻 | 결과 |
/// |---|---|---|
/// | `R1C1:R14C13` | 일반 범위 | `Some((14, 13))` |
/// | `R3C2` | 셀 하나 | `Some((1, 1))` |
/// | `C1` · `C1:C3` | **열 전체** | `None` |
/// | `R5` · `R5:R9` | **행 전체** | `None` |
/// | 그 밖(여러 구역 · 못 읽음) | — | `None` |
///
/// `None` = **크기를 모른다 = 그림을 청하지 않는다**(안전한 쪽). 행·열 글자는 Excel 언어에 따라
/// 다르므로(`R`/`C` · 독일어 `Z`/`S` · 프랑스어 `L`/`C`) 글자를 가리지 않고 **"글자 + 숫자" 토막 수**로 읽는다 —
/// 토막 둘 = 셀 주소, 하나 = 행 또는 열 전체.
#[must_use]
pub fn cell_range_dims(link: &[u8]) -> Option<(u32, u32)> {
    // 마지막 비어 있지 않은 NUL 구분 칸이 범위다(앞의 문서·시트 이름은 비ASCII일 수 있어 건드리지 않는다).
    let item = link.split(|b| *b == 0).filter(|f| !f.is_empty()).nth(2)?;
    let item = std::str::from_utf8(item).ok()?;
    // 셀 주소 하나 → (행, 열). 토막이 둘이 아니면 행·열 전체이거나 모르는 꼴.
    let cell = |s: &str| -> Option<(u32, u32)> {
        let mut nums = Vec::new();
        let mut rest = s;
        while !rest.is_empty() {
            let letters = rest.chars().take_while(char::is_ascii_alphabetic).count();
            let digits = rest[letters..]
                .chars()
                .take_while(char::is_ascii_digit)
                .count();
            if letters == 0 || digits == 0 {
                return None;
            }
            nums.push(rest[letters..letters + digits].parse::<u32>().ok()?);
            rest = &rest[letters + digits..];
        }
        (nums.len() == 2).then(|| (nums[0], nums[1]))
    };
    let (from, to) = item.split_once(':').unwrap_or((item, item));
    let ((r1, c1), (r2, c2)) = (cell(from)?, cell(to)?);
    Some((r1.abs_diff(r2) + 1, c1.abs_diff(c2) + 1))
}

/// ★ **이 표현은 원본 앱에 렌더링을 청하지 않는다** — 셀 범위 복사의 그림 표현(10-04 사용자 실기).
///
/// Excel은 지연 렌더링이라 **누가 달라고 할 때** 표현을 만든다. 행·열 전체를 복사한 뒤
/// 그림 표현(`CF_ENHMETAFILE`·`CF_DIB`…)을 청하면 Excel이 범위 전체를 그림으로 그리려다
/// **"그림이 너무 커서 잘립니다"** 대화상자를 사용자에게 띄운다 — 감시가 전부 읽는 한
/// 복사할 때마다 뜬다.
///
/// 그렇다고 그림을 전부 버리면 **"복사한 Excel 그대로의 그림"** 을 잃는다(10-04 사용자 —
/// 1차 수정이 과했다). 그래서 셀 범위일 때:
///
/// - **벡터 그림(`CF_ENHMETAFILE`) 하나만**, 그것도 `Link`로 읽은 범위가
///   **상한 이내의 일반 범위**일 때만 청한다([`cell_range_dims`] · [`CELL_PICTURE_MAX_CELLS`]).
/// - 비트맵(`CF_DIB` 등)은 **언제나** 청하지 않는다 — 범위가 조금만 커도 수백 MB라
///   보관 예산을 한 번에 밀어낸다. 미리보기·"이미지로 복사"는 벡터 그림으로 충분하다.
/// - 행·열 전체 · 상한 초과 · 범위를 못 읽음(`link` 없음) = 그림 없이 글·서식만.
///
/// `names` = 지금 클립보드에 있는 표현 이름 전부, `fmt` = 판정할 표현, `link` = `Link` 표현의 바이트.
#[must_use]
pub fn skip_render<S: AsRef<str>>(names: &[S], fmt: &str, link: Option<&[u8]>) -> bool {
    skip_render_with(names, fmt, link, cell_picture_limits())
}

/// [`skip_render`]의 본체 — 상한을 인자로 받는다(순수 · 테스트가 직접 본다).
#[must_use]
pub fn skip_render_with<S: AsRef<str>>(
    names: &[S],
    fmt: &str,
    link: Option<&[u8]>,
    limits: CellPictureLimits,
) -> bool {
    if !(is_bitmap_format(fmt) || is_metafile_format(fmt))
        || !names.iter().any(|n| is_cell_range_format(n.as_ref()))
    {
        return false;
    }
    if fmt != "CF_ENHMETAFILE" {
        return true;
    }
    !link.and_then(cell_range_dims).is_some_and(|(rows, cols)| {
        rows <= limits.rows && cols <= limits.cols && rows.saturating_mul(cols) <= limits.cells
    })
}

/// ★ **앱 고유 포맷인가** — 아는 표준도 곁다리도 아니면 벤더다([§2](#2--벤더-포맷을-목록으로-알아보지-않는다)).
#[must_use]
pub fn is_vendor_format(fmt: &str) -> bool {
    !fmt.is_empty()
        && !is_metadata_format(fmt)
        && !is_files_format(fmt)
        && !is_html_format(fmt)
        && !is_rtf_format(fmt)
        && !is_bitmap_format(fmt)
        && !is_metafile_format(fmt)
        && !is_plain_format(fmt)
}

// ─────────────────────────────────────────────── ⓪ 연속 변화 합치기 (D-80)

/// ★ **짧은 간격의 두 스냅숏이 "같은 복사의 두 장면"인가**(T-14g · [DR 색인 D-80]).
///
/// 08-27 실기에서 탐색기 복사 한 번이 **여러 항목**으로 잡혔다:
///
/// | 장면 | 무엇 |
/// |---|---|
/// | 동일 재게시 | 같은 내용을 seq만 올려 다시 게시 — 항목이 **쌍**으로 쌓인다 |
/// | 부분 → 완본 | 플러시 중간(표현 3개)을 읽은 직후 완본(16개)이 온다 |
///
/// 둘 다 **나중 것이 정본**이다. 이 함수가 `true`면 호출자는 이전 것을 버리고
/// 나중 것으로 바꾼다(시간 창은 호출자가 잰다 — 이 함수는 순수하게 내용만 본다).
///
/// ⚠️ **좁게 판정한다** — 같은 앱에서 온 **다른 내용**(연속 복사 자동화 등)을 합치면
/// 항목이 사라진다. 표현 집합이 같으면 **바이트까지 같아야** 하고, 다르면
/// **이전이 나중의 부분집합**일 때만(중간 장면) 합친다.
#[must_use]
pub fn coalesces(prev: &crate::ClipSnapshot, next: &crate::ClipSnapshot) -> bool {
    coalesces_parts(
        prev.source_app.as_deref(),
        &prev.reps,
        next.source_app.as_deref(),
        &next.reps,
    )
}

/// ★ 휘발 벤더 표현 — **세션 포인터라 복사마다 값이 다르다**. 동일성·연속 장면(coalesce)
/// 비교에서 제외한다(저장·재적재는 그대로 — 붙여넣기 충실도 불변).
///
/// 실측 근거: `ole.source.0x…`(08-29 mac) · `PowerPoint 12.0 Internal *` 3종(09-01
/// diff_dupes — 같은 글상자 재복사에서 이 8B짜리들만 달랐다 → ×가 매번 늘던 J6/K1).
#[must_use]
pub fn is_volatile_format(fmt: &str) -> bool {
    fmt.starts_with("ole.source.") || (fmt.starts_with("PowerPoint ") && fmt.contains(" Internal "))
}

/// [`coalesces`]의 부품형 — 스냅숏이 아니라 저장된 조각(이력 항목 등)으로도 판정한다.
#[must_use]
pub fn coalesces_parts(
    prev_app: Option<&str>,
    prev_reps: &[crate::RawRep],
    next_app: Option<&str>,
    next_reps: &[crate::RawRep],
) -> bool {
    if prev_app != next_app {
        return false;
    }
    // ★ 휘발 표현(세션 포인터)은 비교 전부에서 제외(09-01 — PPT 연타가 교체 대신
    //   승격(×증가)으로 새던 원인. 텍스트 연타와 같은 거동이 된다: 연타 = ×유지).
    let names = |reps: &[crate::RawRep]| -> std::collections::BTreeSet<String> {
        reps.iter()
            .filter(|r| !is_volatile_format(&r.format))
            .map(|r| r.format.clone())
            .collect()
    };
    let (p, n) = (names(prev_reps), names(next_reps));
    if p == n {
        // 동일 재게시 — 이름이 같으면 **내용까지** 같아야 한다(다른 텍스트 연속 복사 보호).
        fn sorted(reps: &[crate::RawRep]) -> Vec<(&str, &[u8])> {
            let mut v: Vec<(&str, &[u8])> = reps
                .iter()
                .filter(|r| !is_volatile_format(r.format.as_str()))
                .map(|r| (r.format.as_str(), r.data.as_slice()))
                .collect();
            v.sort();
            v
        }
        return sorted(prev_reps) == sorted(next_reps);
    }
    // 부분 → 완본 — 이전 표현이 전부 나중에도 있다(플러시 중간 장면).
    p.is_subset(&n)
}

/// ★ **스냅숏 한 줄 요약** — 종류 + 목록·메뉴에 보일 한 줄(트레이·이력 공용).
///
/// [`capture`]를 기본 정책으로 통과시키고 [`Preview::one_line`]을 돌려준다.
/// 이미지 치수는 [`crate::img::image_dimensions`]로 머리글만 읽는다(압축 해제 없음).
#[must_use]
pub fn summarize(snap: &crate::ClipSnapshot) -> (crate::ClipKind, String) {
    let plain = snap.plain_text();
    let names = snap.file_names();
    let thumb = thumbnail_source(&snap.reps).and_then(|i| {
        let r = &snap.reps[i];
        crate::img::image_dimensions(&r.format, &r.data).map(|(w, h)| ([0u8; 32], w, h))
    });
    let c = capture(
        &snap.reps,
        plain.as_deref(),
        thumb,
        None,
        &names,
        CapturePolicy::default(),
    );
    (c.kind, c.preview.one_line())
}

// ─────────────────────────────────────────────── ① 종류 판정

/// 표현 이름들로 항목 종류를 정한다 — ★ **순서가 규칙 전체**다([§1](#1-종류-판정)).
///
/// `ClipKind::Color`는 여기서 나오지 않는다 — 색은 **평문 내용**을 봐야 알고(`#RRGGBB`),
/// 이 함수는 이름만 본다. 색 판별은 호출자가 평문을 얻은 뒤에 한다.
#[must_use]
pub fn classify<S: AsRef<str>>(formats: &[S]) -> ClipKind {
    let f = |pred: fn(&str) -> bool| formats.iter().any(|s| pred(s.as_ref()));

    // ① 파일이 가장 먼저 — 탐색기 복사에도 이름이 담긴 평문이 따라온다.
    if f(is_files_format) {
        return ClipKind::Files;
    }
    // ② 서식 있는 **글**이 실제로 있다.
    if f(is_html_format) || f(is_rtf_format) {
        return ClipKind::RichText;
    }
    // ③ 벤더(앱 고유) — ★ **글이 딸려 있는지**로 갈린다.
    if f(is_vendor_format) {
        if f(is_plain_format) {
            // Excel 범위 · 글 있는 PPT 도형 — 글이 있으니 "서식 있는 글"이 맞다.
            return ClipKind::RichText;
        }
        // ★ 08-27 실기 정정 2차 — 글이 하나도 없는 앱 개체는 **`Object`** 다.
        //   `Image`라고 하면 *"붙여넣으면 편집 가능한 도형"* 이라는 사실이 가려지고,
        //   `RichText`라고 하면 글이 없는데 거짓말이 된다(PPT `Art::GVML ClipFormat`).
        return ClipKind::Object;
    }
    // ④ 그림 — 벤더가 없는 순수 래스터(스크린샷 도구 등).
    if f(is_bitmap_format) || f(is_metafile_format) {
        return ClipKind::Image;
    }
    ClipKind::Text
}

/// ★ **내용을 담은 표현이 하나라도 있는가** — 없으면 **항목이 아니다**.
///
/// ⚠️ 08-27 실기에서 Excel이 지연 렌더링으로 클립보드를 다시 채우는 순간에 읽혀
/// **표현 0개짜리 항목**이 만들어졌다. rdpclip의 `Terminal Services Private Data`처럼
/// **곁다리만 있는** 경우도 마찬가지다.
///
/// 목록에 빈 줄이 쌓이면 사용자는 **제품이 고장 났다고 읽는다**.
#[must_use]
pub fn has_content<R: RepInfo>(reps: &[R]) -> bool {
    reps.iter().any(|r| !is_metadata_format(r.format()))
}

/// [`classify`]와 같되 **평문 내용까지** 본다 — 색 코드 한 줄이면 [`ClipKind::Color`].
///
/// 색으로 보는 조건은 좁게 잡는다: `#RGB` · `#RRGGBB` · `#RRGGBBAA` **한 덩어리만** 있을 때.
/// ⚠️ 넓히면 `#hashtag`가 든 문장이 전부 색이 된다.
#[must_use]
pub fn classify_with_text<S: AsRef<str>>(formats: &[S], plain: Option<&str>) -> ClipKind {
    let kind = classify(formats);
    if kind == ClipKind::Text {
        if let Some(t) = plain {
            if looks_like_color(t) {
                return ClipKind::Color;
            }
        }
    }
    kind
}

/// `#RGB`/`#RRGGBB`/`#RRGGBBAA` **하나만** 있는 문자열인가.
#[must_use]
pub fn looks_like_color(text: &str) -> bool {
    let t = text.trim();
    let Some(hex) = t.strip_prefix('#') else {
        return false;
    };
    matches!(hex.len(), 3 | 6 | 8) && hex.bytes().all(|b| b.is_ascii_hexdigit())
}

// ─────────────────────────────────────────────── ①-2 평문 디코드

/// ★ 래스터 표현 없이 SVG만 오는 항목(PPT 글상자)의 텍스트 폴백(09-02 실기 · main_win에서 이관 —
/// 순위 선택 도입으로 SVG 마크업이 통째로 빠지자 크기·내용이 아예 안 보였다).
/// `<text>` 요소 안의 글만 모은다 — 내부 태그(tspan) 제거 · 기본 엔티티 해제.
pub fn svg_text(reps: &[crate::RawRep]) -> Option<String> {
    let r = reps.iter().find(|r| r.format.starts_with("image/svg"))?;
    let xml = std::str::from_utf8(&r.data).ok()?;
    let mut out = String::new();
    let mut rest = xml;
    while let Some(i) = rest.find("<text") {
        let after = &rest[i..];
        let Some(open_end) = after.find('>') else {
            break;
        };
        let Some(close) = after.find("</text") else {
            break;
        };
        if close > open_end {
            let mut in_tag = false;
            for ch in after[open_end + 1..close].chars() {
                match ch {
                    '<' => in_tag = true,
                    '>' => in_tag = false,
                    c if !in_tag => out.push(c),
                    _ => {}
                }
            }
            out.push(' ');
        }
        rest = &after[close + 6..];
    }
    let out = out
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&");
    let t = out.trim();
    (!t.is_empty()).then(|| t.to_string())
}

/// ★ **평문 표현의 바이트를 글자로 푼다** — 포맷마다 인코딩이 다르다.
///
/// ⚠️ **`CF_UNICODETEXT`는 UTF-16LE다.** UTF-8로 읽으면
///
/// | 입력 | UTF-8로 읽으면 |
/// |---|---|
/// | `cargo run` (ASCII) | `c a r g o   r u n` — **NUL이 공백처럼 끼어 조용히 망가진다** |
/// | `평문 한 줄` (한글) | 디코드 실패 → **통째로 사라진다** |
///
/// 둘 다 오류를 내지 않는다는 게 고약한 점이다(08-27 `watch` 실기에서 발견).
///
/// `CF_TEXT`·`CF_OEMTEXT`는 시스템 코드 페이지라 우리가 정확히 못 푼다 —
/// Windows가 텍스트가 있으면 `CF_UNICODETEXT`를 **자동 합성**하므로 그쪽을 먼저 본다.
#[must_use]
pub fn decode_plain(format: &str, data: &[u8]) -> Option<String> {
    if data.is_empty() {
        return None;
    }
    let text = if format == "CF_UNICODETEXT" {
        // UTF-16LE — 홀수 바이트가 남으면 버린다(잘린 데이터).
        let units: Vec<u16> = data
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&units)
    } else {
        String::from_utf8(data.to_vec()).ok()?
    };
    // 클립보드 문자열은 널 종단이 붙어 온다 — 남기면 화면에 네모가 뜬다.
    let trimmed = text.trim_end_matches('\0');
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

/// 평문 표현을 고르는 **우선순위** — 정확히 풀 수 있는 것이 먼저다.
///
/// ★ `CF_UNICODETEXT` > `public.utf8-plain-text`·`text/plain` > `CF_TEXT` > `CF_OEMTEXT`.
/// 코드 페이지에 묶인 `CF_TEXT`를 먼저 보면 한글이 깨진다.
#[must_use]
pub fn plain_rank(format: &str) -> Option<u8> {
    Some(match format {
        "CF_UNICODETEXT" => 0,
        "public.utf8-plain-text" | "text/plain" => 1,
        "CF_TEXT" => 2,
        "CF_OEMTEXT" => 3,
        f if is_plain_format(f) => 4,
        _ => return None,
    })
}

// ─────────────────────────────────────────────── ①-3 파일 경로 해석

/// `CF_HDROP`의 바이트를 경로 목록으로 푼다.
///
/// ## 구조
///
/// ```text
/// DROPFILES(20B)  ┌ 0  pFiles : u32  — 목록이 시작하는 오프셋
///                 │ 4  pt     : 8B   — 드롭 좌표(우리는 안 쓴다)
///                 │12  fNC    : u32
///                 └16  fWide  : u32  — ★ 0이 아니면 UTF-16LE
/// …목록: 널로 끊긴 문자열들 + 마지막에 널 하나 더(이중 널 종단)
/// ```
///
/// ⚠️ **`pFiles`를 20으로 가정하면 안 된다** — 구조체 뒤에 여백이 붙는 구현이 있다.
/// ⚠️ **`fWide`를 안 보면 ANSI 복사에서 글자가 깨진다**.
///
/// 잘린 데이터·이상한 오프셋에는 **빈 목록**을 준다(패닉 금지 — 클립보드는 남의 데이터다).
#[must_use]
pub fn parse_hdrop(data: &[u8]) -> Vec<String> {
    const HEADER: usize = 20;
    if data.len() < HEADER {
        return Vec::new();
    }
    let off = u32::from_le_bytes([data[0], data[1], data[2], data[3]]) as usize;
    let wide = u32::from_le_bytes([data[16], data[17], data[18], data[19]]) != 0;
    if off < HEADER || off > data.len() {
        return Vec::new();
    }
    let body = &data[off..];
    let mut out = Vec::new();
    if wide {
        let units: Vec<u16> = body
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        for part in units.split(|u| *u == 0) {
            if part.is_empty() {
                continue;
            }
            out.push(String::from_utf16_lossy(part));
        }
    } else {
        for part in body.split(|b| *b == 0) {
            if part.is_empty() {
                continue;
            }
            // ANSI 코드 페이지는 정확히 못 푼다 — ASCII 범위만 신뢰한다.
            if let Ok(t) = std::str::from_utf8(part) {
                out.push(t.to_string());
            }
        }
    }
    out
}

/// `text/uri-list`(X11·Wayland) → 경로. `file://` 만 받는다.
#[must_use]
pub fn parse_uri_list(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.strip_prefix("file://"))
        .map(percent_decode)
        .collect()
}

/// `%20` 같은 퍼센트 인코딩을 되돌린다(URI 경로 전용 · 실패하면 원문 유지).
fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            let hex = std::str::from_utf8(&b[i + 1..i + 3]).ok();
            if let Some(v) = hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| s.to_string())
}

/// 경로 → `file://` URI — [`parse_uri_list`]의 **역방향**(09-12 · 파일 경로 전파 수신측).
///
/// ★ POSIX 경로 전용이다(Linux·macOS 파일 표현을 만들 때만 쓴다). Windows는
/// `CF_HDROP`(UTF-16 경로 그대로)이라 URI를 거치지 않는다 — 드라이브 문자·역슬래시를
/// URI로 옮기는 규칙은 여기 없다.
///
/// 비예약 문자(RFC 3986 `unreserved`) + `/`만 그대로 두고 나머지는 `%XX`로 —
/// 공백·한글·`#`·`%`가 든 이름이 목록에서 잘리지 않게 한다.
#[must_use]
pub fn file_uri(path: &str) -> String {
    let mut out = String::from("file://");
    for b in path.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                out.push(*b as char);
            }
            _ => {
                out.push('%');
                out.push(
                    char::from_digit(u32::from(b >> 4), 16)
                        .unwrap_or('0')
                        .to_ascii_uppercase(),
                );
                out.push(
                    char::from_digit(u32::from(b & 0xF), 16)
                        .unwrap_or('0')
                        .to_ascii_uppercase(),
                );
            }
        }
    }
    out
}

/// macOS `NSFilenamesPboardType`(경로 배열 plist) → 경로.
///
/// ⚠️ **XML plist만 읽는다** — 우리가 만들어 게시하는 모양이 XML이다(09-12 전파 수신측).
/// 이진 plist(`bplist00`)는 **빈 목록**을 돌려준다: 반쯤 해석해 경로를 지어내느니
/// 없다고 하는 편이 맞다(DR-31 "있는 척 금지"). Finder는 이 타입 대신
/// `public.file-url`을 내놓으므로 실사용 캡처 경로에는 영향이 없다.
#[must_use]
pub fn parse_plist_paths(data: &[u8]) -> Vec<String> {
    let Ok(text) = std::str::from_utf8(data) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("<string>") {
        rest = &rest[i + "<string>".len()..];
        let Some(j) = rest.find("</string>") else {
            break;
        };
        let raw = &rest[..j];
        rest = &rest[j + "</string>".len()..];
        out.push(
            raw.replace("&lt;", "<")
                .replace("&gt;", ">")
                .replace("&quot;", "\"")
                .replace("&apos;", "'")
                .replace("&amp;", "&"),
        );
    }
    out
}

/// 표현 묶음 → **파일 경로 목록**(파일 표현이 없으면 빈 목록).
///
/// [`crate::ClipSnapshot::file_paths`]의 본체 — 전파 송신([`나가는 페이로드`])처럼
/// 스냅숏이 아니라 표현만 든 자리에서도 같은 판정을 쓰려고 여기 둔다(09-12).
///
/// ⚠️ **같은 경로를 두 번 담지 않는다** — GNOME은 `text/uri-list`와
/// `x-special/gnome-copied-files`를 함께 내놓아 그대로 두면 파일 하나가 둘로 보인다(08-29).
///
/// [`나가는 페이로드`]: ../../../docs/08-clipboard-propagation.md
#[must_use]
pub fn paths_of(reps: &[crate::RawRep]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for r in reps {
        let found = match r.format.as_str() {
            "CF_HDROP" => parse_hdrop(&r.data),
            "NSFilenamesPboardType" => parse_plist_paths(&r.data),
            crate::remote_files::FORMAT => crate::remote_files::RemoteFiles::decode(&r.data)
                .map(|m| m.paths())
                .unwrap_or_default(),
            "text/uri-list"
            | "public.file-url"
            | "x-special/gnome-copied-files"
            | "x-special/KDE-copied-files"
            | "x-special/nautilus-clipboard" => std::str::from_utf8(&r.data)
                .map(parse_uri_list)
                .unwrap_or_default(),
            _ => continue,
        };
        for p in found {
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out
}

/// Nautilus 레거시 표식 — 평문 **내용**의 첫 줄에 오는 이름(형식 이름이 아니다).
const NAUTILUS_TEXT_MARK: &str = "x-special/nautilus-clipboard";

/// ★ 평문에 실려 온 **Nautilus 레거시 파일 표식**을 파일 표현으로 올린다(T-55 · 10-04).
///
/// Nautilus 3.x 계열과 VMware Tools 클립보드 다리(`vmtoolsd -n vmusr`)는 파일 복사를
/// `text/plain` **내용**에 싣는다:
///
/// ```text
/// x-special/nautilus-clipboard
/// copy
/// file:///home/u/a.txt
/// ```
///
/// 형식 이름만 보면 글이라, 그대로 두면 이 생 문자열이 글 항목으로 남고 상대 기기에도 글로 간다.
/// 첫 줄이 표식이고 `file://` 줄이 하나라도 있으면 그 평문 표현을
/// `x-special/gnome-copied-files`(동사 줄 + URI) + `text/uri-list`로 **바꿔 놓는다** —
/// 이후 판정·전파·붙여넣기는 파일 관리자 복사와 같은 길을 탄다. 바꿨으면 `true`.
pub fn promote_nautilus_text(reps: &mut Vec<crate::RawRep>) -> bool {
    let Some(i) = reps.iter().position(|r| {
        plain_rank(&r.format).is_some()
            && std::str::from_utf8(&r.data).is_ok_and(|t| {
                let mut lines = t.lines();
                lines.next().map(str::trim) == Some(NAUTILUS_TEXT_MARK)
                    && !parse_uri_list(t).is_empty()
            })
    }) else {
        return false;
    };
    let text = String::from_utf8_lossy(&reps[i].data).into_owned();
    let body: Vec<&str> = text
        .lines()
        .skip(1)
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let uris: Vec<&str> = body
        .iter()
        .copied()
        .filter(|l| l.starts_with("file://"))
        .collect();
    // 동사 줄이 없는 변종은 복사로 본다(파일을 옮기는 쪽으로 지어내지 않는다).
    let verb = if body.first() == Some(&"cut") {
        "cut"
    } else {
        "copy"
    };
    let copied = format!("{verb}\n{}", uris.join("\n"));
    // 다른 평문 별칭(같은 생 문자열)은 걷어낸다 — 남기면 붙여넣기에서 글이 이긴다.
    reps.retain(|r| plain_rank(&r.format).is_none());
    reps.push(crate::RawRep {
        format: "x-special/gnome-copied-files".into(),
        data: copied.into_bytes(),
    });
    reps.push(crate::RawRep {
        format: "text/uri-list".into(),
        data: format!("{}\r\n", uris.join("\r\n")).into_bytes(),
    });
    true
}

/// ★ **잘라내기**인가(T-53 · 10-04) — Linux 파일 관리자 표현의 첫 줄 동사가 `cut`.
///
/// 잘라내기는 붙여넣는 순간 원본이 **옮겨진다** — 다른 기기로 보내면 그쪽에서는 경로만 남고
/// 원본은 사라질 수 있다. Windows 탐색기는 잘라내기에 `CF_HDROP`을 주지 않아 저절로 안 가므로,
/// Linux도 같은 결로 **전파하지 않는다**(이 PC 이력에는 남는다). mac은 잘라내기 개념이 없다.
#[must_use]
pub fn is_file_cut(reps: &[crate::RawRep]) -> bool {
    reps.iter().any(|r| {
        matches!(
            r.format.as_str(),
            "x-special/gnome-copied-files"
                | "x-special/KDE-copied-files"
                | "x-special/nautilus-clipboard"
        ) && std::str::from_utf8(&r.data)
            .is_ok_and(|t| t.lines().next().map(str::trim) == Some("cut"))
    })
}

/// 경로에서 **이름만** 뽑는다 — 목록에 전체 경로를 띄우면 길고 사생활이다.
#[must_use]
pub fn base_name(path: &str) -> &str {
    path.trim_end_matches(['/', '\\'])
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(path)
}

/// ★ NFD 첫가끝 자모를 **음절로 조합**한다(한글 한정 NFC — 08-29 실기).
///
/// macOS는 파일명을 NFD(분해형)로 준다 — `한글.pdf`가 `한글.pdf`(자모 6개)로
/// 온다. 우리 래스터라이저는 자모 결합(shaping)을 하지 않으므로 **그대로 그리면
/// 자모가 낱낱이 보인다**(사용자 실기 — 터미널도 동일). 검색도 NFC 입력(IME)과
/// 안 맞는다. → 표시용 이름은 여기서 조합한다.
///
/// 유니코드 표준 조합(L·V·T → `0xAC00 + L×588 + V×28 + T`)만 쓴다 — 현대 한글 전부.
/// 범위 밖(옛한글·라틴 결합 부호)은 **그대로 둔다**(지어내지 않는다).
/// NFC 입력(Windows 경로 등)은 조합할 자모가 없어 그대로 나온다 — 멱등.
///
/// ⚠️ beep `hangul.rs`와 다른 물건이다 — 그쪽은 **호환 자모(ㄱㅏ) IME 조합기**(키 입력),
/// 여기는 **첫가끝 자모(NFD) 정규화**(파일명 표시). 층도 다르다(UI vs core).
#[must_use]
pub fn compose_hangul_nfd(s: &str) -> String {
    // 첫가끝 자모 범위 — L(초성 19) · V(중성 21) · T(종성 27).
    const L0: u32 = 0x1100;
    const V0: u32 = 0x1161;
    const T0: u32 = 0x11A8;
    let is_l = |c: char| ('\u{1100}'..='\u{1112}').contains(&c);
    let is_v = |c: char| ('\u{1161}'..='\u{1175}').contains(&c);
    let is_t = |c: char| ('\u{11A8}'..='\u{11C2}').contains(&c);

    let mut out = String::with_capacity(s.len());
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if is_l(c) {
            if let Some(&v) = it.peek() {
                if is_v(v) {
                    it.next();
                    let mut syl = 0xAC00 + (c as u32 - L0) * 588 + (v as u32 - V0) * 28;
                    if let Some(&t) = it.peek() {
                        if is_t(t) {
                            it.next();
                            syl += t as u32 - T0 + 1;
                        }
                    }
                    // 범위 계산상 항상 유효한 음절(AC00..D7A3)이다.
                    out.push(char::from_u32(syl).unwrap_or(c));
                    continue;
                }
            }
        }
        out.push(c);
    }
    out
}

// ─────────────────────────────────────────────── ② 대표·썸네일 원본

/// 붙여넣기 사다리 꼭대기 — **벤더 > HTML > RTF > 비트맵 > 파일 > 평문**.
///
/// ★ 이 값은 *"원본 붙여넣기에서 이걸 쓴다"* 는 뜻이 **아니다**. 원본은 표현을
/// 전부 올린다([docs/26 §4-5](../../../docs/26-file-content-sharing.md) P-2).
/// 여기는 **용량 상한에서 무엇을 끝까지 지킬지**의 순위다.
#[must_use]
pub fn primary_index<R: RepInfo>(reps: &[R]) -> Option<usize> {
    let rank = |fmt: &str| -> u8 {
        if is_vendor_format(fmt) {
            0
        } else if is_html_format(fmt) {
            1
        } else if is_rtf_format(fmt) {
            2
        } else if is_bitmap_format(fmt) {
            3
        } else if is_files_format(fmt) {
            4
        } else if is_plain_format(fmt) {
            5
        } else {
            6
        }
    };
    reps.iter()
        .enumerate()
        .filter(|(_, r)| !is_metadata_format(r.format()))
        .min_by_key(|(i, r)| (rank(r.format()), *i))
        .map(|(i, _)| i)
}

/// 썸네일을 뽑을 표현 — ★ **PNG > `CF_DIBV5` > `CF_DIB` > 그 외 래스터**.
///
/// ⚠️ **`CF_DIB`는 알파를 잃는 일이 잦다** — 32bpp `BITMAPINFOHEADER`의 상위 바이트를
/// 앱마다 다르게 다룬다. PNG가 있으면 PNG가 정본인 이유다([docs/27 §4-1]).
///
/// ★ **PPT 도형 미리보기가 공짜인 지점이기도 하다** — GVML은 못 읽지만
/// Office가 같은 클립보드에 비트맵을 함께 넣어 준다.
#[must_use]
pub fn thumbnail_source<R: RepInfo>(reps: &[R]) -> Option<usize> {
    thumbnail_sources(reps).into_iter().next()
}

/// ★ 섬네일 후보 **전부**(순위순 · 09-02 실기) — 1순위 하나만 쓰면 PPT처럼
/// PNG 디코드가 실패할 때 DIB·EMF가 있어도 버리게 된다(thumb=- 실측).
#[must_use]
pub fn thumbnail_sources<R: RepInfo>(reps: &[R]) -> Vec<usize> {
    let rank = |fmt: &str| -> Option<u8> {
        match fmt {
            "PNG" | "public.png" | "image/png" => Some(0),
            "CF_DIBV5" => Some(1),
            "CF_DIB" | "image/bmp" => Some(2),
            // ★ CF_BITMAP은 항상 빈 핸들(바이트 없음) — 골라봐야 디코드 불가라 제외
            //   (09-02 — PPT에서 이게 EMF를 가려 글상자 렌더가 죽었다).
            "CF_BITMAP" => None,
            _ if is_bitmap_format(fmt) => Some(3), // TIFF·JPEG — 디코더가 없을 수 있다
            // ★ EMF = 최후순 재료 — 래스터가 아예 없을 때(GDI 래스터화 · Windows).
            "CF_ENHMETAFILE" => Some(4),
            _ => None,
        }
    };
    let mut all: Vec<(u8, usize)> = reps
        .iter()
        .enumerate()
        .filter_map(|(i, r)| rank(r.format()).map(|k| (k, i)))
        .collect();
    all.sort_unstable();
    all.into_iter().map(|(_, i)| i).collect()
}

// ─────────────────────────────────────────────── ③ 용량 상한

/// [`select_reps`] 결과.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RepSelection {
    /// 남길 표현 인덱스(원래 순서 유지).
    pub keep: Vec<usize>,
    /// 버릴 표현 인덱스(원래 순서 유지).
    pub dropped: Vec<usize>,
    /// 버린 바이트 합 — ★ **0이 아니면 항목에 표시한다**(C-3).
    pub dropped_bytes: u64,
    /// ⚠️ **필수 세트만으로도 상한을 넘었다** — 더 버릴 수 없어 그대로 둔 상태.
    pub over_budget: bool,
}

/// 용량 상한을 적용해 남길 표현을 고른다([docs/27 §7](../../../docs/27-capture-cases.md)).
///
/// | # | 규칙 |
/// |:--:|---|
/// | **C-1** | ★ **필수 세트는 항상 남긴다** — 대표 1 · HTML · RTF · 평문 · 썸네일용 1 · 파일 목록 |
/// | **C-2** | 상한을 넘으면 **필수가 아닌 것부터, 큰 것부터** 버린다 |
/// | **C-3** | 버린 양을 돌려준다 — ★ **조용히 버리면 한 달 뒤 붙여넣기가 이상해지고 이유를 알 수 없다** |
///
/// 곁다리(메타데이터)는 필수가 아니지만 **작아서 대개 살아남는다** — 굳이 먼저 버리지 않는다.
/// `limit_bytes == 0` = 상한 없음.
#[must_use]
pub fn select_reps<R: RepInfo>(reps: &[R], limit_bytes: u64) -> RepSelection {
    let total: u64 = reps.iter().map(RepInfo::bytes).sum();
    if limit_bytes == 0 || total <= limit_bytes {
        return RepSelection {
            keep: (0..reps.len()).collect(),
            dropped: Vec::new(),
            dropped_bytes: 0,
            over_budget: false,
        };
    }

    // C-1 — 필수 세트.
    let mut essential = vec![false; reps.len()];
    for i in primary_index(reps)
        .into_iter()
        .chain(thumbnail_source(reps))
    {
        essential[i] = true;
    }
    for (i, r) in reps.iter().enumerate() {
        if is_html_format(r.format())
            || is_rtf_format(r.format())
            || is_plain_format(r.format())
            || is_files_format(r.format())
        {
            essential[i] = true;
        }
    }

    // C-2 — 필수가 아닌 것을 **큰 것부터** 버린다(같으면 뒤쪽부터 — 결과가 결정적이도록).
    let mut candidates: Vec<usize> = (0..reps.len()).filter(|i| !essential[*i]).collect();
    candidates.sort_by_key(|i| (std::cmp::Reverse(reps[*i].bytes()), std::cmp::Reverse(*i)));

    let mut drop = vec![false; reps.len()];
    let mut cur = total;
    let mut dropped_bytes = 0;
    for i in candidates {
        if cur <= limit_bytes {
            break;
        }
        drop[i] = true;
        cur -= reps[i].bytes();
        dropped_bytes += reps[i].bytes();
    }

    RepSelection {
        keep: (0..reps.len()).filter(|i| !drop[*i]).collect(),
        dropped: (0..reps.len()).filter(|i| drop[*i]).collect(),
        dropped_bytes,
        // ⚠️ 필수만 남기고도 넘으면 그대로 둔다 — 필수를 버리면 붙여넣기가 망가진다.
        over_budget: cur > limit_bytes,
    }
}

// ─────────────────────────────────────────────── 미리보기

/// 미리보기를 만들지 못한 이유 — ★ **빈 상자만 두고 넘어가지 않는다**([DR-31]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PreviewMissing {
    /// 그릴 수 있는 표현이 없다(메타파일만 있는 경우 등).
    NoRenderableRep,
    /// 디코더가 없는 이미지 포맷(v1은 PNG·BMP·DIB만) — 포맷 이름을 함께 남긴다.
    NoDecoder(&'static str),
    /// ★ 그릴 수 있는 래스터는 있는데 **축소본이 아직 안 만들어졌다**(T-14c 이전).
    ///
    /// `TooLarge`나 `NoDecoder`로 뭉뚱그리면 **원인을 잘못 짚게 된다** —
    /// 사용자는 파일이 너무 크거나 포맷을 못 읽는 줄 안다.
    ThumbMissing,
    /// 미리보기를 만들기엔 너무 크다.
    TooLarge,
}

impl PreviewMissing {
    /// 사용자에게 보일 짧은 사유(목록 배지).
    #[must_use]
    pub fn reason(self) -> &'static str {
        match self {
            PreviewMissing::NoRenderableRep => "미리보기 없음",
            PreviewMissing::NoDecoder(f) => f,
            PreviewMissing::ThumbMissing => "미리보기 준비 중",
            PreviewMissing::TooLarge => "미리보기 없음(용량)",
        }
    }
}

/// ★ **목록이 읽는 유일한 것**([docs/27 §6](../../../docs/27-capture-cases.md)).
///
/// 표현과 **따로** 두는 이유 세 가지:
///
/// 1. **속도** — 스크롤마다 3MB DIB를 디코드할 수 없다([docs/00 §2] 검색 ≤16ms)
/// 2. ★ **보안 경계가 한 지점에 모인다** — HTML 정제(스크립트·외부 참조 제거)를
///    **캡처 때 한 번**만 한다. 렌더 때마다 하면 언젠가 빠뜨린다
/// 3. **동기화가 싸진다** — 다른 기기엔 미리보기만 먼저 보낸다
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Preview {
    /// 잘라 둔 평문.
    Text(String),
    /// ★ **캡처 때 한 번 정제된** HTML 부분집합.
    Rich(String),
    /// 축소본 blob + 원본 크기.
    Thumb {
        /// 축소본 내용 주소.
        blob_id: [u8; 32],
        /// 원본 가로.
        w: u32,
        /// 원본 세로.
        h: u32,
    },
    /// 파일 이름 목록(경로 전체는 표현에 있다).
    Files(Vec<String>),
    /// 만들지 못했다 — ★ **왜인지를 함께 남긴다**.
    None(PreviewMissing),
}

impl Preview {
    /// 한 줄 보기에 쓸 평문 — 어떤 종류든 **무엇이든 준다**(빈 줄을 그리지 않는다).
    #[must_use]
    pub fn one_line(&self) -> String {
        match self {
            Preview::Text(t) | Preview::Rich(t) => t
                .lines()
                .find(|l| !l.trim().is_empty())
                .unwrap_or("")
                .into(),
            Preview::Thumb { w, h, .. } => format!("[이미지] {w}×{h}"),
            Preview::Files(names) => match names.split_first() {
                None => "[파일]".into(),
                Some((first, [])) => first.clone(),
                Some((first, rest)) => format!("{first} 외 {}개", rest.len()),
            },
            Preview::None(why) => why.reason().into(),
        }
    }
}

/// 평문을 목록용으로 자른다 — **문자 경계에서** 자르고 줄바꿈은 공백으로 접는다.
///
/// ⚠️ 바이트로 자르면 한글이 깨진다.
#[must_use]
pub fn clip_text(text: &str, max_chars: usize) -> String {
    let folded: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let trimmed = folded.trim();
    if trimmed.chars().count() <= max_chars {
        return trimmed.to_string();
    }
    let head: String = trimmed.chars().take(max_chars).collect();
    format!("{}…", head.trim_end())
}

// ─────────────────────────────────────────────── 파이프라인 조립

/// 만들어 둔 축소본 — `(내용 주소, 원본 가로, 원본 세로)`.
///
/// ★ 축소는 **디코더를 가진 층**이 한다 — 이 모듈은 순수해서 픽셀을 못 만진다.
pub type ThumbInfo = ([u8; 32], u32, u32);

/// 캡처 정책 — 호스트(설정)가 준다.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CapturePolicy {
    /// 항목 하나가 차지할 수 있는 바이트 상한(0 = 무제한).
    pub max_item_bytes: u64,
    /// 목록 미리보기에 남길 글자 수.
    pub preview_chars: usize,
}

impl Default for CapturePolicy {
    /// 항목 32MB · 미리보기 200자 — [docs/14 §3-3](../../../docs/14-settings-registry.md) `cap.max_item_mb`.
    fn default() -> Self {
        Self {
            max_item_bytes: 32 * 1024 * 1024,
            preview_chars: 200,
        }
    }
}

/// 캡처가 만들어 낸 것 — 판정 결과 + **버려진 것에 대한 사실**.
///
/// ★ 표현을 **복제하지 않고 인덱스**로 돌려준다 — 원본은 호출자가 들고 있고,
/// 20MB짜리를 판정 한 번에 한 벌 더 만들 이유가 없다.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Captured {
    /// 종류.
    pub kind: ClipKind,
    /// 남길 표현의 **입력 인덱스**(원래 순서).
    pub keep: Vec<usize>,
    /// 목록이 읽는 것.
    pub preview: Preview,
    /// ★ 용량 때문에 버린 바이트 — **0이 아니면 항목에 표시한다**(C-3).
    pub dropped_bytes: u64,
    /// ⚠️ 필수 세트만으로도 상한을 넘었다.
    pub over_budget: bool,
}

/// ★ **클립보드 한 벌 → 항목 하나**([docs/27](../../../docs/27-capture-cases.md) 전체 규칙의 조립 지점).
///
/// `plain`은 평문 표현의 **내용**이다(있으면). 이 함수는 blob을 열지 못하므로
/// 호출자가 읽어서 넘긴다 — 그래야 여기가 순수 함수로 남는다.
/// `thumb`은 썸네일을 실제로 만들 수 있었을 때 그 결과다(디코더가 없으면 `None`).
///
/// ⚠️ **민감 표식(`concealed`)은 여기서 보지 않는다** — 저장 여부는 이 함수보다 **앞**에서
/// 결정된다([`crate::ports::ClipSnapshot`] · FR-S-1 fail-closed). 여기까지 왔다면 이미 통과한 것이다.
#[must_use]
pub fn capture<R: RepInfo>(
    reps: &[R],
    plain: Option<&str>,
    thumb: Option<ThumbInfo>,
    rich_html: Option<&str>,
    file_names: &[String],
    policy: CapturePolicy,
) -> Captured {
    let formats: Vec<&str> = reps.iter().map(RepInfo::format).collect();
    let kind = classify_with_text(&formats, plain);

    let sel = select_reps(reps, policy.max_item_bytes);
    // 남긴 것들의 **이름만** 미리보기 판정에 넘긴다(썸네일 원본 고르기).
    let kept_names: Vec<KeptName> = sel
        .keep
        .iter()
        .map(|i| KeptName(reps[*i].format().to_string()))
        .collect();

    let preview = build_preview(
        kind,
        plain,
        thumb,
        rich_html,
        file_names,
        &kept_names,
        policy,
    );

    Captured {
        kind,
        keep: sel.keep,
        preview,
        dropped_bytes: sel.dropped_bytes,
        over_budget: sel.over_budget,
    }
}

/// 미리보기 판정에만 쓰는 가벼운 이름 상자(크기는 필요 없다).
struct KeptName(String);

impl RepInfo for KeptName {
    fn format(&self) -> &str {
        &self.0
    }
    fn bytes(&self) -> u64 {
        0
    }
}

/// 종류에 맞는 미리보기를 고른다 — ★ **못 만들면 이유를 남긴다**.
fn build_preview<R: RepInfo>(
    kind: ClipKind,
    plain: Option<&str>,
    thumb: Option<ThumbInfo>,
    rich_html: Option<&str>,
    file_names: &[String],
    kept: &[R],
    policy: CapturePolicy,
) -> Preview {
    match kind {
        ClipKind::Files => {
            if file_names.is_empty() {
                Preview::None(PreviewMissing::NoRenderableRep)
            } else {
                Preview::Files(file_names.to_vec())
            }
        }
        // 개체는 그림처럼 보여 준다 — 함께 온 비트맵이 곧 미리보기다.
        ClipKind::Image | ClipKind::Object => image_preview(thumb, kept),
        // 리치는 정제된 HTML이 있으면 그걸, 없으면 평문으로 **강등**한다.
        // ★ 도형처럼 글자가 없는 리치는 썸네일이 미리보기다.
        ClipKind::RichText => match (rich_html, plain) {
            (Some(h), _) if !h.trim().is_empty() => {
                Preview::Rich(clip_text(h, policy.preview_chars))
            }
            (_, Some(t)) if !t.trim().is_empty() => {
                Preview::Text(clip_text(t, policy.preview_chars))
            }
            _ => image_preview(thumb, kept),
        },
        ClipKind::Text | ClipKind::Color => match plain {
            Some(t) if !t.trim().is_empty() => Preview::Text(clip_text(t, policy.preview_chars)),
            _ => Preview::None(PreviewMissing::NoRenderableRep),
        },
    }
}

/// 썸네일이 있으면 그것, 없으면 **왜 없는지**.
fn image_preview<R: RepInfo>(thumb: Option<ThumbInfo>, kept: &[R]) -> Preview {
    if let Some((blob_id, w, h)) = thumb {
        return Preview::Thumb { blob_id, w, h };
    }
    // 래스터는 있는데 썸네일이 없다 = 디코더가 없다. 어느 포맷인지 밝힌다.
    match thumbnail_source(kept).map(|i| kept[i].format()) {
        Some("image/jpeg") => Preview::None(PreviewMissing::NoDecoder("JPEG")),
        Some("public.tiff" | "image/tiff") => Preview::None(PreviewMissing::NoDecoder("TIFF")),
        Some(_) => Preview::None(PreviewMissing::ThumbMissing),
        None => Preview::None(PreviewMissing::NoRenderableRep),
    }
}

/// 원격 데스크톱의 클립보드 중계 프로그램인가(12-26) — 출처 앱 이름으로 본다.
///
/// Windows = `rdpclip`(접속을 받는 쪽) · `mstsc`/`msrdc`(접속하는 쪽) · macOS = "Windows App"(옛 이름
/// "Microsoft Remote Desktop"). 이들이 올린 내용은 **청할 때마다 원격 채널로 건너온다** — 그림은 무압축으로.
#[must_use]
pub fn is_remote_desktop_app(name: &str) -> bool {
    ["rdpclip", "mstsc", "msrdc"]
        .iter()
        .any(|n| name.eq_ignore_ascii_case(n))
        || matches!(name, "Windows App" | "Microsoft Remote Desktop")
}

/// `names[idx]`가 **앞에 이미 있는 그림과 같은 그림의 다른 포장**인가(12-26) — 그렇다면 읽지 않는다.
///
/// - `CF_DIBV5`: `CF_DIB`가 있으면 건너뛴다 — 둘 다 무압축 비트맵이고 앱이 하나만 올려도 OS가 나머지를
///   지어낸다. **순서와 무관하게 `CF_DIB`를 남긴다**: 이력의 동일성 판정이 `CF_DIBV5`를 OS 합성으로 보고
///   비교에서 빼므로([`crate::history`]), V5만 남기면 서로 다른 그림이 같은 내용으로 판정된다(12-26 재현).
///   V5에만 있는 알파는 잃는다(알파를 쓰는 앱은 대개 PNG도 올린다).
/// - `public.tiff`: 같은 항목에 `public.png`가 있으면 건너뛴다(mac 화면 캡처·원격 데스크톱은 둘 다 올린다).
///
/// 종전에는 전부 읽었다 — 원격 데스크톱 클립보드에서는 형식 하나가 곧 그림 한 장의 무압축 전송이라
/// 화면 캡처 한 번에 같은 그림이 두세 번 건너왔다(2048×1240 = 한 번에 10MB · 4K = 33MB).
#[must_use]
pub fn redundant_image(names: &[&str], idx: usize) -> bool {
    let Some(&name) = names.get(idx) else {
        return false;
    };
    match name {
        "CF_DIBV5" => names.contains(&"CF_DIB"),
        "public.tiff" => names.contains(&"public.png"),
        _ => false,
    }
}

/// 글·파일 없이 **그림만** 든 표현 목록인가(12-26 · 이름만 본다 — 내용을 읽기 전에 판정하는 용도).
#[must_use]
pub fn image_only(names: &[&str]) -> bool {
    let is_img = |n: &str| {
        matches!(
            n,
            "CF_DIB"
                | "CF_DIBV5"
                | "CF_BITMAP"
                | "PNG"
                | "public.png"
                | "public.tiff"
                | "image/png"
                | "image/bmp"
        )
    };
    let is_other = |n: &str| {
        crate::is_plain_format(n)
            || matches!(
                n,
                "CF_HDROP" | "HTML Format" | "Rich Text Format" | "public.html" | "public.rtf"
            )
            || n == "public.file-url"
    };
    names.iter().any(|n| is_img(n)) && !names.iter().any(|n| is_other(n))
}

#[cfg(test)]
mod rdp_tests {
    use super::*;

    #[test]
    fn remote_desktop_apps_by_name() {
        for n in ["rdpclip", "RDPCLIP", "mstsc", "Windows App"] {
            assert!(is_remote_desktop_app(n), "{n}");
        }
        for n in ["Greenshot", "explorer", "Windows Terminal"] {
            assert!(!is_remote_desktop_app(n), "{n}");
        }
    }

    /// 무압축 두 종류는 **`CF_DIB`만** 읽는다 — 어느 쪽이 먼저든(이력 동일성 판정의 재료가 DIB다).
    #[test]
    fn dibv5_is_redundant_beside_dib_in_any_order() {
        let a = ["PNG", "CF_DIB", "CF_BITMAP", "CF_DIBV5"];
        assert!(!redundant_image(&a, 0));
        assert!(!redundant_image(&a, 1));
        assert!(!redundant_image(&a, 2));
        assert!(redundant_image(&a, 3));
        let b = ["CF_DIBV5", "CF_DIB"];
        assert!(redundant_image(&b, 0));
        assert!(!redundant_image(&b, 1), "DIB는 언제나 읽는다");
        assert!(!redundant_image(&["CF_DIBV5"], 0), "하나뿐이면 읽는다");
        assert!(!redundant_image(&["CF_DIB"], 0));
    }

    #[test]
    fn tiff_is_redundant_only_beside_png() {
        assert!(redundant_image(&["public.tiff", "public.png"], 0));
        assert!(!redundant_image(&["public.tiff", "public.png"], 1));
        assert!(!redundant_image(&["public.tiff"], 0), "TIFF뿐이면 읽는다");
    }

    #[test]
    fn image_only_ignores_text_and_files() {
        assert!(image_only(&["CF_DIB", "CF_DIBV5"]));
        assert!(image_only(&["public.tiff", "public.png"]));
        assert!(!image_only(&["CF_UNICODETEXT", "CF_DIB"]));
        assert!(!image_only(&["CF_HDROP"]));
        assert!(!image_only(&["Terminal Services Private Data"]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rep(fmt: &str, bytes: u64) -> Representation {
        Representation {
            format: fmt.into(),
            blob_id: [0; 32],
            bytes,
        }
    }

    /// ★ **PPT 도형 2개** — 이 프로젝트에서 가장 중요한 판정.
    ///
    /// 비트맵을 벤더보다 먼저 보면 도형이 "이미지"가 된다([docs/27 §1]).
    #[test]
    fn ppt_shapes_are_rich_not_image() {
        let formats = [
            "Art::GVML ClipFormat",
            "PowerPoint 14.0 Slides Package",
            "Object Descriptor",
            "CF_ENHMETAFILE",
            "CF_DIB", // ← 함정: 도형 복사에도 비트맵이 들어 있다
            "CF_DIBV5",
            "HTML Format",
            "Rich Text Format",
            "CF_UNICODETEXT",
        ];
        assert_eq!(
            classify(&formats),
            ClipKind::RichText,
            "★ 도형이 이미지로 분류되면 검색·필터·보관 정책이 전부 틀어진다"
        );
    }

    /// 같은 항목의 **썸네일은 비트맵에서** 온다 — GVML을 읽지 않아도 미리보기가 나온다.
    #[test]
    fn ppt_thumbnail_comes_from_the_bitmap_office_left_for_us() {
        let reps = [
            rep("Art::GVML ClipFormat", 40_000),
            rep("CF_ENHMETAFILE", 90_000),
            rep("CF_DIB", 120_000),
            rep("CF_UNICODETEXT", 60),
        ];
        let i = thumbnail_source(&reps).expect("비트맵이 있으면 썸네일 원본이 있다");
        assert_eq!(reps[i].format, "CF_DIB");
        // 대표는 여전히 벤더다.
        let p = primary_index(&reps).unwrap();
        assert_eq!(reps[p].format, "Art::GVML ClipFormat");
    }

    /// PNG가 있으면 PNG가 정본 — `CF_DIB`는 알파를 잃는다.
    #[test]
    fn png_beats_dib_for_thumbnail() {
        let reps = [rep("CF_DIB", 100), rep("PNG", 100), rep("CF_DIBV5", 100)];
        let i = thumbnail_source(&reps).unwrap();
        assert_eq!(reps[i].format, "PNG");
    }

    /// ★ 탐색기 복사 — 파일 이름이 담긴 평문이 따라와도 **Files**여야 한다.
    #[test]
    fn explorer_copy_is_files_even_with_text() {
        let formats = [
            "CF_HDROP",
            "Preferred DropEffect",
            "Shell IDList Array",
            "CF_UNICODETEXT",
        ];
        assert_eq!(classify(&formats), ClipKind::Files);
    }

    /// ★ `CF_UNICODETEXT`는 **UTF-16LE**다 — UTF-8로 읽으면 조용히 망가진다.
    ///
    /// 08-27 `watch` 실기에서 `cargo run`이 `c a r g o   r u n`으로 찍혀 발각됐다.
    #[test]
    fn unicode_text_is_utf16() {
        // "가나" + 널 종단
        let mut bytes = Vec::new();
        for u in "가나".encode_utf16().chain(std::iter::once(0)) {
            bytes.extend_from_slice(&u.to_le_bytes());
        }
        assert_eq!(
            decode_plain("CF_UNICODETEXT", &bytes).as_deref(),
            Some("가나")
        );

        // ASCII도 마찬가지 — UTF-8로 읽으면 NUL이 사이사이 낀다.
        let mut ascii = Vec::new();
        for u in "ab".encode_utf16() {
            ascii.extend_from_slice(&u.to_le_bytes());
        }
        assert_eq!(
            decode_plain("CF_UNICODETEXT", &ascii).as_deref(),
            Some("ab")
        );
        assert_ne!(
            String::from_utf8_lossy(&ascii),
            "ab",
            "★ UTF-8로 읽으면 다른 것이 나온다는 사실 자체를 박아 둔다"
        );
    }

    /// 다른 포맷은 UTF-8이고, 널 종단은 잘라 낸다.
    #[test]
    fn other_plain_formats_are_utf8() {
        assert_eq!(
            decode_plain("public.utf8-plain-text", b"hi\0").as_deref(),
            Some("hi")
        );
        assert!(decode_plain("CF_TEXT", &[]).is_none(), "빈 데이터는 None");
        assert!(
            decode_plain("CF_TEXT", &[0xFF, 0xFE]).is_none(),
            "UTF-8이 아니면 None — 억지로 읽지 않는다"
        );
    }

    /// ★ 정확히 풀 수 있는 평문이 먼저다 — `CF_TEXT`를 먼저 보면 한글이 깨진다.
    #[test]
    fn unicode_text_outranks_codepage_text() {
        let u = plain_rank("CF_UNICODETEXT").unwrap();
        assert!(u < plain_rank("CF_TEXT").unwrap());
        assert!(u < plain_rank("CF_OEMTEXT").unwrap());
        assert!(plain_rank("CF_DIB").is_none());
    }

    /// ★ 08-27 실기 회귀 — PowerShell `Set-Clipboard` 한 줄이 **리치로 분류됐다**.
    ///
    /// 원인은 `DataObject`(8바이트 OLE 표식)가 "모르는 포맷 = 벤더"에 걸린 것.
    #[test]
    fn powershell_plain_copy_is_text_not_rich() {
        let formats = [
            "DataObject",
            "CF_UNICODETEXT",
            "Ole Private Data",
            "CF_LOCALE",
            "CF_TEXT",
            "CF_OEMTEXT",
        ];
        assert_eq!(
            classify(&formats),
            ClipKind::Text,
            "★ 곁다리 하나 때문에 맨 텍스트가 서식 글이 되면 안 된다"
        );
    }

    /// ★ 08-27 실기 — Edge 복사에서 나온 Chromium 내부 표식.
    ///
    /// 이 항목 자체는 `HTML Format`이 있어 리치가 맞았지만, **브라우저 입력창에서
    /// 맨 텍스트를 복사하면** 이 표식만 딸려 온다 → 평문이 리치로 분류된다.
    #[test]
    fn chromium_internal_markers_are_metadata() {
        for f in [
            "Chromium internal source URL",
            "Chromium internal source RFH token",
        ] {
            assert!(is_metadata_format(f), "{f}는 곁다리여야 한다");
        }
        // 브라우저 입력창 복사 = 평문 + 내부 표식뿐.
        assert_eq!(
            classify(&[
                "Chromium internal source URL",
                "Chromium internal source RFH token",
                "CF_UNICODETEXT",
                "CF_LOCALE",
                "CF_TEXT",
                "CF_OEMTEXT",
            ]),
            ClipKind::Text
        );
        // 웹 본문 복사는 여전히 리치(HTML이 있다).
        assert_eq!(
            classify(&[
                "HTML Format",
                "Chromium internal source URL",
                "CF_UNICODETEXT"
            ]),
            ClipKind::RichText
        );
    }

    /// ★ D-80 — 탐색기 복사 한 번이 여러 항목이 되지 않게(08-27 실기).
    #[test]
    fn explorer_double_post_and_partial_flush_coalesce() {
        use crate::{ClipSnapshot, RawRep};
        let snap = |app: &str, reps: &[(&str, &[u8])]| ClipSnapshot {
            reps: reps
                .iter()
                .map(|(f, d)| RawRep {
                    format: (*f).to_string(),
                    data: d.to_vec(),
                })
                .collect(),
            source_app: Some(app.into()),
            ..Default::default()
        };
        // ① 동일 재게시(내용까지 같다) — 합친다.
        let a = snap(
            "explorer",
            &[("CF_HDROP", b"x"), ("Shell IDList Array", b"y")],
        );
        assert!(coalesces(&a, &a.clone()));
        // ② 부분 → 완본 — 합친다.
        let partial = snap(
            "explorer",
            &[("DataObject", b"a"), ("Shell IDList Array", b"b")],
        );
        let full = snap(
            "explorer",
            &[
                ("DataObject", b"a"),
                ("Shell IDList Array", b"b"),
                ("CF_HDROP", b"c"),
                ("FileNameW", b"d"),
            ],
        );
        assert!(
            coalesces(&partial, &full),
            "플러시 중간 → 완본은 한 항목이다"
        );
        // ⚠️ 반대 방향(완본 → 부분)은 아니다 — 줄어드는 건 새 복사다.
        assert!(!coalesces(&full, &partial));
        // ③ 같은 앱·같은 표현·**다른 내용** — 합치면 항목이 사라진다. 안 합친다.
        let t1 = snap("Code", &[("CF_UNICODETEXT", b"first")]);
        let t2 = snap("Code", &[("CF_UNICODETEXT", b"second")]);
        assert!(!coalesces(&t1, &t2), "★ 다른 내용을 합치면 복사가 사라진다");
        // ④ 다른 앱 — 안 합친다.
        let other = snap(
            "EXCEL",
            &[
                ("DataObject", b"a"),
                ("Shell IDList Array", b"b"),
                ("CF_HDROP", b"c"),
            ],
        );
        assert!(!coalesces(&partial, &other));
    }

    /// ★ D-79 — 브라우저 암호 관리자 페이지 출처 판정(옵트인 차단의 재료).
    ///
    /// 08-27 실기: Edge 암호 복사에 민감 표식이 없어 평문으로 잡혔다.
    #[test]
    fn password_manager_urls_are_detected() {
        for u in [
            // ★ 08-28 실기 그대로 — Edge는 settings/autofill 아래에 있었다.
            "edge://settings/autofill/passwords/details?domain=0daydown.com",
            "edge://wallet/passwordsDetail?id=3",
            "EDGE://WALLET/passwords", // 대소문자 무관
            "chrome://password-manager/passwords",
            "chrome://settings/passwords/check",
            "  edge://wallet/x  ", // 앞뒤 공백
        ] {
            assert!(is_password_manager_url(u), "{u}는 암호 관리자 출처다");
        }
        for u in [
            "https://edge.example.com/wallet", // 진짜 웹사이트가 흉내 못 낸다(스킴이 다르다)
            "edge://settings/appearance",
            "edge://settings/autofill", // 자동 채우기 일반(주소 등) — 암호 하위만 민감
            "chrome://newtab/",
            "https://www.400gb.com/login",
            "",
        ] {
            assert!(!is_password_manager_url(u), "{u}는 아니어야 한다");
        }
    }

    /// ★ 08-28 사용자 요청 — 차단 목록을 설정으로 직접 편집한다.
    #[test]
    fn block_lists_parse_and_match() {
        // 파싱 — `;` 구분, 공백·빈 조각 정리.
        let l = parse_block_list("edge://wallet/ ; myapp://secret;; KeePass ;");
        assert_eq!(l, ["edge://wallet/", "myapp://secret", "KeePass"]);
        assert!(parse_block_list("  ;  ; ").is_empty());

        // 사용자 목록으로 URL 판정 — 기본 목록과 독립이다.
        let urls = parse_block_list("myapp://secret");
        assert!(url_in_prefixes(
            "MyApp://Secret/page",
            urls.iter().map(String::as_str)
        ));
        assert!(
            !url_in_prefixes(
                "edge://settings/autofill/passwords/x",
                urls.iter().map(String::as_str)
            ),
            "★ 목록을 수정하면 기본 항목도 빠진다 — 사용자가 주인이다"
        );

        // 앱 제외 — 대소문자 무시 **완전 일치**만.
        let apps = parse_block_list("KeePass; pwsh");
        assert!(app_in_list("keepass", &apps));
        assert!(app_in_list("PWSH", &apps));
        assert!(
            !app_in_list("KeePassXC", &apps),
            "부분 일치는 사고를 만든다"
        );
    }

    /// 기본 접두 상수와 `is_password_manager_url`이 같은 것을 본다.
    #[test]
    fn default_prefixes_back_the_default_checker() {
        for p in PASSWORD_MANAGER_URL_PREFIXES {
            assert!(is_password_manager_url(&format!("{p}rest")), "{p}");
        }
    }

    /// ⚠️ 이름에 "Source"가 들어간다고 곁다리로 몰면 **진짜 내용을 버린다**.
    ///
    /// `Embed Source`는 OLE **개체 본문**이고 `Link Source`는 연결 정보다.
    /// 그래서 규칙이 아니라 **명시 목록**으로만 거른다.
    #[test]
    fn source_in_name_is_not_a_rule() {
        assert!(
            !is_metadata_format("Embed Source"),
            "★ 개체 본문을 버리면 안 된다"
        );
        assert!(is_vendor_format("Embed Source"));
    }

    /// Nautilus 실기(08-29)가 내놓은 표현 5개 — 포털 키 둘은 곁다리, 나머지는 파일.
    #[test]
    fn nautilus_portal_keys_are_metadata() {
        for f in [
            "application/vnd.portal.files",
            "application/vnd.portal.filetransfer",
        ] {
            assert!(is_metadata_format(f), "{f}는 곁다리여야 한다");
            assert!(!is_vendor_format(f), "{f}가 벤더로 세어졌다");
        }
        assert!(is_files_format("text/uri-list"));
        assert!(is_files_format("x-special/gnome-copied-files"));
    }

    /// 클립보드 기록 표식도 곁다리다 — 있다고 리치가 되면 안 된다.
    #[test]
    fn clipboard_history_markers_are_metadata() {
        for f in [
            "CanIncludeInClipboardHistory",
            "CanUploadToCloudClipboard",
            "DataObject",
        ] {
            assert!(is_metadata_format(f), "{f}는 곁다리여야 한다");
            assert!(!is_vendor_format(f), "{f}가 벤더로 세어졌다");
        }
    }

    /// ★ 08-27 실기 2차 — 탐색기 **잘라내기**는 `CF_HDROP` 없이 온다(지연 렌더링).
    ///
    /// `Shell IDList Array`가 파일 목록의 본체다 — 곁다리로 치면
    /// 미지 셸 포맷(`DataObjectAttributes` 등)이 벤더로 세어져 **`Object`가 된다**.
    #[test]
    fn shell_idlist_is_the_file_list_itself() {
        assert!(is_files_format("Shell IDList Array"));
        assert!(!is_metadata_format("Shell IDList Array"));
        assert!(!is_vendor_format("Shell IDList Array"));
    }

    /// ★ 곁다리를 벤더로 세면 **맨 텍스트가 서식 글이 된다**.
    #[test]
    fn metadata_only_text_stays_text() {
        let formats = ["CF_UNICODETEXT", "CF_TEXT", "CF_LOCALE", "Ole Private Data"];
        assert_eq!(
            classify(&formats),
            ClipKind::Text,
            "★ CF_LOCALE 하나 때문에 텍스트가 리치가 되면 안 된다"
        );
    }

    /// 색·크기가 적용된 텍스트 — HTML/RTF가 있으면 리치.
    #[test]
    fn styled_text_is_rich() {
        assert_eq!(
            classify(&["HTML Format", "Rich Text Format", "CF_UNICODETEXT"]),
            ClipKind::RichText
        );
        assert_eq!(
            classify(&["public.rtf", "public.utf8-plain-text"]),
            ClipKind::RichText
        );
    }

    /// 순수 이미지 — 평문이 없다.
    #[test]
    fn plain_image_is_image() {
        assert_eq!(classify(&["PNG", "CF_DIB", "CF_DIBV5"]), ClipKind::Image);
        assert_eq!(classify(&["public.png", "public.tiff"]), ClipKind::Image);
    }

    /// 메타파일만 있어도 **이미지로 분류**하고, ★ EMF는 이제 섬네일 재료다
    /// (09-02 — GDI 래스터화 · 항상 빈 핸들인 CF_BITMAP은 재료에서 제외).
    #[test]
    fn metafile_only_is_image_kind() {
        assert_eq!(classify(&["CF_ENHMETAFILE"]), ClipKind::Image);
        assert_eq!(thumbnail_source(&[rep("CF_ENHMETAFILE", 10)]), Some(0));
        assert!(thumbnail_source(&[rep("CF_BITMAP", 0)]).is_none());
        // PNG가 있으면 PNG가 정본 — EMF는 최후순.
        assert_eq!(
            thumbnail_source(&[rep("CF_ENHMETAFILE", 10), rep("PNG", 10)]),
            Some(1)
        );
    }

    #[test]
    fn empty_clipboard_is_text() {
        let none: [&str; 0] = [];
        assert_eq!(classify(&none), ClipKind::Text);
    }

    /// 색 판별은 **좁게** — 문장 속 `#`은 색이 아니다.
    #[test]
    fn color_detection_is_narrow() {
        let f = ["CF_UNICODETEXT"];
        assert_eq!(classify_with_text(&f, Some("#1E90FF")), ClipKind::Color);
        assert_eq!(classify_with_text(&f, Some("  #abc  ")), ClipKind::Color);
        assert_eq!(classify_with_text(&f, Some("#11223344")), ClipKind::Color);
        assert_eq!(
            classify_with_text(&f, Some("#태그 붙은 문장")),
            ClipKind::Text
        );
        assert_eq!(
            classify_with_text(&f, Some("#1E90FF 로 칠하자")),
            ClipKind::Text
        );
        assert_eq!(classify_with_text(&f, Some("#12345")), ClipKind::Text);
        // 리치는 색으로 강등되지 않는다.
        assert_eq!(
            classify_with_text(&["HTML Format"], Some("#1E90FF")),
            ClipKind::RichText
        );
    }

    /// 상한 아래면 아무것도 안 버린다.
    #[test]
    fn under_limit_keeps_everything() {
        let reps = [rep("PNG", 100), rep("CF_UNICODETEXT", 10)];
        let s = select_reps(&reps, 1_000);
        assert_eq!(s.keep, vec![0, 1]);
        assert!(s.dropped.is_empty() && s.dropped_bytes == 0 && !s.over_budget);
    }

    /// 상한 0 = 무제한.
    #[test]
    fn zero_limit_means_unlimited() {
        let reps = [rep("PNG", 9_999_999)];
        assert!(select_reps(&reps, 0).dropped.is_empty());
    }

    /// ★ 필수 세트는 살아남고, 무거운 곁가지부터 버린다.
    #[test]
    fn drops_heavy_non_essentials_first() {
        let reps = [
            rep("Art::GVML ClipFormat", 1_000),           // 대표 — 필수
            rep("PowerPoint 14.0 Slides Package", 8_000), // 벤더지만 대표가 아니다
            rep("CF_ENHMETAFILE", 5_000),                 // 그릴 수 없다 — 먼저 버릴 후보
            rep("CF_DIB", 2_000),                         // 썸네일 원본 — 필수
            rep("HTML Format", 300),                      // 필수
            rep("CF_UNICODETEXT", 50),                    // 필수
        ];
        let s = select_reps(&reps, 4_000);
        let kept: Vec<&str> = s.keep.iter().map(|i| reps[*i].format.as_str()).collect();
        assert!(kept.contains(&"Art::GVML ClipFormat"), "대표가 사라졌다");
        assert!(kept.contains(&"CF_DIB"), "썸네일 원본이 사라졌다");
        assert!(kept.contains(&"HTML Format") && kept.contains(&"CF_UNICODETEXT"));
        assert!(
            !kept.contains(&"PowerPoint 14.0 Slides Package"),
            "가장 큰 곁가지가 남았다"
        );
        assert_eq!(s.dropped_bytes, 8_000 + 5_000);
        assert!(!s.over_budget);
    }

    /// ★ 필수만으로 상한을 넘으면 **그대로 둔다** — 필수를 버리면 붙여넣기가 망가진다.
    #[test]
    fn essentials_are_never_dropped_even_over_budget() {
        let reps = [
            rep("Art::GVML ClipFormat", 50_000),
            rep("CF_UNICODETEXT", 50),
        ];
        let s = select_reps(&reps, 1_000);
        assert_eq!(s.keep, vec![0, 1], "필수는 버리지 않는다");
        assert_eq!(s.dropped_bytes, 0);
        assert!(s.over_budget, "★ 넘었다는 사실을 알려야 한다");
    }

    /// 같은 크기면 결과가 **결정적**이다(같은 입력 → 같은 출력).
    #[test]
    fn selection_is_deterministic() {
        let reps = [
            rep("CF_UNICODETEXT", 10),
            rep("Vendor A", 100),
            rep("Vendor B", 100),
            rep("Vendor C", 100),
        ];
        let a = select_reps(&reps, 150);
        let b = select_reps(&reps, 150);
        assert_eq!(a, b);
    }

    /// 한 줄 보기는 **어떤 종류든 무엇이든** 준다 — 빈 줄을 그리지 않는다.
    #[test]
    fn one_line_never_empty_for_known_kinds() {
        assert_eq!(Preview::Text("  \n첫 줄\n둘째".into()).one_line(), "첫 줄");
        assert_eq!(
            Preview::Thumb {
                blob_id: [0; 32],
                w: 1920,
                h: 1080
            }
            .one_line(),
            "[이미지] 1920×1080"
        );
        assert_eq!(Preview::Files(vec!["a.txt".into()]).one_line(), "a.txt");
        assert_eq!(
            Preview::Files(vec!["a.txt".into(), "b".into(), "c".into()]).one_line(),
            "a.txt 외 2개"
        );
        assert!(!Preview::None(PreviewMissing::NoRenderableRep)
            .one_line()
            .is_empty());
    }

    /// 디코더가 없으면 **포맷 이름을 남긴다** — "미리보기 없음"만으로는 이유를 모른다.
    #[test]
    fn missing_preview_says_why() {
        assert_eq!(PreviewMissing::NoDecoder("JPEG").reason(), "JPEG");
        assert!(!PreviewMissing::TooLarge.reason().is_empty());
    }

    /// ⚠️ 자를 때 **문자 경계**를 지킨다 — 바이트로 자르면 한글이 깨진다.
    #[test]
    fn clip_text_respects_char_boundaries() {
        let out = clip_text("가나다라마바사", 3);
        assert_eq!(out, "가나다…");
        assert!(out.chars().count() == 4);
    }

    /// 줄바꿈·제어문자는 공백으로 접는다(목록 한 줄이 깨지지 않게).
    #[test]
    fn clip_text_folds_control_chars() {
        assert_eq!(clip_text("a\nb\tc", 10), "a b c");
        assert_eq!(clip_text("   \n  ", 10), "");
    }

    #[test]
    fn clip_text_keeps_short_text_as_is() {
        assert_eq!(clip_text("짧다", 10), "짧다");
    }

    /// 대표는 곁다리를 고르지 않는다.
    #[test]
    fn primary_skips_metadata() {
        let reps = [rep("CF_LOCALE", 4), rep("CF_UNICODETEXT", 10)];
        let i = primary_index(&reps).unwrap();
        assert_eq!(reps[i].format, "CF_UNICODETEXT");
    }

    #[test]
    fn primary_of_empty_is_none() {
        let none: [Representation; 0] = [];
        assert!(primary_index(&none).is_none());
        assert!(thumbnail_source(&none).is_none());
    }

    // ───────────────────────── docs/27 네 케이스 전수 ─────────────────────────

    const P: CapturePolicy = CapturePolicy {
        max_item_bytes: 0,
        preview_chars: 200,
    };

    /// 케이스 ① — PPT 글상자 2개. ★ 리치로 분류되고 **썸네일이 미리보기**다.
    #[test]
    fn case1_ppt_shapes() {
        let reps = [
            rep("Art::GVML ClipFormat", 40_000),
            rep("CF_DIB", 120_000),
            rep("HTML Format", 800),
            rep("CF_UNICODETEXT", 60),
        ];
        let c = capture(
            &reps,
            Some("『세방전지㈜ ERP 시스템 고도화 구축』\n요구사항 분석 (MP)"),
            Some(([7; 32], 640, 180)),
            None,
            &[],
            P,
        );
        assert_eq!(c.kind, ClipKind::RichText);
        // 글자가 있으므로 평문 미리보기가 먼저다(썸네일은 일반 보기가 따로 쓴다).
        assert!(matches!(c.preview, Preview::Text(_)));
        assert!(c.one_line_contains("세방전지"));
    }

    /// ★ **PPT 도형(글 없음)은 `Object`** 다 — 08-27 실기의 [1]·[4]·[6].
    ///
    /// `Image`라고 하면 *"붙여넣으면 편집 가능한 도형"* 이라는 사실이 가려지고,
    /// `RichText`라고 하면 글이 하나도 없는데 거짓말이다.
    #[test]
    fn ppt_shape_without_text_is_object() {
        let reps = [
            rep("DataObject", 8),
            rep("Object Descriptor", 352),
            rep("PowerPoint 12.0 Internal Shapes", 8),
            rep("Art::GVML ClipFormat", 4_300),
            rep("image/svg+xml", 1_800),
            rep("PNG", 6_700),
            rep("JFIF", 19_600),
            rep("GIF", 3_600),
            rep("CF_DIB", 448_000),
            rep("CF_DIBV5", 448_000),
        ];
        let c = capture(&reps, None, Some(([3; 32], 320, 240)), None, &[], P);
        assert_eq!(c.kind, ClipKind::Object);
        // 미리보기는 그림처럼 — 함께 온 비트맵이 곧 미리보기다.
        assert_eq!(
            c.preview,
            Preview::Thumb {
                blob_id: [3; 32],
                w: 320,
                h: 240
            }
        );
    }

    /// ★ 반대로 **스크린샷 도구**는 진짜 `Image`다 — 08-27 실기의 [2](Greenshot).
    ///
    /// 진짜 벤더 포맷이 없고 그림 인코딩만 있다.
    #[test]
    fn screenshot_tool_copy_is_image() {
        let reps = [
            rep("DataObject", 8),
            rep("PNG", 23_500),
            rep("CF_DIB", 1_600_000),
            rep("Ole Private Data", 216),
            rep("CF_DIBV5", 1_600_000),
        ];
        assert_eq!(
            capture(&reps, None, None, None, &[], P).kind,
            ClipKind::Image
        );
    }

    /// ★ `JFIF`·`GIF`·SVG는 **그림 인코딩**이지 벤더가 아니다(08-27 실기).
    ///
    /// 목록에 없으면 PPT 복사에서 벤더 수를 부풀려 판정이 흔들린다.
    #[test]
    fn common_image_encodings_are_not_vendor() {
        for f in [
            "JFIF",
            "JPEG",
            "GIF",
            "image/gif",
            "image/svg+xml",
            "image/webp",
        ] {
            assert!(is_bitmap_format(f), "{f}는 그림 포맷이다");
            assert!(!is_vendor_format(f), "{f}가 벤더로 세어졌다");
        }
    }

    /// PPT **표**는 HTML이 있으므로 여전히 `RichText`다 — 실기의 [3].
    #[test]
    fn ppt_table_with_html_is_rich() {
        let reps = [
            rep("Art::Table ClipFormat", 7_100),
            rep("HTML Format", 48_800),
            rep("PNG", 34_000),
            rep("CF_DIB", 2_100_000),
        ];
        assert_eq!(
            capture(&reps, None, None, Some("<table>…</table>"), &[], P).kind,
            ClipKind::RichText
        );
    }

    /// Excel 범위는 글이 있으므로 `RichText` — 실기의 [13]·[15].
    #[test]
    fn excel_range_is_rich() {
        let reps = [
            rep("Biff12", 7_000),
            rep("XML Spreadsheet", 4_200),
            rep("HTML Format", 6_100),
            rep("CF_UNICODETEXT", 1_010),
            rep("Rich Text Format", 9_500),
            rep("CF_DIB", 1_100_000),
        ];
        assert_eq!(
            capture(&reps, Some("수요계획"), None, None, &[], P).kind,
            ClipKind::RichText
        );
    }

    /// `Link` 범위 글자 → 크기. 행·열 전체와 못 읽는 꼴은 `None`(= 그림을 청하지 않는다).
    #[test]
    fn cell_range_dims_reads_link_item() {
        let link = |item: &str| format!("Excel\0[세방.xlsx]권한 매트릭스\0{item}\0\0").into_bytes();
        assert_eq!(cell_range_dims(&link("R1C1:R14C13")), Some((14, 13)));
        assert_eq!(cell_range_dims(&link("R3C2")), Some((1, 1)));
        assert_eq!(
            cell_range_dims(&link("R14C13:R1C1")),
            Some((14, 13)),
            "거꾸로 잡은 범위"
        );
        // 다른 언어의 Excel(독일어 Z/S) — 글자를 가리지 않는다.
        assert_eq!(cell_range_dims(&link("Z2S3:Z5S4")), Some((4, 2)));
        // 행·열 전체 = 크기를 모른다.
        for whole in ["C1", "C1:C3", "R5", "R5:R9"] {
            assert_eq!(cell_range_dims(&link(whole)), None, "{whole}");
        }
        // 여러 구역 · 깨진 값 · 칸이 모자람.
        assert_eq!(cell_range_dims(&link("R1C1:R2C2,R5C1:R6C2")), None);
        assert_eq!(cell_range_dims(&link("")), None);
        assert_eq!(cell_range_dims(b"Excel\0Sheet1\0\0"), None);
        assert_eq!(cell_range_dims(b""), None);
    }

    /// ★ 셀 범위의 그림 — **상한 이내의 일반 범위에서 벡터 그림만** 청한다(10-04).
    /// 행·열 전체는 Excel이 "그림이 너무 커서 잘립니다"를 띄우므로 청하지 않는다.
    #[test]
    fn cell_range_picture_policy() {
        let excel = [
            "CF_ENHMETAFILE",
            "CF_METAFILEPICT",
            "CF_BITMAP",
            "Biff12",
            "Biff8",
            "XML Spreadsheet",
            "HTML Format",
            "CF_UNICODETEXT",
            "CF_DIB",
            "Link",
        ];
        let link = |item: &str| format!("Excel\0[b.xlsx]S\0{item}\0\0").into_bytes();
        let small = link("R1C1:R14C13");
        // 일반 범위 — 벡터 그림은 청하고, 비트맵은 언제나 청하지 않는다.
        assert!(!skip_render(&excel, "CF_ENHMETAFILE", Some(&small)));
        for f in ["CF_METAFILEPICT", "CF_BITMAP", "CF_DIB", "CF_DIBV5", "PNG"] {
            assert!(skip_render(&excel, f, Some(&small)), "{f}는 청하지 않는다");
        }
        // 행·열 전체 · 상한 초과 · 범위를 모름 — 벡터 그림도 청하지 않는다.
        for item in ["C1", "R5:R9", "R1C1:R201C1", "R1C1:R1C51", "R1C1:R200C50"] {
            assert!(
                skip_render(&excel, "CF_ENHMETAFILE", Some(&link(item))),
                "{item}"
            );
        }
        assert!(skip_render(&excel, "CF_ENHMETAFILE", None), "Link 없음");
        // 상한 경계 — 100행 × 50열 = 5,000셀은 받는다.
        assert!(!skip_render(
            &excel,
            "CF_ENHMETAFILE",
            Some(&link("R1C1:R100C50"))
        ));
        // 글·서식 표현은 그대로 읽는다 — 셀 범위의 본체다.
        for f in [
            "Biff12",
            "XML Spreadsheet",
            "HTML Format",
            "CF_UNICODETEXT",
            "Link",
        ] {
            assert!(!skip_render(&excel, f, None), "{f}는 읽는다");
        }
        // ⚠️ 셀 범위가 아니면 그림은 그대로 읽는다 — PPT 도형·스크린샷이 미리보기를 잃으면 안 된다.
        let ppt = ["Art::GVML ClipFormat", "PNG", "CF_ENHMETAFILE", "CF_DIB"];
        for f in ["PNG", "CF_ENHMETAFILE", "CF_DIB"] {
            assert!(!skip_render(&ppt, f, None), "PPT의 {f}는 읽는다");
        }
    }

    /// ★ **내용 표현이 없으면 항목이 아니다** — 실기의 [14](Excel 0개)·[9](rdpclip).
    #[test]
    fn metadata_only_snapshot_has_no_content() {
        let none: [Representation; 0] = [];
        assert!(!has_content(&none), "빈 클립보드는 항목이 아니다");

        let only_meta = [
            rep("DataObject", 8),
            rep("Terminal Services Private Data", 4),
            rep("Ole Private Data", 168),
        ];
        assert!(
            !has_content(&only_meta),
            "★ 곁다리만 있는 것도 항목이 아니다 — 목록에 빈 줄이 쌓이면 고장으로 읽힌다"
        );

        let real = [rep("DataObject", 8), rep("CF_UNICODETEXT", 20)];
        assert!(has_content(&real));
    }

    /// 반면 **글이 딸린** 벤더는 여전히 리치다 — PPT 도형이 그림으로 떨어지면 안 된다.
    #[test]
    fn vendor_with_text_stays_rich() {
        let reps = [
            rep("Art::GVML ClipFormat", 9_000),
            rep("CF_DIB", 50_000),
            rep("CF_UNICODETEXT", 40),
        ];
        let c = capture(&reps, Some("도형 속 글"), None, None, &[], P);
        assert_eq!(c.kind, ClipKind::RichText);
    }

    /// 글도 그림도 없는 **순수 개체**도 `Object`다(되돌려 주는 것 말고 할 게 없다).
    #[test]
    fn bare_object_is_object() {
        assert_eq!(classify(&["Embed Source"]), ClipKind::Object);
    }

    /// ★ 래스터는 있는데 썸네일이 없으면 **"준비 중"** 이라고 말한다.
    ///
    /// `용량 초과`나 `디코더 없음`으로 뭉뚱그리면 사용자가 원인을 잘못 짚는다.
    #[test]
    fn missing_thumbnail_is_not_reported_as_too_large() {
        let reps = [rep("CF_DIB", 300_000)];
        let c = capture(&reps, None, None, None, &[], P);
        assert_eq!(c.preview, Preview::None(PreviewMissing::ThumbMissing));
        assert_ne!(c.preview, Preview::None(PreviewMissing::TooLarge));
    }

    /// 케이스 ② — 색·크기가 적용된 텍스트. 정제된 HTML이 있으면 그것이 미리보기다.
    #[test]
    fn case2_styled_text() {
        let reps = [
            rep("HTML Format", 2_400),
            rep("Rich Text Format", 3_100),
            rep("CF_UNICODETEXT", 220),
        ];
        let c = capture(
            &reps,
            Some("* 공장별 SKU에 대해서 MP계획 수립"),
            None,
            Some("<b>* 공장별 SKU</b>에 대해서 MP계획 수립"),
            &[],
            P,
        );
        assert_eq!(c.kind, ClipKind::RichText);
        assert!(matches!(c.preview, Preview::Rich(_)), "{:?}", c.preview);
    }

    /// ★ 정제된 HTML이 없으면 **평문으로 강등**한다 — 조용히 틀리게 그리지 않는다.
    #[test]
    fn case2_falls_back_to_plain_when_sanitize_failed() {
        let reps = [rep("HTML Format", 100), rep("CF_UNICODETEXT", 20)];
        let c = capture(&reps, Some("본문"), None, None, &[], P);
        assert_eq!(c.preview, Preview::Text("본문".into()));
    }

    /// 케이스 ③ — 이미지.
    #[test]
    fn case3_image() {
        let reps = [rep("PNG", 412_000), rep("CF_DIB", 8_100_000)];
        let c = capture(&reps, None, Some(([9; 32], 1920, 1080)), None, &[], P);
        assert_eq!(c.kind, ClipKind::Image);
        assert_eq!(c.preview.one_line(), "[이미지] 1920×1080");
    }

    /// ★ 디코더가 없으면 **어느 포맷인지 밝힌다** — 보관은 그대로 한다.
    #[test]
    fn case3_undecodable_image_says_which_format() {
        let reps = [rep("image/jpeg", 300_000)];
        let c = capture(&reps, None, None, None, &[], P);
        assert_eq!(c.kind, ClipKind::Image);
        assert_eq!(c.preview, Preview::None(PreviewMissing::NoDecoder("JPEG")));
        assert_eq!(c.keep.len(), 1, "★ 못 그린다고 안 담지 않는다");
    }

    /// ★ `CF_HDROP` — 헤더 오프셋과 `fWide`를 **둘 다** 봐야 한다.
    #[test]
    fn hdrop_wide_parses_paths() {
        let mut d = vec![0u8; 20];
        d[0] = 20; // pFiles = 20
        d[16] = 1; // fWide = TRUE
        for p in ["C:\\a\\보고서.xlsx", "C:\\b.txt"] {
            for u in p.encode_utf16() {
                d.extend_from_slice(&u.to_le_bytes());
            }
            d.extend_from_slice(&0u16.to_le_bytes());
        }
        d.extend_from_slice(&0u16.to_le_bytes()); // 이중 널 종단
        let got = parse_hdrop(&d);
        assert_eq!(got, vec!["C:\\a\\보고서.xlsx", "C:\\b.txt"]);
        assert_eq!(base_name(&got[0]), "보고서.xlsx");
    }

    /// ⚠️ 오프셋이 20이 아닐 수 있다 — 가정하면 경로가 잘린다.
    #[test]
    fn hdrop_honours_offset() {
        let mut d = vec![0u8; 24]; // 헤더 뒤 4바이트 여백
        d[0] = 24;
        d[16] = 1;
        for u in "C:\\x.txt".encode_utf16() {
            d.extend_from_slice(&u.to_le_bytes());
        }
        d.extend_from_slice(&0u16.to_le_bytes());
        d.extend_from_slice(&0u16.to_le_bytes());
        assert_eq!(parse_hdrop(&d), vec!["C:\\x.txt"]);
    }

    /// ANSI(`fWide` = 0)도 읽는다.
    #[test]
    fn hdrop_ansi_parses() {
        let mut d = vec![0u8; 20];
        d[0] = 20;
        d.extend_from_slice(b"C:\\a.txt\0C:\\b.txt\0\0");
        assert_eq!(parse_hdrop(&d), vec!["C:\\a.txt", "C:\\b.txt"]);
    }

    /// ★ 잘린 데이터에 **패닉하지 않는다** — 클립보드는 남의 데이터다.
    #[test]
    fn hdrop_rejects_garbage_without_panic() {
        assert!(parse_hdrop(&[]).is_empty());
        assert!(parse_hdrop(&[1, 2, 3]).is_empty());
        let mut bad = vec![0u8; 20];
        bad[0] = 200; // 데이터 밖을 가리키는 오프셋
        assert!(parse_hdrop(&bad).is_empty());
        let mut zero = vec![0u8; 20]; // 오프셋 0 = 헤더 안쪽
        zero[16] = 1;
        assert!(parse_hdrop(&zero).is_empty());
    }

    /// `text/uri-list` — `file://` 만 받고 퍼센트 인코딩을 되돌린다.
    #[test]
    fn uri_list_parses_file_urls() {
        let text = "# comment\nfile:///home/u/a%20b.txt\nhttps://example.com/x\nfile:///tmp/c\n";
        assert_eq!(
            parse_uri_list(text),
            vec!["/home/u/a b.txt".to_string(), "/tmp/c".to_string()]
        );
    }

    #[test]
    fn base_name_handles_both_separators() {
        assert_eq!(base_name("C:\\a\\b.txt"), "b.txt");
        assert_eq!(base_name("/home/u/c.md"), "c.md");
        assert_eq!(base_name("d.txt"), "d.txt");
        assert_eq!(base_name("C:\\folder\\"), "folder");
    }

    /// 케이스 ④ — 파일.
    #[test]
    fn case4_files() {
        let reps = [
            rep("CF_HDROP", 300),
            rep("Preferred DropEffect", 4),
            rep("CF_UNICODETEXT", 120),
        ];
        let names = vec!["보고서.xlsx".to_string(), "a.png".into(), "b.txt".into()];
        let c = capture(&reps, Some("D:\\문서\\보고서.xlsx"), None, None, &names, P);
        assert_eq!(c.kind, ClipKind::Files);
        assert_eq!(c.preview.one_line(), "보고서.xlsx 외 2개");
    }

    /// ★ 용량 상한이 걸리면 **버린 양을 알려 준다** — 조용히 버리지 않는다.
    #[test]
    fn capture_reports_what_it_dropped() {
        let reps = [
            rep("Art::GVML ClipFormat", 1_000),
            rep("PowerPoint 14.0 Slides Package", 9_000_000),
            rep("CF_DIB", 2_000),
            rep("CF_UNICODETEXT", 40),
        ];
        let c = capture(
            &reps,
            Some("도형"),
            Some(([1; 32], 10, 10)),
            None,
            &[],
            CapturePolicy {
                max_item_bytes: 100_000,
                preview_chars: 200,
            },
        );
        assert_eq!(c.dropped_bytes, 9_000_000);
        assert!(!c.over_budget);
        assert_eq!(c.keep.len(), 3, "필수 세트는 남는다");
    }

    /// 빈 클립보드에서도 **패닉하지 않고** 이유가 남는다.
    #[test]
    fn empty_capture_is_honest() {
        let none: [Representation; 0] = [];
        let c = capture(&none, None, None, None, &[], P);
        assert_eq!(c.kind, ClipKind::Text);
        assert_eq!(c.preview, Preview::None(PreviewMissing::NoRenderableRep));
        assert!(!c.preview.one_line().is_empty());
    }

    impl Captured {
        fn one_line_contains(&self, needle: &str) -> bool {
            self.preview.one_line().contains(needle)
        }
    }
}

#[cfg(test)]
mod hangul_nfd_tests {
    use super::compose_hangul_nfd;

    /// ★ macOS NFD 파일명이 음절로 보인다(08-29 실기 — 자모가 낱낱이 보였다).
    #[test]
    fn nfd_jamo_compose_to_syllables() {
        // "한글" NFD: ᄒ+ᅡ+ᆫ · ᄀ+ᅳ+ᆯ (LVT · LVT)
        assert_eq!(
            compose_hangul_nfd("\u{1112}\u{1161}\u{11AB}\u{1100}\u{1173}\u{11AF}"),
            "한글"
        );
        // 받침 없는 LV: "가나" = ᄀ+ᅡ · ᄂ+ᅡ
        assert_eq!(
            compose_hangul_nfd("\u{1100}\u{1161}\u{1102}\u{1161}"),
            "가나"
        );
        // 파일명 꼴 — ASCII와 섞여도 한글만 조합된다.
        assert_eq!(
            compose_hangul_nfd("\u{1112}\u{1161}\u{11AB}_v1.0.pdf"),
            "한_v1.0.pdf"
        );
    }

    /// NFC 입력(Windows 경로 등)은 그대로 — 멱등이라 3-OS 공통으로 걸어도 안전하다.
    #[test]
    fn nfc_and_ascii_pass_through() {
        assert_eq!(compose_hangul_nfd("한글.pdf"), "한글.pdf");
        assert_eq!(compose_hangul_nfd("report_final.txt"), "report_final.txt");
        assert_eq!(compose_hangul_nfd(""), "");
    }

    /// 범위 밖(짝 없는 자모·비한글)은 **그대로 둔다** — 지어내지 않는다.
    #[test]
    fn unpaired_jamo_stay_as_is() {
        // 초성 뒤에 중성이 없다 — 조합할 수 없으니 원문 유지.
        assert_eq!(compose_hangul_nfd("\u{1100}x"), "\u{1100}x");
        // 종성 단독도 그대로.
        assert_eq!(compose_hangul_nfd("\u{11AB}"), "\u{11AB}");
    }
}
// ─────────────────────────────────────────────── CF_HTML 정제 (T-14d · D-62 1단)

/// ★ CF_HTML 정제(09-01 · D-62 1단 — **차단 목록**) — 캡처 때 **한 번**만 부른다.
///
/// 지운다: `<script>`·`<iframe>`·`<object>`·`<embed>`(내용째) · `<link>`(외부 리소스) ·
/// `on*` 이벤트 속성 · `javascript:` href/src. **서식은 보존한다** — `<style>`·클래스·표까지
/// 붙여넣기 충실도가 우선이다(Word 서식 실기 09-01의 교훈). 전면 화이트리스트는 본편(D-62).
///
/// CF_HTML 헤더(StartHTML/EndHTML/StartFragment/EndFragment — **바이트 오프셋**)는
/// 내용이 바뀌므로 **다시 계산해 다시 쓴다**(SourceURL은 보존). 바뀐 게 없으면 `None`.
#[must_use]
pub fn sanitize_cf_html(data: &[u8]) -> Option<Vec<u8>> {
    let text = core::str::from_utf8(data).ok()?;
    // 헤더/본문 분리 — StartHTML 오프셋(십진)을 읽는다. 못 읽으면 손대지 않는다(fail-soft).
    let start_html = header_num(text, "StartHTML:")?;
    let (header, html) = (text.get(..start_html)?, text.get(start_html..)?);
    let cleaned = sanitize_html(html);
    if cleaned == html {
        return None;
    }
    // 헤더 재작성 — 원본 키 순서를 지키되 오프셋 4종만 새 값으로.
    let source_url: Option<&str> = header
        .lines()
        .find(|l| l.starts_with("SourceURL:"))
        .map(str::trim_end);
    let version: &str = header
        .lines()
        .find(|l| l.starts_with("Version:"))
        .map_or("Version:0.9", str::trim_end);
    // 자리수 고정(10자리) — 헤더 길이가 값에 영향을 주는 순환을 끊는 관례.
    let mut head = String::new();
    head.push_str(version);
    head.push_str("\r\nStartHTML:__________\r\nEndHTML:__________\r\nStartFragment:__________\r\nEndFragment:__________\r\n");
    if let Some(u) = source_url {
        head.push_str(u);
        head.push_str("\r\n");
    }
    let head_len = head.len();
    let frag_start = cleaned
        .find("<!--StartFragment-->")
        .map_or(0, |i| i + "<!--StartFragment-->".len());
    let frag_end = cleaned.find("<!--EndFragment-->").unwrap_or(cleaned.len());
    let fill = |h: &str, key: &str, v: usize| -> String {
        h.replacen(&format!("{key}__________"), &format!("{key}{v:010}"), 1)
    };
    let mut out_head = head;
    out_head = fill(&out_head, "StartHTML:", head_len);
    out_head = fill(&out_head, "EndHTML:", head_len + cleaned.len());
    out_head = fill(&out_head, "StartFragment:", head_len + frag_start);
    out_head = fill(&out_head, "EndFragment:", head_len + frag_end);
    let mut out = out_head.into_bytes();
    out.extend_from_slice(cleaned.as_bytes());
    Some(out)
}

fn header_num(text: &str, key: &str) -> Option<usize> {
    let i = text.find(key)?;
    let rest = &text[i + key.len()..];
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    let v: usize = digits.parse().ok()?;
    (v <= text.len()).then_some(v)
}

/// 요소·속성 차단 목록 정제 — 파서 없이 태그 경계 스캔(대소문자 무시).
/// ★ 헤더 없는 HTML(mac `public.html` · Linux `text/html`) 정제(09-04) — CF_HTML과 같은
/// 차단 목록. 바뀐 게 없으면 None(손대지 않는다). 보안 경계는 여전히 `sanitize_html` 한 지점.
#[must_use]
pub fn sanitize_plain_html(data: &[u8]) -> Option<Vec<u8>> {
    let html = core::str::from_utf8(data).ok()?;
    let cleaned = sanitize_html(html);
    (cleaned != html).then(|| cleaned.into_bytes())
}

fn sanitize_html(html: &str) -> String {
    // ① 내용째 지우는 요소.
    let mut s = strip_element(html, "script");
    s = strip_element(&s, "iframe");
    s = strip_element(&s, "object");
    s = strip_element(&s, "embed");
    // ② 단독 태그 제거.
    s = strip_void_tag(&s, "link");
    // ③ 태그 안 속성 정제(on* · javascript:).
    strip_attrs(&s)
}

/// `<tag …> … </tag>`(중첩 없음 가정 — 이 요소들은 중첩이 무의미)를 통째로 지운다.
fn strip_element(html: &str, tag: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    loop {
        let Some(open) = find_tag_open(rest, tag) else {
            out.push_str(rest);
            return out;
        };
        out.push_str(&rest[..open]);
        let after_open = &rest[open..];
        // 여는 태그의 '>'까지 — 자기닫힘(`/>`)이면 거기서 끝.
        let Some(gt) = after_open.find('>') else {
            // 깨진 태그 — 나머지를 통째로 버리기보다 그대로 두는 게 정직하다.
            out.push_str(after_open);
            return out;
        };
        let self_closing = after_open[..gt].ends_with('/');
        let mut cursor = open + gt + 1;
        if !self_closing {
            let lower = rest.to_ascii_lowercase();
            let close = format!("</{tag}");
            if let Some(c) = lower[cursor..].find(&close) {
                let c_abs = cursor + c;
                let c_end = rest[c_abs..]
                    .find('>')
                    .map_or(rest.len(), |g| c_abs + g + 1);
                cursor = c_end;
            } else {
                // 닫는 태그가 없다 — 나머지 전부가 그 요소 내용일 수 있어 버린다(fail-closed).
                return out;
            }
        }
        rest = &rest[cursor..];
    }
}

/// `<link …>` 단독 태그 제거.
fn strip_void_tag(html: &str, tag: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(open) = find_tag_open(rest, tag) {
        out.push_str(&rest[..open]);
        match rest[open..].find('>') {
            Some(gt) => rest = &rest[open + gt + 1..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}

/// `<tag` 여는 위치(대소문자 무시 · 단어 경계).
fn find_tag_open(html: &str, tag: &str) -> Option<usize> {
    let lower = html.to_ascii_lowercase();
    let needle = format!("<{tag}");
    let mut from = 0;
    while let Some(i) = lower[from..].find(&needle) {
        let at = from + i;
        let after = lower.as_bytes().get(at + needle.len()).copied();
        // `<li>`가 `<link>` 검색에 걸리지 않게 — 태그명 다음은 공백·'>'·'/'.
        if matches!(
            after,
            Some(b' ' | b'\t' | b'\r' | b'\n' | b'>' | b'/') | None
        ) {
            return Some(at);
        }
        from = at + needle.len();
    }
    None
}

/// 태그 내부의 `on*=` 속성과 `javascript:` URL 값을 걷어낸다.
fn strip_attrs(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let bytes = html.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'<' || i + 1 >= bytes.len() || !bytes[i + 1].is_ascii_alphabetic() {
            // 태그 밖(텍스트·주석·닫는 태그)은 그대로.
            out.push(bytes[i] as char);
            i += 1;
            continue;
        }
        let end = html[i..].find('>').map_or(html.len(), |g| i + g + 1);
        out.push_str(&clean_tag(&html[i..end]));
        i = end;
    }
    // UTF-8 경계 안전: 위 루프는 ASCII '<'/'>' 기준 분할이라 멀티바이트를 깨지 않지만,
    // 태그 밖 단일 바이트 push가 멀티바이트를 쪼갤 수 있어 재조립로 교정한다.
    if out.as_bytes() != html.as_bytes() {
        return rebuild_non_tag_safe(html);
    }
    out
}

/// strip_attrs의 안전 재구현 — 문자 단위로 태그를 찾아 처리(멀티바이트 안전).
fn rebuild_non_tag_safe(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(lt) = rest.find('<') {
        out.push_str(&rest[..lt]);
        let tag_rest = &rest[lt..];
        let is_elem = tag_rest[1..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic());
        let end = tag_rest.find('>').map_or(tag_rest.len(), |g| g + 1);
        if is_elem {
            out.push_str(&clean_tag(&tag_rest[..end]));
        } else {
            out.push_str(&tag_rest[..end]);
        }
        rest = &tag_rest[end..];
    }
    out.push_str(rest);
    out
}

/// 한 태그 문자열(`<a href=… onclick=…>`)에서 위험 속성 제거.
fn clean_tag(tag: &str) -> String {
    let mut out = String::with_capacity(tag.len());
    let mut chars = tag.char_indices().peekable();
    // 태그명까지 복사.
    let name_end = tag
        .find(|c: char| c.is_ascii_whitespace())
        .unwrap_or(tag.len());
    out.push_str(&tag[..name_end]);
    let mut rest = &tag[name_end..];
    loop {
        let trimmed = rest.trim_start();
        if trimmed.is_empty() || trimmed == ">" || trimmed == "/>" {
            out.push_str(rest);
            return out;
        }
        let ws_len = rest.len() - trimmed.len();
        let (attr, next) = take_attr(trimmed);
        let lower = attr.to_ascii_lowercase();
        let is_event = lower.starts_with("on")
            && lower[2..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic());
        let is_js_url = (lower.starts_with("href") || lower.starts_with("src"))
            && lower
                .split_once('=')
                .map(|x| x.1)
                .map(|v| v.trim_matches(|c| c == '"' || c == '\'' || c == ' '))
                .is_some_and(|v| v.to_ascii_lowercase().starts_with("javascript:"));
        if !(is_event || is_js_url) {
            out.push_str(&rest[..ws_len]);
            out.push_str(attr);
        } else if !out.ends_with(' ') {
            // 지운 자리는 공백 하나로(속성 붙음 방지).
            out.push(' ');
        }
        rest = next;
        let _ = &mut chars;
    }
}

/// 다음 속성 토큰 하나(값 포함 · 따옴표 인지)를 떼어 돌려준다.
fn take_attr(s: &str) -> (&str, &str) {
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut quote: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        match quote {
            Some(q) => {
                if b == q {
                    quote = None;
                }
            }
            None => match b {
                b'"' | b'\'' => quote = Some(b),
                b' ' | b'\t' | b'\r' | b'\n' => break,
                b'>' => break,
                b'/' if i + 1 < bytes.len() && bytes[i + 1] == b'>' => break,
                _ => {}
            },
        }
        i += 1;
    }
    (&s[..i], &s[i..])
}

#[cfg(test)]
mod cf_html_tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn wrap(html: &str) -> Vec<u8> {
        let head = format!(
            "Version:0.9\r\nStartHTML:{:010}\r\nEndHTML:{:010}\r\nStartFragment:{:010}\r\nEndFragment:{:010}\r\n",
            97,
            97 + html.len(),
            97,
            97 + html.len()
        );
        let mut v = head.into_bytes();
        v.extend_from_slice(html.as_bytes());
        v
    }

    /// 스크립트·이벤트 속성·javascript: URL이 사라지고 오프셋이 다시 맞는다.
    #[test]
    fn strips_script_events_and_js_urls_and_fixes_offsets() {
        let html = "<html><body><!--StartFragment--><p onclick=\"evil()\">안녕</p>\
<script>alert(1)</script><a href=\"javascript:x()\">링크</a><!--EndFragment--></body></html>";
        let out = sanitize_cf_html(&wrap(html)).expect("변경이 있어야 한다");
        let text = String::from_utf8(out).unwrap();
        assert!(!text.to_lowercase().contains("<script"));
        assert!(!text.to_lowercase().contains("onclick"));
        assert!(!text.to_lowercase().contains("javascript:"));
        assert!(text.contains("안녕"), "본문은 산다");
        // 오프셋 검증 — StartFragment가 정확히 마커 뒤를 가리킨다.
        let sf: usize = header_num(&text, "StartFragment:").unwrap();
        assert_eq!(
            &text[sf - "<!--StartFragment-->".len()..sf],
            "<!--StartFragment-->"
        );
        let eh: usize = header_num(&text, "EndHTML:").unwrap();
        assert_eq!(eh, text.len());
    }

    /// 서식(<style>·클래스·표)은 보존 — 붙여넣기 충실도 우선(D-62 1단은 차단 목록).
    #[test]
    fn keeps_styles_and_tables() {
        let html = "<html><head><style>.x{color:red}</style></head><body>\
<table class=\"x\"><tr><td>셀</td></tr></table></body></html>";
        assert!(
            sanitize_cf_html(&wrap(html)).is_none(),
            "위험 요소가 없으면 무변경"
        );
    }

    /// `<li>`는 `<link>` 제거에 걸리지 않는다(단어 경계).
    #[test]
    fn li_survives_link_stripping() {
        let html = "<ul><li>하나</li></ul><link rel=\"stylesheet\" href=\"x.css\">";
        let out = sanitize_cf_html(&wrap(html)).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("<li>하나</li>"));
        assert!(!text.contains("<link"));
    }

    /// 깨진 헤더·비UTF-8은 손대지 않는다(fail-soft).
    #[test]
    fn malformed_input_is_left_alone() {
        assert!(sanitize_cf_html(b"\xff\xfe not utf8").is_none());
        assert!(sanitize_cf_html(b"no header at all <script>x</script>").is_none());
    }
}

/// ★ 파일 경로 표현(09-12 · 기기 간 경로 전파) — URI 왕복 · plist · 중복 제거.
#[cfg(test)]
mod file_path_tests {
    use super::*;

    /// ★ 경로 → URI → 경로(09-12) — 공백·한글·`#`·`%`가 든 이름이 살아 돌아온다.
    #[test]
    fn file_uri_round_trips_through_parse_uri_list() {
        for path in ["/home/나/문서 초안.md", "/tmp/a#b%c.txt", "/srv/plain.txt"] {
            let uri = file_uri(path);
            assert!(uri.starts_with("file://"), "{uri}");
            assert_eq!(parse_uri_list(&uri), vec![path.to_string()], "{uri}");
        }
    }

    /// macOS 경로 배열 plist(XML) — 이스케이프된 이름까지 되돌린다.
    #[test]
    fn parse_plist_paths_reads_xml_array() {
        let xml = "<plist><array><string>/a/b.txt</string><string>/c/d &amp; e.md</string></array></plist>";
        assert_eq!(
            parse_plist_paths(xml.as_bytes()),
            vec!["/a/b.txt".to_string(), "/c/d & e.md".to_string()]
        );
        // 이진 plist는 **지어내지 않는다**(DR-31).
        assert!(parse_plist_paths(b"bplist00\x00\x01").is_empty());
    }

    /// ★ GNOME은 같은 목록을 두 이름으로 내놓는다 — 파일 하나가 둘로 보이면 안 된다(08-29).
    #[test]
    fn paths_of_dedupes_double_listing() {
        let reps = vec![
            crate::RawRep {
                format: "text/uri-list".into(),
                data: b"file:///tmp/a.txt".to_vec(),
            },
            crate::RawRep {
                format: "x-special/gnome-copied-files".into(),
                data: b"copy\nfile:///tmp/a.txt\nfile:///tmp/b.txt".to_vec(),
            },
        ];
        assert_eq!(
            paths_of(&reps),
            vec!["/tmp/a.txt".to_string(), "/tmp/b.txt".to_string()]
        );
    }
    /// ★ 셀 범위 그림 상한은 설정값을 따른다(10-04) — 상한을 올리면 큰 범위도 벡터 그림을 청한다.
    #[test]
    fn cell_picture_limits_are_configurable() {
        let excel = ["CF_ENHMETAFILE", "Biff12", "Link"];
        let link = b"Excel\0[b.xlsx]S\0R1C1:R300C10\0\0";
        let def = CellPictureLimits::default();
        assert!(
            skip_render_with(&excel, "CF_ENHMETAFILE", Some(link), def),
            "기본 200행 초과"
        );
        let wide = CellPictureLimits {
            rows: 500,
            cols: 50,
            cells: 5_000,
        };
        assert!(!skip_render_with(
            &excel,
            "CF_ENHMETAFILE",
            Some(link),
            wide
        ));
        let few_cells = CellPictureLimits {
            rows: 500,
            cols: 50,
            cells: 2_000,
        };
        assert!(
            skip_render_with(&excel, "CF_ENHMETAFILE", Some(link), few_cells),
            "셀 수 상한"
        );
        // 행·열 전체는 상한과 무관하게 언제나 청하지 않는다.
        let whole = b"Excel\0[b.xlsx]S\0C1\0\0";
        let huge = CellPictureLimits {
            rows: u32::MAX,
            cols: u32::MAX,
            cells: u32::MAX,
        };
        assert!(skip_render_with(
            &excel,
            "CF_ENHMETAFILE",
            Some(whole),
            huge
        ));
    }

    /// ★ T-55 — 평문 내용에 실린 Nautilus 레거시 표식은 파일 표현으로 올라간다.
    #[test]
    fn nautilus_text_mark_is_promoted_to_file_reps() {
        let rep = |f: &str, d: &str| crate::RawRep {
            format: f.into(),
            data: d.as_bytes().to_vec(),
        };
        let raw = "x-special/nautilus-clipboard\ncopy\nfile:///tmp/a.txt\nfile:///tmp/b%20c.txt\n";
        let mut reps = vec![rep("text/plain", raw)];
        assert!(promote_nautilus_text(&mut reps));
        assert_eq!(
            classify(&reps.iter().map(|r| r.format.as_str()).collect::<Vec<_>>()),
            ClipKind::Files
        );
        assert_eq!(
            paths_of(&reps),
            vec!["/tmp/a.txt".to_string(), "/tmp/b c.txt".to_string()]
        );
        assert!(
            reps.iter().all(|r| plain_rank(&r.format).is_none()),
            "생 문자열은 남지 않는다"
        );
        assert!(!is_file_cut(&reps));

        // 잘라내기 동사는 보존된다.
        let mut cut = vec![rep(
            "text/plain",
            "x-special/nautilus-clipboard\ncut\nfile:///tmp/a.txt",
        )];
        assert!(promote_nautilus_text(&mut cut));
        assert!(is_file_cut(&cut));

        // 표식이 첫 줄이 아니거나 file:// 줄이 없으면 글 그대로다.
        for t in [
            "메모: x-special/nautilus-clipboard\ncopy\nfile:///tmp/a.txt",
            "x-special/nautilus-clipboard\ncopy\n",
            "file:///tmp/a.txt",
        ] {
            let mut r = vec![rep("text/plain", t)];
            assert!(!promote_nautilus_text(&mut r), "{t}");
            assert_eq!(r[0].format, "text/plain");
        }
    }

    /// ★ T-53 — 파일 관리자 표현의 첫 줄이 `cut`이면 잘라내기(전파 제외 판정).
    #[test]
    fn file_cut_is_read_from_the_verb_line() {
        let rep = |f: &str, d: &str| crate::RawRep {
            format: f.into(),
            data: d.as_bytes().to_vec(),
        };
        assert!(is_file_cut(&[rep(
            "x-special/gnome-copied-files",
            "cut\nfile:///tmp/a.txt"
        )]));
        assert!(is_file_cut(&[rep(
            "x-special/KDE-copied-files",
            "cut\nfile:///tmp/a.txt"
        )]));
        assert!(!is_file_cut(&[rep(
            "x-special/gnome-copied-files",
            "copy\nfile:///tmp/a.txt"
        )]));
        // uri-list만 있으면(동사 없음) 복사다 · 글에 cut이 적혀 있어도 무관.
        assert!(!is_file_cut(&[rep("text/uri-list", "file:///tmp/a.txt")]));
        assert!(!is_file_cut(&[rep("text/plain", "cut\nfile:///tmp/a.txt")]));
    }
}
