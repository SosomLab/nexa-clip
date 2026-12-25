//! 메모리 이력 — ★ **잡은 것을 들고 있다가 승격·상한을 적용한다**(T-13).
//!
//! 시작 때 저장소(T-16 · [`from_items`](History::from_items))에서 복원되고, 변화는 셸이
//! id로 짝을 맞춰 이벤트로 흘려보낸다(이력 자체는 여전히 순수 메모리 — 디스크를 모른다):
//!
//! | 규칙 | 왜 |
//! |---|---|
//! | ★ **같은 내용 재복사 = 새 항목이 아니라 승격** | 목록이 같은 것으로 도배되면 이력이 아니다([docs/20 §3-2]) |
//! | 상한 초과 = 오래된 것부터 제거 | `store.max_items` — 무한히 크는 목록은 상주 예산의 적(DR-9) |
//! | ★ 연속 장면([`coalesces`])은 **교체** | 탐색기 재게시·플러시 중간이 항목을 불리면 안 된다(D-80) |
//!
//! 내용 동일성은 **정렬된 (표현 이름, 바이트) 전체**다 — 미리보기 문자열 비교는
//! 다른 내용을 같다고 오판한다(같은 첫 줄, 다른 본문). 매번 전량 비교하면 이미지에서
//! 비싸므로 **FNV-1a 지문으로 거르고 바이트로 확정**한다.

use crate::capture::coalesces_parts;
use crate::{ClipKind, ClipSnapshot, RawRep};
use std::collections::VecDeque;

/// 이력 항목 — 표현 원본을 통째로 든다(재적재가 존재 이유다).
/// ★ 섬네일 blob 참조(09-04 · 30 §5 A) — (blob id, PNG 길이, 폭, 높이). 인덱스엔 이것만 남고 화소는 blob에.
pub type ThumbRef = ([u8; 32], u64, u32, u32);

/// ★ 축출 사유별 건수(T-61 · 10-04) — 이력이 **왜** 줄었는지 로그에 남기기 위한 값.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct EvictCounts {
    /// 개수 상한(`store.max_items`) 초과.
    pub cap: u32,
    /// 총용량 예산(`store.max_total_mb`) 초과.
    pub bytes: u32,
    /// 보관 기한(`store.max_age_days`) 경과.
    pub age: u32,
    /// 총용량 예산으로 걷어낸 바이트 합.
    pub freed_bytes: u64,
}

impl EvictCounts {
    /// 걷어낸 항목 수 합.
    #[must_use]
    pub fn total(&self) -> u32 {
        self.cap + self.bytes + self.age
    }
}

#[derive(Clone, Debug)]
pub struct HistoryItem {
    /// ★ 항목 id — 셸이 영속(T-16)과 짝을 맞추는 열쇠. `push`가 단조 증가로 부여하고,
    ///   복원([`History::from_items`])된 항목은 저장돼 있던 값을 그대로 쓴다.
    pub id: u64,
    /// ★ 핀(T-18b0 기초) — 상한 축출에서 지켜진다. UI는 후속.
    pub pinned: bool,
    /// 종류.
    pub kind: ClipKind,
    /// 목록·메뉴에 보일 한 줄(호출자가 만든다 — 이력은 미리보기 정책을 모른다).
    pub label: String,
    /// 표현 원본 — ★ **재적재 때 전부 되돌린다**(P-2 · 원본 붙여넣기).
    pub reps: Vec<RawRep>,
    /// 출처 앱.
    pub source_app: Option<String>,
    /// 복사된 횟수(승격마다 +1).
    pub copies: u32,
    /// ★ 목록용 썸네일(w, h, RGBA) — 호출자가 만든다(이력은 디코더를 모른다).
    ///   `None` = 이미지 아님·미리보기 꺼짐·디코드 실패(목록은 글리프 폴백).
    pub thumb: Option<(u32, u32, Vec<u8>)>,
    /// ★ 섬네일 PNG blob 참조(09-04) — 있으면 `thumb`(RGBA)는 내려도 된다(캐시가 다시 디코드).
    pub thumb_ref: Option<ThumbRef>,
    /// ★ 미적재 blob 참조(09-03 지연 로드 — `(reps 인덱스, blob id, 길이)`).
    /// 비어 있으면 본문까지 적재된 항목. 셸이 접근 시 채운다.
    pub blob_refs: Vec<(u32, [u8; 32], u64)>,
    /// ★ 생성 시각(epoch ms) — 보관 기간 정책(T-13)의 근거. 구본 복원은 0(= 기간 면제 —
    ///   모르는 나이로 지우지 않는다 · fail-soft).
    pub created_ms: u64,
    /// 표현 바이트 합계 캠시 — 총용량 예산(500MB 기본) 판정이 매번 재지 않게.
    bytes: u64,
    /// 내용 지문(빠른 동일성 후보 판정).
    fingerprint: u64,
    /// ★ 이 항목에 **새 캡처 장면이 마지막으로 들어온 시각**(epoch ms · 12-22) — 새 항목·장면 교체 때만 찍는다.
    /// 0 = 확정된 내용(저장소 복원 · 승격 · 편집) → 이름만 늘어난 다음 캡처가 덮지 못한다([`SCENE_WINDOW_MS`]).
    /// 영속하지 않는다(재시작 뒤의 캡처는 어떤 항목의 다음 장면도 아니다).
    scene_ms: u64,
}

/// 벽시계 epoch ms — 보관 기간 판정은 달력 시간이 맞다(단조 시계 아님).
fn epoch_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn reps_bytes(reps: &[RawRep]) -> u64 {
    reps.iter().map(|r| r.data.len() as u64).sum()
}

use crate::capture::is_volatile_format;

impl HistoryItem {
    /// 저장소에서 복원할 때의 생성자 — 지문은 여기서 재계산한다(디스크의 지문을 믿지 않는다).
    #[must_use]
    #[allow(clippy::too_many_arguments)] // 영속 형상 1:1 — 묶으면 오히려 한 겹 더 생긴다
    pub fn restored(
        id: u64,
        kind: ClipKind,
        label: String,
        reps: Vec<RawRep>,
        source_app: Option<String>,
        copies: u32,
        pinned: bool,
        thumb: Option<(u32, u32, Vec<u8>)>,
        thumb_ref: Option<ThumbRef>,
        created_ms: u64,
        blob_refs: Vec<(u32, [u8; 32], u64)>,
    ) -> Self {
        let fingerprint = fingerprint(&reps);
        // ★ 예산 회계는 미적재 본문 길이까지(09-03) — RAM이 아니라 보관량 기준.
        let bytes = reps_bytes(&reps) + blob_refs.iter().map(|(_, _, l)| *l).sum::<u64>();
        Self {
            id,
            pinned,
            kind,
            label,
            reps,
            source_app,
            copies,
            thumb,
            thumb_ref,
            created_ms,
            bytes,
            fingerprint,
            blob_refs,
            scene_ms: 0,
        }
    }

    /// 본문까지 적재됐는가 — 미적재면 붙여넣기/디코드 전에 셸이 채워야 한다.
    /// ★ 09-04(30 §3): 참조는 적재 뒤에도 남는다(다시 내릴 수 있게) — "적재됨" = 참조가 가리키는 표현이 다 차 있다.
    #[must_use]
    pub fn is_loaded(&self) -> bool {
        self.blob_refs.iter().all(|(ri, _, len)| {
            self.reps
                .get(*ri as usize)
                .is_some_and(|r| r.data.len() as u64 == *len)
        })
    }

    /// ★ 냉 본문 내리기(09-04 · 30 §3 · DR-42): blob 참조가 있는 **비텍스트** 표현의 바이트를 비운다 —
    /// 텍스트·HTML·RTF는 목록·미리보기 렌더가 쓰므로 남긴다(작다). 돌려주는 값 = 해제한 바이트.
    /// 참조가 없는(인라인 · 16KB 미만) 표현은 내릴 수 없다(다시 읽을 곳이 없다).
    /// ★ T-81 ④(11-04 · D-33 표현별 차등 수명 1차): 텍스트류라도 [`TEXT_COLD_MIN`] 이상이면 내린다 — Office 한 번 복사의
    /// HTML/RTF가 수십 MB라 "텍스트류는 작다"는 전제가 깨진 것이 설치본 Peak 336MB의 네 번째 원인. 기동 복원은 어차피
    /// 16KB 이상 모든 표현을 미적재로 시작하므로(셸 지연 로드 · 색인은 배경 스레드) 앱은 그 상태를 이미 감당한다 —
    /// 이 변경은 큰 텍스트류에 한해 그 상태를 GC 때 재현하는 것이다. 작은 텍스트(라벨·평문·보통 HTML)는 종전대로 남는다.
    pub fn unload_cold(&mut self) -> u64 {
        let mut freed = 0u64;
        for (ri, _, _) in &self.blob_refs {
            if let Some(r) = self.reps.get_mut(*ri as usize) {
                if r.data.is_empty()
                    || (is_text_like(&r.format) && (r.data.len() as u64) < TEXT_COLD_MIN)
                {
                    continue;
                }
                freed += r.data.len() as u64;
                r.data = Vec::new();
            }
        }
        freed
    }

    /// 섬네일 치수 — RGBA가 있든 참조만 있든(행 높이 계산은 화소 없이도 된다).
    #[must_use]
    pub fn thumb_dims(&self) -> Option<(u32, u32)> {
        self.thumb
            .as_ref()
            .map(|(w, h, _)| (*w, *h))
            .or_else(|| self.thumb_ref.map(|(_, _, w, h)| (w, h)))
    }

