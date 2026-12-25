//! i18n — **프로세스 전역 로케일 + 메시지 카탈로그**(영어 기본 · 한/중/일 언어팩).
//!
//! ★ **형태를 `nexa-beep` `nbeep-core::i18n`과 동형으로 맞춘다**([docs/13 §5](../../../docs/13-ui-reuse-from-beep.md)) —
//! 이식해 오는 `settings.rs`·컨트롤이 `tr(lang, Msg::…)` 계약에 의존하므로, 같은 모양이면
//! **`use` 경로만 바꾸면 된다**(DR-16).
//!
//! 외부 i18n 크레이트를 쓰지 않는다(DR-8). 문자열은 전부 `&'static str`이라 힙 할당·파일
//! 로드가 없다 — 예산 게이트(DR-9)에 무해하다.
//!
//! ## 카탈로그 형태 — "한 키 = 한 줄 4언어"
//!
//! [`Msg`]의 각 변형이 `[en, ko, zh, ja]`를 한 줄로 갖는다([`Msg::row`]). 한 줄에 모여 있어
//! **누락·불일치를 리뷰에서 바로 본다**. 새 UI 문자열 = 변형 1개 + 줄 1개.

use core::sync::atomic::{AtomicU8, Ordering};

/// 지원 언어 — **영어 기본** · 4개 기본 관리(사용자 확정 2026-08-26).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum Lang {
    /// 영어(기본·폴백).
    #[default]
    En,
    /// 한국어.
    Ko,
    /// 중국어(간체).
    Zh,
    /// 일본어.
    Ja,
}

impl Lang {
    /// 전 언어(설정 콤보·순회용).
    pub const ALL: [Lang; 4] = [Lang::En, Lang::Ko, Lang::Zh, Lang::Ja];

    /// 값 코드(설정 저장·복원 계약).
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ko => "ko",
            Lang::Zh => "zh",
            Lang::Ja => "ja",
        }
    }

    /// 코드 → 언어(미지 코드는 `None` — 호출자가 기본으로 폴백).
    #[must_use]
    pub fn from_code(s: &str) -> Option<Lang> {
        match s {
            "en" => Some(Lang::En),
            "ko" => Some(Lang::Ko),
            "zh" => Some(Lang::Zh),
            "ja" => Some(Lang::Ja),
            _ => None,
        }
    }

    /// 카탈로그 열 번호([`Msg::row`]의 인덱스).
    #[must_use]
    pub fn column(self) -> usize {
        match self {
            Lang::En => 0,
            Lang::Ko => 1,
            Lang::Zh => 2,
            Lang::Ja => 3,
        }
    }
}

static LANG: AtomicU8 = AtomicU8::new(0);

/// 현재 언어를 바꾼다(프로세스 전역).
pub fn set_lang(lang: Lang) {
    LANG.store(lang.column() as u8, Ordering::Relaxed);
}

/// 현재 언어.
#[must_use]
pub fn current_lang() -> Lang {
    match LANG.load(Ordering::Relaxed) {
        1 => Lang::Ko,
        2 => Lang::Zh,
        3 => Lang::Ja,
        _ => Lang::En,
    }
}

/// UI 문자열 키. **화면에 나가는 문자열은 전부 여기를 거친다** — 하드코딩 금지.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub enum Msg {
    /// 앱 이름.
    AppName,
    /// 검색 입력 안내문.
    SearchPlaceholder,
    /// 항목이 하나도 없을 때.
    EmptyHistory,
    /// 검색 결과 없음.
    NoMatches,

    // ── 타입 라벨 ─────────────────────────────
    /// 텍스트 항목.
    KindText,
    /// 서식 있는 텍스트.
    KindRichText,
    /// 이미지 항목.
    KindImage,
    /// 파일·폴더 목록 항목.
    KindFiles,
    /// 색상 항목.
    KindColor,

    // ── 보기 모드(FR-U-14) ────────────────────
    /// 일반 보기(서식·이미지를 그대로).
    ViewRich,
    /// 간략 보기(1행 + 작은 썸네일) — 기본값.
    ViewCompact,
    /// 한 줄 보기(평문 1줄).
    ViewPlain,

    // ── 동작 ──────────────────────────────────
    /// 복사(클립보드에 올림).
    ActionCopy,
    /// 종류 — 앱 고유 개체(도형·차트).
    KindObject,
    /// 보관 개수 입력 범위 경고.
    ValItemsRange,
    /// 트레이 최근 개수 입력 범위 경고.
    ValTrayCountRange,
    /// 붙여넣기 모드 — 원본 그대로.
    PasteOriginal,
    /// 붙여넣기 모드 — 평문으로.
    PastePlain,
    /// ★ 붙여넣기 모드 — **객체로**(파일·개체 표현만).
    PasteObject,
    /// ★ 붙여넣기 모드 — **경로만**(원격 내용을 끌어오지 않는다).
    PastePathOnly,
    /// 평문으로 붙여넣기(메뉴 항목 — 모드 라벨보다 길다).
    ActionPastePlain,
    /// 고정 토글.
    ActionPin,
    /// 항목 삭제.
    ActionDelete,
    /// 전체 비우기.
    ActionClearAll,
    /// 설정 열기.
    ActionSettings,
    /// 정보.
    ActionAbout,
    /// 종료.
    ActionQuit,
    /// 메인창 열기.
    ActionOpenMain,
    /// 캡처 일시정지 토글.
    ActionPauseCapture,

    // ── 상태 ──────────────────────────────────
    /// 기록이 암호화되어 있음.
    StatusEncrypted,
    /// 로컬 전용(네트워크로 나가지 않음).
    StatusLocalOnly,
    /// 현재 클립보드 내용(트레이 메뉴 머리).
    StatusCurrentClipboard,
    /// 이 환경에서는 클립보드 수집이 불가능함(Wayland/GNOME 등).
    StatusWatchUnsupported,

    // ── 동기화(기본 기능 — 사용자 확정 08-26) ──
    /// 기기 간 동기화.
    SyncTitle,
    /// 동기화 사용 여부.
    SyncEnabled,
    /// 연결된 기기 목록.
    SyncDevices,
    /// 새 기기 승인 대기.
    SyncPendingApproval,
    /// 전송 구간은 종단 암호화된다.
    SyncEndToEnd,

    // ── 설정 화면(registry) — docs/14 ──
    /// 작게.
    SizeSmall,
    /// 보통(기본).
    SizeNormal,
    /// 크게.
    SizeLarge,
    /// 아주 크게.
    SizeExtraLarge,
    /// 가장 크게.
    SizeXLarge,
    /// 분 단위 입력 범위 오류.
    ValMinutesRange,
    /// 콤보의 직접 입력 항목.
    CustomInput,
    /// 목록 컨트롤 빈 상태 표시(ListEditor · 09-01).
    ListEmpty,
    /// UI 글꼴 설정(09-01 사용자 요청 — JetBrains Mono 등 시스템 글꼴 지정).
    SetUiFont,
    SetUiFontDesc,
    /// ★ 고정폭 글꼴(09-04 — 터미널/코드 리치 런).
    SetMonoFont,
    SetMonoFontDesc,
    /// 보관 기간(T-13 · 09-01).
    SetMaxAge,
    SetMaxAgeDesc,
    /// 총용량 상한(T-13 · 09-01).
    SetMaxTotal,
    SetMaxTotalDesc,
    /// ★ 항목 용량 상한(T-81 · 10-17).
    SetItemMaxMb,
    SetItemMaxMbDesc,
    /// 시스템 기본 글꼴.
    SystemDefaultFont,
    /// 설정 카테고리: 일반.
    CatGeneral,
    /// 설정 카테고리: 단축키.
    CatShortcuts,
    /// ★ 단축키 설정(09-04): 동작 라벨 3 · 공통 설명 · 캡처 오버레이 문구.
    SetHotkeyOpen,
    SetHotkeyOpenAlt,
    SetHotkeyPastePlain,
    SetHotkeyDesc,
    /// ★ 창 안 단축키(09-08 사용자 — "내장 단축키도 전부 설정 항목에"): 하위 그룹 2 · 공통 설명 · 동작 라벨 14.
    SubKeysGlobal,
    SubKeysWindow,
    SetKeyWindowDesc,
    SetKeyPick,
    SetKeyPickPlain,
    SetKeyPickN,
    SetKeyStackToggle,
    SetKeyStackPaste,
    SetKeyStackPasteNl,
    SetKeyStackPastePlain,
    SetKeyStackPastePlainNl,
    SetKeyPin,
    SetKeyDelete,
    SetKeySettings,
    SetKeyViewRich,
    SetKeyViewCompact,
    SetKeyViewPlain,
    /// ★ T-47 잔여(11-08) — 팝업 → 메인창 · 미리보기 토글 · 전체 비우기.
    SetKeyMainWindow,
    SetKeyPreview,
    SetKeyClearAll,
    /// ★ 전체 비우기 2단계 무장 안내(메인창 상태줄 · `{}` = 단축키 표기).
    StatusClearArm,
    HotkeyNone,
    HotkeyTitle,
    HotkeyPrompt,
    HotkeyNeedMod,
    /// 창 안 단축키 캡처의 규칙 안내(09-08) — 글자·숫자·`,`만 수식 키 필수.
    HotkeyNeedModWin,
    HotkeyRemove,
    HotkeyOk,
    HotkeyCancel,
    /// 설정 카테고리: 캡처.
    CatCapture,
    /// 설정 카테고리: 보관.
    CatStorage,
    /// 설정 카테고리: 보안·개인정보.
    CatPrivacy,
    /// 설정 카테고리: 붙여넣기.
    CatPaste,
    /// 설정 카테고리: 모양.
    CatAppearance,
    /// 설정 카테고리: 검색.
    CatSearch,
    /// 설정 카테고리: 동기화.
    CatSync,
    /// 설정 카테고리: 고급.
    CatAdvanced,
    /// ★ 설정 카테고리: 정보(About · 09-12).
    CatAbout,
    // ── 설정 체계 개편(10-10 · nexa-beep docs/50 P2 동일) — 그룹 트리·카드 문구 ──
    /// 설정 그룹(트리 최상위 — nexa-sql CATEGORY_TREE 차용): 일반(일반·단축키).
    GrpGeneral,
    /// 설정 그룹: 클립보드(캡처·붙여넣기·검색·보관·개인정보).
    GrpClipboard,
    /// 설정 그룹: 모양.
    GrpAppearance,
    /// 설정 그룹: 동기화.
    GrpSync,
    /// 설정 그룹: 고급(고급·정보).
    GrpAdvanced,
    /// 언어 "시스템 언어 따름"(`app.lang=system` · 기본값).
    LangSystem,
    /// 고급 설정 스위치 라벨.
    PrefsAdvanced,
    /// "고급 설정 {}개 숨김 — 고급을 켜면 보입니다".
    PrefsAdvancedHidden,
    /// "기본값: {}".
    LblDefaultValue,
    /// 카드 [초기화].
    BtnReset,
    /// 하단 [설정 파일 열기…].
    BtnOpenSettingsFile,
    /// 하단 [닫기].
    BtnClose,
    /// 키 복사 버튼 툴팁.
    PrefsCopyKey,
    /// 종속 잠금 안내 "“{}”을(를) 켜면 쓸 수 있습니다".
    PrefsLockedBy,
    /// 종속 잠금 안내(값 일치형) "“{}”이(가) {}일 때 쓸 수 있습니다".
    PrefsLockedByValue,
    /// 상태줄 "설정 파일을 열었습니다: {}".
    StSettingsFileOpened,
    /// 상태줄 "키를 복사했습니다: {}".
    StKeyCopied,
    /// 설정 창 제목(10-10 · 종전 한국어 고정 → i18n · Linux는 서버 장식 글꼴 문제로 ASCII 유지).
    WinTitleSettings,
    // ── 라이선스 화면(10-10 P4 · beep nbeep-ui license_win 이식) · 파일 선택기 라벨(P3 · nexa-dlg) ──
    LicInfoState,
    LicInfoStateDesc,
    LicInfoId,
    LicInfoIdDesc,
    LicInfoFile,
    LicInfoFileDesc,
    LicInfoMachine,
    LicInfoMachineDesc,
    /// 도움말 ▸ 라이선스… 메뉴 항목·창 제목 꼬리.
    LicMenu,
    /// 라이선스 창 제목.
    LicTitle,
    /// 상태 줄: 파일 없음(무료 · 비상업).
    LicStateFree,
    /// 상태 줄: 정식 — `{}` = 등급(pro·org…).
    LicStateLicensed,
    /// 상태 줄: 무효 — `{}` = 사유(LicWhy*).
    LicStateInvalid,
    /// 상태 줄: 영구 라이선스의 업데이트 기한 뒤 빌드 — `{}` = updates_until.
    LicStateOutdated,
    /// 상태 줄: 만료 — `{}` = expires.
    LicStateExpired,
    /// 무효 사유: 서명.
    LicWhySignature,
    /// 무효 사유: 다른 제품.
    LicWhyProduct,
    /// 무효 사유: 다른 기기.
    LicWhyMachine,
    /// 무효 사유: 이 빌드에 검증 키 없음.
    LicWhyNoRoot,
    /// 무효 사유: 형식(읽을 수 없음·중복 키·손상).
    LicWhyFormat,
    /// 표 라벨: 파일.
    LicRowFile,
    /// 표 라벨: 라이선스 ID.
    LicRowId,
    /// 표 라벨: 사용자.
    LicRowLicensee,
    /// 표 라벨: 종류 / 등급.
    LicRowTier,
    /// 표 라벨: 유효 기한.
    LicRowTerm,
    /// 표 라벨: 업데이트 기한(영구 모델).
    LicRowUpdates,
    /// 표 라벨: 빌드일.
    LicRowBuild,
    /// 표 라벨: 기기 코드.
    LicRowMachine,
    /// 기한 없음.
    LicTermForever,
    /// 요청 코드 안내 — `{}` = 보낼 이메일(링크 · 클릭 = 복사).
    LicReqTitle,
    /// 요청 코드 메타: 이름(입력 안내).
    LicReqName,
    /// 요청 코드 메타: 이메일(입력 안내).
    LicReqEmail,
    /// 버튼: 요청 코드 복사(발급기 안내 문구와 일치 — nexa-license presets).
    LicBtnCopyReq,
    /// 버튼: 라이선스 파일 열기…(발급기 안내 문구와 일치).
    LicBtnOpen,
    /// 버튼: 제거.
    LicBtnRemove,
    /// 버튼: 닫기.
    LicBtnClose,
    /// 기기 ID 없음 — 요청 코드 불가.
    LicNoMachine,
    /// 창 아래 안내(D-33-6).
    LicHint,
    /// 결과: 설치 — `{}` = 라이선스 ID.
    LicNoteInstalled,
    /// 결과: 거부(쓰지 않음) — `{}` = 상태 사유.
    LicNoteRejected,
    /// 결과: 제거.
    LicNoteRemoved,
    /// 결과: 제거할 것 없음.
    LicNoteNothing,
    /// 결과: 요청 코드 복사.
    LicNoteCopied,
    /// 결과: 이메일 주소 복사.
    LicNoteAddrCopied,
    /// 결과: 입출력 실패 — `{}` = 오류.
    LicNoteError,
    /// 파일 이름 라벨.
    PkFileName,
    /// 파일 형식 라벨.
    PkFileType,
    /// 확정 버튼(열기).
    PkOkOpen,
    /// 확정 버튼(저장).
    PkOkSave,
    /// 확정 버튼(폴더 고르기).
    PkOkFolder,
    /// 폴더 고르기의 이름 상자 라벨.
    PkFolderName,
    /// 취소.
    PkCancel,
    /// 새 폴더 버튼.
    PkNewFolder,
    /// 새 폴더 기본 이름.
    PkNewFolderName,
    /// 숨김 파일 표시.
    PkShowHidden,
    /// 점 파일 표시.
    PkShowDot,
    /// 열 제목: 이름.
    PkColName,
    /// 열 제목: 수정한 날짜.
    PkColModified,
    /// 열 제목: 크기.
    PkColSize,
    /// 열 제목: 종류.
    PkColKind,
    /// 종류 셀: 폴더.
    PkKindFolder,
    /// 종류 셀: 파일(`{EXT} File`의 뒷말).
    PkKindFile,
    /// 장소: 홈.
    PkPlaceHome,
    /// 장소: 바탕 화면.
    PkPlaceDesktop,
    /// 장소: 문서.
    PkPlaceDocuments,
    /// 장소: 다운로드.
    PkPlaceDownloads,
    /// 장소 그룹: 내 PC(드라이브 목록).
    PkPlaceDrives,
    /// 종류 셀: 드라이브.
    PkKindDrive,
    /// 장소 그룹: 최근.
    PkPlaceRecent,
    /// 경로 상자 안내.
    PkPathHint,
    /// 오류: 파일 없음.
    PkErrNotFound,
    /// 안내: 같은 이름 존재.
    PkErrExists,
    /// 덮어쓰기 확인 — `{0}` = 파일 이름.
    PkOverwriteAsk,
    /// 덮어쓰기 확인 버튼.
    PkOverwriteYes,
    /// 오류: 파일명 규칙.
    PkErrBadName,
    /// 오류: 폴더를 읽을 수 없음.
    PkErrList,
    /// 오류: 새 폴더 실패.
    PkErrMkdir,
    /// 우클릭: 열기.
    PkMenuOpen,
    /// 우클릭: 경로 복사.
    PkMenuCopyPath,
    /// 우클릭: 이름 복사.
    PkMenuCopyName,
    /// 우클릭: 새로 고침.
    PkMenuRefresh,
    /// 다중 선택 안내 — `{0}` = 파일 수 · `{1}` = 합계 크기.
    PkMultiSelected,
    /// 필터: 모든 파일.
    PkFilterAll,
    /// 필터: 폴더(폴더 고르기).
    PkFilterFolders,
    /// 필터: 신원 키.
    PkFilterKey,
    /// 필터: 설정 백업.
    PkFilterSettings,
    /// 필터: 이미지.
    PkFilterImage,
    /// 필터: 대화 기록 세그먼트.
    PkFilterHistory,
    /// 필터: 라이선스.
    PkFilterLicense,
    /// 로그인 시 자동 시작.
    SetAutostart,
    /// 자동 시작 설명.
    SetAutostartDesc,
    /// 언어.
    SetLang,
    /// 언어 설명.
    SetLangDesc,
    /// 팝업 위치.
    SetPopupAt,
    /// 팝업 위치 설명(커서 기본).
    SetPopupAtDesc,
    /// 값: 마우스 커서 위치.
    ValCursor,
    /// 값: 화면 중앙.
    ValScreenCenter,
    /// 값: 마지막 위치.
    ValLastPos,
    /// 목록 보기 모드.
    SetViewMode,
    /// 퀵 팝업 보기 모드 설정 라벨(09-02).
    SetPopupView,
    /// 퀵 팝업 보기 모드 설정 설명.
    SetPopupViewDesc,
    /// 보기 모드 설명.
    SetViewModeDesc,
    /// 테마.
    SetTheme,
    /// 테마 설명.
    SetThemeDesc,
    /// ★ 창 투명도 — 포커스 있을 때(11-06 · nexa-dir3 T-102·T-199 이식).
    SetTransparency,
    SetTransparencyDesc,
    /// 창 투명도 — 포커스 없을 때(메인만).
    SetTransparencyBlur,
    SetTransparencyBlurDesc,
    /// 창 투명도 설명 꼬리 — Wayland 네이티브 창이라 적용 안 됨(T-91 · 11-14).
    SetTransparencyWaylandNote,
    /// 자체 창(설정 · 팝업) 포커스 때 메인 활성 유지(GAP-039 묶음).
    SetDialogKeepsActive,
    SetDialogKeepsActiveDesc,
    /// 포커스 없을 때 투명도 적용 유예(ms · 고급).
    SetBlurGraceMs,
    SetBlurGraceMsDesc,
    /// 값: 시스템 설정을 따름.
    ValSystem,
    /// 값: 다크.
    ValDark,
    /// 값: 라이트.
    ValLight,
    /// 텍스트 저장.
    SetCapText,
    /// 이미지 저장.
    SetCapImage,
    /// 파일·폴더 저장.
    SetCapFiles,
    /// 서식 저장.
    SetCapRich,
    /// 원본 포맷 보존.
    SetCapNative,
    /// 원본 포맷 설명.
    SetCapNativeDesc,
    /// Excel 셀 범위 그림 상한(10-04) — 행 · 열 · 셀.
    SetCellPicRows,
    SetCellPicRowsDesc,
    SetCellPicCols,
    SetCellPicColsDesc,
    SetCellPicCells,
    SetCellPicCellsDesc,
    /// 최대 항목 수.
    SetMaxItems,
    /// 항목 수 설명.
    SetMaxItemsDesc,
    /// 정렬.
    SetSortBy,
    /// 값: 최근 복사순.
    ValRecentCopy,
    /// 값: 최초 복사순.
    ValFirstCopy,
    /// 값: 복사 횟수순.
    ValCopyCount,
    /// 민감 표식 존중.
    SetRespectMarks,
    /// 표식 설명.
    SetRespectMarksDesc,
    /// 브라우저 암호 관리자 복사 차단(D-79).
    SetConcealBrowserPw,
    /// 위 설명.
    SetConcealBrowserPwDesc,
    /// 차단할 출처 URL 목록(직접 편집).
    SetConcealUrls,
    /// 위 설명.
    SetConcealUrlsDesc,
    /// 제외 앱 목록(FR-S-2).
    SetExcludeApps,
    /// 위 설명.
    SetExcludeAppsDesc,
    /// 트레이 메뉴 — 열기.
    TrayOpen,
    /// 트레이 메뉴 — 종료.
    TrayQuit,
    /// 트레이 메뉴 "설정"(09-01 사용자 요청 — 우클릭에서 바로).
    TraySettings,
    /// ★ Dock 아이콘 표시(T-12e mac · 09-03).
    SetDockIcon,
    StSyncRevoke,
    StSyncDelete,
    StSyncSas,
    SetSyncRetry,
    SetSyncRetryDesc,
    SyncRetryNormal,
    SyncRetryPatient,
    SyncRetryEager,
    /// ★ 파일 경로 전파 on/off(09-12 · DR-6).
    SetSyncFiles,
    SetSyncFilesDesc,
    /// 받은 파일 항목을 파일로 올릴지 경로 글자로 올릴지(docs/08 §3-1 안 "다" vs "나").
    SetSyncFilesPaste,
    SetSyncFilesPasteDesc,
    SyncFilesAdaptive,
    SyncFilesTextOnly,
    /// 한 항목에 실어 보낼 경로 수 상한.
    SetSyncFilesMax,
    SetSyncFilesMaxDesc,
    // ── ★ 파일 내용 공유(09-12 · DR-30 · docs/26) ─────────────
    /// 붙여넣을 때 원본 기기에서 내용 받기 on/off.
    SetSyncFileContents,
    SetSyncFileContentsDesc,
    /// 자동(백그라운드) 캐시 상한(항목 합계 MB · 0 = 끔).
    SetSyncFileAuto,
    SetSyncFileAutoDesc,
    /// 백그라운드 속도 상한(KB/s).
    SetSyncFileBgRate,
    SetSyncFileBgRateDesc,
    /// 붙여넣기 시 받아올 최대 합계(MB) — 넘으면 경로만.
    SetSyncFileMax,
    SetSyncFileMaxDesc,
    /// 캐시 용량(MB).
    SetSyncFileCache,
    SetSyncFileCacheDesc,
    /// ★ 받은 파일 저장 폴더(09-13 사용자) — 빈 값 = OS 사용자 다운로드 폴더 아래 `Nexa Clip`.
    SetSyncFileDir,
    SetSyncFileDirDesc,
    SetSyncFileDirHint,
    /// 전송 패널·배지·알림.
    XferPanel,
    XferStop,
    XferRetry,
    XferClear,
    XferStopAll,
    XferQueued,
    XferActive,
    XferOffline,
    XferDone,
    /// 패널이 열려 있는데 전송이 없다(09-13 토글 버튼).
    XferNone,
    XferFailed,
    XferStopped,
    BadgeCached,
    BadgeRemote,
    NotifyFilesReady,
    NotifyFilesFetching,
    NotifyFilesFailed,
    TrayXfer,
    SyncRelayOff,
    StSyncLanOnly,
    SyncApprove,
    SyncApproveDesc,
    SyncApproveVerb,
    StSyncApproved,
    StSyncApproveNone,
    StSyncDevApproved,
    StSyncDevNeedsApproval,
    /// 위 설명.
    SetDockIconDesc,
    // ── 메인창·팝업 표시 문자열(09-02 i18n 스윕 — "기본 언어 en인데 한글이 보인다").
    SearchHint,
    MainTitleSuffix,
    MainNoItems,
    MainNoMatch,
    PopupNoItems,
    /// 상태줄 — `{}`에 개수가 들어간다(replacen).
    StatusLine,
    StatusLineFiltered,
    TipPin,
    TipDelete,
    TipCopy,
    TipCopyPlain,
    TipAlwaysTop,
    /// ★ ⚙ 툴팁(09-07) — `{}` = OS별 단축키(`Ctrl+,` · `⌘,`).
    TipSettings,
    /// ★ 상태줄 보기 모드 표시(09-07) — 첫 `{}` = 보기 이름 · 둘째 `{}` = 전환 단축키(`Alt+1/2/3` · `⌥1/2/3`).
    StatusView,
    /// 미리보기 패널 토글 툴팁(09-02 K4).
    TipPreview,
    /// ★ 전송 패널 토글 툴팁(09-13).
    TipXfer,
    /// ★ 감시 토글 툴팁(09-04) — 감시 중: 누르면 중지.
    TipCaptureStop,
    /// 감시 중지됨: 누르면 재개.
    TipCaptureResume,
    TipSyncRelay,
    TipSyncLocal,
    TipSyncOff,
    TipSyncDown,
    MenuCopy,
    MenuCopyPlain,
    MenuCopyObject,
    MenuCopyPath,
    MenuPin,
    MenuUnpin,
    MenuEdit,
    MenuDelete,
    /// 컨텍스트 메뉴: 이미지로 복사(렌더 · 09-03).
    MenuCopyImage,
    MenuOrigin,
    DedupLabel,
    /// 팝업 푸터: 스택 순차 붙여넣기 힌트 1행(09-03 ③ · 09-08 — `{}` = 개수 · 순차 키 · 줄바꿈 키).
    HintStack,
    /// 팝업 푸터: 스택 힌트 2행(09-08 — `{}` = 평문 키 · 평문+줄바꿈 키 · 담기 키).
    HintStack2,
    /// 동기화: 핸들(내 아이디) 설정 라벨(09-03 기반).
    SetSyncHandle,
    SetSyncDeviceName,
    SetSyncDeviceNameDesc,
    SetSyncDevices,
    SetSyncDevicesDesc,
    StSyncDevMe,
    StSyncDevOnline,
    StSyncDevAgo,
    /// 동기화: 핸들 설명.
    SetSyncHandleDesc,
    /// 동기화: 페어링 패스프레이즈 라벨.
    SetSyncPass,
    /// 동기화: 패스프레이즈 설명.
    SetSyncPassDesc,
    /// 동기화: 릴레이 서버 주소 라벨.
    SetSyncRelay,
    /// 릴레이 기본 옵션 라벨(공식 서버).
    SyncRelayDefault,
    /// 릴레이 포트 설정 라벨.
    SetSyncPort,
    /// 릴레이 포트 설명.
    SetSyncPortDesc,
    /// 포트 47300 옵션 라벨(실값 표기 — beep 08-22 교훈).
    SyncPort47300,
    /// 연결 테스트 라벨.
    SyncTest,
    /// 연결 테스트 설명.
    SyncTestDesc,
    /// 연결 테스트 버튼 동사.
    SyncTestVerb,
    /// 상태: 접속 중.
    StSyncTesting,
    /// 상태: 접속 성공(`{}` = 서버 · `{}` = 핀 앞 8자).
    StSyncTestOk,
    /// 상태: 접속 실패(`{}` = 사유).
    StSyncTestFail,
    /// ★ 접속 실패 사유(11-08 · 와이어 v2 후속 · `SyncFail` 종류별) — `StSyncTestFail`의 `{}` 자리에 들어간다.
    StSyncFailWire,
    StSyncFailWireNone,
    StSyncFailRejected,
    StSyncFailPin,
    StSyncFailHandshake,
    StSyncFailIo,
    StSyncFailProtocol,
    StSyncFailIdentity,
    StSyncFailResolve,
    /// 재시도 안내 꼬리 — `{}` = 초 · `{}` = 연속 실패 횟수.
    StSyncRetryIn,
    /// ★ 설정 › 동기화 "서버" 보고 행(11-08) — 제목 · 설명 · 본문(연결됨 / 미접속).
    SyncServerInfo,
    SyncServerInfoDesc,
    StSyncServerLine,
    StSyncServerNone,
    /// ★ 로그 화면(S9 · T-22b · 11-08) — 설정 행 · 화면 라벨.
    SetLogView,
    SetLogViewDesc,
    SetLogViewVerb,
    LogFilterAll,
    LogFilterWarn,
    LogFilterError,
    LogBtnCopy,
    LogBtnClear,
    LogBtnClose,
    LogEmpty,
    /// `{}` = 보이는 수 · `{}` = 전체 수.
    LogCount,
    /// `{}` = 상한 때문에 버려진 수.
    LogDropped,
    LogColSubject,
    LogColCause,
    LogColAction,
    LogCopied,
    /// ★ 진단 기록(DR-31 "원인 + 조치") — 무엇/조치 짝(원인은 오류 원문).
    DiagWhatSync,
    DiagActSyncUpdate,
    DiagActSyncPin,
    DiagActSyncAddr,
    DiagActSyncRetry,
    DiagWhatAutostart,
    DiagActAutostart,
    DiagWhatPublish,
    DiagActPublish,
    DiagWhatReload,
    DiagWhatStore,
    DiagActStore,
    DiagWhatInject,
    DiagActInject,
    DiagWhatFiles,
    DiagActFiles,
    /// 상태: 패스프레이즈 추천됨.
    StSyncPassSuggested,
    /// 연결 해제 라벨.
    SyncDisconnect,
    /// 연결 해제 설명.
    SyncDisconnectDesc,
    /// 연결 해제 버튼 동사.
    SyncDisconnectVerb,
    /// 상태: 해제됨.
    StSyncDisconnected,
    /// ★ 기기 목록 갱신 라벨(10-15 · T-80).
    SyncRefresh,
    /// 기기 목록 갱신 설명.
    SyncRefreshDesc,
    /// 기기 목록 갱신 버튼 동사.
    SyncRefreshVerb,
    /// 상태: 탐색 중(`{}` = 알려진 기기 수 · `{}` = 힌트 수).
    StSyncRefreshing,
    /// ★ 상태: 핸들·암호 미설정(09-04) — 접속 불가.
    StSyncNeedIdentity,
    /// 상태: 연결 안 됨.
    StSyncNotConnected,
    /// 동기화: 릴레이 주소 설명.
    SetSyncRelayDesc,
    EditorHint,
    HintFiles,
    HintRich,
    HintImage,
    HintDefault,
    /// ★ 팝업 푸터 — 핀 지정/해제 키 안내(10-17 사용자 — 팝업에서도 핀).
    HintPin,
    CtxSelectAll,
    CtxCopy,
    CtxCut,
    CtxPaste,
    /// 편집 시트 줄 바꿈 스위치 라벨(09-02).
    WrapLabel,
    /// 닫을 때 트레이로.
    SetCloseToTray,
    /// 위 설명.
    SetCloseToTrayDesc,
    /// 이미지 미리보기(썸네일).
    SetImagePreview,
    /// 위 설명.
    SetImagePreviewDesc,
    /// 종료 시 기록 비우기.
    SetClearOnQuit,
    /// 자동 붙여넣기.
    SetPasteAuto,
    /// 자동 붙여넣기 설명.
    SetPasteAutoDesc,
    /// 항상 평문으로.
    SetPastePlainDefault,
    /// 검색 방식.
    SetSearchMode,
    /// 값: 정확히 일치.
    ValExact,
    /// 값: 유사 검색.
    ValFuzzy,
    /// 값: 정규식.
    ValRegex,
    /// ★ 검색 방식 설명(09-04).
    SetSearchModeDesc,
    /// 한글 조합 중 검색.
    SetHangulCompose,
    /// 동기화 설명.
    SetSyncEnabledDesc,
    /// 트레이 최근 항목 수.
    SetTrayRecent,
    SetTrayRecentDesc,
    /// ★ 정보 화면(09-12) — 보고 행 · 복사 행 · 줄 라벨.
    SetAboutInfo,
    SetAboutInfoDesc,
    SetAboutCopy,
    SetAboutCopyDesc,
    SetAboutCopyVerb,
    AboutBuild,
    AboutExe,
    AboutSize,
    AboutHash,
    AboutHashPending,
    AboutOs,
    AboutData,
    /// 진단 로그.
    SetDiagLog,
    /// 로그 설명.
    SetDiagLogDesc,
    /// ★ 기록 모두 삭제(09-04 · 고급) — 라벨 · 설명 · 버튼 · 무장 노트 · 완료 노트.
    SetClearHistory,
    SetClearHistoryDesc,
    SetClearHistoryVerb,
    NoteClearArmed,
    NoteClearDone,
    /// 값: 영어.
    ValLangEn,
    /// 값: 한국어.
    ValLangKo,
    /// 값: 중국어(간체).
    ValLangZh,
    /// 값: 일본어.
    ValLangJa,
    // ── ★ 알림·움직임(11-03 · nexa-sql `ui.toast_*`·`ui.flash_*`·`scroll.fast_*` 차용) ──
    /// 카테고리: 알림·움직임.
    CatNotify,
    SubNotifyToast,
    SubNotifyFlash,
    SubNotifyScroll,
    SetToastMs,
    SetToastMsDesc,
    SetToastAlpha,
    SetToastAlphaDesc,
    SetToastProgress,
    SetToastProgressDesc,
    SetToastPos,
    SetToastPosDesc,
    ValCornerBr,
    ValCornerBl,
    ValCornerTr,
    ValCornerTl,
    SetFlashHoldMs,
    SetFlashHoldMsDesc,
    SetFlashMs,
    SetFlashMsDesc,
    SetFlashShape,
    SetFlashShapeDesc,
    ValShapeRounded,
    ValShapeRect,
    ValShapeNone,
    SetScrollFast,
    SetScrollFastDesc,
    SetScrollFastSpeed,
    SetScrollFastSpeedDesc,
    ValSpeedSlow,
    ValSpeedNormal,
    ValSpeedFast,
    ValSpeedFaster,
    SetScrollFastHud,
    SetScrollFastHudDesc,
    SetScrollFastHudPos,
    SetScrollFastHudPosDesc,
    SetScrollFastHudFadeMs,
    SetScrollFastHudFadeMsDesc,
    SetScrollFastHudHoldMs,
    SetScrollFastHudHoldMsDesc,
    SetScrollFastWindowMs,
    SetScrollFastWindowMsDesc,
    ValToastMsRange,
    ValPctRange,
    ValFlashMsRange,
    ValScrollMsRange,
    /// 범위: 창 투명도 0~90 %(11-06).
    ValTransparencyRange,
    /// 범위: 흐리기 유예 0~2000 ms(11-06).
    ValGraceMsRange,
    // ── ★ 설정 창 "변경" 보기 · JSON 편집 · 가져오기/내보내기(11-03 · nexa-sql prefs_win 차용) ──
    PrefsChangedOnly,
    PrefsNoChanged,
    /// 설정 검색 0건 안내(11-16 · nexa-sql D-475 차용) — "'{}'와 일치하는 설정이 없습니다".
    PrefsNoMatch,
    BtnEditJson,
    BtnImportSettings,
    BtnExportSettings,
    SetOpenSettingsFile,
    SetOpenSettingsFileDesc,
    ToastSettings,
    StJsonOpened,
    StJsonReloaded,
    StJsonError,
    StUnknownKeys,
    StInvalidKeys,
    StExported,
    StImported,
    StSettingRejected,
    PkFilterJson,
    // ── 파일 선택기 이름 바꾸기·삭제·되돌리기(11-03 · nexa-ui nexa-dlg PickerLabels 8필드 추가 대응) ──
    PkMenuRename,
    PkErrRename,
    PkMenuDelete,
    PkErrDelete,
    PkPermDeleteAsk,
    PkMenuUndo,
    PkMenuRedo,
    PkErrUndo,
}

