//! 검색창 클립보드 연동(09-01 — 캐럿·선택 편집 요청) — 텍스트 한 줄 넣고/빼기.
//!
//! 재적재(`set_reps`)와 같은 경로라 감시가 에코를 볼 수 있다 — 검색어 복사는 사용자
//! 명시 행위이므로 이력에 잡혀도 정직하다(숨기지 않는다).

/// 선택 텍스트를 클립보드로.
pub(crate) fn set_text(text: &str) {
    let _ = nclip_plat::clipboard::set_reps(&nclip_plat::clipboard::plain_text_reps(text));
}

/// 지금 클립보드의 평문(없으면 None).
pub(crate) fn get_text() -> Option<String> {
    // ★ 평문만 청한다(12-25) — 전체 읽기는 표현을 전부 받아 와 원격 세션에서 UI 스레드를 세운다.
    nclip_plat::clipboard::get_text()
}

/// 클립보드에 평문이 있는가 — 우클릭 편집 메뉴의 "붙여넣기" 활성 근거.
pub(crate) fn has_text() -> bool {
    // ★ 표현 목록만 본다(12-25) — 종전 Windows·mac은 있는지만 보려고 내용을 통째로 읽었다.
    nclip_plat::clipboard::has_text()
}