    /// ★ 섬네일 RGBA 내리기(09-04 · 30 §2 T) — PNG 참조가 있을 때만(다시 디코드할 수 있다). 반환 = 해제 바이트.
    pub fn unload_thumb(&mut self) -> u64 {
        if self.thumb_ref.is_none() {
            return 0;
        }
        let freed = self.thumb.as_ref().map_or(0, |(_, _, b)| b.len() as u64);
        self.thumb = None;
        freed
    }

    /// 지금 RAM에 있는 바이트(표현 + 섬네일) — 30 §3 예산 회계.
    #[must_use]
    pub fn resident_bytes(&self) -> u64 {
        reps_bytes(&self.reps) + self.thumb.as_ref().map_or(0, |(_, _, b)| b.len() as u64)
    }
}

/// ★ 텍스트류 표현을 GC가 내리기 시작하는 크기(T-81 ④ · 11-04 · D-33 1차). 이보다 작은 텍스트·HTML·RTF는 목록·Rich 보기가
/// 바로 읽으므로 상주시킨다. 이 이상(Office HTML · 거대 RTF)은 blob 참조가 있으면 내리고 붙여넣기·미리보기 전에 셸이 다시
/// 읽는다(`ensure_loaded` · 수 ms). 이미 그린 Rich 행은 메인창 `rich_cache`(파싱 결과)가 들고 있어 화면이 바뀌지 않는다.
/// 수치는 초안(D-34 실측 뒤 조정) — 설정 키로 노출하지 않는다(DR-41 최소 처리 · 사용자가 고를 이유가 없는 내부 임계).
pub const TEXT_COLD_MIN: u64 = 1 << 20;

/// 목록·미리보기 렌더가 직접 읽는 표현(작다) — [`TEXT_COLD_MIN`] 미만이면 내리지 않는다.
fn is_text_like(fmt: &str) -> bool {
    crate::capture::is_html_format(fmt)
        || crate::capture::is_rtf_format(fmt)
        || crate::capture::plain_rank(fmt).is_some()
}

/// ★ 다음 장면 시간 창(ms · 12-22) — 맨 앞 항목에 새 캡처 장면이 들어온 뒤 이 안에 온, **표현 이름만 늘어난**
/// 같은 앱의 캡처만 그 항목의 다음 장면(플러시 중간 → 완본)으로 본다. `coalesces`의 계약("시간 창은 호출자가
/// 잰다")을 이력도 지킨다 — `watch` 명령은 500ms로 재고 있었고 상주 셸의 이력에는 창이 없었다. 큰 그림의
/// 지연 읽기·캡처 대기 줄을 감안해 넉넉히 잡는다(사람이 같은 앱에서 서로 다른 것을 이 안에 두 번 복사하는
/// 경우는 종전 D-80의 절충 그대로다).
pub const SCENE_WINDOW_MS: u64 = 2_000;

/// [`History::push`]의 결과 — 호출자가 화면 갱신 여부를 판단한다.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pushed {
    /// 새 항목이 맨 위에 들어갔다.
    New,
    /// ★ 같은 내용이 이미 있어 **맨 위로 승격**됐다(`copies` +1).
    Promoted,
    /// ★ 맨 위 항목의 **다음 장면**이라 교체됐다(재게시·플러시 완본 — D-80).
    Replaced,
}

/// 세션 이력 — 최신이 앞(인덱스 0).
#[derive(Debug)]
pub struct History {
    items: VecDeque<HistoryItem>,
    cap: usize,
    /// ★ 재적재 직후 기대하는 **에코**의 원본 지문(08-30 Linux 실기 "같은 항목이 둘").
    /// 플랫폼이 표현을 **일부만** 게시하면(Linux 1단 = 한 표현 · ⇧Enter 평문) 되돌아온
    /// 스냅숏이 원본과 동일하지 않아 새 항목이 된다 — 다음 캡처가 그 원본의 **부분집합**이면
    /// 원본을 승격시키고 새로 넣지 않는다. 한 번 쓰고 비운다.
    pending_echo: Option<u64>,
    /// 다음에 부여할 항목 id(단조 증가 — 복원 시 최댓값+1로 이어진다).
    next_id: u64,
    /// ★ 상한 축출로 빠진 항목 id — 셸이 [`Self::drain_evicted`]로 가져가 저장소에 반영한다.
    evicted: Vec<u64>,
    /// ★ 축출 사유별 건수(T-61) — 셸이 [`Self::take_evict_counts`]로 가져가 로그에 남긴다.
    evict_counts: EvictCounts,
    /// 총용량 예산(바이트 · 0 = 무제한) — 기본 500MB(사용자 확정 09-01).
    max_bytes: u64,
    /// 보관 기간(ms · 0 = 무제한 — 기본값 · 사용자 확정 09-01).
    max_age_ms: u64,
}

/// 정렬된 (이름, 바이트) 위의 FNV-1a 64 — 암호학적일 필요가 없다(후보 거르기 전용,
/// 확정은 바이트 비교).
/// ★ OS가 **합성**하는 표현(09-04) — Windows는 `CF_UNICODETEXT` 하나를 게시해도 `CF_TEXT`·`CF_OEMTEXT`·
/// `CF_LOCALE`를 함께 읽어 준다(DIB → `CF_DIBV5`·`CF_BITMAP`도). 동일성·부분집합·지문에서 빼야
/// "원격에서 받아 게시한 것"과 "감시가 다시 읽은 것"이 같은 내용으로 판정된다.
fn is_synthesized_format(fmt: &str) -> bool {
    matches!(
        fmt,
        "CF_TEXT" | "CF_OEMTEXT" | "CF_LOCALE" | "CF_DIBV5" | "CF_BITMAP" | "CF_METAFILEPICT"
    )
}

/// 동일성 판정에서 빼는 표현(휘발 + 합성).
fn ignored_format(fmt: &str) -> bool {
    is_volatile_format(fmt) || is_synthesized_format(fmt)
}

/// ★ 평문 표현 이름 정규화(T-71 · 10-10) — Linux 감시는 되읽은 글을 `text/plain`으로 보고하는데
/// 우리가 합성하는 평문(원격 수신·경로만·편집 — `plain_text_reps`)은 `text/plain;charset=utf-8`로
/// 들어온다. 이름을 정확 일치로 비교하면 **같은 바이트의 같은 글**이 에코·부분집합으로 안 잡혀
/// (가상 머신 다리가 우리 게시를 되쓴 뒤) 새 항목이 됐다. 동일성·부분집합·지문은 이 이름으로 잰다.
fn canon_format(fmt: &str) -> &str {
    match fmt {
        "text/plain;charset=utf-8" => "text/plain",
        other => other,
    }
}

/// ★ 원격 수신 출처(09-04) — `⇄ `로 시작하는 출처 = 다른 기기가 보낸 항목. 같은 내용이라도
/// **보낸 기기별로 별도 항목**(사용자 "송신 Peer별로 표시"). 로컬(None·앱명)끼리는 종전대로 한 항목.
fn remote_origin(src: Option<&str>) -> Option<&str> {
    src.filter(|s| s.starts_with("⇄ "))
}

fn fingerprint(reps: &[RawRep]) -> u64 {
    let mut sorted: Vec<(&str, &[u8])> = reps
        .iter()
        .filter(|r| !ignored_format(&r.format))
        .map(|r| (canon_format(&r.format), r.data.as_slice()))
        .collect();
    sorted.sort();
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    // ★ 8바이트씩 먹는다(12-26) — 종전에는 바이트마다 곱셈 한 번이라 24MB 그림 한 장에 약 90ms였고
    //   (mac 실측 · 릴리스 · 약 265MB/초), 캡처 한 건에 두 번(맨 앞 반복 판정 · 이력 넣기) 화면 스레드에서 돌았다.
    //   이 값은 메모리 안에서만 쓴다(저장·전송하지 않는다 · 같은 내용 판정은 바이트 비교로 확정한다).
    const M: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut eat = |b: &[u8]| {
        let mut words = b.chunks_exact(8);
        for w in &mut words {
            let v = u64::from_le_bytes([w[0], w[1], w[2], w[3], w[4], w[5], w[6], w[7]]);
            h = (h ^ v).wrapping_mul(M);
            h ^= h >> 32;
        }
        for &x in words.remainder() {
            h = (h ^ u64::from(x)).wrapping_mul(M);
            h ^= h >> 32;
        }
        // 필드 경계와 길이 — "ab"+"c"와 "a"+"bc"를 구분한다.
        h = (h ^ (b.len() as u64) ^ 0xff00_0000_0000_0000).wrapping_mul(M);
        h ^= h >> 32;
    };
    for (f, d) in sorted {
        eat(f.as_bytes());
        eat(d);
    }
    h
}

/// `sub`의 표현 전부가 `sup`에 같은 이름·같은 바이트로 있는가(에코 판정 — 게시한 것만 돌아온다).
/// 이름은 [`canon_format`]으로 잰다(평문 별칭 — T-71).
fn is_subset(sub: &[RawRep], sup: &[RawRep]) -> bool {
    let core: Vec<&RawRep> = sub.iter().filter(|r| !ignored_format(&r.format)).collect();
    !core.is_empty()
        && core.iter().all(|r| {
            sup.iter()
                .any(|s| canon_format(&s.format) == canon_format(&r.format) && s.data == r.data)
        })
}

