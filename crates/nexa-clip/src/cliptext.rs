//! 검색창 클립보드 연동(09-01 — 캐럿·선택 편집 요청) — 텍스트 한 줄 넣고/빼기.
//!
//! 재적재(`set_reps`)와 같은 경로라 감시가 에코를 볼 수 있다 — 검색어 복사는 사용자
//! 명시 행위이므로 이력에 잡혀도 정직하다(숨기지 않는다).

/// 선택 텍스트를 클립보드로.
pub(crate) fn set_text(text: &str) {
    let _ = nclip_plat::clipboard::set_reps(&nclip_plat::clipboard::plain_text_reps(text));
}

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