impl Msg {
    /// `[en, ko, zh, ja]` — 한 줄에 모아 누락을 리뷰에서 잡는다.
    #[must_use]
    pub fn row(self) -> [&'static str; 4] {
        match self {
            Msg::AppName => ["Nexa Clip", "Nexa Clip", "Nexa Clip", "Nexa Clip"],
            Msg::SearchPlaceholder => [
                "type to search…",
                "검색어를 입력하세요…",
                "输入以搜索…",
                "検索…",
            ],
            Msg::EmptyHistory => [
                "Nothing copied yet",
                "복사한 항목이 없습니다",
                "还没有复制记录",
                "コピー履歴がありません",
            ],
            Msg::NoMatches => ["No matches", "일치하는 항목 없음", "无匹配项", "一致なし"],

            Msg::KindText => ["Text", "텍스트", "文本", "テキスト"],
            Msg::KindRichText => [
                "Formatted text",
                "서식 있는 텍스트",
                "带格式文本",
                "書式付きテキスト",
            ],
            Msg::KindImage => ["Image", "이미지", "图片", "画像"],
            Msg::KindFiles => ["Files", "파일", "文件", "ファイル"],
            Msg::KindColor => ["Color", "색상", "颜色", "色"],

            Msg::ViewRich => ["Rich", "일반 보기", "标准视图", "リッチ表示"],
            Msg::ViewCompact => ["Compact", "간략 보기", "简洁视图", "簡易表示"],
            Msg::ViewPlain => ["Plain", "한 줄 보기", "单行视图", "1行表示"],

            Msg::ActionCopy => ["Copy", "복사", "复制", "コピー"],
            Msg::KindObject => ["Object", "개체", "对象", "オブジェクト"],
            Msg::ValItemsRange => [
                "Enter 10-100000",
                "10~100000 사이로 입력하세요",
                "请输入 10~100000",
                "10~100000 で入力してください",
            ],
            Msg::ValTrayCountRange => [
                "Enter 3-20",
                "3~20 사이로 입력하세요",
                "请输入 3~20",
                "3~20 で入力してください",
            ],
            Msg::PasteOriginal => ["Original", "원본", "原始格式", "元の形式"],
            Msg::PastePlain => ["Plain text", "평문", "纯文本", "書式なし"],
            Msg::PasteObject => ["As object", "객체로", "作为对象", "オブジェクトとして"],
            Msg::PastePathOnly => ["Path only", "경로만", "仅路径", "パスのみ"],
            Msg::ActionPastePlain => [
                "Paste as plain text",
                "평문으로 붙여넣기",
                "以纯文本粘贴",
                "書式なしで貼り付け",
            ],
            Msg::ActionPin => ["Pin", "고정", "固定", "ピン留め"],
            Msg::ActionDelete => ["Delete", "삭제", "删除", "削除"],
            Msg::ActionClearAll => ["Clear all", "전체 비우기", "全部清除", "すべて消去"],
            Msg::ActionSettings => ["Preferences…", "설정…", "偏好设置…", "設定…"],
            Msg::ActionAbout => ["About", "정보", "关于", "情報"],
            Msg::ActionQuit => ["Quit", "종료", "退出", "終了"],
            Msg::ActionOpenMain => [
                "Open main window…",
                "메인창 열기…",
                "打开主窗口…",
                "メインウィンドウ…",
            ],
            Msg::ActionPauseCapture => [
                "Pause capturing",
                "캡처 일시정지",
                "暂停采集",
                "取り込みを一時停止",
            ],

            Msg::StatusEncrypted => ["Encrypted", "암호화됨", "已加密", "暗号化済み"],
            Msg::StatusLocalOnly => ["Local only", "로컬 전용", "仅本地", "ローカルのみ"],
            Msg::StatusCurrentClipboard => {
                ["Clipboard", "현재 클립보드", "剪贴板", "クリップボード"]
            }
            Msg::StatusWatchUnsupported => [
                "Clipboard capture is not available in this environment",
                "이 환경에서는 클립보드 수집을 할 수 없습니다",
                "当前环境无法采集剪贴板",
                "この環境ではクリップボードを取得できません",
            ],

            Msg::SyncTitle => ["Device sync", "기기 간 동기화", "设备同步", "デバイス同期"],
            Msg::SyncEnabled => ["Enable sync", "동기화 사용", "启用同步", "同期を有効にする"],
            Msg::SyncDevices => [
                "Linked devices",
                "연결된 기기",
                "已连接设备",
                "接続済みデバイス",
            ],
            Msg::SyncPendingApproval => [
                "Waiting for approval",
                "승인 대기 중",
                "等待批准",
                "承認待ち",
            ],
            Msg::SyncEndToEnd => [
                "End-to-end encrypted in transit",
                "전송 구간 종단 암호화",
                "传输过程端到端加密",
                "転送区間はエンドツーエンド暗号化",
            ],
            Msg::SizeSmall => ["Small", "작게", "小", "小"],
            Msg::SizeNormal => ["Normal", "보통", "中", "標準"],
            Msg::SizeLarge => ["Large", "크게", "大", "大"],
            Msg::SizeExtraLarge => ["Extra large", "아주 크게", "特大", "特大"],
            Msg::SizeXLarge => ["XL", "가장 크게", "超大", "最大"],
            Msg::ValMinutesRange => [
                "Enter minutes in range",
                "분 단위로 범위 안에서 입력하세요",
                "请输入范围内的分钟数",
                "範囲内の分数を入力してください",
            ],
            Msg::CustomInput => ["Custom…", "직접 입력…", "自定义…", "カスタム…"],
            Msg::ListEmpty => ["No items", "내용 없음", "无项目", "項目なし"],
            Msg::SetUiFont => ["UI font", "UI 글꼴", "UI 字体", "UI フォント"],
            Msg::SetUiFontDesc => [
                "Font family name (e.g. JetBrains Mono). Empty = system default. Applies after restart",
                "글꼴 이름(예: JetBrains Mono) · 비우면 시스템 기본 · 재시작 후 적용",
                "字体名称（例：JetBrains Mono）。空 = 系统默认。重启后生效",
                "フォント名（例: JetBrains Mono）。空欄 = システム既定。再起動後に適用",
            ],
            Msg::SetMonoFont => ["Monospace font", "고정폭 글꼴", "等宽字体", "等幅フォント"],
            Msg::SetMonoFontDesc => [
                "Used for terminal/code copies (colors kept). Empty = Nerd Font → D2Coding → Consolas… first installed. Applies after restart",
                "터미널·코드 복사본(색 유지)에 쓰는 글꼴 · 비우면 Nerd Font → D2Coding → Consolas… 설치된 첫 후보 · 재시작 후 적용",
                "用于终端/代码副本（保留颜色）。空 = Nerd Font → D2Coding → Consolas… 首个已安装。重启后生效",
                "ターミナル/コードのコピー（色保持）に使用。空欄 = Nerd Font → D2Coding → Consolas… 最初の導入済み。再起動後に適用",
            ],
            Msg::SystemDefaultFont => ["System default", "시스템 기본", "系统默认", "システム標準"],
            Msg::CatGeneral => ["General", "일반", "常规", "一般"],
            Msg::CatShortcuts => ["Shortcuts", "단축키", "快捷键", "ショートカット"],
            Msg::SetHotkeyOpen => ["Show quick popup", "퀵 팝업 띄우기", "显示快捷弹窗", "クイック ポップアップを表示"],
            Msg::SetHotkeyOpenAlt => [
                "Show quick popup (secondary)",
                "퀵 팝업 띄우기 (보조)",
                "显示快捷弹窗（备用）",
                "クイック ポップアップを表示（予備）",
            ],
            Msg::SetHotkeyPastePlain => [
                "Paste clipboard as plain text",
                "클립보드를 평문으로 붙여넣기",
                "以纯文本粘贴剪贴板",
                "クリップボードをプレーンテキストで貼り付け",
            ],
            Msg::SetHotkeyDesc => [
                "Global — works from any app. Click the shortcut to change it. Windows/macOS apply immediately; Linux after restart",
                "전역 — 어느 앱에서나 동작합니다. 조합을 누르면 바꿉니다. Windows/macOS는 즉시, Linux는 재시작 후 적용",
                "全局——在任何应用中生效。点击组合键以更改。Windows/macOS 立即生效；Linux 重启后生效",
                "グローバル — どのアプリでも動作。組み合わせを押すと変更。Windows/macOS は即時、Linux は再起動後に適用",
            ],
            Msg::SubKeysGlobal => ["Global", "전역", "全局", "グローバル"],
            Msg::SubKeysWindow => ["In-window", "창 안", "窗口内", "ウィンドウ内"],
            Msg::SetKeyWindowDesc => [
                "In-window — while the popup or main window has focus. Letters/digits need Ctrl, Alt or Win; Enter/Delete/Space may stand alone",
                "창 안 — 팝업·메인창이 포커스일 때. 글자·숫자는 Ctrl·Alt·Win과 함께, Enter·Delete·Space는 단독 가능",
                "窗口内——弹窗或主窗口获得焦点时。字母/数字需配合 Ctrl、Alt 或 Win；Enter/Delete/Space 可单独使用",
                "ウィンドウ内 — ポップアップ/メインがフォーカス時。文字・数字は Ctrl・Alt・Win と併用、Enter・Delete・Space は単独可",
            ],
            Msg::SetKeyPick => [
                "Paste selected item (popup) / copy (main window)",
                "선택 항목 붙여넣기 (팝업) / 복사 (메인창)",
                "粘贴所选项（弹窗）/ 复制（主窗口）",
                "選択項目を貼り付け（ポップアップ）/ コピー（メイン）",
            ],
            Msg::SetKeyPickPlain => [
                "Paste/copy selected item as plain text",
                "선택 항목을 평문으로 붙여넣기/복사",
                "以纯文本粘贴/复制所选项",
                "選択項目をプレーンテキストで貼り付け/コピー",
            ],
            Msg::SetKeyPickN => [
                "Pick the Nth visible item (the digit stands for 1–9)",
                "보이는 N번째 항목 선택 (숫자 자리 = 1~9)",
                "选择可见的第 N 项（数字位 = 1～9）",
                "表示中の N 番目を選択（数字の位置 = 1〜9）",
            ],
            Msg::SetKeyStackToggle => [
                "Add/remove current item to the paste stack",
                "현재 항목을 붙여넣기 스택에 담기/빼기",
                "将当前项加入/移出粘贴堆栈",
                "現在の項目を貼り付けスタックに追加/除外",
            ],
            Msg::SetKeyStackPaste => [
                "Paste stack in order",
                "스택 순차 붙여넣기",
                "按序粘贴堆栈",
                "スタックを順に貼り付け",
            ],
            Msg::SetKeyStackPasteNl => [
                "Paste stack in order + newline between items",
                "스택 순차 붙여넣기 + 항목 사이 줄바꿈",
                "按序粘贴堆栈 + 项间换行",
                "スタックを順に貼り付け + 項目間に改行",
            ],
            Msg::SetKeyStackPastePlain => [
                "Paste stack in order as plain text",
                "스택 순차 붙여넣기 (평문)",
                "按序粘贴堆栈（纯文本）",
                "スタックを順に貼り付け（プレーン）",
            ],
            Msg::SetKeyStackPastePlainNl => [
                "Paste stack as plain text + newline between items",
                "스택 순차 붙여넣기 (평문) + 항목 사이 줄바꿈",
                "按序粘贴堆栈（纯文本）+ 项间换行",
                "スタックを順に貼り付け（プレーン）+ 項目間に改行",
            ],
            Msg::SetKeyPin => ["Pin/unpin (popup · main window)", "고정/해제 (팝업·메인창)", "固定/取消（弹窗·主窗口）", "固定/解除（ポップアップ·メイン）"],
            Msg::SetKeyDelete => ["Delete item (popup · main window)", "항목 삭제 (팝업·메인창)", "删除项（弹窗·主窗口）", "項目を削除（ポップアップ·メイン）"],
            Msg::SetKeySettings => ["Open settings", "설정 열기", "打开设置", "設定を開く"],
            Msg::SetKeyViewRich => ["View: Normal (main window)", "보기: 일반 (메인창)", "视图：常规（主窗口）", "表示：標準（メイン）"],
            Msg::SetKeyViewCompact => ["View: Compact (main window)", "보기: 간략 (메인창)", "视图：紧凑（主窗口）", "表示：コンパクト（メイン）"],
            Msg::SetKeyViewPlain => ["View: One line (main window)", "보기: 한 줄 (메인창)", "视图：单行（主窗口）", "表示：1 行（メイン）"],
            Msg::SetKeyMainWindow => ["Open main window (popup)", "메인창 열기 (팝업)", "打开主窗口（弹窗）", "メインウィンドウを開く（ポップアップ）"],
            Msg::SetKeyPreview => ["Toggle preview panel (main window)", "미리보기 패널 토글 (메인창)", "切换预览面板（主窗口）", "プレビューパネル切替（メイン）"],
            Msg::SetKeyClearAll => [
                "Clear all unpinned items (main window · press twice)",
                "고정 제외 전부 비우기 (메인창 · 두 번 누름)",
                "清空所有未固定项（主窗口·按两次）",
                "固定以外をすべて消去（メイン·2 回押し）",
            ],
            Msg::StatusClearArm => [
                "Press {} again to clear all unpinned items",
                "{} 다시 누르면 고정 제외 전부 비웁니다",
                "再按一次 {} 清空所有未固定项",
                "もう一度 {} を押すと固定以外をすべて消去",
            ],
            Msg::HotkeyNone => ["None", "없음", "无", "なし"],
            Msg::HotkeyTitle => ["Set shortcut", "단축키 지정", "设置快捷键", "ショートカットを設定"],
            Msg::HotkeyPrompt => [
                "Press the key combination",
                "키 조합을 누르세요",
                "请按下组合键",
                "キーの組み合わせを押してください",
            ],
            Msg::HotkeyNeedMod => [
                "Include Ctrl, Shift, Alt or Win (F-keys may stand alone)",
                "Ctrl·Shift·Alt·Win 중 하나를 포함하세요 (F키는 단독 가능)",
                "请包含 Ctrl、Shift、Alt 或 Win（F 键可单独使用）",
                "Ctrl・Shift・Alt・Win のいずれかを含めてください（F キーは単独可）",
            ],
            Msg::HotkeyNeedModWin => [
                "Letters, digits and ',' need Ctrl, Alt or Win (Enter, Delete, Space, F-keys may stand alone)",
                "글자·숫자·','는 Ctrl·Alt·Win 중 하나와 함께 (Enter·Delete·Space·F키는 단독 가능)",
                "字母、数字和 ',' 需配合 Ctrl、Alt 或 Win（Enter、Delete、Space、F 键可单独使用）",
                "文字・数字・',' は Ctrl・Alt・Win のいずれかと併用（Enter・Delete・Space・F キーは単独可）",
            ],
            Msg::HotkeyRemove => ["Remove shortcut", "바로가기 제거", "移除快捷键", "ショートカットを削除"],
            Msg::HotkeyOk => ["OK", "확인", "确定", "OK"],
            Msg::HotkeyCancel => ["Cancel", "취소", "取消", "キャンセル"],
            Msg::CatCapture => ["Capture", "캡처", "采集", "取り込み"],
            Msg::CatStorage => ["Storage", "보관", "存储", "保存"],
            Msg::CatPrivacy => ["Privacy", "보안·개인정보", "隐私与安全", "プライバシー"],
            Msg::CatPaste => ["Paste", "붙여넣기", "粘贴", "貼り付け"],
            Msg::CatAppearance => ["Appearance", "모양", "外观", "外観"],
            Msg::CatSearch => ["Search", "검색", "搜索", "検索"],
            Msg::CatSync => ["Sync", "동기화", "同步", "同期"],
            Msg::CatAdvanced => ["Advanced", "고급", "高级", "詳細"],
            Msg::CatAbout => ["About", "정보", "关于", "情報"],
            // ── 설정 체계 개편(10-10) ──
            Msg::GrpGeneral => ["General", "일반", "常规", "一般"],
            Msg::GrpClipboard => ["Clipboard", "클립보드", "剪贴板", "クリップボード"],
            Msg::GrpAppearance => ["Appearance", "모양", "外观", "外観"],
            Msg::GrpSync => ["Sync", "동기화", "同步", "同期"],
            Msg::GrpAdvanced => ["Advanced", "고급", "高级", "詳細"],
            Msg::LangSystem => [
                "Follow system language",
                "시스템 언어 따름",
                "跟随系统语言",
                "システムの言語に従う",
            ],
            // 하단 줄 스위치 라벨 — 짧게(사용자 11-03 · nexa-dir와 동일 "고급"/"변경").
            Msg::PrefsAdvanced => ["Advanced", "고급", "高级", "詳細"],
            Msg::PrefsAdvancedHidden => [
                "{} advanced settings hidden — turn on Advanced to show them",
                "고급 설정 {}개 숨김 — 고급 설정을 켜면 보입니다",
                "已隐藏 {} 项高级设置 — 打开“高级设置”即可显示",
                "詳細設定 {} 件を非表示 — 詳細設定をオンにすると表示されます",
            ],
            Msg::LblDefaultValue => ["default: {}", "기본값: {}", "默认: {}", "既定: {}"],
            Msg::BtnReset => ["Reset", "초기화", "重置", "リセット"],
            Msg::BtnOpenSettingsFile => [
                "Open settings file…",
                "설정 파일 열기…",
                "打开设置文件…",
                "設定ファイルを開く…",
            ],
            Msg::BtnClose => ["Close", "닫기", "关闭", "閉じる"],
            Msg::PrefsCopyKey => ["Copy key name", "키 이름 복사", "复制键名", "キー名をコピー"],
            Msg::PrefsLockedBy => [
                "Available when “{}” is on",
                "“{}”을(를) 켜면 쓸 수 있습니다",
                "打开“{}”后可用",
                "“{}”をオンにすると使えます",
            ],
            Msg::PrefsLockedByValue => [
                "Available when “{}” is {}",
                "“{}”이(가) {}일 때 쓸 수 있습니다",
                "“{}”为 {} 时可用",
                "“{}”が {} のとき使えます",
            ],
            Msg::StSettingsFileOpened => [
                "Opened settings file: {}",
                "설정 파일을 열었습니다: {}",
                "已打开设置文件: {}",
                "設定ファイルを開きました: {}",
            ],
            Msg::StKeyCopied => ["Copied key: {}", "키를 복사했습니다: {}", "已复制键名: {}", "キーをコピーしました: {}"],
            // ── 알림·움직임(11-03) ──
            Msg::CatNotify => ["Notifications & motion", "알림·움직임", "通知与动效", "通知・モーション"],
            Msg::SubNotifyToast => ["Toast", "토스트", "提示框", "トースト"],
            Msg::SubNotifyFlash => ["Flash message", "플래시 메시지", "闪现消息", "フラッシュメッセージ"],
            Msg::SubNotifyScroll => ["Fast scroll", "고속 스크롤", "快速滚动", "高速スクロール"],
            Msg::SetToastMs => ["Toast duration", "토스트 표시 시간", "提示框显示时长", "トースト表示時間"],
            Msg::SetToastMsDesc => [
                "How long a toast stays before it fades (unit: ms).",
                "토스트가 사라지기 전까지 보이는 시간(단위: ms).",
                "提示框在淡出前停留的时间(单位: ms)。",
                "トーストが消えるまでの表示時間(単位: ms)。",
            ],
            Msg::SetToastAlpha => ["Toast opacity", "토스트 불투명도", "提示框不透明度", "トースト不透明度"],
            Msg::SetToastAlphaDesc => [
                "Opacity of the toast panel (unit: %).",
                "토스트 패널의 불투명도(단위: %).",
                "提示框面板的不透明度(单位: %)。",
                "トーストパネルの不透明度(単位: %)。",
            ],
            Msg::SetToastProgress => ["Show remaining time", "남은 시간 표시", "显示剩余时间", "残り時間を表示"],
            Msg::SetToastProgressDesc => [
                "Draw a bar on the toast edge that shrinks as time runs out.",
                "토스트 가장자리에 남은 시간만큼 줄어드는 막대를 그립니다.",
                "在提示框边缘绘制随时间缩短的进度条。",
                "トーストの端に残り時間とともに縮むバーを描きます。",
            ],
            Msg::SetToastPos => ["Toast position", "토스트 위치", "提示框位置", "トースト位置"],
            Msg::SetToastPosDesc => [
                "Which corner of the window toasts stack in.",
                "토스트가 쌓이는 창 모서리.",
                "提示框堆叠在窗口的哪个角。",
                "トーストを積むウィンドウの隅。",
            ],
            Msg::ValCornerBr => ["Bottom right", "오른쪽 아래", "右下", "右下"],
            Msg::ValCornerBl => ["Bottom left", "왼쪽 아래", "左下", "左下"],
            Msg::ValCornerTr => ["Top right", "오른쪽 위", "右上", "右上"],
            Msg::ValCornerTl => ["Top left", "왼쪽 위", "左上", "左上"],
            Msg::SetFlashHoldMs => ["Flash hold time", "플래시 유지 시간", "闪现保持时间", "フラッシュ保持時間"],
            Msg::SetFlashHoldMsDesc => [
                "How long a flash message (e.g. \"Copied\") stays fully visible before fading (unit: ms).",
                "플래시 메시지(\"복사됨\" 등)가 사라지기 시작하기 전 그대로 보이는 시간(단위: ms).",
                "闪现消息(如“已复制”)开始淡出前完整显示的时间(单位: ms)。",
                "フラッシュメッセージ(「コピー済み」など)がフェード開始前に表示される時間(単位: ms)。",
            ],
            Msg::SetFlashMs => ["Flash fade time", "플래시 사라짐 시간", "闪现淡出时间", "フラッシュフェード時間"],
            Msg::SetFlashMsDesc => [
                "How long the flash message takes to fade out (unit: ms).",
                "플래시 메시지가 서서히 사라지는 데 걸리는 시간(단위: ms).",
                "闪现消息淡出所需的时间(单位: ms)。",
                "フラッシュメッセージがフェードアウトする時間(単位: ms)。",
            ],
            Msg::SetFlashShape => ["Flash shape", "플래시 모양", "闪现外形", "フラッシュの形"],
            Msg::SetFlashShapeDesc => [
                "Background shape of flash messages. None = text only.",
                "플래시 메시지의 배경 모양. 없음 = 글자만.",
                "闪现消息的背景形状。无 = 仅文字。",
                "フラッシュメッセージの背景の形。なし = 文字のみ。",
            ],
            Msg::ValShapeRounded => ["Rounded", "둥근 사각", "圆角", "角丸"],
            Msg::ValShapeRect => ["Rectangle", "사각", "矩形", "矩形"],
            Msg::ValShapeNone => ["None", "없음", "无", "なし"],
            Msg::SetScrollFast => ["Fast scroll", "고속 스크롤", "快速滚动", "高速スクロール"],
            Msg::SetScrollFastDesc => [
                "Speed up when wheel ticks in the same direction follow each other quickly (lists, settings).",
                "같은 방향의 휠 틱이 빠르게 이어지면 이동량을 늘립니다(목록·설정 화면).",
                "同方向滚轮快速连续时加大移动量(列表、设置)。",
                "同じ方向のホイールが素早く続くと移動量を増やします(リスト・設定)。",
            ],
            Msg::SetScrollFastSpeed => ["Acceleration", "가속 정도", "加速程度", "加速の強さ"],
            Msg::SetScrollFastSpeedDesc => [
                "How quickly the multiplier grows and how high it goes.",
                "배수가 얼마나 빨리, 얼마나 높이 오르는지.",
                "倍数增长的速度与上限。",
                "倍率の上がる速さと上限。",
            ],
            Msg::ValSpeedSlow => ["Gentle", "완만", "平缓", "ゆるやか"],
            Msg::ValSpeedNormal => ["Normal", "보통", "普通", "普通"],
            Msg::ValSpeedFast => ["Fast", "빠름", "快", "速い"],
            Msg::ValSpeedFaster => ["Faster", "더 빠름", "更快", "さらに速い"],
            Msg::SetScrollFastHud => ["Speed indicator", "속도 표시", "速度指示", "速度表示"],
            Msg::SetScrollFastHudDesc => [
                "Show ×N while accelerating, then fade it out.",
                "가속 중 ×N을 보이고 멈추면 서서히 지웁니다.",
                "加速时显示 ×N，停止后淡出。",
                "加速中に ×N を表示し、止まると徐々に消します。",
            ],
            Msg::SetScrollFastHudPos => ["Indicator position", "속도 표시 위치", "指示位置", "速度表示の位置"],
            Msg::SetScrollFastHudPosDesc => [
                "Where the ×N indicator appears inside the list.",
                "×N 표시가 목록 안 어디에 뜨는지.",
                "×N 指示在列表中的位置。",
                "×N 表示をリスト内のどこに出すか。",
            ],
            Msg::SetScrollFastHudFadeMs => ["Indicator fade time", "속도 표시 사라짐 시간", "指示淡出时间", "速度表示フェード時間"],
            Msg::SetScrollFastHudFadeMsDesc => [
                "How long the indicator takes to fade after scrolling stops (unit: ms).",
                "스크롤이 멈춘 뒤 표시가 사라지는 데 걸리는 시간(단위: ms).",
                "滚动停止后指示淡出所需时间(单位: ms)。",
                "スクロール停止後に表示が消えるまでの時間(単位: ms)。",
            ],
            Msg::SetScrollFastHudHoldMs => ["Indicator hold time", "속도 표시 유지 시간", "指示保持时间", "速度表示保持時間"],
            Msg::SetScrollFastHudHoldMsDesc => [
                "How long the indicator stays after the last tick before fading (unit: ms).",
                "마지막 틱 뒤 표시가 그대로 남는 시간(단위: ms).",
                "最后一次滚动后指示保持的时间(单位: ms)。",
                "最後のティック後に表示がそのまま残る時間(単位: ms)。",
            ],
            Msg::SetScrollFastWindowMs => ["Tick window", "연속 판정 간격", "连续判定间隔", "連続判定間隔"],
            Msg::SetScrollFastWindowMsDesc => [
                "Ticks closer than this count as one continuous scroll (unit: ms).",
                "이 간격 안에 이어진 틱만 연속 스크롤로 봅니다(단위: ms).",
                "间隔小于此值的滚动视为连续(单位: ms)。",
                "この間隔内のティックだけを連続スクロールと見なします(単位: ms)。",
            ],
            Msg::ValToastMsRange => ["Enter 100-60000 ms.", "100~60000 ms 사이로 입력하세요.", "请输入 100~60000 ms。", "100~60000 ms の範囲で入力してください。"],
            Msg::ValPctRange => ["Enter 30-100 %.", "30~100 % 사이로 입력하세요.", "请输入 30~100 %。", "30~100 % の範囲で入力してください。"],
            Msg::ValFlashMsRange => ["Enter 0-30000 ms.", "0~30000 ms 사이로 입력하세요.", "请输入 0~30000 ms。", "0~30000 ms の範囲で入力してください。"],
            Msg::ValScrollMsRange => ["Enter 20-10000 ms.", "20~10000 ms 사이로 입력하세요.", "请输入 20~10000 ms。", "20~10000 ms の範囲で入力してください。"],
            Msg::ValTransparencyRange => ["Enter 0-90 %.", "0~90 % 사이로 입력하세요.", "请输入 0~90 %。", "0~90 % の範囲で入力してください。"],
            Msg::ValGraceMsRange => ["Enter 0-2000 ms.", "0~2000 ms 사이로 입력하세요.", "请输入 0~2000 ms。", "0~2000 ms の範囲で入力してください。"],
            // ── 설정 창 "변경" 보기 · JSON · 가져오기/내보내기(11-03) ──
            Msg::PrefsChangedOnly => ["Changed", "변경", "已更改", "変更"],
            Msg::PrefsNoChanged => [
                "No settings differ from their defaults.",
                "기본값과 다른 설정이 없습니다.",
                "没有与默认值不同的设置。",
                "既定値と異なる設定はありません。",
            ],
            Msg::PrefsNoMatch => [
                "No settings match '{}'.",
                "'{}'와 일치하는 설정이 없습니다.",
                "没有与“{}”匹配的设置。",
                "「{}」に一致する設定はありません。",
            ],
            Msg::BtnEditJson => ["Edit JSON…", "JSON 편집…", "编辑 JSON…", "JSON を編集…"],
            Msg::BtnImportSettings => ["Import…", "가져오기…", "导入…", "インポート…"],
            Msg::BtnExportSettings => ["Export…", "내보내기…", "导出…", "エクスポート…"],
            Msg::SetOpenSettingsFile => ["Settings file", "설정 파일", "设置文件", "設定ファイル"],
            Msg::SetOpenSettingsFileDesc => [
                "Open settings.cfg with the default program. Changes made there apply after restart; use Edit JSON for live reload.",
                "settings.cfg를 기본 프로그램으로 엽니다. 거기서 고친 값은 재시작 뒤 적용됩니다 — 즉시 반영은 [JSON 편집…].",
                "用默认程序打开 settings.cfg。在那里修改的值重启后生效；即时生效请用[编辑 JSON…]。",
                "settings.cfg を既定のプログラムで開きます。そこで変えた値は再起動後に反映 — 即時反映は[JSON を編集…]。",
            ],
            Msg::ToastSettings => ["Settings", "설정", "设置", "設定"],
            Msg::StJsonOpened => [
                "Opened {} — saving the file applies changed keys immediately.",
                "{} 을(를) 열었습니다 — 파일을 저장하면 바뀐 키가 즉시 반영됩니다.",
                "已打开 {} — 保存文件后更改的键立即生效。",
                "{} を開きました — 保存すると変更したキーが即時反映されます。",
            ],
            Msg::StJsonReloaded => ["Reloaded settings.json: {} changed{}", "settings.json 다시 읽음: {}개 변경{}", "已重新读取 settings.json: {} 项更改{}", "settings.json を再読込: {} 件変更{}"],
            Msg::StJsonError => ["Settings JSON error: {}", "설정 JSON 오류: {}", "设置 JSON 错误: {}", "設定 JSON エラー: {}"],
            Msg::StUnknownKeys => [" · unknown: {}", " · 모르는 키: {}", " · 未知键: {}", " · 不明なキー: {}"],
            Msg::StInvalidKeys => [" · invalid: {}", " · 잘못된 값: {}", " · 无效值: {}", " · 無効な値: {}"],
            Msg::StExported => ["Exported settings to {}", "설정을 내보냈습니다: {}", "已导出设置: {}", "設定をエクスポート: {}"],
            Msg::StImported => ["Imported settings: {} changed{}", "설정을 가져왔습니다: {}개 변경{}", "已导入设置: {} 项更改{}", "設定をインポート: {} 件変更{}"],
            Msg::StSettingRejected => ["Value not applied: {}", "적용되지 않은 값: {}", "未应用的值: {}", "適用されなかった値: {}"],
            Msg::PkFilterJson => ["JSON settings (*.json)", "JSON 설정 (*.json)", "JSON 设置 (*.json)", "JSON 設定 (*.json)"],
            // ── 파일 선택기 이름 바꾸기·삭제·되돌리기(11-03) ──
            Msg::PkMenuRename => ["Rename", "이름 바꾸기", "重命名", "名前の変更"],
            Msg::PkErrRename => ["Cannot rename", "이름을 바꿀 수 없습니다", "无法重命名", "名前を変更できません"],
            Msg::PkMenuDelete => ["Delete", "삭제", "删除", "削除"],
            Msg::PkErrDelete => ["Cannot delete", "삭제할 수 없습니다", "无法删除", "削除できません"],
            Msg::PkPermDeleteAsk => [
                "Permanently delete {0}? This cannot be undone.",
                "{0}을(를) 영구 삭제할까요? 되돌릴 수 없습니다.",
                "永久删除 {0}？此操作无法撤销。",
                "{0} を完全に削除しますか？元に戻せません。",
            ],
            Msg::PkMenuUndo => ["Undo", "되돌리기", "撤销", "元に戻す"],
            Msg::PkMenuRedo => ["Redo", "다시 실행", "重做", "やり直し"],
            Msg::PkErrUndo => ["Cannot undo", "되돌릴 수 없습니다", "无法撤销", "元に戻せません"],
            Msg::WinTitleSettings => ["Nexa Clip — Settings", "Nexa Clip — 설정", "Nexa Clip — 设置", "Nexa Clip — 設定"],
            // ── 라이선스 화면 · 파일 선택기(10-10) ──
            Msg::LicInfoState => ["License status", "라이선스 상태", "许可证状态", "ライセンス状態"],
            Msg::LicInfoStateDesc => [
                "free = no file (non-commercial use is free). Install or remove in Help ▸ License…",
                "free = 파일 없음(비상업 사용 무료). 설치·제거는 도움말 ▸ 라이선스…",
                "free = 无文件（非商业使用免费）。安装或移除请在 帮助 ▸ 许可证…",
                "free = ファイルなし（非商用は無料）。インストール・削除は ヘルプ ▸ ライセンス…",
            ],
            Msg::LicInfoId => ["License ID", "라이선스 ID", "许可证 ID", "ライセンス ID"],
            Msg::LicInfoIdDesc => [
                "Identifier printed on the issued license (quote it when asking for support)",
                "발급된 라이선스에 적힌 식별자(문의 시 알려 주세요)",
                "签发许可证上的标识符（咨询时请提供）",
                "発行ライセンスに記載の識別子（問い合わせ時にお知らせください）",
            ],
            Msg::LicInfoFile => ["License file", "라이선스 파일", "许可证文件", "ライセンスファイル"],
            Msg::LicInfoFileDesc => [
                "Where the installed file lives (user folder first, then machine-wide)",
                "설치된 파일 위치(사용자 폴더 우선 · 다음 기기 공용 폴더)",
                "已安装文件的位置（先用户目录，再本机公用目录）",
                "インストール済みファイルの場所（ユーザー → 機器共通の順）",
            ],
            Msg::LicInfoMachine => ["Machine code", "기기 코드", "设备代码", "機器コード"],
            Msg::LicInfoMachineDesc => [
                "Stable code for this PC that a license is bound to (part of the request code)",
                "이 PC를 가리키는 고정 코드(라이선스가 묶이는 대상 · 요청 코드에 포함)",
                "绑定许可证的本机固定代码（包含在请求代码中）",
                "ライセンスを紐付けるこのPCの固定コード（要求コードに含まれる）",
            ],
            Msg::LicMenu => [
                "License…",
                "라이선스…",
                "许可证…",
                "ライセンス…",
            ],
            Msg::LicTitle => [
                "License",
                "라이선스",
                "许可证",
                "ライセンス",
            ],
            Msg::LicStateFree => [
                "Free — non-commercial use",
                "무료 — 비상업적 사용",
                "免费 — 非商业用途",
                "無料 — 非商用利用",
            ],
            Msg::LicStateLicensed => [
                "Licensed — {}",
                "정식 라이선스 — {}",
                "已授权 — {}",
                "ライセンス済み — {}",
            ],
            Msg::LicStateInvalid => [
                "License file is not valid ({}) — running as Free",
                "라이선스 파일이 유효하지 않습니다({}) — 무료로 동작합니다",
                "许可证文件无效（{}）— 以免费模式运行",
                "ライセンスファイルが無効です（{}）— 無料として動作します",
            ],
            Msg::LicStateOutdated => [
                "This build is newer than the license covers (updates until {}) — earlier builds stay licensed",
                "이 빌드는 라이선스 범위(업데이트 {}까지) 이후에 나왔습니다 — 그 전 버전은 계속 정식입니다",
                "此版本晚于许可证覆盖范围（更新至 {}）— 之前的版本仍有效",
                "このビルドはライセンス範囲（更新 {} まで）より新しいものです — それ以前の版は引き続き有効です",
            ],
            Msg::LicStateExpired => [
                "License expired on {}",
                "라이선스가 {}에 만료되었습니다",
                "许可证已于 {} 过期",
                "ライセンスは {} に期限切れになりました",
            ],
            Msg::LicWhySignature => [
                "signature mismatch",
                "서명 불일치",
                "签名不匹配",
                "署名不一致",
            ],
            Msg::LicWhyProduct => [
                "issued for another product",
                "다른 제품용",
                "为其他产品签发",
                "別製品用",
            ],
            Msg::LicWhyMachine => [
                "issued for another PC",
                "다른 PC용",
                "为其他电脑签发",
                "別のPC用",
            ],
            Msg::LicWhyNoRoot => [
                "no verification key in this build",
                "이 빌드에 검증 키 없음",
                "此版本没有验证密钥",
                "このビルドに検証キーがありません",
            ],
            Msg::LicWhyFormat => [
                "unreadable file",
                "읽을 수 없는 파일",
                "无法读取的文件",
                "読めないファイル",
            ],
            Msg::LicRowFile => [
                "File",
                "파일",
                "文件",
                "ファイル",
            ],
            Msg::LicRowId => [
                "License ID",
                "라이선스 ID",
                "许可证 ID",
                "ライセンス ID",
            ],
            Msg::LicRowLicensee => [
                "Licensee",
                "사용자",
                "被许可人",
                "ライセンシー",
            ],
            Msg::LicRowTier => [
                "Type / tier",
                "종류 / 등급",
                "类型 / 等级",
                "種類 / 等級",
            ],
            Msg::LicRowTerm => [
                "Valid until",
                "유효 기한",
                "有效期至",
                "有効期限",
            ],
            Msg::LicRowUpdates => [
                "Updates until",
                "업데이트 기한",
                "更新期限",
                "アップデート期限",
            ],
            Msg::LicRowBuild => [
                "Build date",
                "빌드일",
                "构建日期",
                "ビルド日",
            ],
            Msg::LicRowMachine => [
                "Machine code",
                "기기 코드",
                "设备代码",
                "マシンコード",
            ],
            Msg::LicTermForever => [
                "No expiry",
                "무기한",
                "无限期",
                "無期限",
            ],
            Msg::LicReqTitle => [
                "To get a license, send the request code to {}",
                "라이선스를 받으려면 요청 코드를 {} 로 보내 주세요",
                "如需许可证，请将请求代码发送至 {}",
                "ライセンスを受けるには、リクエストコードを {} へ送ってください",
            ],
            Msg::LicReqName => [
                "Name",
                "이름",
                "姓名",
                "名前",
            ],
            Msg::LicReqEmail => [
                "Email",
                "이메일",
                "邮箱",
                "メール",
            ],
            Msg::LicBtnCopyReq => [
                "Copy request code",
                "요청 코드 복사",
                "复制请求代码",
                "リクエストコードをコピー",
            ],
            Msg::LicBtnOpen => [
                "Open license file…",
                "라이선스 파일 열기…",
                "打开许可证文件…",
                "ライセンスファイルを開く…",
            ],
            Msg::LicBtnRemove => [
                "Remove",
                "제거",
                "移除",
                "削除",
            ],
            Msg::LicBtnClose => [
                "Close",
                "닫기",
                "关闭",
                "閉じる",
            ],
            Msg::LicNoMachine => [
                "This PC's machine ID is unavailable — a request code cannot be made",
                "이 PC의 기기 ID를 얻을 수 없어 요청 코드를 만들 수 없습니다",
                "无法获取此电脑的设备 ID — 无法生成请求代码",
                "このPCのマシンIDを取得できないため、リクエストコードを作れません",
            ],
            Msg::LicHint => [
                "Free for non-commercial use. Commercial use requires a license.",
                "비상업적 사용은 무료입니다. 상업적 사용에는 라이선스가 필요합니다.",
                "非商业用途免费。商业用途需要许可证。",
                "非商用利用は無料です。商用利用にはライセンスが必要です。",
            ],
            Msg::LicNoteInstalled => [
                "Installed — {}",
                "설치했습니다 — {}",
                "已安装 — {}",
                "インストールしました — {}",
            ],
            Msg::LicNoteRejected => [
                "Not installed — {}",
                "설치하지 않았습니다 — {}",
                "未安装 — {}",
                "インストールしませんでした — {}",
            ],
            Msg::LicNoteRemoved => [
                "License removed",
                "라이선스를 제거했습니다",
                "已移除许可证",
                "ライセンスを削除しました",
            ],
            Msg::LicNoteNothing => [
                "No license to remove",
                "제거할 라이선스가 없습니다",
                "没有可移除的许可证",
                "削除するライセンスはありません",
            ],
            Msg::LicNoteCopied => [
                "Request code copied",
                "요청 코드를 복사했습니다",
                "已复制请求代码",
                "リクエストコードをコピーしました",
            ],
            Msg::LicNoteAddrCopied => [
                "Address copied",
                "주소를 복사했습니다",
                "已复制地址",
                "アドレスをコピーしました",
            ],
            Msg::LicNoteError => [
                "Failed — {}",
                "실패 — {}",
                "失败 — {}",
                "失敗 — {}",
            ],
            Msg::PkFileName => [
                "File name:",
                "파일 이름:",
                "文件名:",
                "ファイル名:",
            ],
            Msg::PkFileType => [
                "File type:",
                "파일 형식:",
                "文件类型:",
                "ファイルの種類:",
            ],
            Msg::PkOkOpen => [
                "Open",
                "열기",
                "打开",
                "開く",
            ],
            Msg::PkOkSave => [
                "Save",
                "저장",
                "保存",
                "保存",
            ],
            Msg::PkOkFolder => [
                "Select folder",
                "폴더 선택",
                "选择文件夹",
                "フォルダーを選択",
            ],
            Msg::PkFolderName => [
                "Folder:",
                "폴더:",
                "文件夹:",
                "フォルダー:",
            ],
            Msg::PkCancel => [
                "Cancel",
                "취소",
                "取消",
                "キャンセル",
            ],
            Msg::PkNewFolder => [
                "New folder",
                "새 폴더",
                "新建文件夹",
                "新しいフォルダー",
            ],
            Msg::PkNewFolderName => [
                "New folder",
                "새 폴더",
                "新建文件夹",
                "新しいフォルダー",
            ],
            Msg::PkShowHidden => [
                "Show hidden files",
                "숨김 파일 표시",
                "显示隐藏文件",
                "隠しファイルを表示",
            ],
            Msg::PkShowDot => [
                "Show dot files",
                "점(.) 파일 표시",
                "显示点文件",
                "ドットファイルを表示",
            ],
            Msg::PkColName => [
                "Name",
                "이름",
                "名称",
                "名前",
            ],
            Msg::PkColModified => [
                "Date modified",
                "수정한 날짜",
                "修改日期",
                "更新日時",
            ],
            Msg::PkColSize => [
                "Size",
                "크기",
                "大小",
                "サイズ",
            ],
            Msg::PkColKind => [
                "Type",
                "종류",
                "类型",
                "種類",
            ],
            Msg::PkKindFolder => [
                "Folder",
                "폴더",
                "文件夹",
                "フォルダー",
            ],
            Msg::PkKindFile => [
                "File",
                "파일",
                "文件",
                "ファイル",
            ],
            Msg::PkPlaceHome => [
                "Home",
                "홈",
                "主目录",
                "ホーム",
            ],
            Msg::PkPlaceDesktop => [
                "Desktop",
                "바탕 화면",
                "桌面",
                "デスクトップ",
            ],
            Msg::PkPlaceDocuments => [
                "Documents",
                "문서",
                "文档",
                "ドキュメント",
            ],
            Msg::PkPlaceDownloads => [
                "Downloads",
                "다운로드",
                "下载",
                "ダウンロード",
            ],
            Msg::PkPlaceDrives => [
                "This PC",
                "내 PC",
                "此电脑",
                "PC",
            ],
            Msg::PkKindDrive => [
                "Drive",
                "드라이브",
                "驱动器",
                "ドライブ",
            ],
            Msg::PkPlaceRecent => [
                "Recent",
                "최근",
                "最近",
                "最近",
            ],
            Msg::PkPathHint => [
                "Type a path",
                "경로 입력",
                "输入路径",
                "パスを入力",
            ],
            Msg::PkErrNotFound => [
                "File not found",
                "파일이 없습니다",
                "找不到文件",
                "ファイルが見つかりません",
            ],
            Msg::PkErrExists => [
                "A file with this name exists — press again to overwrite",
                "같은 이름의 파일이 있습니다 — 한 번 더 누르면 덮어씁니다",
                "已存在同名文件 — 再按一次将覆盖",
                "同名のファイルがあります — もう一度押すと上書きします",
            ],
            Msg::PkOverwriteAsk => [
                "\"{0}\" already exists. Replace it?",
                "\"{0}\" 파일이 이미 있습니다. 바꿀까요?",
                "\"{0}\" 已存在。要替换吗？",
                "\"{0}\" は既に存在します。置き換えますか？",
            ],
            Msg::PkOverwriteYes => [
                "Replace",
                "바꾸기",
                "替换",
                "置き換え",
            ],
            Msg::PkErrBadName => [
                "This name is not allowed",
                "사용할 수 없는 이름입니다",
                "不允许使用此名称",
                "この名前は使用できません",
            ],
            Msg::PkErrList => [
                "Cannot read this folder",
                "폴더를 읽을 수 없습니다",
                "无法读取此文件夹",
                "このフォルダーを読み取れません",
            ],
            Msg::PkErrMkdir => [
                "Cannot create the folder",
                "폴더를 만들 수 없습니다",
                "无法创建文件夹",
                "フォルダーを作成できません",
            ],
            Msg::PkMenuOpen => [
                "Open",
                "열기",
                "打开",
                "開く",
            ],
            Msg::PkMenuCopyPath => [
                "Copy path",
                "경로 복사",
                "复制路径",
                "パスをコピー",
            ],
            Msg::PkMenuCopyName => [
                "Copy name",
                "이름 복사",
                "复制名称",
                "名前をコピー",
            ],
            Msg::PkMenuRefresh => [
                "Refresh",
                "새로 고침",
                "刷新",
                "最新の情報に更新",
            ],
            Msg::PkMultiSelected => [
                "{0} files selected ({1})",
                "파일 {0}개 선택({1})",
                "已选择 {0} 个文件（{1}）",
                "{0} 個のファイルを選択（{1}）",
            ],
            Msg::PkFilterAll => [
                "All files (*.*)",
                "모든 파일 (*.*)",
                "所有文件 (*.*)",
                "すべてのファイル (*.*)",
            ],
            Msg::PkFilterFolders => [
                "Folders",
                "폴더",
                "文件夹",
                "フォルダー",
            ],
            Msg::PkFilterKey => [
                "Identity key (*.key)",
                "신원 키 (*.key)",
                "身份密钥 (*.key)",
                "ID キー (*.key)",
            ],
            Msg::PkFilterSettings => [
                "Settings backup (*.cfg)",
                "설정 백업 (*.cfg)",
                "设置备份 (*.cfg)",
                "設定バックアップ (*.cfg)",
            ],
            Msg::PkFilterImage => [
                "Images (*.png;*.jpg;…)",
                "이미지 (*.png;*.jpg;…)",
                "图像 (*.png;*.jpg;…)",
                "画像 (*.png;*.jpg;…)",
            ],
            Msg::PkFilterHistory => [
                "Chat history (*.seg)",
                "대화 기록 (*.seg)",
                "聊天记录 (*.seg)",
                "会話履歴 (*.seg)",
            ],
            Msg::PkFilterLicense => [
                "License (*.license)",
                "라이선스 (*.license)",
                "许可证 (*.license)",
                "ライセンス (*.license)",
            ],
            Msg::SetAutostart => [
                "Launch at login",
                "로그인 시 자동 시작",
                "登录时启动",
                "ログイン時に起動",
            ],
            Msg::SetAutostartDesc => [
                "Start Nexa Clip when you log in",
                "로그인하면 Nexa Clip을 자동으로 시작합니다",
                "登录后自动启动 Nexa Clip",
                "ログイン時に自動的に起動します",
            ],
            Msg::SetLang => ["Language", "언어", "语言", "言語"],
            Msg::SetLangDesc => [
                "Interface language",
                "화면에 쓰이는 언어",
                "界面语言",
                "表示言語",
            ],
            Msg::SetPopupAt => ["Popup at", "팝업 위치", "弹出位置", "ポップアップ位置"],
            Msg::SetPopupAtDesc => [
                "Where the quick popup appears",
                "퀵 팝업이 뜨는 위치입니다",
                "快捷弹窗出现的位置",
                "クイックポップアップが開く位置",
            ],
            Msg::ValCursor => ["At cursor", "마우스 위치", "鼠标位置", "カーソル位置"],
            Msg::ValScreenCenter => ["Screen center", "화면 중앙", "屏幕中央", "画面中央"],
            Msg::ValLastPos => ["Last position", "마지막 위치", "上次位置", "前回の位置"],
            Msg::SetViewMode => ["List view", "목록 보기", "列表视图", "リスト表示"],
            Msg::SetPopupView => [
                "Popup view",
                "팝업 보기",
                "弹窗视图",
                "ポップアップ表示",
            ],
            Msg::SetPopupViewDesc => [
                "View mode for the quick popup (default: rich)",
                "퀵 팝업의 보기 모드 (기본: 리치)",
                "快捷弹窗的视图模式（默认：丰富）",
                "クイックポップアップの表示モード（既定: リッチ）",
            ],
            Msg::SetViewModeDesc => [
                "How much of each item to show",
                "항목을 얼마나 펼쳐 보일지",
                "每项显示多少内容",
                "各項目をどこまで表示するか",
            ],
            Msg::SetTheme => ["Theme", "테마", "主题", "テーマ"],
            Msg::SetThemeDesc => [
                "Follow the system or pick one",
                "시스템을 따르거나 직접 고릅니다",
                "跟随系统或手动选择",
                "システムに従うか手動で選択",
            ],
            // ── 창 투명도(11-06 · nexa-dir3 T-102·T-199 이식) ──
            Msg::SetTransparency => [
                "Window transparency when focused",
                "창 투명도 — 포커스 있을 때",
                "窗口透明度（有焦点时）",
                "ウィンドウの透明度 — フォーカス時",
            ],
            Msg::SetTransparencyDesc => [
                "How transparent the main window is while it has focus (unit: %, 0 = opaque, up to 90). The settings window and popup use this value too.",
                "메인창에 포커스가 있는 동안의 투명도(단위: % · 0 = 불투명 · 최대 90). 설정 창과 팝업도 이 값을 씁니다.",
                "主窗口有焦点时的透明度（单位: %，0 = 不透明，最大 90）。设置窗口和弹出窗口也使用此值。",
                "メインウィンドウにフォーカスがある間の透明度（単位: % · 0 = 不透明 · 最大 90）。設定ウィンドウとポップアップもこの値を使います。",
            ],
            Msg::SetTransparencyBlur => [
                "Window transparency when not focused",
                "창 투명도 — 포커스 없을 때",
                "窗口透明度（无焦点时）",
                "ウィンドウの透明度 — フォーカスなし",
            ],
            Msg::SetTransparencyBlurDesc => [
                "How transparent the main window becomes when another app has focus (unit: %, 0 = opaque, up to 90). Applied when focus leaves and restored when it returns.",
                "다른 앱으로 포커스가 가면 메인창이 이만큼 투명해집니다(단위: % · 0 = 불투명 · 최대 90). 포커스가 떠나면 적용되고 돌아오면 복원됩니다.",
                "焦点转到其他应用时主窗口的透明度（单位: %，0 = 不透明，最大 90）。失去焦点时应用，焦点返回时恢复。",
                "他のアプリにフォーカスが移るとメインウィンドウがこの値まで透明になります（単位: % · 0 = 不透明 · 最大 90）。フォーカスが離れると適用され、戻ると復元されます。",
            ],
            Msg::SetTransparencyWaylandNote => [
                "Not applied in this Wayland session (Wayland has no window opacity request) — turn on \"Always on top\" in the toolbar and restart to run the windows via XWayland, where it works.",
                "이 Wayland 세션에서는 적용되지 않습니다(Wayland에는 창 투명도 요청이 없음) — 툴바의 '최상위 고정'을 켜고 다시 시작하면 XWayland 창으로 떠서 적용됩니다.",
                "在此 Wayland 会话中不生效（Wayland 没有窗口透明度请求）— 打开工具栏的“总在最前”并重新启动后，窗口将通过 XWayland 运行并生效。",
                "この Wayland セッションでは適用されません（Wayland にはウィンドウ透明度の要求がない）— ツールバーの「常に手前」をオンにして再起動すると XWayland のウィンドウで起動し、適用されます。",
            ],
            Msg::SetDialogKeepsActive => [
                "Own windows keep the main window active",
                "자체 창에 포커스가 있으면 메인창 활성 유지",
                "自身窗口有焦点时主窗口保持活动",
                "自アプリのウィンドウにフォーカスがあればメインを活性に保つ",
            ],
            Msg::SetDialogKeepsActiveDesc => [
                "When on, the main window counts as active while the settings window or popup has focus, so it keeps the focused transparency. When off, it uses the unfocused transparency as soon as one of them takes focus.",
                "켜면 설정 창이나 팝업에 포커스가 있어도 메인창을 활성으로 보아 포커스 있을 때 투명도를 유지합니다. 끄면 그 창으로 포커스가 가는 순간 포커스 없을 때 투명도를 적용합니다.",
                "开启时，设置窗口或弹出窗口有焦点时主窗口仍视为活动，保持有焦点时的透明度。关闭时，焦点一转到这些窗口就应用无焦点透明度。",
                "オンにすると、設定ウィンドウやポップアップにフォーカスがあってもメインウィンドウを活性と見てフォーカス時の透明度を保ちます。オフにすると、それらにフォーカスが移った瞬間にフォーカスなしの透明度を適用します。",
            ],
            Msg::SetBlurGraceMs => [
                "Delay before unfocused transparency",
                "포커스 없을 때 투명도 적용 지연",
                "无焦点透明度的延迟",
                "フォーカスなし透明度までの遅延",
            ],
            Msg::SetBlurGraceMsDesc => [
                "Wait this long after focus leaves the main window before applying the unfocused transparency (unit: ms, 0-2000). Bridges the moment between the main window losing focus and the settings window or popup taking it, so the window does not flicker. Raise it on a slow window manager.",
                "메인창이 포커스를 잃은 뒤 포커스 없을 때 투명도를 적용하기까지 기다리는 시간(단위: ms · 0~2000). 메인창이 포커스를 잃고 설정 창·팝업이 받기까지의 순간을 넘겨 깜빡임을 막습니다. 느린 창 관리자에서는 늘리세요.",
                "主窗口失去焦点后，等待这么久再应用无焦点透明度（单位: ms，0~2000）。跨过主窗口失去焦点到设置窗口或弹出窗口获得焦点之间的瞬间，避免闪烁。窗口管理器较慢时请增大。",
                "メインウィンドウがフォーカスを失ってからフォーカスなしの透明度を適用するまでの待ち時間（単位: ms · 0~2000）。メインが失ってから設定ウィンドウやポップアップが受け取るまでの瞬間を越えてちらつきを防ぎます。遅いウィンドウマネージャーでは増やしてください。",
            ],
            Msg::ValSystem => ["System", "시스템", "跟随系统", "システム"],
            Msg::ValDark => ["Dark", "다크", "深色", "ダーク"],
            Msg::ValLight => ["Light", "라이트", "浅色", "ライト"],
            Msg::SetCapText => ["Save text", "텍스트 저장", "保存文本", "テキストを保存"],
            Msg::SetCapImage => ["Save images", "이미지 저장", "保存图片", "画像を保存"],
            Msg::SetCapFiles => ["Save files", "파일 저장", "保存文件", "ファイルを保存"],
            Msg::SetCapRich => ["Save formatting", "서식 저장", "保存格式", "書式を保存"],
            Msg::SetCapNative => [
                "Keep original formats",
                "원본 포맷 보존",
                "保留原始格式",
                "元の形式を保持",
            ],
            Msg::SetCapNativeDesc => [
                "Keeps Word/PowerPoint objects pasteable as objects",
                "Word·PPT 개체를 개체 그대로 붙여넣을 수 있게 합니다",
                "让 Word/PPT 对象仍可作为对象粘贴",
                "Word/PPT のオブジェクトをそのまま貼り付けられます",
            ],
            Msg::SetCellPicRows => [
                "Excel range picture: max rows",
                "Excel 범위 그림: 최대 행",
                "Excel 区域图片：最大行数",
                "Excel 範囲の図：最大行数",
            ],
            Msg::SetCellPicRowsDesc => [
                "Copied cell ranges keep their picture only up to this many rows; larger ranges keep text and formatting only",
                "복사한 셀 범위가 이 행 수 이하일 때만 그림을 함께 보관합니다 · 넘으면 글·서식만",
                "复制的单元格区域不超过此行数时才保留图片；超出仅保留文字和格式",
                "コピーしたセル範囲がこの行数以下のときだけ図を保持します。超えると文字と書式のみ",
            ],
            Msg::SetCellPicCols => [
                "Excel range picture: max columns",
                "Excel 범위 그림: 최대 열",
                "Excel 区域图片：最大列数",
                "Excel 範囲の図：最大列数",
            ],
            Msg::SetCellPicColsDesc => [
                "Column limit for keeping the picture of a copied cell range",
                "셀 범위 그림을 보관하는 열 수 상한",
                "保留单元格区域图片的列数上限",
                "セル範囲の図を保持する列数の上限",
            ],
            Msg::SetCellPicCells => [
                "Excel range picture: max cells",
                "Excel 범위 그림: 최대 셀 수",
                "Excel 区域图片：最大单元格数",
                "Excel 範囲の図：最大セル数",
            ],
            Msg::SetCellPicCellsDesc => [
                "Rows × columns limit. Whole rows or columns never keep a picture (Excel shows an error)",
                "행 × 열 상한 · 행·열 전체 복사는 언제나 그림 없이 받습니다(Excel이 오류를 띄움)",
                "行 × 列上限。整行或整列复制始终不保留图片（Excel 会报错）",
                "行 × 列の上限。行・列全体のコピーは常に図なし（Excel がエラーを表示）",
            ],
            Msg::SetMaxItems => ["Maximum items", "최대 항목 수", "最大条目数", "最大項目数"],
            Msg::SetMaxItemsDesc => [
                "Older items are removed first; pinned items are kept (unit: items)",
                "오래된 항목부터 지워집니다. 고정한 항목은 남습니다 (단위: 개)",
                "优先删除旧条目，固定项会保留（单位：条）",
                "古い項目から削除されます。ピン留めは残ります（単位：件）",
            ],
            Msg::SetSortBy => ["Sort by", "정렬", "排序方式", "並び順"],
            Msg::ValRecentCopy => [
                "Time of last copy",
                "최근 복사순",
                "最近复制时间",
                "最終コピー順",
            ],
            Msg::ValFirstCopy => [
                "Time of first copy",
                "최초 복사순",
                "首次复制时间",
                "初回コピー順",
            ],
            Msg::ValCopyCount => [
                "Number of copies",
                "복사 횟수순",
                "复制次数",
                "コピー回数順",
            ],
            Msg::SetRespectMarks => [
                "Respect password manager marks",
                "비밀번호 관리자 표식 존중",
                "遵循密码管理器标记",
                "パスワード管理アプリの印を尊重",
            ],
            Msg::SetRespectMarksDesc => [
                "Recommended. Skips anything marked as secret",
                "권장. 비밀로 표시된 것은 저장하지 않습니다",
                "推荐。跳过标记为机密的内容",
                "推奨。機密と印が付いたものは保存しません",
            ],
            Msg::SetConcealBrowserPw => [
                "Block browser password copies",
                "브라우저 암호 관리자 복사 차단",
                "阻止浏览器密码管理器复制",
                "ブラウザのパスワードコピーをブロック",
            ],
            Msg::SetConcealBrowserPwDesc => [
                "Edge/Chrome password managers don't mark copies as secret. Detects them by source page",
                "Edge/Chrome 암호 관리자는 비밀 표식을 붙이지 않습니다. 복사 출처 페이지로 알아냅니다",
                "Edge/Chrome 密码管理器不会标记机密。按复制来源页面识别",
                "Edge/Chrome のパスワード管理は機密印を付けません。コピー元ページで検出します",
            ],
            Msg::SetConcealUrls => [
                "Blocked source pages",
                "차단할 출처 페이지",
                "屏蔽的来源页面",
                "ブロックするコピー元ページ",
            ],
            Msg::SetConcealUrlsDesc => [
                "URL prefixes separated by ; — copies from these pages are not recorded. Empty restores defaults",
                "; 로 구분한 URL 접두 — 이 페이지에서 복사한 것은 기록하지 않습니다. 비우면 기본 목록으로 돌아갑니다",
                "以 ; 分隔的 URL 前缀 — 来自这些页面的复制不记录。清空则恢复默认",
                "; 区切りの URL 接頭辞 — これらのページからのコピーは記録しません。空にすると既定に戻ります",
            ],
            Msg::SetExcludeApps => [
                "Excluded apps",
                "제외할 앱",
                "排除的应用",
                "除外するアプリ",
            ],
            Msg::SetExcludeAppsDesc => [
                "App names separated by ; (e.g. KeePass) — copies from these apps are never recorded",
                "; 로 구분한 앱 이름(예: KeePass) — 이 앱에서 복사한 것은 기록하지 않습니다",
                "以 ; 分隔的应用名（如 KeePass）— 来自这些应用的复制不记录",
                "; 区切りのアプリ名（例: KeePass）— これらのアプリからのコピーは記録しません",
            ],
            Msg::SetMaxAge => ["Keep for (days)", "보관 기간(일)", "保留天数", "保持日数"],
            Msg::SetMaxAgeDesc => [
                "0 = keep forever. Older unpinned items are removed (unit: days)",
                "0 = 무제한 · 기한이 지난 비고정 항목을 삭제합니다 (단위: 일)",
                "0 = 永久保留。删除超期的未固定项（单位：天）",
                "0 = 無期限。期限切れの未固定項目を削除（単位：日）",
            ],
            Msg::SetMaxTotal => ["Storage limit (MB)", "총용량 상한(MB)", "存储上限(MB)", "保存上限(MB)"],
            Msg::SetMaxTotalDesc => [
                "Oldest unpinned items are removed first when over the limit (unit: MB)",
                "초과하면 오래된 비고정 항목부터 삭제합니다(핀 면제) (단위: MB)",
                "超出时从最旧的未固定项开始删除（单位：MB）",
                "超過時は古い未固定項目から削除（単位：MB）",
            ],
            Msg::SetItemMaxMb => ["Per-item size limit (MB)", "항목 용량 상한(MB)", "单项大小上限(MB)", "項目サイズ上限(MB)"],
            Msg::SetItemMaxMbDesc => [
                "Over the limit, non-essential formats (duplicate bitmaps, metafiles) are dropped largest first; text, HTML, RTF and files are always kept (0 = unlimited)",
                "넘으면 필수가 아닌 표현(중복 비트맵·메타파일)을 큰 것부터 버립니다 · 글·HTML·RTF·파일은 항상 남깁니다(0 = 무제한)",
                "超出时先丢弃非必需格式（重复位图、图元文件），文本、HTML、RTF 和文件始终保留（0 = 不限）",
                "超過時は必須でない表現（重複ビットマップ・メタファイル）を大きい順に捨てます · テキスト・HTML・RTF・ファイルは常に保持（0 = 無制限）",
            ],
            Msg::TrayOpen => ["Open", "열기", "打开", "開く"],
            Msg::TrayQuit => ["Quit", "종료", "退出", "終了"],
            Msg::TraySettings => ["Settings", "설정", "设置", "設定"],
            Msg::SetDockIcon => [
                "Show Dock icon",
                "Dock 아이콘 표시",
                "显示 Dock 图标",
                "Dock アイコンを表示",
            ],
            Msg::SyncApprove => ["Approve devices", "기기 승인", "批准设备", "端末を承認"],
            Msg::SyncApproveDesc => [
                "Approve each device on its row (the same 6-digit code must show on both devices). Clipboard is shared only with approved devices.",
                "각 기기 행에서 승인합니다(같은 6자리 대조 코드가 양쪽에 떠야 합니다). 클립보드는 승인된 기기와만 오갑니다.",
                "在各设备行上批准（两台设备须显示相同的 6 位校验码）。剪贴板仅与已批准的设备共享。",
                "各端末の行で承認します（同じ6桁の照合コードが両端末に出ること）。クリップボードは承認済み端末とのみ共有します。",
            ],
            Msg::SyncApproveVerb => ["Approve", "승인", "批准", "承認"],
            Msg::StSyncApproved => [
                "Approved {} device(s) — clipboard now syncs",
                "{}대 승인 — 이제 클립보드가 동기화됩니다",
                "已批准 {} 台设备——剪贴板现在会同步",
                "{} 台を承認 — クリップボードが同期されます",
            ],
            Msg::StSyncApproveNone => [
                "No connected device to approve",
                "승인할 연결된 기기가 없습니다",
                "没有可批准的已连接设备",
                "承認できる接続中の端末がありません",
            ],
            Msg::StSyncDevApproved => ["approved", "승인됨", "已批准", "承認済み"],
            Msg::StSyncDevNeedsApproval => ["approval needed", "승인 필요", "需要批准", "要承認"],
            Msg::SetSyncRetry => ["Retry backoff", "재시도 대기", "重试退避", "再試行の待機"],
            Msg::SetSyncRetryDesc => [
                "Wait doubles after each failure (5→10→20 s…, up to 5 min), ±20% random, reset on success. Same rule for relay reconnect, device redial, pairing search and LAN dial. Patient: 15 s→15 min · Eager: 2 s→1 min",
                "실패할 때마다 대기가 2배(5→10→20초…, 최대 5분), ±20% 무작위, 성공하면 초기화. 릴레이 재접속·기기 재다이얼·페어링 탐색·LAN 직결 모두 같은 규칙. 느긋: 15초→15분 · 적극: 2초→1분",
                "每次失败后等待翻倍（5→10→20 秒…，最长 5 分钟），±20% 随机，成功后重置。中继重连、设备重拨、配对搜索、局域网直连同一规则。耐心：15 秒→15 分钟 · 积极：2 秒→1 分钟",
                "失敗ごとに待機が2倍（5→10→20秒…、最大5分）、±20%ランダム、成功で初期化。リレー再接続・端末再ダイヤル・ペアリング探索・LAN直結すべて同じ規則。のんびり: 15秒→15分 · 積極: 2秒→1分",
            ],
            Msg::SyncRetryNormal => ["Normal (5 s → 5 min)", "표준 (5초 → 5분)", "标准（5 秒 → 5 分钟）", "標準（5秒 → 5分）"],
            Msg::SyncRetryPatient => ["Patient (15 s → 15 min)", "느긋 (15초 → 15분)", "耐心（15 秒 → 15 分钟）", "のんびり（15秒 → 15分）"],
            Msg::SyncRetryEager => ["Eager (2 s → 1 min)", "적극 (2초 → 1분)", "积极（2 秒 → 1 分钟）", "積極（2秒 → 1分）"],
            Msg::SetSyncFiles => [
                "Propagate file paths",
                "파일 경로 전파",
                "传播文件路径",
                "ファイルパスを伝播",
            ],
            Msg::SetSyncFilesDesc => [
                "Copy files and your other devices get the path list, not the contents (DR-6). The receiving device pastes real files when every path exists there (shared or network folders), otherwise the paths as text — it never fails silently. Off: file items are not sent at all.",
                "파일을 복사하면 다른 기기에 **내용이 아니라 경로 목록**이 갑니다(DR-6). 받는 기기에 경로가 전부 있으면(공유·네트워크 폴더) 진짜 파일로, 아니면 경로 글자로 붙습니다 — 조용히 실패하지 않습니다. 끄면 파일 항목은 아예 보내지 않습니다.",
                "复制文件时，其他设备收到的是路径列表而非内容（DR-6）。接收设备上路径全部存在时（共享或网络文件夹）粘贴为真实文件，否则粘贴为路径文本——不会悄无声息地失败。关闭则完全不发送文件项。",
                "ファイルをコピーすると、他の端末には内容ではなく**パス一覧**が届きます（DR-6）。受け取った端末にパスがすべて存在すれば（共有・ネットワークフォルダ）実際のファイルとして、なければパス文字列として貼り付きます — 黙って失敗しません。オフにするとファイル項目は送りません。",
            ],
            Msg::SetSyncFilesPaste => [
                "Pasting received files",
                "받은 파일 붙여넣기",
                "粘贴收到的文件",
                "受け取ったファイルの貼り付け",
            ],
            Msg::SetSyncFilesPasteDesc => [
                "Adaptive checks each path on this device and pastes real files only when all of them exist. Paths as text never touches the file system — pick it on metered links or when the other device's paths mean nothing here.",
                "적응형은 경로를 이 기기에서 하나씩 확인해 **전부 있을 때만** 파일로 올립니다. 경로 텍스트는 파일 시스템을 건드리지 않습니다 — 상대 기기의 경로가 여기선 뜻이 없을 때 고릅니다.",
                "自适应会在本设备逐个检查路径，仅当全部存在时才粘贴为真实文件。仅路径文本则完全不访问文件系统——当对方路径在此毫无意义时选择它。",
                "適応型はこの端末でパスを一つずつ確認し、すべて存在するときだけ実ファイルとして貼り付けます。パス文字列のみはファイルシステムに触れません — 相手のパスがここでは意味を持たない場合に選びます。",
            ],
            Msg::SyncFilesAdaptive => [
                "Adaptive (files if the paths exist)",
                "적응형 (경로가 있으면 파일)",
                "自适应（路径存在则为文件）",
                "適応型（パスがあればファイル）",
            ],
            Msg::SyncFilesTextOnly => [
                "Paths as text only",
                "경로 텍스트만",
                "仅路径文本",
                "パス文字列のみ",
            ],
            Msg::SetSyncFilesMax => [
                "Max file paths",
                "파일 경로 최대 개수",
                "文件路径上限",
                "ファイルパスの上限",
            ],
            Msg::SetSyncFilesMaxDesc => [
                "Upper bound for one copy. Selecting 10,000 files would otherwise send one enormous item; paths past the limit are dropped and the cut is logged. (unit: items)",
                "한 번 복사에 실어 보낼 경로 수 상한입니다. 1만 개를 선택 복사하면 한 항목이 통째로 흐르므로, 넘는 경로는 버리고 잘랐다는 사실을 로그로 남깁니다. (단위: 개)",
                "单次复制的上限。选中一万个文件会发送一个巨大的条目；超出的路径将被丢弃并记录。（单位：条）",
                "1回のコピーの上限です。1万個を選ぶと巨大な項目が流れるため、超えたパスは捨てて切ったことを記録します。（単位：件）",
            ],
            Msg::SetSyncFileContents => [
                "Fetch file contents on paste",
                "붙여넣을 때 파일 내용 받기",
                "粘贴时获取文件内容",
                "貼り付け時にファイル内容を取得",
            ],
            Msg::SetSyncFileContentsDesc => [
                "Files copied on another device paste as real files: the contents are fetched from that device only when you paste (nothing is sent on copy) and kept in a local cache for reuse. Approved devices of the same user only.",
                "다른 기기에서 복사한 파일을 **진짜 파일로** 붙여넣습니다 — 내용은 붙여넣을 때 그 기기에서 받아오고(복사 시점엔 아무것도 보내지 않음), 받은 파일은 로컬 캐시에 남겨 다시 씁니다. 승인된 내 기기끼리만.",
                "在其他设备复制的文件将作为真实文件粘贴：内容仅在粘贴时从该设备获取（复制时不发送任何内容），并保留在本地缓存中以便重用。仅限同一用户已批准的设备。",
                "他の端末でコピーしたファイルを**実ファイルとして**貼り付けます — 内容は貼り付け時にその端末から取得し（コピー時には何も送らない）、ローカルキャッシュに残して再利用します。承認済みの自分の端末同士のみ。",
            ],
            Msg::SetSyncFileAuto => [
                "Auto-cache up to",
                "자동 캐시 상한",
                "自动缓存上限",
                "自動キャッシュ上限",
            ],
            Msg::SetSyncFileAutoDesc => [
                "File items whose total size is within this limit are fetched in the background at low speed right after they arrive, so pasting is instant and still works if the source goes offline. 0 turns pre-caching off. (unit: MB)",
                "합계가 이 크기 이하인 파일 항목은 받자마자 **백그라운드에서 천천히** 미리 받아 둡니다 — 붙여넣기가 즉시 되고 원본이 꺼져도 살아남습니다. 0 = 미리 받지 않음. (단위: MB)",
                "总大小在此限制内的文件项在到达后立即在后台低速获取，粘贴即刻完成，且源设备离线后仍可用。0 表示关闭预缓存。（单位：MB）",
                "合計サイズがこの上限以内のファイル項目は、届いた直後にバックグラウンドで低速に先読みします — 貼り付けが即座になり、元の端末がオフラインでも使えます。0 で先読みをオフ。（単位：MB）",
            ],
            Msg::SetSyncFileBgRate => [
                "Background speed limit",
                "백그라운드 속도 상한",
                "后台速度上限",
                "バックグラウンド速度上限",
            ],
            Msg::SetSyncFileBgRateDesc => [
                "Pre-caching never exceeds this rate. A transfer you are waiting on for a paste is not limited. (unit: KB/s)",
                "미리 받기는 이 속도를 넘지 않습니다. 붙여넣기로 기다리는 전송은 제한하지 않습니다. (단위: KB/s)",
                "预缓存不会超过此速率。粘贴时等待的传输不受限制。（单位：KB/s）",
                "先読みはこの速度を超えません。貼り付けで待っている転送は制限しません。（単位：KB/s）",
            ],
            Msg::SetSyncFileMax => [
                "Max size to fetch on paste",
                "붙여넣기 시 최대 크기",
                "粘贴时最大大小",
                "貼り付け時の最大サイズ",
            ],
            Msg::SetSyncFileMaxDesc => [
                "Above this total, only the paths are pasted as text and the reason is logged. The decision is made before a single byte flows, so the target app never gets a promise that fails. (unit: MB)",
                "합계가 이보다 크면 경로만 글자로 붙이고 사유를 로그에 남깁니다. 한 바이트도 흐르기 전에 판정하므로 대상 앱이 '주겠다고 하고 못 주는' 일이 없습니다. (단위: MB)",
                "超过此总量时仅将路径作为文本粘贴并记录原因。在传输任何字节之前即作出判断，目标应用不会收到无法兑现的承诺。（单位：MB）",
                "合計がこれを超えると、パスだけを文字として貼り付け、理由を記録します。1バイトも流れる前に判定するので、対象アプリが果たせない約束を受け取ることはありません。（単位：MB）",
            ],
            Msg::SetSyncFileCache => [
                "File cache size",
                "파일 캐시 용량",
                "文件缓存大小",
                "ファイルキャッシュ容量",
            ],
            Msg::SetSyncFileCacheDesc => [
                "Received files stay here for reuse. When the cache grows past this size, the oldest files are removed first. (unit: MB)",
                "받은 파일은 여기 남아 다시 쓰입니다. 이 용량을 넘으면 오래된 것부터 지웁니다. (단위: MB)",
                "收到的文件保留在此以便重用。超过此大小时先删除最旧的文件。（单位：MB）",
                "受信したファイルはここに残して再利用します。この容量を超えると古いものから削除します。（単位：MB）",
            ],
            Msg::SetSyncFileDir => [
                "Received files folder",
                "받은 파일 저장 폴더",
                "接收文件的保存文件夹",
                "受信ファイルの保存フォルダ",
            ],
            Msg::SetSyncFileDirDesc => [
                "Files received from other devices are saved here (one subfolder per item). Leave empty to use the OS Downloads folder → Nexa Clip. Applies to new transfers; files already received stay where they are.",
                "다른 기기에서 받은 파일이 저장되는 폴더입니다(항목마다 하위 폴더). 비우면 운영체제의 사용자 다운로드 폴더 아래 Nexa Clip 폴더를 씁니다. 이후 전송부터 적용되고 이미 받은 파일은 그 자리에 남습니다.",
                "从其他设备接收的文件保存在此（每个条目一个子文件夹）。留空则使用操作系统的下载文件夹下的 Nexa Clip。对之后的传输生效，已接收的文件保持原位。",
                "他の端末から受信したファイルの保存先です（項目ごとにサブフォルダ）。空欄なら OS のダウンロードフォルダ下の Nexa Clip を使います。以後の転送から適用され、受信済みのファイルはそのまま残ります。",
            ],
            Msg::SetSyncFileDirHint => [
                "Downloads/Nexa Clip",
                "다운로드/Nexa Clip",
                "下载/Nexa Clip",
                "ダウンロード/Nexa Clip",
            ],
            Msg::XferPanel => ["File transfers", "파일 전송", "文件传输", "ファイル転送"],
            Msg::XferStop => ["Stop", "중지", "停止", "停止"],
            Msg::XferRetry => ["Retry", "재시도", "重试", "再試行"],
            Msg::XferClear => ["Clear", "지우기", "清除", "消去"],
            Msg::XferStopAll => ["Stop all", "모두 중지", "全部停止", "すべて停止"],
            Msg::XferQueued => ["Waiting", "대기", "等待", "待機"],
            Msg::XferActive => ["Receiving", "받는 중", "接收中", "受信中"],
            Msg::XferOffline => ["Source offline", "원본 오프라인", "源设备离线", "元の端末がオフライン"],
            Msg::XferDone => ["Done", "완료", "完成", "完了"],
            Msg::XferNone => ["No transfers", "전송 없음", "没有传输", "転送なし"],
            Msg::XferFailed => ["Failed", "실패", "失败", "失敗"],
            Msg::XferStopped => ["Stopped", "중지됨", "已停止", "停止済み"],
            Msg::BadgeCached => ["cached", "캐시됨", "已缓存", "キャッシュ済み"],
            Msg::BadgeRemote => ["remote", "원격", "远程", "リモート"],
            Msg::NotifyFilesReady => [
                "Files ready — press {} to paste",
                "파일 준비됨 — {}로 붙여넣으세요",
                "文件已就绪——按 {} 粘贴",
                "ファイル準備完了 — {} で貼り付け",
            ],
            Msg::NotifyFilesFetching => [
                "Receiving files — the clipboard is updated when done",
                "파일 받는 중 — 완료되면 클립보드에 올립니다",
                "正在接收文件——完成后更新剪贴板",
                "ファイル受信中 — 完了後にクリップボードへ載せます",
            ],
            Msg::NotifyFilesFailed => [
                "Could not receive files",
                "파일을 받지 못했습니다",
                "无法接收文件",
                "ファイルを受信できません",
            ],
            Msg::TrayXfer => [
                "{} receiving · {}%",
                "{}개 받는 중 · {}%",
                "{} 个接收中 · {}%",
                "{}件受信中 · {}%",
            ],
            Msg::SyncRelayOff => ["None", "None", "None", "None"],
            Msg::StSyncLanOnly => [
                "Relay: None — devices on the same network connect directly",
                "릴레이 None — 같은 네트워크의 기기끼리 직접 연결됩니다",
                "中继已关闭——同一网络的设备直接连接",
                "リレー未使用 — 同じネットワークの端末同士が直接つながります",
            ],
            Msg::StSyncRevoke => ["Revoke", "해제", "撤销", "解除"],
            Msg::StSyncDelete => ["Remove", "삭제", "删除", "削除"],
            Msg::StSyncSas => ["code {}", "대조 {}", "校验 {}", "照合 {}"],
            Msg::SetDockIconDesc => [
                "macOS only: off hides the app from Dock and Cmd+Tab — open it from the menu bar icon",
                "macOS 전용: 끄면 Dock·Cmd+Tab에서 사라지고 메뉴 막대 아이콘에서만 엽니다",
                "仅 macOS：关闭后从 Dock 和 Cmd+Tab 消失，仅可从菜单栏图标打开",
                "macOS のみ: オフにすると Dock・Cmd+Tab から消え、メニューバーのアイコンからのみ開けます",
            ],
            Msg::SearchHint => ["Search…", "검색…", "搜索…", "検索…"],
            Msg::MainTitleSuffix => [
                "Clipboard Manager",
                "클립보드 관리자",
                "剪贴板管理器",
                "クリップボードマネージャー",
            ],
            Msg::MainNoItems => [
                "No items yet — copy something",
                "항목이 없습니다 — 복사하면 여기 쌓입니다",
                "暂无项目 — 复制即可收集",
                "項目なし — コピーすると溜まります",
            ],
            Msg::MainNoMatch => ["No matches", "일치하는 항목이 없습니다", "无匹配项", "一致なし"],
            Msg::PopupNoItems => [
                "Nothing captured yet — try copying",
                "아직 잡은 항목이 없습니다 — 복사해 보세요",
                "尚未捕获 — 试试复制",
                "まだ何もありません — コピーしてみて",
            ],
            Msg::StatusLine => ["{} items · encrypted · local", "{}개 · 암호화 · 로컬", "{} 项 · 已加密 · 本地", "{} 件 · 暗号化 · ローカル"],
            Msg::StatusLineFiltered => ["{} / {} items · encrypted · local", "{} / {}개 · 암호화 · 로컬", "{} / {} 项 · 已加密 · 本地", "{} / {} 件 · 暗号化 · ローカル"],
            // ★ 툴바 툴팁의 괄호 = 설정된 창 안 단축키(09-08 — `{}` · 없으면 괄호째 뺀다).
            Msg::TipPin => ["Pin/unpin ({})", "고정/해제 ({})", "固定/取消 ({})", "固定/解除 ({})"],
            Msg::TipDelete => ["Delete ({})", "삭제 ({})", "删除 ({})", "削除 ({})"],
            Msg::TipCopy => ["Copy ({})", "복사 ({})", "复制 ({})", "コピー ({})"],
            Msg::TipCopyPlain => [
                "Copy as plain text ({})",
                "평문으로 복사 ({})",
                "复制为纯文本 ({})",
                "プレーンでコピー ({})",
            ],
            Msg::TipAlwaysTop => ["Always on top", "최상위 고정", "总在最前", "常に手前"],
            Msg::TipSettings => ["Settings ({})", "설정 ({})", "设置 ({})", "設定 ({})"],
            Msg::StatusView => ["{} · {}", "{} · {}", "{} · {}", "{} · {}"],
            Msg::TipPreview => ["Preview ({})", "미리보기 ({})", "预览 ({})", "プレビュー ({})"],
            Msg::TipXfer => ["File transfers panel", "파일 전송 패널", "文件传输面板", "ファイル転送パネル"],
            Msg::TipCaptureStop => [
                "Capturing — click to stop",
                "캡처 중 — 누르면 캡처 중지",
                "采集中 — 点击停止",
                "取り込み中 — 押すと停止",
            ],
            Msg::TipCaptureResume => [
                "Capture stopped — click to resume",
                "캡처 중지됨 — 누르면 캡처 재개",
                "已停止采集 — 点击恢复",
                "取り込み停止中 — 押すと再開",
            ],
            Msg::TipSyncRelay => [
                "Green: relay connected — syncing over the internet and the same network",
                "녹색: 릴레이 서버 연결됨 — 인터넷·같은 네트워크 모두 동기화",
                "绿色：已连接中继——通过互联网和同一网络同步",
                "緑: リレー接続中 — インターネット・同一ネットワークで同期",
            ],
            Msg::TipSyncLocal => [
                "Blue: relay None — syncing only on the same network",
                "파랑: 릴레이 None — 같은 네트워크에서만 동기화",
                "蓝色：中继为 None——仅在同一网络同步",
                "青: リレー None — 同じネットワーク内のみ同期",
            ],
            Msg::TipSyncOff => [
                "Gray: sync is off",
                "회색: 동기화 사용 안 함",
                "灰色：同步已关闭",
                "灰: 同期オフ",
            ],
            Msg::TipSyncDown => [
                "Dim: relay set but not connected (connecting / failed / disconnected)",
                "흐림: 릴레이 설정됨, 미연결(접속 중 · 실패 · 해제)",
                "暗淡：已设置中继但未连接（连接中 / 失败 / 已断开）",
                "淡色: リレー設定済みだが未接続（接続中・失敗・切断）",
            ],
            Msg::MenuCopy => ["Copy", "복사", "复制", "コピー"],
            Msg::MenuCopyPlain => ["Copy as plain text", "평문으로 복사", "复制为纯文本", "プレーンでコピー"],
            Msg::MenuCopyObject => ["Copy as object", "개체로 복사", "复制为对象", "オブジェクトでコピー"],
            Msg::MenuCopyPath => ["Copy paths only", "경로만 복사", "仅复制路径", "パスのみコピー"],
            Msg::MenuPin => ["Pin", "고정", "固定", "固定"],
            Msg::MenuUnpin => ["Unpin", "고정 해제", "取消固定", "固定解除"],
            Msg::MenuEdit => ["Edit (as plain text)", "편집(평문화)", "编辑(纯文本)", "編集(プレーン化)"],
            Msg::MenuDelete => ["Delete", "삭제", "删除", "削除"],
            Msg::MenuOrigin => ["From {}", "출처 {}", "来自 {}", "送信元 {}"],
            Msg::DedupLabel => ["Hide duplicates", "중복 제외", "隐藏重复", "重複を隠す"],
            Msg::MenuCopyImage => [
                "Copy as image",
                "이미지로 복사",
                "复制为图片",
                "画像としてコピー",
            ],
            Msg::SetSyncHandle => ["Handle", "내 아이디(핸들)", "我的 ID", "ハンドル"],
            Msg::SetSyncHandleDesc => [
                "Short public name shared by your devices (e.g. kiros33)",
                "내 기기들이 공유하는 짧은 공개 이름 (예: kiros33)",
                "您的设备共享的简短公开名称（例如 kiros33）",
                "端末間で共有する短い公開名（例: kiros33）",
            ],
            Msg::SetSyncDeviceName => ["Device name", "기기 이름", "设备名称", "デバイス名"],
            Msg::SetSyncDeviceNameDesc => [
                "Shown to your other devices to tell them apart (blank = computer name)",
                "다른 기기에 보이는 이 기기의 이름 — 같은 아이디의 기기를 구별합니다 (비우면 컴퓨터 이름)",
                "显示给其他设备以区分本机（留空 = 计算机名）",
                "他の端末に表示されるこの端末の名前（空欄 = コンピューター名）",
            ],
            Msg::SetSyncDevices => ["Devices", "기기 목록", "设备", "端末一覧"],
            Msg::SetSyncDevicesDesc => [
                "No devices met yet — enter the same handle and passphrase on another device, then Test. Approve each device on its row once the same 6-digit code shows on both.",
                "아직 만난 기기가 없습니다 — 다른 기기에 같은 아이디·페어링 암호를 넣고 Test",
                "尚未遇到设备——在另一台设备输入相同的账号和配对口令后按 Test",
                "まだ端末に出会っていません — 別の端末に同じ ID とパスフレーズを入れて Test",
            ],
            Msg::StSyncDevMe => ["This device", "이 기기", "本机", "この端末"],
            Msg::StSyncDevOnline => ["connected", "연결됨", "已连接", "接続中"],
            Msg::StSyncDevAgo => ["last seen {} ago", "마지막 접속 {} 전", "上次 {} 前", "最終 {} 前"],
            Msg::SetSyncPass => ["Pairing passphrase", "페어링 암호", "配对口令", "ペアリングパスフレーズ"],
            Msg::SetSyncPassDesc => [
                "Secret used only to derive the meeting point — never sent to the server",
                "만남 지점 파생에만 쓰는 비밀 — 서버로 전송되지 않습니다",
                "仅用于派生会合点的秘密——不会发送到服务器",
                "待ち合わせ地点の導出のみに使う秘密 — サーバーへは送られません",
            ],
            Msg::SetSyncRelay => ["Relay server", "릴레이 서버", "中继服务器", "リレーサーバー"],
            Msg::SyncRelayDefault => [
                "beepd.sosomlab.com",
                "beepd.sosomlab.com",
                "beepd.sosomlab.com",
                "beepd.sosomlab.com",
            ],
            Msg::SetSyncPort => ["Relay port", "릴레이 포트", "中继端口", "リレーポート"],
            Msg::SetSyncPortDesc => [
                "TCP control port of the relay. 47300 is the default port of the official relay.",
                "릴레이의 TCP 제어 포트. 47300이 공식 릴레이의 기본 포트입니다.",
                "中继的 TCP 控制端口。47300 为官方中继的默认端口。",
                "リレーの TCP 制御ポート。47300 は公式リレーの既定ポートです。",
            ],
            Msg::SyncPort47300 => [
                "47300",
                "47300",
                "47300",
                "47300",
            ],
            Msg::SyncTest => ["Connection test", "연결 테스트", "连接测试", "接続テスト"],
            Msg::SyncTestDesc => [
                "Try connecting to the relay with the current settings",
                "지금 설정값으로 릴레이에 실제 접속해 봅니다",
                "使用当前设置实际连接中继",
                "現在の設定でリレーへ実際に接続します",
            ],
            Msg::SyncTestVerb => ["Test", "테스트", "测试", "テスト"],
            Msg::StSyncTesting => [
                "Connecting…",
                "접속 중…",
                "连接中…",
                "接続中…",
            ],
            Msg::StSyncTestOk => [
                "Connected — {} · server pin {}",
                "접속 성공 — {} · 서버 핀 {}",
                "连接成功 — {} · 服务器指纹 {}",
                "接続成功 — {} · サーバーピン {}",
            ],
            Msg::StSyncTestFail => [
                "Failed — {}",
                "실패 — {}",
                "失败 — {}",
                "失敗 — {}",
            ],
            Msg::StSyncFailWire => [
                "The server speaks a different protocol generation (server wire v{} · app v{}) — update the app",
                "서버 세대 불일치(서버 와이어 v{} · 앱 v{}) — 앱 업데이트 필요",
                "服务器协议代际不同（服务器 v{} · 应用 v{}）— 请更新应用",
                "サーバーのプロトコル世代が異なります（サーバー v{} · アプリ v{}）— アプリを更新してください",
            ],
            Msg::StSyncFailWireNone => [
                "The server did not identify itself (older relay or not a relay) — update the server or the app",
                "서버가 세대를 알리지 않음(구버전 릴레이 또는 릴레이 아님) — 서버/앱 업데이트 필요",
                "服务器未报告协议代际（旧版中继或非中继）— 请更新服务器或应用",
                "サーバーが世代を通知しません（旧版リレーまたはリレーではない）— サーバーかアプリを更新してください",
            ],
            Msg::StSyncFailRejected => [
                "The server refused the connection (code {}): {}",
                "서버가 연결을 거절했습니다(코드 {}): {}",
                "服务器拒绝连接（代码 {}）：{}",
                "サーバーが接続を拒否しました（コード {}）: {}",
            ],
            Msg::StSyncFailPin => [
                "The server key differs from the pinned key — connection refused (check server.pin)",
                "서버 키가 고정(핀)된 키와 다릅니다 — 접속 거부(server.pin 확인)",
                "服务器密钥与已固定的密钥不同 — 已拒绝连接（检查 server.pin）",
                "サーバー鍵が固定（ピン）された鍵と異なります — 接続拒否（server.pin を確認）",
            ],
            Msg::StSyncFailHandshake => [
                "Secure handshake with the server failed",
                "서버와의 보안 핸드셰이크 실패",
                "与服务器的安全握手失败",
                "サーバーとのセキュアハンドシェイクに失敗",
            ],
            Msg::StSyncFailIo => [
                "Connection failed: {}",
                "연결 실패: {}",
                "连接失败：{}",
                "接続に失敗: {}",
            ],
            Msg::StSyncFailProtocol => [
                "No registration reply from the server (protocol error)",
                "서버 등록 응답 없음(프로토콜 오류)",
                "服务器无注册响应（协议错误）",
                "サーバーから登録応答なし（プロトコルエラー）",
            ],
            Msg::StSyncFailIdentity => [
                "Device identity key: {}",
                "기기 신원 키: {}",
                "设备身份密钥：{}",
                "端末 ID 鍵: {}",
            ],
            Msg::StSyncFailResolve => [
                "Cannot resolve the relay address: {}",
                "릴레이 주소를 해석할 수 없음: {}",
                "无法解析中继地址：{}",
                "リレーアドレスを解決できません: {}",
            ],
            Msg::StSyncRetryIn => [
                " · retrying in {} s (attempt {})",
                " · {}초 뒤 재시도(실패 {}회)",
                " · {} 秒后重试（第 {} 次失败）",
                " · {} 秒後に再試行（失敗 {} 回）",
            ],
            Msg::SyncServerInfo => ["Server", "서버", "服务器", "サーバー"],
            Msg::SyncServerInfoDesc => [
                "The relay server this device is connected to — type, version, wire generation and capabilities",
                "이 기기가 붙어 있는 릴레이 서버 — 종류 · 버전 · 와이어 세대 · 능력",
                "此设备连接的中继服务器 — 类型·版本·协议代际·能力",
                "この端末が接続中のリレーサーバー — 種類・バージョン・ワイヤー世代・能力",
            ],
            Msg::StSyncServerLine => [
                "{} · {} v{} · wire v{}.{} · {} · up to {} RIDs",
                "{} · {} v{} · 와이어 v{}.{} · {} · RID 최대 {}",
                "{} · {} v{} · 协议 v{}.{} · {} · 最多 {} 个 RID",
                "{} · {} v{} · ワイヤー v{}.{} · {} · RID 最大 {}",
            ],
            Msg::StSyncServerNone => ["Not connected", "연결 안 됨", "未连接", "未接続"],
            Msg::SetLogView => ["Log", "로그", "日志", "ログ"],
            Msg::SetLogViewDesc => [
                "What failed, why, and what to do — kept locally, newest first (no clipboard contents)",
                "무엇이 실패했고 왜 · 무엇을 하면 되는지 — 로컬에만 · 최신이 위(클립보드 내용은 남기지 않음)",
                "失败了什么、原因以及该怎么做 — 仅保存在本地，最新在前（不记录剪贴板内容）",
                "何が失敗し、なぜ、どうすればよいか — ローカルのみ・新しい順（クリップボード内容は記録しない）",
            ],
            Msg::SetLogViewVerb => ["View…", "보기…", "查看…", "表示…"],
            Msg::LogFilterAll => ["All", "전체", "全部", "すべて"],
            Msg::LogFilterWarn => ["Warnings+", "주의 이상", "警告以上", "警告以上"],
            Msg::LogFilterError => ["Errors", "실패", "错误", "エラー"],
            Msg::LogBtnCopy => ["Copy", "복사", "复制", "コピー"],
            Msg::LogBtnClear => ["Clear", "지우기", "清除", "消去"],
            Msg::LogBtnClose => ["Close", "닫기", "关闭", "閉じる"],
            Msg::LogEmpty => ["Nothing to show", "표시할 기록이 없습니다", "没有可显示的记录", "表示する記録はありません"],
            Msg::LogCount => ["{} of {} entries", "{} / {}건", "{} / {} 条", "{} / {} 件"],
            Msg::LogDropped => [
                "{} older entries were dropped (limit)",
                "오래된 {}건은 상한 때문에 지워졌습니다",
                "{} 条较早的记录因上限被丢弃",
                "古い {} 件は上限のため削除されました",
            ],
            Msg::LogColSubject => ["Subject", "대상", "对象", "対象"],
            Msg::LogColCause => ["Cause", "원인", "原因", "原因"],
            Msg::LogColAction => ["What to do", "조치", "处理", "対処"],
            Msg::LogCopied => ["Copied", "복사했습니다", "已复制", "コピーしました"],
            Msg::DiagWhatSync => ["Sync: could not connect to the relay server", "동기화: 릴레이 서버에 접속하지 못함", "同步：无法连接中继服务器", "同期：リレーサーバーに接続できません"],
            Msg::DiagActSyncUpdate => [
                "Update Nexa Clip — the server moved to a newer protocol generation",
                "Nexa Clip을 업데이트하세요 — 서버가 새 프로토콜 세대로 바뀌었습니다",
                "请更新 Nexa Clip — 服务器已切换到新协议代际",
                "Nexa Clip を更新してください — サーバーが新しいプロトコル世代に移行しました",
            ],
            Msg::DiagActSyncPin => [
                "If the server really changed its key, delete server.pin in the data folder and reconnect; otherwise do not trust this server",
                "서버 키가 정말 바뀌었다면 데이터 폴더의 server.pin을 지우고 다시 접속하세요 — 아니면 이 서버를 믿지 마세요",
                "如果服务器密钥确实已更换，请删除数据文件夹中的 server.pin 后重新连接；否则不要信任此服务器",
                "サーバー鍵が本当に変わったならデータフォルダの server.pin を削除して再接続 — そうでなければこのサーバーを信用しないでください",
            ],
            Msg::DiagActSyncAddr => [
                "Check the relay address and port in Settings › Sync",
                "설정 › 동기화의 릴레이 주소·포트를 확인하세요",
                "请检查 设置 › 同步 中的中继地址和端口",
                "設定 › 同期 のリレーアドレスとポートを確認してください",
            ],
            Msg::DiagActSyncRetry => [
                "It retries automatically — check the network or firewall if it keeps failing",
                "자동으로 재시도합니다 — 계속 실패하면 네트워크·방화벽을 확인하세요",
                "会自动重试 — 若持续失败请检查网络或防火墙",
                "自動で再試行します — 続く場合はネットワークやファイアウォールを確認してください",
            ],
            Msg::DiagWhatAutostart => ["Could not register/unregister autostart", "자동 시작 등록/해제 실패", "无法注册/取消开机自启", "自動起動の登録/解除に失敗"],
            Msg::DiagActAutostart => [
                "It retries at the next start — or toggle Settings › General › Start with system again",
                "다음 시작 때 재시도합니다 — 또는 설정 › 일반 › 시스템과 함께 시작을 다시 켜 보세요",
                "将在下次启动时重试 — 或重新切换 设置 › 常规 › 随系统启动",
                "次回起動時に再試行します — または 設定 › 一般 › システムと一緒に起動 を切り替えてください",
            ],
            Msg::DiagWhatPublish => ["Could not place the received item on the clipboard", "받은 항목을 클립보드에 올리지 못함", "无法将收到的项放入剪贴板", "受信した項目をクリップボードに置けません"],
            Msg::DiagActPublish => [
                "The item is in the history — copy it from there",
                "항목은 이력에 들어 있습니다 — 이력에서 다시 복사하세요",
                "该项已在历史记录中 — 请从历史记录重新复制",
                "項目は履歴にあります — 履歴からコピーしてください",
            ],
            Msg::DiagWhatReload => ["Could not place the chosen item on the clipboard", "고른 항목을 클립보드에 올리지 못함", "无法将所选项放入剪贴板", "選んだ項目をクリップボードに置けません"],
            Msg::DiagWhatStore => ["Could not open the history store", "이력 저장소를 열지 못함", "无法打开历史存储", "履歴ストアを開けません"],
            Msg::DiagActStore => [
                "This session keeps items in memory only — check the data folder permissions and restart",
                "이번 세션은 메모리로만 보관합니다 — 데이터 폴더 권한을 확인하고 다시 시작하세요",
                "本次会话仅保存在内存中 — 请检查数据文件夹权限并重新启动",
                "このセッションはメモリのみで保持します — データフォルダの権限を確認して再起動してください",
            ],
            Msg::DiagWhatInject => ["Could not send the paste keystroke", "붙여넣기 키를 보내지 못함", "无法发送粘贴按键", "貼り付けキーを送信できません"],
            Msg::DiagActInject => [
                "The clipboard is already set — press Ctrl+V / ⌘V yourself, or allow keyboard control (macOS: Accessibility)",
                "클립보드에는 이미 실려 있습니다 — 직접 Ctrl+V / ⌘V 하거나 키 입력 권한(macOS: 손쉬운 사용)을 허용하세요",
                "剪贴板已就绪 — 请手动按 Ctrl+V / ⌘V，或允许键盘控制（macOS：辅助功能）",
                "クリップボードには入っています — Ctrl+V / ⌘V を押すか、キー入力の権限（macOS: アクセシビリティ）を許可してください",
            ],
            Msg::DiagWhatFiles => ["File sharing: could not place the file paths on the clipboard", "파일 공유: 파일 경로를 클립보드에 올리지 못함", "文件共享：无法将文件路径放入剪贴板", "ファイル共有：ファイルパスをクリップボードに置けません"],
            Msg::DiagActFiles => [
                "The files are cached — pick the item again",
                "파일은 캐시에 있습니다 — 항목을 다시 고르세요",
                "文件已缓存 — 请重新选择该项",
                "ファイルはキャッシュにあります — 項目をもう一度選んでください",
            ],
            Msg::SyncDisconnect => ["Disconnect", "연결 해제", "断开连接", "切断"],
            Msg::SyncDisconnectDesc => [
                "Drop the current relay session (reconnects on next start)",
                "지금 릴레이 세션을 끊습니다 (다음 시작 때 다시 연결)",
                "断开当前中继会话（下次启动时重新连接）",
                "現在のリレーセッションを切断（次回起動時に再接続）",
            ],
            Msg::SyncDisconnectVerb => ["Disconnect", "해제", "断开", "切断"],
            Msg::SyncRefresh => [
                "Refresh device list",
                "기기 목록 갱신",
                "刷新设备列表",
                "デバイス一覧を更新",
            ],
            Msg::SyncRefreshDesc => [
                "Look for devices again right now — redial known devices, reopen the pairing rendezvous and send a LAN beacon. Devices learned from an approved device are dialed too.",
                "지금 바로 기기를 다시 찾습니다 — 알려진 기기 재다이얼 · 페어링 랑데부 다시 열기 · LAN 비콘 송신. 승인된 기기가 알려 준 다른 기기도 함께 겁니다.",
                "立即重新查找设备——重拨已知设备、重新打开配对会合点并发送局域网信标。也会拨打已批准设备告知的其他设备。",
                "今すぐデバイスを再検索します — 既知デバイスの再ダイヤル・ペアリング待ち合わせの再開・LAN ビーコン送信。承認済みデバイスが教えた他のデバイスにも接続を試みます。",
            ],
            Msg::SyncRefreshVerb => ["Refresh", "갱신", "刷新", "更新"],
            Msg::StSyncRefreshing => [
                "Searching — known {} · hinted {} (new devices appear below within a minute)",
                "탐색 중 — 알려진 기기 {} · 힌트 {} (새 기기는 1분 안에 아래 목록에 뜹니다)",
                "正在搜索——已知 {} · 提示 {}（新设备将在一分钟内出现在下方列表）",
                "検索中 — 既知 {} · ヒント {}（新しいデバイスは1分以内に下の一覧に表示）",
            ],
            Msg::StSyncNeedIdentity => [
                "Handle and pairing passphrase are both required — nothing connects until both are set",
                "핸들과 페어링 암호가 모두 있어야 합니다 — 둘 다 채우기 전엔 접속하지 않습니다",
                "需要同时填写 Handle 和配对口令——否则不会连接",
                "ハンドルとペアリング パスフレーズの両方が必要です — 揃うまで接続しません",
            ],
            Msg::StSyncDisconnected => [
                "Disconnected — reconnect with Test or on next start",
                "해제됨 — Test 또는 다음 시작 때 다시 연결합니다",
                "已断开——按 Test 或下次启动时重新连接",
                "切断しました — Test か次回起動時に再接続します",
            ],
            Msg::StSyncNotConnected => [
                "Not connected",
                "연결되어 있지 않습니다",
                "未连接",
                "接続されていません",
            ],
            Msg::StSyncPassSuggested => [
                "Suggested a passphrase — press the eye to view",
                "패스프레이즈를 추천해 채웠습니다 — 눈 버튼으로 확인",
                "已生成推荐口令——点眼睛图标查看",
                "パスフレーズを提案しました — 目のボタンで確認",
            ],
            Msg::SetSyncRelayDesc => [
                "Relay address — beepd.sosomlab.com is the official SosomLab relay (default). None = same network only (no server; port, Test and Disconnect are not used).",
                "릴레이 주소 — beepd.sosomlab.com은 SosomLab 공식 릴레이(기본값). None = 같은 네트워크만(서버 없음 · 포트·Test·Disconnect 사용 안 함).",
                "中继地址 — beepd.sosomlab.com 为 SosomLab 官方中继（默认）。None = 仅同一网络（无服务器；端口、Test、Disconnect 不使用）。",
                "リレーアドレス — beepd.sosomlab.com は SosomLab 公式リレー（既定）。None = 同じネットワークのみ（サーバーなし・ポート・Test・Disconnect は使いません）。",
            ],
            Msg::HintStack => [
                "{} items · {} in order · {} +newline",
                "{}개 · {} 순차 · {} +줄바꿈",
                "{} 项 · {} 按序 · {} +换行",
                "{} 件 · {} 順に · {} +改行",
            ],
            Msg::HintStack2 => [
                "{} plain · {} plain+newline · {}/Ctrl+Click toggle · Esc",
                "{} 평문 · {} 평문+줄바꿈 · {}/Ctrl+클릭 담기 · Esc",
                "{} 纯文本 · {} 纯文本+换行 · {}/Ctrl+点击 选择 · Esc",
                "{} プレーン · {} プレーン+改行 · {}/Ctrl+クリック 選択 · Esc",
            ],
            Msg::EditorHint => [
                "Ctrl+Enter save · Esc cancel · Alt+Z wrap (saved as plain text)",
                "Ctrl+Enter 저장 · Esc 취소 · Alt+Z 줄 바꿈 (평문으로 저장됩니다)",
                "Ctrl+Enter 保存 · Esc 取消 · Alt+Z 换行 (保存为纯文本)",
                "Ctrl+Enter 保存 · Esc 取消 · Alt+Z 折り返し (プレーンで保存)",
            ],
            Msg::HintFiles => [
                "{} original · Ctrl object · Alt paths · Shift plain · Esc close",
                "{} 원본 · Ctrl 개체 · Alt 경로 · ⇧ 평문 · Esc 닫기",
                "{} 原始 · Ctrl 对象 · Alt 路径 · Shift 纯文本 · Esc 关闭",
                "{} 原本 · Ctrl オブジェクト · Alt パス · Shift プレーン · Esc 閉じる",
            ],
            Msg::HintRich => [
                "{} original · {} plain · Esc close",
                "{} 원본 · {} 평문 · Esc 닫기",
                "{} 原始 · {} 纯文本 · Esc 关闭",
                "{} 原本 · {} プレーン · Esc 閉じる",
            ],
            Msg::HintImage => ["{} original · Esc close", "{} 원본 · Esc 닫기", "{} 原始 · Esc 关闭", "{} 原本 · Esc 閉じる"],
            Msg::HintDefault => ["{} paste · Esc close", "{} 붙여넣기 · Esc 닫기", "{} 粘贴 · Esc 关闭", "{} 貼り付け · Esc 閉じる"],
            Msg::HintPin => ["{} pin", "{} 고정", "{} 固定", "{} 固定"],
            Msg::CtxSelectAll => ["Select All", "전체 선택", "全选", "すべて選択"],
            Msg::CtxCopy => ["Copy", "복사", "复制", "コピー"],
            Msg::CtxCut => ["Cut", "잘라내기", "剪切", "切り取り"],
            Msg::CtxPaste => ["Paste", "붙여넣기", "粘贴", "貼り付け"],
            Msg::WrapLabel => ["Wrap", "줄 바꿈", "换行", "折り返し"],
            Msg::SetCloseToTray => [
                "Keep running in tray when closed",
                "창을 닫아도 트레이에 남기",
                "关闭窗口后保留在托盘",
                "閉じてもトレイに常駐",
            ],
            Msg::SetCloseToTrayDesc => [
                "Closing the window hides it to the tray instead of quitting",
                "창을 닫으면 종료 대신 트레이로 숨습니다",
                "关闭窗口时隐藏到托盘而不是退出",
                "ウィンドウを閉じると終了せずトレイに隠れます",
            ],
            Msg::SetImagePreview => [
                "Image previews",
                "이미지 미리보기",
                "图片预览",
                "画像プレビュー",
            ],
            Msg::SetImagePreviewDesc => [
                "Show thumbnails for image items in the list. Off shows size only",
                "목록의 이미지 항목에 썸네일을 보여 줍니다. 끄면 크기만 표시합니다",
                "在列表中为图片项显示缩略图。关闭则只显示尺寸",
                "リストの画像項目にサムネイルを表示します。オフはサイズのみ",
            ],
            Msg::SetClearOnQuit => [
                "Clear history on quit",
                "종료 시 기록 비우기",
                "退出时清空历史",
                "終了時に履歴を消去",
            ],
            Msg::SetPasteAuto => [
                "Paste automatically",
                "자동 붙여넣기",
                "自动粘贴",
                "自動で貼り付け",
            ],
            Msg::SetPasteAutoDesc => [
                "Selecting an item pastes it into the window you came from",
                "항목을 고르면 원래 있던 창에 바로 붙여넣습니다",
                "选择条目后直接粘贴到原窗口",
                "項目を選ぶと元のウィンドウに貼り付けます",
            ],
            Msg::SetPastePlainDefault => [
                "Always paste as plain text",
                "항상 평문으로 붙여넣기",
                "始终以纯文本粘贴",
                "常に書式なしで貼り付け",
            ],
            Msg::SetSearchMode => ["Search mode", "검색 방식", "搜索方式", "検索方法"],
            Msg::ValExact => ["Exact", "정확히", "精确", "完全一致"],
            Msg::ValFuzzy => ["Fuzzy", "유사", "模糊", "あいまい"],
            Msg::ValRegex => ["Regular expression", "정규식", "正则表达式", "正規表現"],
            Msg::SetSearchModeDesc => [
                "Searches label and full text, case-insensitive. Exact = substring · Fuzzy = every space-separated word, any order · Regex = built-in engine (. * + ? {n,m} [] () | ^ $ \\d \\w \\s \\b); invalid pattern falls back to Exact",
                "라벨과 본문 전체를 대소문자 무시로 찾습니다. 정확히 = 부분 문자열 · 유사 = 띄어쓴 단어 전부(순서 무관) · 정규식 = 자체 엔진(. * + ? {n,m} [] () | ^ $ \\d \\w \\s \\b) · 잘못된 패턴은 정확히로 대체",
                "搜索标签和全文，忽略大小写。精确 = 子串 · 模糊 = 所有空格分隔的词，顺序不限 · 正则 = 内置引擎 (. * + ? {n,m} [] () | ^ $ \\d \\w \\s \\b)；无效模式回退为精确",
                "ラベルと本文全体を大文字小文字無視で検索。完全 = 部分文字列 · あいまい = 空白区切りの語をすべて（順不同） · 正規表現 = 内蔵エンジン (. * + ? {n,m} [] () | ^ $ \\d \\w \\s \\b)；無効なパターンは完全に戻す",
            ],
            Msg::SetHangulCompose => [
                "Search while composing Hangul",
                "한글 조합 중에도 검색",
                "输入韩文时即时搜索",
                "ハングル入力中も検索",
            ],
            Msg::SetSyncEnabledDesc => [
                "Devices you approved share clipboard items end-to-end encrypted",
                "승인한 기기끼리 종단 암호화로 클립보드를 나눕니다",
                "已批准的设备之间端到端加密共享剪贴板",
                "承認したデバイス間でE2E暗号化して共有",
            ],
            Msg::SetTrayRecent => [
                "Recent items in tray menu",
                "트레이 메뉴의 최근 항목 수",
                "托盘菜单中的最近条目数",
                "トレイメニューの最近の項目数",
            ],
            Msg::SetTrayRecentDesc => [
                "How many recent items the tray menu lists (unit: items)",
                "트레이 메뉴에 보일 최근 항목 수입니다 (단위: 개)",
                "托盘菜单显示的最近条目数（单位：条）",
                "トレイメニューに表示する最近の項目数（単位：件）",
            ],
            Msg::SetClearHistory => [
                "Delete all history",
                "기록 모두 삭제",
                "删除全部记录",
                "履歴をすべて削除",
            ],
            Msg::SetClearHistoryDesc => [
                "Removes every clipboard item except pinned ones, from memory and the encrypted store. Click twice within 2 seconds to confirm. Cannot be undone",
                "고정 항목을 뺀 모든 클립보드 기록을 메모리와 암호화 저장소에서 지웁니다. 2초 안에 두 번 눌러야 실행되며 되돌릴 수 없습니다",
                "从内存和加密存储中删除除固定项外的全部剪贴板记录。2 秒内点击两次以确认。无法撤销",
                "固定項目を除くすべての履歴をメモリと暗号化ストアから削除します。2 秒以内に 2 回押して確定。元に戻せません",
            ],
            Msg::SetClearHistoryVerb => ["Delete", "삭제", "删除", "削除"],
            Msg::NoteClearArmed => [
                "Click again within 2 seconds to delete everything except pinned items",
                "2초 안에 다시 누르면 고정 항목을 뺀 모든 기록을 삭제합니다",
                "2 秒内再次点击将删除除固定项外的全部记录",
                "2 秒以内にもう一度押すと固定項目以外をすべて削除します",
            ],
            Msg::NoteClearDone => [
                "Deleted. Pinned items were kept",
                "삭제했습니다 · 고정 항목은 남겼습니다",
                "已删除。固定项已保留",
                "削除しました。固定項目は残しています",
            ],
            Msg::SetAboutInfo => ["This build", "이 빌드", "此版本", "このビルド"],
            Msg::SetAboutInfoDesc => [
                "Version, git commit, build time and the SHA-256 of the running executable — tells builds apart even when only the .exe was swapped in an installed folder.",
                "버전 · git 커밋 · 빌드 시각 · 실행 중인 실행 파일의 SHA-256 — 설치본은 두고 실행 파일만 바꿨을 때도 어느 빌드인지 알 수 있습니다.",
                "版本、git 提交、构建时间以及当前可执行文件的 SHA-256——即使只替换了安装目录中的 .exe 也能区分版本。",
                "バージョン・git コミット・ビルド時刻・実行中の実行ファイルの SHA-256 — インストール先の .exe だけ差し替えた場合でもビルドを識別できます。",
            ],
            Msg::SetAboutCopy => ["Copy build info", "빌드 정보 복사", "复制版本信息", "ビルド情報をコピー"],
            Msg::SetAboutCopyDesc => [
                "Copies the lines above as plain text for bug reports.",
                "위 내용을 평문으로 클립보드에 복사합니다(버그 보고용).",
                "将上述内容作为纯文本复制到剪贴板（用于错误报告）。",
                "上の内容をプレーンテキストでクリップボードにコピーします（不具合報告用）。",
            ],
            Msg::SetAboutCopyVerb => ["Copy", "복사", "复制", "コピー"],
            Msg::AboutBuild => ["Build", "빌드", "构建", "ビルド"],
            Msg::AboutExe => ["Executable", "실행 파일", "可执行文件", "実行ファイル"],
            Msg::AboutSize => ["Size", "크기", "大小", "サイズ"],
            Msg::AboutHash => ["SHA-256", "SHA-256", "SHA-256", "SHA-256"],
            Msg::AboutHashPending => ["computing…", "계산 중…", "计算中…", "計算中…"],
            Msg::AboutOs => ["OS", "OS", "系统", "OS"],
            Msg::AboutData => ["Data folder", "데이터 폴더", "数据文件夹", "データフォルダ"],
            Msg::SetDiagLog => ["Diagnostic log", "진단 로그", "诊断日志", "診断ログ"],
            Msg::SetDiagLogDesc => [
                "Local only. Never sent anywhere",
                "로컬에만 남고 어디로도 보내지 않습니다",
                "仅保存在本地，不会发送",
                "ローカルのみ。外部へ送信しません",
            ],
            Msg::ValLangEn => ["English", "English", "English", "English"],
            Msg::ValLangKo => ["Korean", "한국어", "韩语", "韓国語"],
            Msg::ValLangZh => ["Chinese", "중국어", "简体中文", "中国語"],
            Msg::ValLangJa => ["Japanese", "일본어", "日语", "日本語"],
        }
    }
}