/// ★ 이 캡처가 맨 앞 항목의 **다음 장면**인가(12-22) — 그렇다면 항목을 그 내용으로 교체한다(D-80).
///
/// 내용 판정([`coalesces_parts`])은 표현 **이름**만 본다(이름 집합이 같으면 바이트까지 · 늘었으면 이름만) —
/// 시간 창은 호출자 몫인데 이력은 재지 않았다. 그래서 맨 앞 항목이 아무리 오래됐어도, 같은 앱에서 온
/// **전혀 다른 내용**이 표현 이름만 더 많으면(평문 → 평문 + HTML) 그 항목을 덮었다. 교체는 id·고정을
/// 물려받으므로 **고정해 둔 글의 내용이 통째로 바뀌었다**(사용자 신고 · 붙여넣기로 고정 항목이 맨 앞에
/// 올라온 뒤 같은 앱에서 서식 있는 것을 복사).
///
/// | 경우 | 판정 |
/// |---|---|
/// | 앞 장면의 표현이 **같은 바이트로 전부** 실려 왔다(동일 재게시 · 같은 복사의 완본) | 교체 — 잃는 것이 없다 |
/// | 앞 장면의 내용을 **비운 채** 왔다(지연 제공 표현을 못 읽은 장면) | 교체 안 함 |
/// | 이름만 늘었다 · 고정 항목 | 교체 안 함 — 고정은 사용자가 지키라고 한 내용이다 |
/// | 이름만 늘었다 · 새 캡처 장면이 [`SCENE_WINDOW_MS`] 안에 들어온 항목 | 교체(플러시 중간 → 완본) |
/// | 이름만 늘었다 · 그 밖(복원 · 승격 · 편집 · 창 밖) | 교체 안 함 |
fn is_next_scene(front: &HistoryItem, snap: &ClipSnapshot, now_ms: u64) -> bool {
    if !coalesces_parts(
        front.source_app.as_deref(),
        &front.reps,
        snap.source_app.as_deref(),
        &snap.reps,
    ) {
        return false;
    }
    let core = || front.reps.iter().filter(|r| !is_volatile_format(&r.format));
    // 같은 이름의 표현이 다음 장면에 `pred`를 만족하며 있는가.
    let has = |f: &RawRep, pred: &dyn Fn(&RawRep) -> bool| {
        snap.reps.iter().any(|r| r.format == f.format && pred(r))
    };
    // 본문이 내려간 항목(냉 본문 GC · 지연 로드 전)은 바이트를 모른다 — "그대로 실려 왔다"고 말할 수 없다.
    if front.is_loaded() && core().all(|f| has(f, &|r| r.data == f.data)) {
        return true;
    }
    let hollowed = core().any(|f| !f.data.is_empty() && has(f, &|r| r.data.is_empty()));
    !hollowed
        && !front.pinned
        && front.scene_ms != 0
        && now_ms.saturating_sub(front.scene_ms) <= SCENE_WINDOW_MS
}

fn same_content(a: &[RawRep], b: &[RawRep]) -> bool {
    // 휘발 표현을 뻐고 비교 — 개수도 같은 기준으로 재다.
    // ★ 빌려서 비교한다(12-12) — 종전에는 양쪽 표현 바이트를 통째로 복제해 정렬했다(이미지 재캡처마다 수십 MB ×2).
    fn sorted(s: &[RawRep]) -> Vec<(&str, &[u8])> {
        let mut v: Vec<_> = s
            .iter()
            .filter(|r| !ignored_format(&r.format))
            .map(|r| (canon_format(&r.format), r.data.as_slice()))
            .collect();
        v.sort();
        v
    }
    sorted(a) == sorted(b)
}

impl History {
    /// 상한은 1 이상으로 강제한다(0이면 이력이라는 개념 자체가 사라진다).
    #[must_use]
    pub fn new(cap: usize) -> Self {
        Self {
            items: VecDeque::new(),
            cap: cap.max(1),
            pending_echo: None,
            next_id: 1,
            evicted: Vec::new(),
            evict_counts: EvictCounts::default(),
            max_bytes: 0,
            max_age_ms: 0,
        }
    }

    /// ★ 저장소에서 복원 — `items`는 최신이 앞. id 부여는 저장된 최댓값 다음부터 잇는다.
    #[must_use]
    pub fn from_items(cap: usize, items: Vec<HistoryItem>) -> Self {
        let next_id = items.iter().map(|i| i.id).max().unwrap_or(0) + 1;
        let mut h = Self {
            items: items.into(),
            cap: cap.max(1),
            pending_echo: None,
            next_id,
            evicted: Vec::new(),
            evict_counts: EvictCounts::default(),
            max_bytes: 0,
            max_age_ms: 0,
        };
        h.evict_over_cap();
        h
    }

    /// 상한 초과분을 **오래된 비고정부터** 걷어낸다 — 핀은 지켜진다(설정 문구의 계약).
    /// 걷힌 id는 [`Self::drain_evicted`]가 가져갈 때까지 쌓인다.
    fn evict_over_cap(&mut self) {
        while self.items.len() > self.cap {
            let Some(i) = self.items.iter().rposition(|it| !it.pinned) else {
                break; // 전부 핀 — 상한보다 핀이 우선이다(지우면 계약 위반)
            };
            if let Some(it) = self.items.remove(i) {
                self.evicted.push(it.id);
                self.evict_counts.cap += 1;
            }
        }
    }

    /// 상한 축출로 빠진 항목 id를 가져간다(한 번 주면 비운다).
    pub fn drain_evicted(&mut self) -> Vec<u64> {
        std::mem::take(&mut self.evicted)
    }

    /// ★ 축출 사유별 건수를 가져간다(한 번 주면 비운다 · T-61) — 조용히 지우지 않기 위한 로그 재료(DR-31).
    pub fn take_evict_counts(&mut self) -> EvictCounts {
        std::mem::take(&mut self.evict_counts)
    }

    /// ★ RAM 상주 바이트 합(09-04 · 30 §3) — O(n) 길이 합산(수백 항목 · μs).
    #[must_use]
    pub fn resident_bytes(&self) -> u64 {
        self.items.iter().map(HistoryItem::resident_bytes).sum()
    }

    /// ★ 메모리 GC(09-04 · DR-42): 고정 제외 · `keep`(미리보기 중) 제외 전 항목의 냉 본문을 내린다. 반환 = 해제 바이트.
    pub fn unload_cold_except(&mut self, keep: Option<u64>) -> u64 {
        self.items
            .iter_mut()
            .filter(|it| !it.pinned && Some(it.id) != keep)
            .map(HistoryItem::unload_cold)
            .sum()
    }

    /// id로 찾기(S2 메인창 — 필터된 뷰가 인덱스 대신 id로 말한다).
    #[must_use]
    /// id로 가변 참조 — ★ 지연 로드가 본문을 채울 때(09-03).
    pub fn get_by_id_mut(&mut self, id: u64) -> Option<&mut HistoryItem> {
        self.items.iter_mut().find(|it| it.id == id)
    }

    pub fn get_by_id(&self, id: u64) -> Option<&HistoryItem> {
        self.items.iter().find(|it| it.id == id)
    }

    /// ★ 편집 저장(S4 평문화 · 09-01 확정) — 내용을 평문 표현으로 교체한다.
    /// id·핀·copies·created는 유지(같은 항목의 새 내용) · 썸네일은 버린다(평문이니까).
    pub fn replace_content(
        &mut self,
        id: u64,
        kind: ClipKind,
        label: String,
        reps: Vec<RawRep>,
    ) -> bool {
        match self.items.iter_mut().find(|it| it.id == id) {
            Some(it) => {
                it.fingerprint = fingerprint(&reps);
                it.bytes = reps_bytes(&reps);
                it.reps = reps;
                it.blob_refs.clear(); // 새 내용으로 대체 — 옛 참조는 무의미.
                it.kind = kind;
                it.label = label;
                it.thumb = None;
                it.thumb_ref = None;
                it.scene_ms = 0; // 편집 저장 = 확정된 내용.
                true
            }
            None => false,
        }
    }

    /// ★ 항목 삭제(S2 메인창 — T-18b0). 있었으면 `true`(저장소 동기화는 호출자 몫).
    pub fn remove(&mut self, id: u64) -> bool {
        match self.items.iter().position(|it| it.id == id) {
            Some(i) => {
                self.items.remove(i);
                true
            }
            None => false,
        }
    }

    /// ★ 일괄 삭제(09-04 사용자 — 설정 고급 "기록 모두 삭제"): **고정 제외** 전부 지우고 지운 id를 돌려준다
    /// (저장소 동기화는 호출자 몫 — `remove`와 같은 규약).
    pub fn remove_unpinned(&mut self) -> Vec<u64> {
        let gone: Vec<u64> = self
            .items
            .iter()
            .filter(|it| !it.pinned)
            .map(|it| it.id)
            .collect();
        self.items.retain(|it| it.pinned);
        gone
    }

    /// ★ 핀 토글(T-18b0 기초) — 축출에서 지켜진다. 있는 id면 `true`.
    pub fn set_pinned(&mut self, id: u64, pinned: bool) -> bool {
        match self.items.iter_mut().find(|it| it.id == id) {
            Some(it) => {
                it.pinned = pinned;
                true
            }
            None => false,
        }
    }

