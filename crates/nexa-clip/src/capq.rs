//! **캡처 대기 줄** — 감시 스레드 → 셸(메인 루프) 사이의 **상한 있는** 스냅숏 줄(12-12).
//!
//! ## 왜 있는가
//!
//! 종전에는 스냅숏을 통째로 실은 `ShellEvent::Captured(Box<ClipSnapshot>)`를 winit 사용자 이벤트
//! 큐에 넣었다. 그 큐는 **상한이 없다**. 클립보드 번호가 내용 변화 없이 계속 오르는 환경(가상 머신
//! 클립보드 다리 · 기기 간 되먹임)에서 큰 내용(이미지 수십 MB)이 초당 4~5번 다시 읽히면, 메인 루프가
//! 한 건(섬네일 디코드 + blob 해시·봉인)을 처리하는 동안 스냅숏이 줄에 쌓인다 — mac 설치본 0.2.10이
//! 2분에 8GB씩 불어나 19일 뒤 236GB가 된 길이다(`cpu_resource.diag` 12-11 00:53 · journal 12-12).
//!
//! ## 규칙 (DR-41 — 폭주는 큐 대신 마지막만)
//!
//! 1. **같은 내용의 연속 스냅숏은 한 칸**이다 — 맨 뒤와 바이트까지 같으면 넣지 않는다.
//! 2. 줄은 **개수·바이트 상한**을 넘지 않는다 — 넘으면 **오래된 것부터** 버린다(클립보드의 뜻:
//!    마지막이 곧 현재). 큰 것 하나는 상한을 넘어도 받는다(하나는 있어야 한다).
//! 3. 이벤트에는 내용이 없다 — 셸은 깨어나면 줄에서 꺼낸다.

use std::collections::VecDeque;
use std::sync::Mutex;

use nclip_core::ClipSnapshot;

/// 줄에 둘 수 있는 스냅숏 개수.
const MAX_ITEMS: usize = 8;
/// 줄에 둘 수 있는 표현 바이트 합 — 넘으면 오래된 것부터 버린다(하나는 남긴다).
const MAX_BYTES: usize = 64 << 20;

/// 대기 줄 본체 — 순수 자료구조(시험 대상).
#[derive(Default)]
pub(crate) struct CapQueue {
    items: VecDeque<Box<ClipSnapshot>>,
    /// 줄의 각 칸에 딸린 **미리 만든 섬네일**(12-26 · `items`와 같은 순서 · 같은 길이).
    pres: VecDeque<PreThumb>,
    bytes: usize,
    /// 상한 때문에 버린 누적 개수(로그용).
    dropped: u64,
    /// 맨 뒤와 같은 내용이라 합친 누적 개수(로그용).
    merged: u64,
}

/// 감시 스레드가 미리 만들어 둔 섬네일(12-26) — 바깥 `None` = 만들지 않았다(셸이 필요하면 만든다) ·
/// `Some(None)` = 만들어 봤지만 안 됐다(다시 시도하지 않는다) · `Some(Some(..))` = (가로, 세로, RGBA).
pub(crate) type PreThumb = Option<Option<(u32, u32, Vec<u8>)>>;

fn snap_bytes(s: &ClipSnapshot) -> usize {
    s.reps.iter().map(|r| r.data.len()).sum()
}

fn same_reps(a: &ClipSnapshot, b: &ClipSnapshot) -> bool {
    a.concealed == b.concealed
        && a.reps.len() == b.reps.len()
        && a.reps
            .iter()
            .zip(&b.reps)
            .all(|(x, y)| x.format == y.format && x.data == y.data)
}

impl CapQueue {
    /// 스냅숏을 줄에 넣는다. 반환 = **셸을 깨워야 하는가**(새 칸이 생겼을 때만).
    #[cfg(test)]
    pub(crate) fn push(&mut self, snap: ClipSnapshot) -> bool {
        self.push_with(snap, None)
    }