/// 현재 언어로 번역(10-10 · beep `t` 동일 — 라이선스·피커 위젯 이식분이 쓴다).
#[must_use]
pub fn t(msg: Msg) -> &'static str {
    tr(current_lang(), msg)
}

/// `{}` 자리에 인자를 **차례로** 넣은 문장(10-10 · nexa-beep `tf` 동일) — 자리가 모자라면 남은 인자는 버리고,
/// 인자가 모자라면 `{}`가 남는다(번역 표의 자리 수와 호출의 인자 수는 시험이 대조한다).
#[must_use]
pub fn tf(msg: Msg, args: &[&str]) -> String {
    let mut s = tr(current_lang(), msg).to_string();
    for a in args {
        s = s.replacen("{}", a, 1);
    }
    s
}

/// 번역 조회. 빈 문자열이면 **영어로 폴백**한다(누락이 화면을 비우지 않게).
#[must_use]
pub fn tr(lang: Lang, msg: Msg) -> &'static str {
    let row = msg.row();
    let s = row[lang.column()];
    if s.is_empty() {
        row[0]
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 카탈로그 전수 — 새 `Msg`를 더하면 여기도 더한다(빈칸 검사가 그걸 강제한다).
    const ALL_MSG: [Msg; 562] = [
        Msg::AppName,
        Msg::SearchPlaceholder,
        Msg::EmptyHistory,
        Msg::NoMatches,
        Msg::KindText,
        Msg::KindRichText,
        Msg::KindImage,
        Msg::KindFiles,
        Msg::KindColor,
        Msg::ViewRich,
        Msg::ViewCompact,
        Msg::ViewPlain,
        Msg::ActionCopy,
        Msg::KindObject,
        Msg::ValItemsRange,
        Msg::ValTrayCountRange,
        Msg::PasteOriginal,
        Msg::PastePlain,
        Msg::PasteObject,
        Msg::PastePathOnly,
        Msg::ActionPastePlain,
        Msg::ActionPin,
        Msg::ActionDelete,
        Msg::ActionClearAll,
        Msg::ActionSettings,
        Msg::ActionAbout,
        Msg::ActionQuit,
        Msg::ActionOpenMain,
        Msg::ActionPauseCapture,
        Msg::StatusEncrypted,
        Msg::StatusLocalOnly,
        Msg::StatusCurrentClipboard,
        Msg::StatusWatchUnsupported,
        Msg::SyncTitle,
        Msg::SyncEnabled,
        Msg::SyncDevices,
        Msg::SyncPendingApproval,
        Msg::SyncEndToEnd,
        Msg::SizeSmall,
        Msg::SizeNormal,
        Msg::SizeLarge,
        Msg::SizeExtraLarge,
        Msg::SizeXLarge,
        Msg::ValMinutesRange,
        Msg::CustomInput,
        Msg::ListEmpty,
        Msg::SetUiFont,
        Msg::SetUiFontDesc,
        Msg::SetMonoFont,
        Msg::SetMonoFontDesc,
        Msg::SetMaxAge,
        Msg::SetMaxAgeDesc,
        Msg::SetMaxTotal,
        Msg::SetMaxTotalDesc,
        Msg::SetItemMaxMb,
        Msg::SetItemMaxMbDesc,
        Msg::SystemDefaultFont,
        Msg::CatGeneral,
        Msg::CatShortcuts,
        Msg::SetHotkeyOpen,
        Msg::SetHotkeyOpenAlt,
        Msg::SetHotkeyPastePlain,
        Msg::SetHotkeyDesc,
        Msg::SubKeysGlobal,
        Msg::SubKeysWindow,
        Msg::SetKeyWindowDesc,
        Msg::SetKeyPick,
        Msg::SetKeyPickPlain,
        Msg::SetKeyPickN,
        Msg::SetKeyStackToggle,
        Msg::SetKeyStackPaste,
        Msg::SetKeyStackPasteNl,
        Msg::SetKeyStackPastePlain,
        Msg::SetKeyStackPastePlainNl,
        Msg::SetKeyPin,
        Msg::SetKeyDelete,
        Msg::SetKeySettings,
        Msg::SetKeyViewRich,
        Msg::SetKeyViewCompact,
        Msg::SetKeyViewPlain,
        Msg::SetKeyMainWindow,
        Msg::SetKeyPreview,
        Msg::SetKeyClearAll,
        Msg::StatusClearArm,
        Msg::HotkeyNone,
        Msg::HotkeyTitle,
        Msg::HotkeyPrompt,
        Msg::HotkeyNeedMod,
        Msg::HotkeyNeedModWin,
        Msg::HotkeyRemove,
        Msg::HotkeyOk,
        Msg::HotkeyCancel,
        Msg::CatCapture,
        Msg::CatStorage,
        Msg::CatPrivacy,
        Msg::CatPaste,
        Msg::CatAppearance,
        Msg::CatSearch,
        Msg::CatSync,
        Msg::CatAdvanced,
        Msg::CatAbout,
        Msg::GrpGeneral,
        Msg::GrpClipboard,
        Msg::GrpAppearance,
        Msg::GrpSync,
        Msg::GrpAdvanced,
        Msg::LangSystem,
        Msg::PrefsAdvanced,
        Msg::PrefsAdvancedHidden,
        Msg::LblDefaultValue,
        Msg::BtnReset,
        Msg::BtnOpenSettingsFile,
        Msg::BtnClose,
        Msg::PrefsCopyKey,
        Msg::PrefsLockedBy,
        Msg::PrefsLockedByValue,
        Msg::StSettingsFileOpened,
        Msg::StKeyCopied,
        Msg::WinTitleSettings,
        Msg::LicInfoState,
        Msg::LicInfoStateDesc,
        Msg::LicInfoId,
        Msg::LicInfoIdDesc,
        Msg::LicInfoFile,
        Msg::LicInfoFileDesc,
        Msg::LicInfoMachine,
        Msg::LicInfoMachineDesc,
        Msg::LicMenu,
        Msg::LicTitle,
        Msg::LicStateFree,
        Msg::LicStateLicensed,
        Msg::LicStateInvalid,
        Msg::LicStateOutdated,
        Msg::LicStateExpired,
        Msg::LicWhySignature,
        Msg::LicWhyProduct,
        Msg::LicWhyMachine,
        Msg::LicWhyNoRoot,
        Msg::LicWhyFormat,
        Msg::LicRowFile,
        Msg::LicRowId,
        Msg::LicRowLicensee,
        Msg::LicRowTier,
        Msg::LicRowTerm,
        Msg::LicRowUpdates,
        Msg::LicRowBuild,
        Msg::LicRowMachine,
        Msg::LicTermForever,
        Msg::LicReqTitle,
        Msg::LicReqName,
        Msg::LicReqEmail,
        Msg::LicBtnCopyReq,
        Msg::LicBtnOpen,
        Msg::LicBtnRemove,
        Msg::LicBtnClose,
        Msg::LicNoMachine,
        Msg::LicHint,
        Msg::LicNoteInstalled,
        Msg::LicNoteRejected,
        Msg::LicNoteRemoved,
        Msg::LicNoteNothing,
        Msg::LicNoteCopied,
        Msg::LicNoteAddrCopied,
        Msg::LicNoteError,
        Msg::PkFileName,
        Msg::PkFileType,
        Msg::PkOkOpen,
        Msg::PkOkSave,
        Msg::PkOkFolder,
        Msg::PkFolderName,
        Msg::PkCancel,
        Msg::PkNewFolder,
        Msg::PkNewFolderName,
        Msg::PkShowHidden,
        Msg::PkShowDot,
        Msg::PkColName,
        Msg::PkColModified,
        Msg::PkColSize,
        Msg::PkColKind,
        Msg::PkKindFolder,
        Msg::PkKindFile,
        Msg::PkPlaceHome,
        Msg::PkPlaceDesktop,
        Msg::PkPlaceDocuments,
        Msg::PkPlaceDownloads,
        Msg::PkPlaceDrives,
        Msg::PkKindDrive,
        Msg::PkPlaceRecent,
        Msg::PkPathHint,
        Msg::PkErrNotFound,
        Msg::PkErrExists,
        Msg::PkOverwriteAsk,
        Msg::PkOverwriteYes,
        Msg::PkErrBadName,
        Msg::PkErrList,
        Msg::PkErrMkdir,
        Msg::PkMenuOpen,
        Msg::PkMenuCopyPath,
        Msg::PkMenuCopyName,
        Msg::PkMenuRefresh,
        Msg::PkMultiSelected,
        Msg::PkFilterAll,
        Msg::PkFilterFolders,
        Msg::PkFilterKey,
        Msg::PkFilterSettings,
        Msg::PkFilterImage,
        Msg::PkFilterHistory,
        Msg::PkFilterLicense,
        Msg::SetAutostart,
        Msg::SetAutostartDesc,
        Msg::SetLang,
        Msg::SetLangDesc,
        Msg::SetPopupAt,
        Msg::SetPopupAtDesc,
        Msg::ValCursor,
        Msg::ValScreenCenter,
        Msg::ValLastPos,
        Msg::SetViewMode,
        Msg::SetPopupView,
        Msg::SetPopupViewDesc,
        Msg::SetViewModeDesc,
        Msg::SetTheme,
        Msg::SetThemeDesc,
        Msg::SetTransparency,
        Msg::SetTransparencyDesc,
        Msg::SetTransparencyBlur,
        Msg::SetTransparencyBlurDesc,
        Msg::SetTransparencyWaylandNote,
        Msg::SetDialogKeepsActive,
        Msg::SetDialogKeepsActiveDesc,
        Msg::SetBlurGraceMs,
        Msg::SetBlurGraceMsDesc,
        Msg::ValSystem,
        Msg::ValDark,
        Msg::ValLight,
        Msg::SetCapText,
        Msg::SetCapImage,
        Msg::SetCapFiles,
        Msg::SetCapRich,
        Msg::SetCapNative,
        Msg::SetCapNativeDesc,
        Msg::SetCellPicRows,
        Msg::SetCellPicRowsDesc,
        Msg::SetCellPicCols,
        Msg::SetCellPicColsDesc,
        Msg::SetCellPicCells,
        Msg::SetCellPicCellsDesc,
        Msg::SetMaxItems,
        Msg::SetMaxItemsDesc,
        Msg::SetSortBy,
        Msg::ValRecentCopy,
        Msg::ValFirstCopy,
        Msg::ValCopyCount,
        Msg::SetRespectMarks,
        Msg::SetRespectMarksDesc,
        Msg::SetConcealBrowserPw,
        Msg::SetConcealBrowserPwDesc,
        Msg::SetConcealUrls,
        Msg::SetConcealUrlsDesc,
        Msg::SetExcludeApps,
        Msg::SetExcludeAppsDesc,
        Msg::TrayOpen,
        Msg::TrayQuit,
        Msg::TraySettings,
        Msg::SetDockIcon,
        Msg::StSyncRevoke,
        Msg::StSyncDelete,
        Msg::StSyncSas,
        Msg::SetSyncRetry,
        Msg::SetSyncRetryDesc,
        Msg::SyncRetryNormal,
        Msg::SyncRetryPatient,
        Msg::SyncRetryEager,
        Msg::SetSyncFiles,
        Msg::SetSyncFilesDesc,
        Msg::SetSyncFilesPaste,
        Msg::SetSyncFilesPasteDesc,
        Msg::SyncFilesAdaptive,
        Msg::SyncFilesTextOnly,
        Msg::SetSyncFilesMax,
        Msg::SetSyncFilesMaxDesc,
        Msg::SetSyncFileContents,
        Msg::SetSyncFileContentsDesc,
        Msg::SetSyncFileAuto,
        Msg::SetSyncFileAutoDesc,
        Msg::SetSyncFileBgRate,
        Msg::SetSyncFileBgRateDesc,
        Msg::SetSyncFileMax,
        Msg::SetSyncFileMaxDesc,
        Msg::SetSyncFileCache,
        Msg::SetSyncFileCacheDesc,
        Msg::SetSyncFileDir,
        Msg::SetSyncFileDirDesc,
        Msg::SetSyncFileDirHint,
        Msg::XferPanel,
        Msg::XferStop,
        Msg::XferRetry,
        Msg::XferClear,
        Msg::XferStopAll,
        Msg::XferQueued,
        Msg::XferActive,
        Msg::XferOffline,
        Msg::XferDone,
        Msg::XferNone,
        Msg::XferFailed,
        Msg::XferStopped,
        Msg::BadgeCached,
        Msg::BadgeRemote,
        Msg::NotifyFilesReady,
        Msg::NotifyFilesFetching,
        Msg::NotifyFilesFailed,
        Msg::TrayXfer,
        Msg::SyncRelayOff,
        Msg::StSyncLanOnly,
        Msg::SyncApprove,
        Msg::SyncApproveDesc,
        Msg::SyncApproveVerb,
        Msg::StSyncApproved,
        Msg::StSyncApproveNone,
        Msg::StSyncDevApproved,
        Msg::StSyncDevNeedsApproval,
        Msg::SetDockIconDesc,
        Msg::SearchHint,
        Msg::MainTitleSuffix,
        Msg::MainNoItems,
        Msg::MainNoMatch,
        Msg::PopupNoItems,
        Msg::StatusLine,
        Msg::StatusLineFiltered,
        Msg::TipPin,
        Msg::TipDelete,
        Msg::TipCopy,
        Msg::TipCopyPlain,
        Msg::TipAlwaysTop,
        Msg::TipSettings,
        Msg::StatusView,
        Msg::TipPreview,
        Msg::TipXfer,
        Msg::TipCaptureStop,
        Msg::TipCaptureResume,
        Msg::TipSyncRelay,
        Msg::TipSyncLocal,
        Msg::TipSyncOff,
        Msg::TipSyncDown,
        Msg::MenuCopy,
        Msg::MenuCopyPlain,
        Msg::MenuCopyObject,
        Msg::MenuCopyPath,
        Msg::MenuPin,
        Msg::MenuUnpin,
        Msg::MenuEdit,
        Msg::MenuDelete,
        Msg::MenuCopyImage,
        Msg::MenuOrigin,
        Msg::DedupLabel,
        Msg::HintStack,
        Msg::HintStack2,
        Msg::SetSyncHandle,
        Msg::SetSyncDeviceName,
        Msg::SetSyncDeviceNameDesc,
        Msg::SetSyncDevices,
        Msg::SetSyncDevicesDesc,
        Msg::StSyncDevMe,
        Msg::StSyncDevOnline,
        Msg::StSyncDevAgo,
        Msg::SetSyncHandleDesc,
        Msg::SetSyncPass,
        Msg::SetSyncPassDesc,
        Msg::SetSyncRelay,
        Msg::SyncRelayDefault,
        Msg::SetSyncPort,
        Msg::SetSyncPortDesc,
        Msg::SyncPort47300,
        Msg::SyncTest,
        Msg::SyncTestDesc,
        Msg::SyncTestVerb,
        Msg::StSyncTesting,
        Msg::StSyncTestOk,
        Msg::StSyncTestFail,
        Msg::StSyncFailWire,
        Msg::StSyncFailWireNone,
        Msg::StSyncFailRejected,
        Msg::StSyncFailPin,
        Msg::StSyncFailHandshake,
        Msg::StSyncFailIo,
        Msg::StSyncFailProtocol,
        Msg::StSyncFailIdentity,
        Msg::StSyncFailResolve,
        Msg::StSyncRetryIn,
        Msg::SyncServerInfo,
        Msg::SyncServerInfoDesc,
        Msg::StSyncServerLine,
        Msg::StSyncServerNone,
        Msg::SetLogView,
        Msg::SetLogViewDesc,
        Msg::SetLogViewVerb,
        Msg::LogFilterAll,
        Msg::LogFilterWarn,
        Msg::LogFilterError,
        Msg::LogBtnCopy,
        Msg::LogBtnClear,
        Msg::LogBtnClose,
        Msg::LogEmpty,
        Msg::LogCount,
        Msg::LogDropped,
        Msg::LogColSubject,
        Msg::LogColCause,
        Msg::LogColAction,
        Msg::LogCopied,
        Msg::DiagWhatSync,
        Msg::DiagActSyncUpdate,
        Msg::DiagActSyncPin,
        Msg::DiagActSyncAddr,
        Msg::DiagActSyncRetry,
        Msg::DiagWhatAutostart,
        Msg::DiagActAutostart,
        Msg::DiagWhatPublish,
        Msg::DiagActPublish,
        Msg::DiagWhatReload,
        Msg::DiagWhatStore,
        Msg::DiagActStore,
        Msg::DiagWhatInject,
        Msg::DiagActInject,
        Msg::DiagWhatFiles,
        Msg::DiagActFiles,
        Msg::StSyncPassSuggested,
        Msg::SyncDisconnect,
        Msg::SyncDisconnectDesc,
        Msg::SyncDisconnectVerb,
        Msg::StSyncDisconnected,
        Msg::SyncRefresh,
        Msg::SyncRefreshDesc,
        Msg::SyncRefreshVerb,
        Msg::StSyncRefreshing,
        Msg::StSyncNeedIdentity,
        Msg::StSyncNotConnected,
        Msg::SetSyncRelayDesc,
        Msg::EditorHint,
        Msg::HintFiles,
        Msg::HintRich,
        Msg::HintImage,
        Msg::HintDefault,
        Msg::HintPin,
        Msg::CtxSelectAll,
        Msg::CtxCopy,
        Msg::CtxCut,
        Msg::CtxPaste,
        Msg::WrapLabel,
        Msg::SetCloseToTray,
        Msg::SetCloseToTrayDesc,
        Msg::SetImagePreview,
        Msg::SetImagePreviewDesc,
        Msg::SetClearOnQuit,
        Msg::SetPasteAuto,
        Msg::SetPasteAutoDesc,
        Msg::SetPastePlainDefault,
        Msg::SetSearchMode,
        Msg::ValExact,
        Msg::ValFuzzy,
        Msg::ValRegex,
        Msg::SetSearchModeDesc,
        Msg::SetHangulCompose,
        Msg::SetSyncEnabledDesc,
        Msg::SetTrayRecent,
        Msg::SetTrayRecentDesc,
        Msg::SetAboutInfo,
        Msg::SetAboutInfoDesc,
        Msg::SetAboutCopy,
        Msg::SetAboutCopyDesc,
        Msg::SetAboutCopyVerb,
        Msg::AboutBuild,
        Msg::AboutExe,
        Msg::AboutSize,
        Msg::AboutHash,
        Msg::AboutHashPending,
        Msg::AboutOs,
        Msg::AboutData,
        Msg::SetDiagLog,
        Msg::SetDiagLogDesc,
        Msg::SetClearHistory,
        Msg::SetClearHistoryDesc,
        Msg::SetClearHistoryVerb,
        Msg::NoteClearArmed,
        Msg::NoteClearDone,
        Msg::ValLangEn,
        Msg::ValLangKo,
        Msg::ValLangZh,
        Msg::ValLangJa,
        Msg::CatNotify,
        Msg::SubNotifyToast,
        Msg::SubNotifyFlash,
        Msg::SubNotifyScroll,
        Msg::SetToastMs,
        Msg::SetToastMsDesc,
        Msg::SetToastAlpha,
        Msg::SetToastAlphaDesc,
        Msg::SetToastProgress,
        Msg::SetToastProgressDesc,
        Msg::SetToastPos,
        Msg::SetToastPosDesc,
        Msg::ValCornerBr,
        Msg::ValCornerBl,
        Msg::ValCornerTr,
        Msg::ValCornerTl,
        Msg::SetFlashHoldMs,
        Msg::SetFlashHoldMsDesc,
        Msg::SetFlashMs,
        Msg::SetFlashMsDesc,
        Msg::SetFlashShape,
        Msg::SetFlashShapeDesc,
        Msg::ValShapeRounded,
        Msg::ValShapeRect,
        Msg::ValShapeNone,
        Msg::SetScrollFast,
        Msg::SetScrollFastDesc,
        Msg::SetScrollFastSpeed,
        Msg::SetScrollFastSpeedDesc,
        Msg::ValSpeedSlow,
        Msg::ValSpeedNormal,
        Msg::ValSpeedFast,
        Msg::ValSpeedFaster,
        Msg::SetScrollFastHud,
        Msg::SetScrollFastHudDesc,
        Msg::SetScrollFastHudPos,
        Msg::SetScrollFastHudPosDesc,
        Msg::SetScrollFastHudFadeMs,
        Msg::SetScrollFastHudFadeMsDesc,
        Msg::SetScrollFastHudHoldMs,
        Msg::SetScrollFastHudHoldMsDesc,
        Msg::SetScrollFastWindowMs,
        Msg::SetScrollFastWindowMsDesc,
        Msg::ValToastMsRange,
        Msg::ValPctRange,
        Msg::ValFlashMsRange,
        Msg::ValScrollMsRange,
        Msg::ValTransparencyRange,
        Msg::ValGraceMsRange,
        Msg::PrefsChangedOnly,
        Msg::PrefsNoChanged,
        Msg::PrefsNoMatch,
        Msg::BtnEditJson,
        Msg::BtnImportSettings,
        Msg::BtnExportSettings,
        Msg::SetOpenSettingsFile,
        Msg::SetOpenSettingsFileDesc,
        Msg::ToastSettings,
        Msg::StJsonOpened,
        Msg::StJsonReloaded,
        Msg::StJsonError,
        Msg::StUnknownKeys,
        Msg::StInvalidKeys,
        Msg::StExported,
        Msg::StImported,
        Msg::StSettingRejected,
        Msg::PkFilterJson,
        Msg::PkMenuRename,
        Msg::PkErrRename,
        Msg::PkMenuDelete,
        Msg::PkErrDelete,
        Msg::PkPermDeleteAsk,
        Msg::PkMenuUndo,
        Msg::PkMenuRedo,
        Msg::PkErrUndo,
    ];

    #[test]
    fn code_roundtrip() {
        for l in Lang::ALL {
            assert_eq!(Lang::from_code(l.code()), Some(l));
        }
        assert_eq!(Lang::from_code("xx"), None);
    }

    /// 열 번호와 `ALL` 순서가 어긋나면 **엉뚱한 언어가 나온다**.
    #[test]
    fn column_matches_all_order() {
        for (i, l) in Lang::ALL.iter().enumerate() {
            assert_eq!(l.column(), i, "{l:?} 의 열 번호가 ALL 순서와 다르다");
        }
    }

    #[test]
    fn current_lang_follows_set() {
        for (l, expect) in [
            (Lang::Ko, "복사"),
            (Lang::Zh, "复制"),
            (Lang::Ja, "コピー"),
            (Lang::En, "Copy"),
        ] {
            set_lang(l);
            assert_eq!(current_lang(), l);
            assert_eq!(tr(current_lang(), Msg::ActionCopy), expect);
        }
        set_lang(Lang::En); // 다른 테스트에 영향 주지 않게 복구
    }

    /// ★ 카탈로그에 빈 칸이 없어야 한다 — 있으면 화면이 비거나 영어로 새어 나간다.
    #[test]
    fn catalog_has_no_empty_cell() {
        for m in ALL_MSG {
            let row = m.row();
            assert_eq!(row.len(), Lang::ALL.len(), "언어 수와 열 수가 다르다");
            for (i, cell) in row.iter().enumerate() {
                assert!(!cell.is_empty(), "{m:?} 의 {i}번 언어가 비어 있다");
            }
        }
    }
}