    /// ★ 항목을 **맨 위로 승격**(`copies` +1) — 캡처가 이 항목의 에코라고 호출자가 **이미 판정**했을 때
    /// (09-12 · 원격 파일 약속을 캐시에서 게시한 뒤 감시가 되읽은 `CF_HDROP` — 표현이 달라 지문·부분집합
    /// 규칙으로는 못 알아본다). 없으면 `false`.
    pub fn promote(&mut self, id: u64) -> bool {
        let Some(i) = self.items.iter().position(|it| it.id == id) else {
            return false;
        };
        let mut it = self.items.remove(i).unwrap_or_else(|| unreachable!());
        it.copies += 1;
        it.scene_ms = 0; // 승격 = 확정된 내용.
        self.items.push_front(it);
        true
    }

    /// ★ 이 캡처가 **맨 앞 항목과 완전히 같은 내용**인가(12-12) — 클립보드 번호만 오른 재캡처를
    /// 셸이 아무 일 없이 흘려보내기 위한 판정이다. 출처 축(로컬/원격 기기)이 같아야 하고, 지문이 같고,
    /// 본문이 적재돼 있으면 바이트까지 확인한다. 본문이 내려간 항목(냉 본문 GC 뒤)은 지문 + 총 길이로
    /// 판정한다 — 내려간 본문을 디스크에서 올려 비교하는 것은 폭주 때 그 자체가 부하다.
    /// 재적재 에코를 기다리는 중([`History::expect_echo`])이면 그 길이 판정하도록 `false`.
    #[must_use]
    pub fn is_front_repeat(&self, reps: &[RawRep], source_app: Option<&str>) -> bool {
        if self.pending_echo.is_some() {
            return false;
        }
        let Some(front) = self.items.front() else {
            return false;
        };
        if remote_origin(front.source_app.as_deref()) != remote_origin(source_app)
            || front.fingerprint != fingerprint(reps)
        {
            return false;
        }
        if front.is_loaded() {
            same_content(&front.reps, reps)
        } else {
            front.bytes == reps_bytes(reps)
        }
    }

    /// 재적재 직후 호출 — 다음 캡처가 이 항목의 부분집합이면 새 항목이 아니라 **이 항목의
    /// 승격**으로 처리한다(`i` = 현재 인덱스 · 지문으로 기억하므로 순서가 바뀌어도 맞는다).
    pub fn expect_echo(&mut self, i: usize) {
        self.pending_echo = self.items.get(i).map(|it| it.fingerprint);
    }

    /// 재적재 에코를 기다리는 중인가([`Self::expect_echo`] 뒤 · 다음 캡처가 올 때까지).
    #[must_use]
    pub fn echo_pending(&self) -> bool {
        self.pending_echo.is_some()
    }

    /// 상한 변경(설정 즉시 적용) — 넘치는 꼬리는 지금 잘린다(핀 제외).
    pub fn set_cap(&mut self, cap: usize) {
        self.cap = cap.max(1);
        self.evict_over_cap();
    }

    /// ★ 보관 예산(T-13 · 사용자 확정 09-01: 기본 기간 무제한 + 500MB) —
    /// 총용량 초과·기한 경과분을 **오래된 비고정부터** 걷어낸다(핀 면제 · 구본 created 0 = 기간 면제).
    pub fn set_budget(&mut self, max_bytes: u64, max_age_ms: u64, now_ms: u64) {
        self.max_bytes = max_bytes;
        self.max_age_ms = max_age_ms;
        self.evict_over_budget(now_ms);
    }

    fn evict_over_budget(&mut self, now_ms: u64) {
        // 기간 — 뒤(오래된 쪽)에서부터 기한 경과를 걷는다.
        if self.max_age_ms > 0 {
            while let Some(i) = self
                .items
                .iter()
                .rposition(|it| !it.pinned && it.created_ms > 0)
            {
                if now_ms.saturating_sub(self.items[i].created_ms) <= self.max_age_ms {
                    break; // 가장 오래된 것이 기한 안 = 나머지도 안
                }
                if let Some(it) = self.items.remove(i) {
                    self.evicted.push(it.id);
                    self.evict_counts.age += 1;
                }
            }
        }
        // 총용량 — 핀 포함 합계가 예산을 넘으면 오래된 비고정부터.
        if self.max_bytes > 0 {
            let mut total: u64 = self.items.iter().map(|it| it.bytes).sum();
            while total > self.max_bytes {
                let Some(i) = self.items.iter().rposition(|it| !it.pinned) else {
                    break; // 전부 핀 — 예산보다 핀이 우선
                };
                if let Some(it) = self.items.remove(i) {
                    total -= it.bytes;
                    self.evicted.push(it.id);
                    self.evict_counts.bytes += 1;
                    self.evict_counts.freed_bytes += it.bytes;
                }
            }
        }
    }

    /// 스냅숏 하나를 이력에 반영한다(참조 · **표현을 복제**한다). 셸의 실제 경로는 [`Self::push_owned`] —
    /// 여기는 시험·소량용으로 남긴다(T-81 · 10-17).
    pub fn push(
        &mut self,
        snap: &ClipSnapshot,
        kind: ClipKind,
        label: String,
        thumb: Option<(u32, u32, Vec<u8>)>,
    ) -> Pushed {
        self.push_owned(snap.clone(), kind, label, thumb)
    }

    /// 스냅숏 하나를 이력에 반영한다 — **소유권째** 받아 표현 바이트를 옮긴다(복제 0 · T-81: Office 한 번 복사가
    /// 수십 MB라 복제 한 번이 곧 피크 메모리다). 내용 없음 걸러내기(민감·제외 앱 포함)와 썸네일 생성은
    /// **호출자 몫**이다 — 이력은 정책도 디코더도 모른다.
    pub fn push_owned(
        &mut self,
        snap: ClipSnapshot,
        kind: ClipKind,
        label: String,
        thumb: Option<(u32, u32, Vec<u8>)>,
    ) -> Pushed {
        self.push_owned_at(snap, kind, label, thumb, epoch_ms())
    }

    /// [`Self::push_owned`]의 시각 주입형(`now_ms` = epoch ms) — 다음 장면 시간 창([`SCENE_WINDOW_MS`]) 시험용.
    pub fn push_owned_at(
        &mut self,
        snap: ClipSnapshot,
        kind: ClipKind,
        label: String,
        thumb: Option<(u32, u32, Vec<u8>)>,
        now_ms: u64,
    ) -> Pushed {
        // ⓪ 맨 앞 항목을 고른 게시의 되읽기(12-26) — 내용이 그대로면 **아무것도 갈지 않는다**.
        //   종전에는 아래 ①이 "같은 바이트의 다음 장면"으로 보고 항목을 통째로 갈았다(Replaced) — 셸이 그때마다
        //   본문을 다시 해시·봉인해 저장했다. 가장 최근 항목을 골라 붙여넣는 것이 가장 흔한 붙여넣기인데,
        //   큰 항목이면 그 저장이 화면 스레드를 멈췄다(mac 실측 · 24MB 한 건 275ms). 기대한 에코가 맨 앞
        //   항목의 것이고 바이트까지 같을 때만 — 남의 재게시(다음 장면 판정)는 건드리지 않는다.
        if let Some(front) = self.items.front_mut() {
            if self.pending_echo == Some(front.fingerprint)
                // 에코는 우리 게시의 되읽기다 — 로컬 캡처로만 온다. 다른 기기가 보낸 같은 내용은 그 기기의
                //   항목이다. (받은 항목을 고른 게시의 에코도 로컬로 오므로 "두 출처가 같은가"로 보면 안 된다.)
                && remote_origin(snap.source_app.as_deref()).is_none()
                && front.is_loaded()
                && same_content(&front.reps, &snap.reps)
            {
                self.pending_echo = None;
                front.copies += 1;
                front.scene_ms = 0; // 승격 = 확정된 내용(①b와 같다).
                                    // 섬네일이 없던 항목이면 채운다(있으면 그대로 — 같은 내용의 같은 그림이다).
                if thumb.is_some() && front.thumb.is_none() && front.thumb_ref.is_none() {
                    front.thumb = thumb;
                }
                return Pushed::Promoted;
            }
        }
        // ① 맨 위의 다음 장면인가(재게시 · 부분→완본) — 교체.
        if let Some(front) = self.items.front() {
            if is_next_scene(front, &snap, now_ms) {
                // ★ 교체는 같은 항목의 다음 장면 — id·핀을 지킨다(저장소도 같은 id로 덮는다).
                let (id, pinned, copies, created_ms) =
                    (front.id, front.pinned, front.copies, front.created_ms);
                self.items[0] = HistoryItem {
                    id,
                    pinned,
                    kind,
                    label,
                    fingerprint: fingerprint(&snap.reps),
                    bytes: reps_bytes(&snap.reps),
                    reps: snap.reps,
                    source_app: snap.source_app,
                    copies,
                    thumb,
                    thumb_ref: None,
                    created_ms,
                    blob_refs: Vec::new(), // 신선 캡처 = 전부 적재.
                    scene_ms: now_ms,
                };
                return Pushed::Replaced;
            }
        }
        // ①b 재적재 에코(부분 게시) — 기대한 원본의 부분집합이면 원본 승격(한 번만).
        //   ★ 수신 항목은 에코가 아니다(12-26) — 기대를 꺼내지 않고 넘긴다. 종전에는 에코를 기다리는 사이 다른
        //   기기가 같은 내용을 보내면 그것이 로컬 항목의 승격으로 끝났고(기기별 항목이 안 생김), 기대도 소비돼
        //   곧이어 온 진짜 에코가 에코로 판정되지 않았다.
        let echo = if remote_origin(snap.source_app.as_deref()).is_none() {
            self.pending_echo.take()
        } else {
            None
        };
        if let Some(src) = echo {
            if let Some(i) = self
                .items
                .iter()
                .position(|it| it.fingerprint == src && is_subset(&snap.reps, &it.reps))
            {
                let mut it = self.items.remove(i).unwrap_or_else(|| unreachable!());
                it.copies += 1;
                it.scene_ms = 0; // 승격 = 확정된 내용(다음 장면 창을 닫는다).
                self.items.push_front(it);
                return Pushed::Promoted;
            }
        }
        // ② 같은 내용이 어딘가 있는가 — 승격(지문으로 거르고 바이트로 확정).
        let fp = fingerprint(&snap.reps);
        // ★ 부분집합도 같은 내용(09-04 실기 — 같은 PC 두 인스턴스): 다른 인스턴스/기기가 게시한
        //   평문(CF_UNICODETEXT 하나)을 감시가 다시 읽으면 원본(HTML 등 표현이 더 많은 항목)의
        //   부분집합이다 → 새 행이 아니라 원본 승격. 출처(로컬/원격 기기)는 같아야 한다.
        if let Some(i) = self.items.iter().position(|it| {
            remote_origin(it.source_app.as_deref()) == remote_origin(snap.source_app.as_deref())
                && ((it.fingerprint == fp && same_content(&it.reps, &snap.reps))
                    || is_subset(&snap.reps, &it.reps))
        }) {
            let mut it = self.items.remove(i).unwrap_or_else(|| unreachable!());
            it.copies += 1;
            it.scene_ms = 0; // 승격 = 확정된 내용(다음 장면 창을 닫는다).
                             // 승격은 기존 섬네일 유지 — 없던 항목만 채운다(설정을 켠 뒤 재복사 등). ★ 12-26: 종전에는 섬네일이
                             //   오면 늘 갈아 끼웠다 — 같은 내용이면 같은 그림인데, 셸이 그때마다 PNG로 다시 인코드하고 본문을
                             //   다시 해시해 저장했다(같은 그림을 다시 복사할 때마다 화면 스레드에서).
            if thumb.is_some() && it.thumb.is_none() && it.thumb_ref.is_none() {
                it.thumb = thumb;
            }
            self.items.push_front(it);
            return Pushed::Promoted;
        }
        // ③ 새 항목.
        let id = self.next_id;
        self.next_id += 1;
        self.items.push_front(HistoryItem {
            id,
            pinned: false,
            kind,
            label,
            fingerprint: fp,
            bytes: reps_bytes(&snap.reps),
            reps: snap.reps,
            source_app: snap.source_app,
            copies: 1,
            thumb,
            thumb_ref: None,
            created_ms: now_ms,
            blob_refs: Vec::new(),
            scene_ms: now_ms,
        });
        self.evict_over_cap();
        self.evict_over_budget(now_ms);
        Pushed::New
    }