    /// 스냅숏과 미리 만든 섬네일을 함께 넣는다. 반환 = 셸을 깨워야 하는가.
    pub(crate) fn push_with(&mut self, snap: ClipSnapshot, pre: PreThumb) -> bool {
        if self.is_back_same(&snap) {
            self.merged += 1;
            return false;
        }
        self.bytes += snap_bytes(&snap);
        self.items.push_back(Box::new(snap));
        self.pres.push_back(pre);
        while self.items.len() > MAX_ITEMS || (self.bytes > MAX_BYTES && self.items.len() > 1) {
            if let Some(old) = self.items.pop_front() {
                self.pres.pop_front();
                self.bytes -= snap_bytes(&old);
                self.dropped += 1;
            }
        }
        true
    }

    /// 줄의 맨 뒤와 같은 내용인가 — 그렇다면 넣어도 합쳐질 뿐이다.
    pub(crate) fn is_back_same(&self, snap: &ClipSnapshot) -> bool {
        self.items.back().is_some_and(|last| same_reps(last, snap))
    }

    /// 가장 오래된 스냅숏을 꺼낸다.
    #[cfg(test)]
    pub(crate) fn pop(&mut self) -> Option<Box<ClipSnapshot>> {
        self.pop_with().map(|(s, _)| s)
    }

    /// 가장 오래된 스냅숏과 그 섬네일을 꺼낸다.
    pub(crate) fn pop_with(&mut self) -> Option<(Box<ClipSnapshot>, PreThumb)> {
        let s = self.items.pop_front()?;
        let pre = self.pres.pop_front().flatten();
        self.bytes -= snap_bytes(&s);
        Some((s, pre))
    }

    /// 지난 조회 뒤로 (버린 개수, 합친 개수) — 읽으면 0으로 돌아간다.
    pub(crate) fn take_counts(&mut self) -> (u64, u64) {
        (
            std::mem::take(&mut self.dropped),
            std::mem::take(&mut self.merged),
        )
    }
}

/// 셸이 꺼내 가는 줄 — 준비 스레드가 섬네일을 붙여 넣는다.
static QUEUE: Mutex<Option<CapQueue>> = Mutex::new(None);
/// ★ 감시 스레드가 넣는 줄(12-26) — 준비 스레드(`tray_cmd`의 `nclip-prep`)가 꺼내 섬네일을 만든 뒤 [`QUEUE`]로
/// 옮긴다. 감시 스레드는 넣기만 하고 바로 돌아간다 — 섬네일 디코드를 기다리면 그 사이의 복사를 놓친다
/// (macOS는 번호를 폴링한다 · 재현: 그림 → 0.7초 → 글 → 0.7초 → 글에서 가운데 글이 빠졌다). 상한은 같다.
static INBOX: Mutex<Option<CapQueue>> = Mutex::new(None);

fn with_q<T>(q: &Mutex<Option<CapQueue>>, f: impl FnOnce(&mut CapQueue) -> T) -> Option<T> {
    let mut g = q.lock().ok()?;
    Some(f(g.get_or_insert_with(CapQueue::default)))
}

fn with<T>(f: impl FnOnce(&mut CapQueue) -> T) -> Option<T> {
    with_q(&QUEUE, f)
}

/// 감시 스레드: 스냅숏을 받는 줄에 넣는다. 반환 = 준비 스레드를 깨워야 하는가.
pub(crate) fn inbox_push(snap: ClipSnapshot) -> bool {
    with_q(&INBOX, |q| q.push_with(snap, None)).unwrap_or(false)
}

/// 준비 스레드: 받는 줄에서 하나 꺼낸다.
pub(crate) fn inbox_pop() -> Option<Box<ClipSnapshot>> {
    with_q(&INBOX, CapQueue::pop_with).flatten().map(|(s, _)| s)
}

/// 준비 스레드: 스냅숏(과 미리 만든 섬네일)을 줄에 넣는다. 반환 = 셸을 깨워야 하는가.
pub(crate) fn push(snap: ClipSnapshot, pre: PreThumb) -> bool {
    with(|q| q.push_with(snap, pre)).unwrap_or(false)
}

