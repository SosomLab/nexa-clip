//! 검색창 클립보드 연동(09-01 — 캐럿·선택 편집 요청) — 텍스트 한 줄 넣고/빼기.
//!
//! 재적재(`set_reps`)와 같은 경로라 감시가 에코를 볼 수 있다 — 검색어 복사는 사용자
//! 명시 행위이므로 이력에 잡혀도 정직하다(숨기지 않는다).

/// 선택 텍스트를 클립보드로.
///
/// ★ 쓰기는 **옆 스레드에서, 될 때까지 몇 번**(12-25 · T-107) — 종전에는 UI 스레드에서 한 번 쓰고 결과를 버렸다.
/// 잘라내기는 글을 먼저 지우고 이 함수를 부르므로, 그 한 번이 실패하면(다른 앱이 클립보드를 쥔 순간) 글이
/// 조용히 사라졌다. mac은 감시 읽기와 같은 잠금이라 UI 스레드가 그 끝을 기다리기도 했다. 연달아 부르면
/// **마지막 글만** 올린다(낡은 쓰기는 버린다 · DR-41). 끝내 못 올리면 콘솔에 알린다.
pub(crate) fn set_text(text: &str) {
    use std::sync::atomic::Ordering;
    let mine = WRITE_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    let reps = nclip_plat::clipboard::plain_text_reps(text);
    let job = reps.clone();
    let spawned = std::thread::Builder::new()
        .name("nclip-cliptext".into())
        .spawn(move || {
            let mut last = String::new();
            for attempt in 0..SET_TRIES {
                if WRITE_GEN.load(Ordering::SeqCst) != mine {
                    return;
                }
                match nclip_plat::clipboard::set_reps(&job) {
                    Ok(_) => return,
                    Err(e) => last = e,
                }
                if attempt + 1 < SET_TRIES {
                    std::thread::sleep(std::time::Duration::from_millis(SET_GAP_MS));
                }
            }
            eprintln!("입력란 글을 클립보드에 올리지 못했습니다: {last}");
        });
    if spawned.is_err() {
        // 스레드를 못 만들면 종전처럼 이 자리에서 한 번 쓴다.
        let _ = nclip_plat::clipboard::set_reps(&reps);
    }
}

/// ★ 이 앱이 청한 클립보드 쓰기의 순번(12-25) — 입력란 복사([`set_text`])와 항목 게시(`tray_cmd::publish_async`)가
/// **함께** 올린다. 재시도 중이던 낡은 쓰기가 그 뒤에 청한 쓰기를 덮지 않게, 각자 자기 순번이 최신일 때만 쓴다
/// (사용자가 고른 항목의 게시만 예외 — 버리지 않는다).
pub(crate) static WRITE_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// 입력란 복사·잘라내기의 쓰기 시도 횟수와 간격 — 합쳐 약 1.5초(시도마다 Windows 열기 재시도 140ms가 더 든다).
const SET_TRIES: u32 = 8;
const SET_GAP_MS: u64 = 150;

/// 지금 클립보드의 평문(없으면 None).
///
/// ★ 읽기는 **옆 스레드에서, 시한을 두고**(12-25) — 평문 하나만 청해도 그 글을 주인 앱이 늦게 주면
/// (원격 데스크톱에서 복사한 글 등) OS 호출이 그만큼 막힌다(실측 1.5초 지연 주인 = 1.5초). UI 스레드는
/// [`GET_TEXT_MS`]까지만 기다리고, 넘으면 붙여넣기를 포기한다(늦게 온 글은 버린다 — 다시 누르면 된다).
pub(crate) fn get_text() -> Option<String> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("nclip-cliptext".into())
        .spawn(move || {
            // ★ 평문만 청한다 — 전체 읽기는 표현을 전부 받아 온다.
            let _ = tx.send(nclip_plat::clipboard::get_text());
        })
        .ok()?;
    rx.recv_timeout(std::time::Duration::from_millis(GET_TEXT_MS))
        .ok()
        .flatten()
}

/// 입력란 붙여넣기가 클립보드 글을 기다리는 상한(ms).
const GET_TEXT_MS: u64 = 700;

/// 클립보드에 평문이 있는가 — 우클릭 편집 메뉴의 "붙여넣기" 활성 근거.
pub(crate) fn has_text() -> bool {
    // ★ 표현 목록만 본다(12-25) — 종전 Windows·mac은 있는지만 보려고 내용을 통째로 읽었다.
    nclip_plat::clipboard::has_text()
}