    /// 항목 수.
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// 비었는가.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// 최신부터 `n`개의 라벨(트레이 메뉴용).
    #[must_use]
    pub fn recent_labels(&self, n: usize) -> Vec<String> {
        self.items.iter().take(n).map(|i| i.label.clone()).collect()
    }

    /// 내용 지문(휘발·합성 표현 제외) — ★ 중복 제외 보기(09-04)의 묶음 열쇠.
    #[must_use]
    pub fn content_key(item: &HistoryItem) -> u64 {
        item.fingerprint
    }

    /// 인덱스 접근(0 = 최신) — 재적재용.
    #[must_use]
    pub fn get(&self, i: usize) -> Option<&HistoryItem> {
        self.items.get(i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ★ 09-04: 같은 내용이라도 보낸 기기별 별도 항목 · 같은 기기 재수신은 승격 · 합성 표현은 무시.
    #[test]
    fn remote_items_separate_per_sender() {
        let mut h = History::new(10);
        let local = snap("Code", &[("CF_UNICODETEXT", b"same"), ("CF_TEXT", b"same")]);
        let from_a = snap("⇄ mac", &[("CF_UNICODETEXT", b"same")]);
        let from_b = snap("⇄ linux", &[("CF_UNICODETEXT", b"same")]);
        assert_eq!(
            h.push(&local, ClipKind::Text, "s".into(), None),
            Pushed::New
        );
        assert_eq!(
            h.push(&from_a, ClipKind::Text, "s".into(), None),
            Pushed::New
        );
        assert_eq!(
            h.push(&from_b, ClipKind::Text, "s".into(), None),
            Pushed::New
        );
        assert_eq!(h.len(), 3, "로컬 1 + 기기별 1");
        assert_eq!(
            h.push(&from_a, ClipKind::Text, "s".into(), None),
            Pushed::Promoted
        );
        assert_eq!(h.len(), 3);
        assert_eq!(h.get(0).map(|i| i.copies), Some(2), "같은 기기 재수신 = ×2");
        // 합성 표현이 있어도 내용 열쇠는 같다 — 중복 제외 보기의 근거.
        let k: Vec<u64> = (0..3)
            .filter_map(|i| h.get(i))
            .map(History::content_key)
            .collect();
        assert!(k.iter().all(|&x| x == k[0]));
        // 로컬 재복사(합성 포함)는 로컬 항목 승격 — 원격 항목을 건드리지 않는다.
        assert_eq!(
            h.push(&local, ClipKind::Text, "s".into(), None),
            Pushed::Promoted
        );
        assert!(h.get(0).and_then(|i| i.source_app.as_deref()) == Some("Code"));
    }

    /// ★ 09-04 실기: 표현이 더 많은 원본이 있을 때 평문만 다시 잡히면 새 행이 아니라 승격.
    #[test]
    fn plain_subset_of_richer_item_promotes() {
        let mut h = History::new(10);
        let rich = snap(
            "Code",
            &[
                ("CF_UNICODETEXT", b"hello"),
                ("HTML Format", b"<b>hello</b>"),
            ],
        );
        let plain = snap(
            "Other",
            &[("CF_UNICODETEXT", b"hello"), ("CF_LOCALE", b"ko")],
        );
        assert_eq!(h.push(&rich, ClipKind::Text, "h".into(), None), Pushed::New);
        assert_eq!(
            h.push(&plain, ClipKind::Text, "h".into(), None),
            Pushed::Promoted
        );
        assert_eq!(h.len(), 1);
        assert_eq!(h.get(0).map(|i| i.reps.len()), Some(2), "원본 표현 유지");
        // 원격 출처의 평문은 로컬 원본을 승격시키지 않는다(기기별 별도 행).
        let remote = snap("⇄ mac", &[("CF_UNICODETEXT", b"hello")]);
        assert_eq!(
            h.push(&remote, ClipKind::Text, "h".into(), None),
            Pushed::New
        );
        assert_eq!(h.len(), 2);
    }

    fn snap(app: &str, reps: &[(&str, &[u8])]) -> ClipSnapshot {
        ClipSnapshot {
            reps: reps
                .iter()
                .map(|(f, d)| RawRep {
                    format: (*f).to_string(),
                    data: d.to_vec(),
                })
                .collect(),
            source_app: Some(app.into()),
            ..Default::default()
        }
    }

    /// ★ 재적재 에코 — 원본(html+plain)을 평문 한 표현만 게시했을 때 되돌아온 스냅숏은
    /// 원본의 부분집합 → 새 항목이 아니라 **원본 승격**(08-30 Linux 실기 "같은 항목 둘").
    /// 기대를 걸지 않았거나 부분집합이 아니면 종전대로 새 항목이다.
    #[test]
    fn partial_repost_echo_promotes_source() {
        let mut h = History::new(10);
        let rich = snap("App", &[("text/html", b"<b>x</b>"), ("text/plain", b"x")]);
        let other = snap("App", &[("text/plain", b"y")]);
        push(&mut h, &rich, "x");
        push(&mut h, &other, "y");
        assert_eq!(h.len(), 2);
        // 재적재(평문만) → 에코.
        h.expect_echo(1);
        let echo = snap("App", &[("text/plain", b"x")]);
        assert_eq!(push(&mut h, &echo, "x"), Pushed::Promoted);
        assert_eq!(h.len(), 2);
        assert_eq!(
            h.get(0).map(|i| i.reps.len()),
            Some(2),
            "원본 표현이 유지된다"
        );
        assert_eq!(h.get(0).map(|i| i.copies), Some(2));
        // ★ 09-04: 기대(에코)가 소진돼도 같은 평문은 원본의 **부분집합** = 같은 내용 → 승격
        //   (같은 PC 두 인스턴스·다른 기기가 게시한 평문이 새 행을 만들지 않는다).
        assert_eq!(push(&mut h, &echo, "x"), Pushed::Promoted);
        assert_eq!(h.len(), 2);
        assert_eq!(h.get(0).map(|i| i.copies), Some(3));
        // 기대와 무관한 내용은 부분집합이 아니면 새 항목.
        h.expect_echo(0);
        let z = snap("App", &[("text/plain", b"z")]);
        assert_eq!(push(&mut h, &z, "z"), Pushed::New);
    }

    fn push(h: &mut History, s: &ClipSnapshot, label: &str) -> Pushed {
        h.push(s, ClipKind::Text, label.into(), None)
    }

    /// ★ T-71(10-10 Linux) — 원격에서 받은 글은 합성 이름 `text/plain;charset=utf-8`로 들어가고,
    /// 우리 게시를 가상 머신 다리가 되쓴 것을 감시가 `text/plain`으로 되읽는다. 이름이 달라도
    /// 같은 바이트면 에코(원본 승격)여야 한다 — 종전엔 새 항목이 하나 더 생겼다.
    #[test]
    fn plain_alias_counts_as_echo() {
        let mut h = History::new(10);
        let remote = snap("⇄ mac", &[("text/plain;charset=utf-8", b"hello")]);
        assert_eq!(push(&mut h, &remote, "hello"), Pushed::New);
        h.expect_echo(0);
        let reread = snap("vmware-user", &[("text/plain", b"hello")]);
        assert_eq!(push(&mut h, &reread, "hello"), Pushed::Promoted);
        assert_eq!(h.len(), 1, "같은 글이 두 항목이 되면 안 된다");
        assert_eq!(h.get(0).map(|i| i.copies), Some(2));
        assert_eq!(
            h.get(0).and_then(|i| i.source_app.clone()).as_deref(),
            Some("⇄ mac"),
            "원격 출처 표식이 남는다(승격이지 교체가 아니다)"
        );
        // 지문도 별칭을 같은 이름으로 잰다 — 로컬끼리 재복사 승격(②)이 이름 철자에 흔들리지 않는다.
        let a = snap("App", &[("text/plain;charset=utf-8", b"x")]);
        let b = snap("App", &[("text/plain", b"x")]);
        assert_eq!(fingerprint(&a.reps), fingerprint(&b.reps));
        assert_eq!(push(&mut h, &a, "x"), Pushed::New);
        assert_eq!(push(&mut h, &b, "x"), Pushed::Promoted);
        assert_eq!(h.len(), 2);
        // 다른 바이트는 여전히 다른 항목.
        let c = snap("App", &[("text/plain", b"y")]);
        assert_eq!(push(&mut h, &c, "y"), Pushed::New);
    }

    /// ★ 같은 내용 재복사 = 승격(횟수 +1) — 목록이 도배되지 않는다.
    #[test]
    fn recopy_promotes_instead_of_duplicating() {
        let mut h = History::new(10);
        let a = snap("Code", &[("CF_UNICODETEXT", b"alpha")]);
        let b = snap("Code", &[("CF_UNICODETEXT", b"beta")]);
        assert_eq!(push(&mut h, &a, "alpha"), Pushed::New);
        assert_eq!(push(&mut h, &b, "beta"), Pushed::New);
        // ⚠️ 사이에 다른 복사가 끼면 coalesces(교체)가 아니라 **승격** 경로여야 한다.
        assert_eq!(push(&mut h, &a, "alpha"), Pushed::Promoted);
        assert_eq!(h.len(), 2, "항목이 늘면 안 된다");
        assert_eq!(h.get(0).unwrap().label, "alpha", "승격 = 맨 위로");
        assert_eq!(h.get(0).unwrap().copies, 2, "횟수가 는다");
    }

    /// 같은 첫 줄이라도 **내용이 다르면 다른 항목**이다(라벨 비교의 함정).
    #[test]
    fn same_label_different_content_are_distinct() {
        let mut h = History::new(10);
        let a = snap("Code", &[("CF_UNICODETEXT", b"line\nAAA")]);
        let b = snap("Code", &[("CF_UNICODETEXT", b"line\nBBB")]);
        assert_eq!(push(&mut h, &a, "line"), Pushed::New);
        assert_eq!(push(&mut h, &b, "line"), Pushed::New);
        assert_eq!(h.len(), 2);
    }

    /// ★ 탐색기 재게시·플러시 완본은 **교체**(D-80) — 항목도 횟수도 늘지 않는다.
    #[test]
    fn next_scene_replaces_front() {
        let mut h = History::new(10);
        let partial = snap("explorer", &[("Shell IDList Array", b"x")]);
        let full = snap(
            "explorer",
            &[("Shell IDList Array", b"x"), ("CF_HDROP", b"paths")],
        );
        assert_eq!(push(&mut h, &partial, "부분"), Pushed::New);
        assert_eq!(push(&mut h, &full, "완본"), Pushed::Replaced);
        assert_eq!(h.len(), 1);
        assert_eq!(h.get(0).unwrap().label, "완본");
        assert_eq!(h.get(0).unwrap().copies, 1, "교체는 재복사가 아니다");
        assert_eq!(h.get(0).unwrap().reps.len(), 2, "완본 표현으로 바뀌었다");
    }

    /// ★ 12-22 사용자 신고("고정해 둔 글이 어느 순간 엉뚱한 내용으로 바뀌었다") — 붙여넣기로 맨 앞에 올라온
    /// 고정 항목(평문 하나)이, 같은 앱에서 온 **다른 내용**의 복사(표현 이름만 더 많음)에 덮였다.
    /// 다음 장면 교체는 방금 잡은 캡처의 연속에만 해당한다 — 고정 항목·승격된 항목·오래된 항목은 덮지 않는다.
    #[test]
    fn unrelated_richer_copy_does_not_overwrite_pinned_front() {
        let mut h = History::new(10);
        let prompt = snap("VMware Fusion", &[("public.utf8-plain-text", b"my prompt")]);
        assert_eq!(push(&mut h, &prompt, "my prompt"), Pushed::New);
        let id = h.get(0).unwrap().id;
        assert!(h.set_pinned(id, true));
        // 같은 앱의 전혀 다른 복사 — 평문 + HTML(이름 집합이 고정 항목의 상위집합).
        let other = snap(
            "VMware Fusion",
            &[
                ("public.utf8-plain-text", b"something else"),
                ("public.html", b"<b>something else</b>"),
            ],
        );
        assert_eq!(push(&mut h, &other, "something else"), Pushed::New);
        assert_eq!(h.len(), 2);
        let pin = h.get_by_id(id).unwrap();
        assert!(pin.pinned, "고정 유지");
        assert_eq!(pin.label, "my prompt");
        assert_eq!(pin.reps[0].data, b"my prompt", "고정 항목의 내용은 그대로");
    }

    /// 고정이 아니어도 같다 — **승격으로 맨 앞에 온 항목**(붙여넣기 에코 · 재복사)은 이미 확정된 내용이라
    /// 이름만 늘어난 다른 복사가 덮지 않는다(12-22 · 로그 실측: 같은 id에 다른 내용이 덮인 기록).
    #[test]
    fn unrelated_richer_copy_does_not_overwrite_promoted_front() {
        let mut h = History::new(10);
        let a = snap("Code", &[("public.utf8-plain-text", b"alpha")]);
        let b = snap("Code", &[("public.utf8-plain-text", b"beta")]);
        push(&mut h, &a, "alpha");
        push(&mut h, &b, "beta");
        assert_eq!(push(&mut h, &a, "alpha"), Pushed::Promoted);
        let rich = snap(
            "Code",
            &[
                ("public.utf8-plain-text", b"gamma"),
                ("public.html", b"<i>gamma</i>"),
            ],
        );
        assert_eq!(push(&mut h, &rich, "gamma"), Pushed::New);
        assert_eq!(h.len(), 3);
        assert_eq!(
            h.get(1).unwrap().reps[0].data,
            b"alpha",
            "승격된 항목은 그대로"
        );
    }

    /// 방금 잡은 캡처라도 **시간 창이 지나면** 다음 장면이 아니다(`coalesces`의 계약 — 시간 창은 호출자가 잰다).
    /// 단 앞 장면의 내용이 **같은 바이트로 그대로 실려 온** 완본은 언제든 교체한다(잃는 것이 없다).
    #[test]
    fn scene_window_bounds_name_only_replacement() {
        let mut h = History::new(10);
        let t0 = 1_000_000;
        let first = snap("Code", &[("public.utf8-plain-text", b"one")]);
        let richer = snap(
            "Code",
            &[
                ("public.utf8-plain-text", b"two"),
                ("public.html", b"<b>two</b>"),
            ],
        );
        h.push_owned_at(first.clone(), ClipKind::Text, "one".into(), None, t0);
        // 창 밖 — 다른 내용이면 새 항목.
        assert_eq!(
            h.push_owned_at(
                richer.clone(),
                ClipKind::RichText,
                "two".into(),
                None,
                t0 + SCENE_WINDOW_MS + 1
            ),
            Pushed::New
        );
        assert_eq!(h.len(), 2);
        // 창 밖이어도 앞 장면의 바이트가 그대로 실린 완본은 교체(같은 복사의 완본 · 손실 0).
        let full = snap(
            "Code",
            &[
                ("public.utf8-plain-text", b"two"),
                ("public.html", b"<b>two</b>"),
                ("public.rtf", b"{two}"),
            ],
        );
        assert_eq!(
            h.push_owned_at(full, ClipKind::RichText, "two".into(), None, t0 + 60_000),
            Pushed::Replaced
        );
        assert_eq!(h.len(), 2);
        assert_eq!(h.get(0).unwrap().reps.len(), 3);
        // 창 안 — 이름만 늘어난 다음 장면은 종전대로 교체(플러시 중간 → 완본 · 바이트가 달라도).
        let mut h = History::new(10);
        h.push_owned_at(first, ClipKind::Text, "one".into(), None, t0);
        assert_eq!(
            h.push_owned_at(richer, ClipKind::RichText, "two".into(), None, t0 + 300),
            Pushed::Replaced
        );
        assert_eq!(h.len(), 1);
    }

    /// 다음 장면이 앞 장면의 내용을 **비운 채** 오면(지연 제공 표현을 못 읽은 장면) 교체하지 않는다 —
    /// 12-22 로그 실측: 그림 항목(PNG)이 평문·TIFF·PNG 전부 0바이트인 장면으로 덮였다.
    #[test]
    fn emptier_scene_does_not_replace_front() {
        let mut h = History::new(10);
        let img = snap("Windows App", &[("public.png", b"\x89PNG-bytes")]);
        let hollow = snap(
            "Windows App",
            &[
                ("public.utf8-plain-text", b""),
                ("public.tiff", b""),
                ("public.png", b""),
            ],
        );
        assert_eq!(push(&mut h, &img, "[이미지]"), Pushed::New);
        assert_ne!(push(&mut h, &hollow, "빈 장면"), Pushed::Replaced);
        assert!(
            (0..h.len()).any(|i| h.get(i).unwrap().reps[0].data == b"\x89PNG-bytes"),
            "그림 항목의 내용이 남아 있다"
        );
    }

    /// 상한 — 오래된 것부터 잘린다. 줄이면 즉시 잘린다.
    #[test]
    fn cap_evicts_oldest() {
        let mut h = History::new(2);
        push(&mut h, &snap("a", &[("CF_UNICODETEXT", b"1")]), "1");
        push(&mut h, &snap("a", &[("CF_UNICODETEXT", b"2")]), "2");
        push(&mut h, &snap("a", &[("CF_UNICODETEXT", b"3")]), "3");
        assert_eq!(h.len(), 2);
        assert_eq!(h.recent_labels(9), ["3", "2"], "가장 오래된 1이 밀려났다");
        h.set_cap(1);
        assert_eq!(h.recent_labels(9), ["3"]);
    }

    /// 지문 경계 — 표현을 다르게 쪼갠 같은 바이트가 같다고 나오면 안 된다.
    /// ★ 맨 앞과 같은 내용 판정(12-12) — 같은 내용만 참 · 출처 축이 다르면 거짓 · 에코 대기 중이면 거짓.
    #[test]
    fn front_repeat_matches_only_identical_front() {
        let mut h = History::new(10);
        let a = snap("x", &[("A", b"hello")]);
        let b = snap("x", &[("A", b"world")]);
        assert!(!h.is_front_repeat(&a.reps, Some("x")), "빈 이력");
        h.push(&a, ClipKind::Text, "a".into(), None);
        assert!(h.is_front_repeat(&a.reps, Some("x")));
        assert!(
            h.is_front_repeat(&a.reps, Some("다른 앱")),
            "출처 앱 이름은 무관(로컬끼리)"
        );
        assert!(!h.is_front_repeat(&b.reps, Some("x")), "다른 내용");
        assert!(
            !h.is_front_repeat(&a.reps, Some("⇄ 기기")),
            "원격 출처는 다른 축"
        );
        h.push(&b, ClipKind::Text, "b".into(), None);
        assert!(
            !h.is_front_repeat(&a.reps, Some("x")),
            "맨 앞이 아니면 승격 몫"
        );
        h.expect_echo(0);
        assert!(
            !h.is_front_repeat(&b.reps, Some("x")),
            "에코 대기 중이면 종전 길로"
        );
    }

    #[test]
    fn fingerprint_separates_field_boundaries() {
        let a = snap("x", &[("A", b"ab"), ("B", b"c")]);
        let b = snap("x", &[("A", b"a"), ("B", b"bc")]);
        assert_ne!(fingerprint(&a.reps), fingerprint(&b.reps));
    }
}

#[cfg(test)]
mod persist_tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn snap(reps: &[(&str, &[u8])]) -> ClipSnapshot {
        ClipSnapshot {
            reps: reps
                .iter()
                .map(|(f, d)| RawRep {
                    format: (*f).to_string(),
                    data: d.to_vec(),
                })
                .collect(),
            source_app: Some("t".into()),
            concealed: false,
            seq: 0,
        }
    }

    /// id는 단조 증가하고, 복원하면 저장된 최댓값 다음부터 잇는다.
    #[test]
    fn ids_are_monotonic_and_continue_after_restore() {
        let mut h = History::new(10);
        h.push(&snap(&[("T", b"a")]), ClipKind::Text, "a".into(), None);
        h.push(&snap(&[("T", b"b")]), ClipKind::Text, "b".into(), None);
        assert_eq!(h.get(0).unwrap().id, 2);
        assert_eq!(h.get(1).unwrap().id, 1);

        let items: Vec<HistoryItem> = (0..2).map(|i| h.get(i).unwrap().clone()).collect();
        let mut h2 = History::from_items(10, items);
        h2.push(&snap(&[("T", b"c")]), ClipKind::Text, "c".into(), None);
        assert_eq!(h2.get(0).unwrap().id, 3, "최댓값 2 다음 = 3");
    }

    /// ★ 상한 축출은 오래된 **비고정**부터 — 핀은 상한보다 우선이다.
    #[test]
    fn eviction_skips_pinned_and_reports_ids() {
        let mut h = History::new(2);
        h.push(&snap(&[("T", b"a")]), ClipKind::Text, "a".into(), None); // id 1
        h.push(&snap(&[("T", b"b")]), ClipKind::Text, "b".into(), None); // id 2
                                                                         // 가장 오래된 a(id 1)를 핀.
        assert_eq!(h.get(1).unwrap().id, 1, "a는 인덱스 1");
        assert!(h.set_pinned(1, true));
        h.push(&snap(&[("T", b"c")]), ClipKind::Text, "c".into(), None); // id 3 — b가 밀린다
        let labels: Vec<_> = (0..h.len())
            .map(|i| h.get(i).unwrap().label.clone())
            .collect();
        assert_eq!(labels, vec!["c", "a"], "핀(a)은 남고 b가 빠졌다");
        assert_eq!(h.drain_evicted(), vec![2], "빠진 id를 셸이 가져간다");
        assert!(h.drain_evicted().is_empty(), "한 번 주면 비운다");
    }

    /// 교체(coalesce 완본)는 id를 지킨다 — 저장소가 같은 자리를 덮을 수 있게.
    #[test]
    fn replace_keeps_id() {
        let mut h = History::new(10);
        h.push(&snap(&[("T", b"part")]), ClipKind::Text, "p".into(), None);
        let id = h.get(0).unwrap().id;
        // 같은 출처의 상위집합 = 다음 장면(coalesce).
        h.push(
            &snap(&[("T", b"part"), ("H", b"whole")]),
            ClipKind::RichText,
            "w".into(),
            None,
        );
        assert_eq!(h.len(), 1);
        assert_eq!(h.get(0).unwrap().id, id, "교체 후에도 같은 id");
    }
}

#[cfg(test)]
mod budget_tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn snap(reps: &[(&str, &[u8])]) -> ClipSnapshot {
        ClipSnapshot {
            reps: reps
                .iter()
                .map(|(f, d)| RawRep {
                    format: (*f).to_string(),
                    data: d.to_vec(),
                })
                .collect(),
            source_app: Some("t".into()),
            concealed: false,
            seq: 0,
        }
    }