/// 준비 스레드: 줄의 맨 뒤와 같은 내용인가(그렇다면 섬네일을 만들 필요가 없다).
pub(crate) fn is_back_same(snap: &ClipSnapshot) -> bool {
    with(|q| q.is_back_same(snap)).unwrap_or(false)
}

/// 셸: 줄에서 하나 꺼낸다.
pub(crate) fn pop() -> Option<(Box<ClipSnapshot>, PreThumb)> {
    with(CapQueue::pop_with).flatten()
}

/// 셸: (버린 개수, 합친 개수) — 로그용.
pub(crate) fn take_counts() -> (u64, u64) {
    let (d1, m1) = with(CapQueue::take_counts).unwrap_or((0, 0));
    let (d2, m2) = with_q(&INBOX, CapQueue::take_counts).unwrap_or((0, 0));
    (d1 + d2, m1 + m2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nclip_core::RawRep;

    fn snap(tag: u8, len: usize) -> ClipSnapshot {
        ClipSnapshot {
            reps: vec![RawRep {
                format: "public.png".into(),
                data: vec![tag; len],
            }],
            source_app: Some("t".into()),
            concealed: false,
            seq: 0,
        }
    }

    /// 같은 내용이 이어 오면 줄이 늘지 않는다 — 번호만 오르는 폭주(가상 머신 다리)의 정상 상태.
    #[test]
    fn identical_run_stays_one_slot() {
        let mut q = CapQueue::default();
        assert!(q.push(snap(1, 1000)));
        for _ in 0..10_000 {
            assert!(!q.push(snap(1, 1000)), "같은 내용은 깨우지도 않는다");
        }
        assert_eq!(q.items.len(), 1);
        assert_eq!(q.bytes, 1000);
        assert_eq!(q.take_counts(), (0, 10_000));
        assert!(q.pop().is_some());
        assert!(q.pop().is_none());
        assert_eq!(q.bytes, 0);
    }

    /// 서로 다른 내용이 밀려도 개수 상한을 넘지 않는다 — 오래된 것부터 버리고 마지막은 남는다.
    #[test]
    fn count_cap_drops_oldest() {
        let mut q = CapQueue::default();
        for i in 0..20u8 {
            assert!(q.push(snap(i, 10)));
        }
        assert_eq!(q.items.len(), MAX_ITEMS);
        assert_eq!(q.take_counts().0, 20 - MAX_ITEMS as u64);
        let first = q.pop().map(|s| s.reps[0].data[0]);
        assert_eq!(
            first,
            Some(20 - MAX_ITEMS as u8),
            "남은 것 중 가장 오래된 것"
        );
        let mut last = None;
        while let Some(s) = q.pop() {
            last = Some(s.reps[0].data[0]);
        }
        assert_eq!(last, Some(19), "마지막 복사는 반드시 남는다");
    }

    /// 바이트 상한 — 큰 것이 번갈아 와도 줄의 합은 상한 근처에 머문다 · 큰 것 하나는 받는다.
    #[test]
    fn byte_cap_keeps_at_least_one() {
        let mut q = CapQueue::default();
        let big = MAX_BYTES / 2 + 1;
        for i in 0..6u8 {
            q.push(snap(i, big));
            assert!(q.bytes <= MAX_BYTES || q.items.len() == 1);
        }
        assert_eq!(q.items.len(), 1, "둘이면 상한을 넘는다");
        let mut q = CapQueue::default();
        q.push(snap(1, MAX_BYTES * 2));
        assert_eq!(q.items.len(), 1, "상한보다 큰 하나도 받는다");
        assert_eq!(q.take_counts().0, 0);
    }

    /// 사이에 다른 내용이 끼면 같은 내용도 새 칸이다(A·B·A는 세 번의 복사).
    #[test]
    fn alternating_contents_are_distinct() {
        let mut q = CapQueue::default();
        assert!(q.push(snap(1, 10)));
        assert!(q.push(snap(2, 10)));
        assert!(q.push(snap(1, 10)));
        assert_eq!(q.items.len(), 3);
    }
}