    /// ★ 총용량 예산 — 초과하면 오래된 비고정부터 빠지고, 핀은 남는다(09-01 확정).
    #[test]
    fn byte_budget_evicts_oldest_unpinned_keeps_pinned() {
        let mut h = History::new(100);
        let big = vec![0u8; 400];
        h.push(&snap(&[("T", &big)]), ClipKind::Text, "a".into(), None); // id 1
        h.push(&snap(&[("U", &big)]), ClipKind::Text, "b".into(), None); // id 2
        h.push(&snap(&[("V", &big)]), ClipKind::Text, "c".into(), None); // id 3
        assert!(h.set_pinned(1, true));
        h.set_budget(1000, 0, 0); // 1200B > 1000B — 비고정 중 가장 오래된 b(id 2)가 빠진다
        assert_eq!(h.drain_evicted(), vec![2]);
        let c = h.take_evict_counts();
        assert_eq!((c.cap, c.bytes, c.age), (0, 1, 0), "사유 = 용량 예산");
        assert_eq!(h.take_evict_counts().total(), 0, "한 번 주면 비운다");
        assert_eq!(h.len(), 2, "핀(a)과 최신(c)이 남는다");
    }

    /// ★ 기간 예산 — 기한 경과 비고정만 · created 0(구본)은 면제.
    #[test]
    fn age_budget_spares_legacy_and_pinned() {
        let now = 10_000_000u64;
        let mk = |id: u64, created: u64, pinned: bool| {
            HistoryItem::restored(
                id,
                ClipKind::Text,
                format!("i{id}"),
                vec![RawRep {
                    format: "T".into(),
                    data: vec![id as u8],
                }],
                None,
                1,
                pinned,
                None,
                None,
                created,
                Vec::new(),
            )
        };
        // 최신이 앞: [신품, 구본(0), 핀 낡음, 낡음]
        let items = vec![
            mk(4, now - 10, false),
            mk(3, 0, false),
            mk(2, now - 9_000_000, true),
            mk(1, now - 9_000_000, false),
        ];
        let mut h = History::from_items(100, items);
        h.set_budget(0, 1_000_000, now); // 기한 1_000_000ms
        assert_eq!(h.drain_evicted(), vec![1], "낡은 비고정만");
        assert_eq!(h.len(), 3);
    }

    /// ★ 휘발 벤더 토큰(`ole.source.*`)은 동일성에서 빠진다 — 재복사가 승격이 된다(08-29 관찰).
    #[test]
    fn volatile_vendor_token_does_not_break_promotion() {
        let mut h = History::new(10);
        h.push(
            &snap(&[("HTML", b"x"), ("ole.source.0xAAAA", b"1")]),
            ClipKind::RichText,
            "x".into(),
            None,
        );
        let r = h.push(
            &snap(&[("HTML", b"x"), ("ole.source.0xBBBB", b"2")]),
            ClipKind::RichText,
            "x".into(),
            None,
        );
        // ★ 정책 갱신(09-01 K1): 연타(맨 위와 같은 내용 재복사)는 coalesce가 먼저 받아
        //   **교체(× 유지)** — 일반 텍스트 연타와 같은 거동. 다른 항목을 거쳐 돌아오면 승격(×+1).
        assert_eq!(r, Pushed::Replaced, "연타 = 교체(× 유지)");
        assert_eq!(h.len(), 1);
        assert_eq!(h.get(0).unwrap().copies, 1, "연타는 ×를 안 올린다");
        // 사이에 다른 복사가 끼면 — 그때는 승격이다.
        h.push(&snap(&[("T", b"other")]), ClipKind::Text, "o".into(), None);
        let r2 = h.push(
            &snap(&[("HTML", b"x"), ("ole.source.0xCCCC", b"3")]),
            ClipKind::RichText,
            "x".into(),
            None,
        );
        assert_eq!(r2, Pushed::Promoted, "재방문 재복사 = 승격(토큰 무시)");
        assert_eq!(h.get(0).unwrap().copies, 2);
    }
}

#[cfg(test)]
mod residency_tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    /// blob 참조를 든 복원 항목 — 표현 전부 적재된 상태(`len` = 실제 길이)로 만든다.
    fn restored_with_refs(reps: &[(&str, usize)]) -> HistoryItem {
        let reps_v: Vec<RawRep> = reps
            .iter()
            .map(|(f, n)| RawRep {
                format: (*f).to_string(),
                data: vec![b'x'; *n],
            })
            .collect();
        let refs: Vec<(u32, [u8; 32], u64)> = reps_v
            .iter()
            .enumerate()
            .map(|(i, r)| (i as u32, [i as u8; 32], r.data.len() as u64))
            .collect();
        HistoryItem::restored(
            1,
            ClipKind::RichText,
            "r".into(),
            reps_v,
            None,
            1,
            false,
            None,
            None,
            0,
            refs,
        )
    }

    /// ★ T-81 ④: 큰 HTML(≥ `TEXT_COLD_MIN`)은 내리고, 작은 평문·HTML은 남긴다 · 비텍스트는 크기 무관하게 내린다.
    #[test]
    fn unload_cold_drops_large_text_like_but_keeps_small() {
        let big = TEXT_COLD_MIN as usize;
        let mut it = restored_with_refs(&[
            ("CF_UNICODETEXT", 2_000),
            ("HTML Format", big),
            ("Rich Text Format", big - 1),
            ("PNG", 4_000),
        ]);
        assert!(it.is_loaded());
        let before = it.resident_bytes();
        let freed = it.unload_cold();
        assert_eq!(freed, (big + 4_000) as u64, "큰 HTML + PNG만");
        assert_eq!(it.resident_bytes(), before - freed);
        assert_eq!(it.reps[0].data.len(), 2_000, "평문은 남는다");
        assert!(it.reps[1].data.is_empty(), "큰 HTML은 내려간다");
        assert_eq!(it.reps[2].data.len(), big - 1, "임계 미만 RTF는 남는다");
        assert!(it.reps[3].data.is_empty(), "PNG는 종전대로");
        assert!(!it.is_loaded(), "참조는 남아 다시 읽을 수 있다");
        // 두 번 불러도 더 해제되지 않는다.
        assert_eq!(it.unload_cold(), 0);
    }

    /// 참조가 없는(인라인) 표현은 크기와 무관하게 내리지 않는다 — 다시 읽을 곳이 없다.
    #[test]
    fn unload_cold_never_drops_inline_reps() {
        let big = TEXT_COLD_MIN as usize + 1;
        let mut it = HistoryItem::restored(
            2,
            ClipKind::RichText,
            "i".into(),
            vec![RawRep {
                format: "HTML Format".into(),
                data: vec![b'h'; big],
            }],
            None,
            1,
            false,
            None,
            None,
            0,
            Vec::new(),
        );
        assert_eq!(it.unload_cold(), 0);
        assert_eq!(it.reps[0].data.len(), big);
    }

    /// `History::unload_cold_except` — 고정·`keep` 항목은 큰 HTML도 남긴다.
    #[test]
    fn history_gc_skips_pinned_and_kept() {
        let big = TEXT_COLD_MIN as usize;
        let mut a = restored_with_refs(&[("HTML Format", big)]);
        a.id = 1;
        let mut b = restored_with_refs(&[("HTML Format", big)]);
        b.id = 2;
        let mut c = restored_with_refs(&[("HTML Format", big)]);
        c.id = 3;
        c.pinned = true;
        let mut h = History::from_items(10, vec![a, b, c]);
        let freed = h.unload_cold_except(Some(2));
        assert_eq!(freed, big as u64, "1만 내려간다(2 = keep · 3 = 핀)");
        assert!(h.get_by_id(1).unwrap().reps[0].data.is_empty());
        assert_eq!(h.get_by_id(2).unwrap().reps[0].data.len(), big);
        assert_eq!(h.get_by_id(3).unwrap().reps[0].data.len(), big);
    }
    /// 에코를 기다리는 사이 다른 기기가 같은 내용을 보냈다 — 그 기기의 항목으로 남고, 기대는 남아
    /// 곧이어 온 진짜 에코가 승격으로 끝난다(협업 세션 재현 · 12-26).
    #[test]
    fn remote_copy_of_same_content_is_not_taken_for_the_echo() {
        let rep = |f: &str, d: &[u8]| RawRep {
            format: f.into(),
            data: d.to_vec(),
        };
        let snap = |src: &str, reps: Vec<RawRep>| ClipSnapshot {
            reps,
            source_app: Some(src.into()),
            concealed: false,
            seq: 0,
        };
        for body in [
            vec![rep("public.utf8-plain-text", b"hello")],
            vec![
                rep("public.utf8-plain-text", b"hello"),
                rep("public.html", b"<b>hello</b>"),
            ],
        ] {
            let mut h = History::new(10);
            let push = |h: &mut History, src: &str, at: u64| {
                h.push_owned_at(
                    snap(src, body.clone()),
                    ClipKind::Text,
                    "hello".into(),
                    None,
                    at,
                )
            };
            assert_eq!(push(&mut h, "app", 1_000), Pushed::New);
            h.expect_echo(0);
            assert_eq!(push(&mut h, "⇄ PC2", 1_100), Pushed::New);
            assert_eq!(h.len(), 2);
            assert_eq!(
                h.get(0).and_then(|it| it.source_app.clone()).as_deref(),
                Some("⇄ PC2")
            );
            assert!(h.echo_pending(), "기대는 남는다");
            // 진짜 에코(로컬) — 새 항목이 아니다.
            assert_eq!(push(&mut h, "app", 1_200), Pushed::Promoted);
            assert_eq!(h.len(), 2);
            assert!(!h.echo_pending());
        }
        // 받은 항목을 고른 게시의 에코는 로컬 이름으로 온다 — 그 항목의 승격이다.
        let mut h = History::new(10);
        let body = vec![rep("public.utf8-plain-text", b"from-pc2")];
        assert_eq!(
            h.push_owned_at(
                snap("⇄ PC2", body.clone()),
                ClipKind::Text,
                "x".into(),
                None,
                1_000
            ),
            Pushed::New
        );
        h.expect_echo(0);
        assert_eq!(
            h.push_owned_at(
                snap("Finder", body),
                ClipKind::Text,
                "x".into(),
                None,
                1_100
            ),
            Pushed::Promoted
        );
        assert_eq!(h.len(), 1);
        assert_eq!(
            h.get(0).and_then(|it| it.source_app.clone()).as_deref(),
            Some("⇄ PC2")
        );
    }

    /// ★ 맨 앞 항목을 고른 게시의 되읽기는 항목을 갈지 않는다(12-26) — 저장소 재기록이 따라붙지 않게.
    #[test]
    fn echo_of_front_item_promotes_without_replacing() {
        let rep = |f: &str, d: &[u8]| RawRep {
            format: f.into(),
            data: d.to_vec(),
        };
        let snap = |reps: Vec<RawRep>| ClipSnapshot {
            reps,
            source_app: Some("app".into()),
            concealed: false,
            seq: 0,
        };
        let mut h = History::new(10);
        let body = vec![
            rep("public.utf8-plain-text", b"hello"),
            rep("public.html", b"<b>hello</b>"),
        ];
        assert_eq!(
            h.push_owned_at(
                snap(body.clone()),
                ClipKind::Text,
                "hello".into(),
                None,
                1_000
            ),
            Pushed::New
        );
        let id = h.get(0).map(|it| it.id);
        // 고른 뒤 같은 내용이 되읽힌다 — 종전에는 Replaced(셸이 통째로 다시 저장).
        h.expect_echo(0);
        assert_eq!(
            h.push_owned_at(
                snap(body.clone()),
                ClipKind::Text,
                "hello".into(),
                None,
                1_500
            ),
            Pushed::Promoted
        );
        assert_eq!(h.len(), 1);
        assert_eq!(h.get(0).map(|it| it.id), id);
        assert!(!h.echo_pending(), "기대한 에코는 소비됐다");
        // 에코를 기대하지 않은 같은 바이트 재게시는 종전 그대로(다음 장면 = 교체).
        assert_eq!(
            h.push_owned_at(snap(body), ClipKind::Text, "hello".into(), None, 1_600),
            Pushed::Replaced
        );
    }
}
