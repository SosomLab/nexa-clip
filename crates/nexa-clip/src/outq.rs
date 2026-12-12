//! **전파 대기 칸** — 셸(UI 스레드) → 전파 워커 사이의 **한 칸짜리** 작업 자리(T-100 · 12-13).
//!
//! ## 왜 있는가
//!
//! 종전에는 로컬 캡처 한 건마다 `nclip-sync-out` 스레드를 새로 띄웠다. 워커 한 건(DIB→PNG 인코드 ·
//! 파일 메타 조회)이 캡처 간격보다 오래 걸리면 워커가 **개수 상한 없이** 겹쳐 돌고, 저마다 표현 한 벌과
//! 페이로드 한 벌을 쥔다. 늦게 끝난 옛 워커가 더 새 항목 **뒤에** 전파해 상대에게 옛 내용이 최신으로
//! 남는 순서 역전도 막혀 있지 않았다(12-12 폭주 후속 · journal 12-12 ⑨).
//!
//! ## 규칙 (DR-41 — 폭주는 큐 대신 마지막만)
//!
//! 1. 워커는 **동시에 하나**만 돈다 — 도는 중에 온 작업은 띄우지 않고 칸에 둔다.
//! 2. 칸은 **하나**다 — 이미 기다리는 작업이 있으면 **덮어쓴다**(클립보드의 뜻: 마지막이 곧 현재).
//! 3. 워커는 칸이 빌 때까지 이어서 처리한다 — 넣은 순서대로만 나가므로 순서가 뒤집히지 않는다.
//! 4. UI 스레드는 기다리지 않는다 — `offer`는 잠금 한 번(자리 바꿈)뿐이다.

use std::sync::{Mutex, PoisonError};

struct State<J> {
    /// 기다리는 작업(최신 하나).
    pending: Option<J>,
    /// 워커가 도는 중인가.
    running: bool,
    /// 덮어써서 버린 누적 개수(로그용).
    replaced: u64,
}

/// 한 칸 대기 + 단일 워커 표지 — 순수 자료구조(시험 대상). 스레드는 부르는 쪽이 띄운다.
pub(crate) struct LatestSlot<J> {
    state: Mutex<State<J>>,
}

impl<J> LatestSlot<J> {
    pub(crate) const fn new() -> Self {
        Self {
            state: Mutex::new(State {
                pending: None,
                running: false,
                replaced: 0,
            }),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State<J>> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// 작업을 칸에 둔다(있던 것은 덮어쓴다). **`true`면 부르는 쪽이 워커를 띄워야 한다** —
    /// 이미 도는 워커가 있으면 `false`(그 워커가 이어서 가져간다).
    #[must_use]
    pub(crate) fn offer(&self, job: J) -> bool {
        let mut s = self.lock();
        if s.pending.replace(job).is_some() {
            s.replaced += 1;
        }
        if s.running {
            false
        } else {
            s.running = true;
            true
        }
    }

    /// 워커가 부른다 — 다음 작업. `None`이면 **같은 잠금 안에서** 워커 표지를 내린다(그 뒤의
    /// `offer`는 새 워커를 띄운다 — 작업이 칸에 남은 채 워커가 없는 틈이 없다).
    pub(crate) fn take(&self) -> Option<J> {
        let mut s = self.lock();
        let job = s.pending.take();
        if job.is_none() {
            s.running = false;
        }
        job
    }

    /// 워커가 `take`의 `None` 없이 끝났을 때(스레드 생성 실패 · 패닉) 표지를 내린다. 칸의 작업은
    /// 그대로 둔다 — 다음 `offer`가 덮어쓰고 새 워커를 띄운다.
    pub(crate) fn release(&self) {
        self.lock().running = false;
    }

    /// 덮어써서 버린 개수를 꺼내고 0으로 되돌린다(로그용).
    pub(crate) fn take_replaced(&self) -> u64 {
        std::mem::take(&mut self.lock().replaced)
    }
}

/// **최신 한 칸** — 넣으면 덮어쓰고, 꺼내면 비운다(T-96 · 피어별 보낼 항목). 워커 표지가 없는
/// [`LatestSlot`]의 절반 — 꺼내는 쪽(세션 스레드)이 이미 따로 돌고 있을 때 쓴다.
pub(crate) struct Latest<T> {
    cell: Mutex<(Option<T>, u64)>,
}

impl<T> Latest<T> {
    pub(crate) const fn new() -> Self {
        Self {
            cell: Mutex::new((None, 0)),
        }
    }

    /// 칸에 둔다 — 아직 안 꺼낸 것이 있으면 덮어쓴다(버린 개수는 센다).
    pub(crate) fn put(&self, v: T) {
        let mut c = self.cell.lock().unwrap_or_else(PoisonError::into_inner);
        if c.0.replace(v).is_some() {
            c.1 += 1;
        }
    }

    /// 칸의 값과 그 사이 덮어써 버린 개수를 함께 꺼낸다(둘 다 비운다).
    pub(crate) fn take(&self) -> (Option<T>, u64) {
        let mut c = self.cell.lock().unwrap_or_else(PoisonError::into_inner);
        (c.0.take(), std::mem::take(&mut c.1))
    }
}

/// 워커 몸통을 감싸는 가드 — 패닉으로 빠져나가도 워커 표지를 내려 전파가 영영 멎지 않게 한다.
pub(crate) struct WorkerGuard<'a, J>(pub(crate) &'a LatestSlot<J>);

impl<J> Drop for WorkerGuard<'_, J> {
    fn drop(&mut self) {
        // 정상 종료(`take` → `None`)면 이미 내려가 있다 — 다시 내려도 같다. 단, 그 사이 새 워커가
        // 떴다면 그 표지를 지우면 안 되므로 **패닉일 때만** 내린다.
        if std::thread::panicking() {
            self.0.release();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    #[test]
    fn latest_keeps_only_the_newest_and_counts_the_overwritten() {
        let l = Latest::new();
        assert_eq!(l.take(), (None, 0));
        l.put(1);
        l.put(2);
        l.put(3);
        assert_eq!(l.take(), (Some(3), 2));
        assert_eq!(l.take(), (None, 0));
        l.put(4);
        assert_eq!(l.take(), (Some(4), 0));
    }

    #[test]
    fn first_offer_asks_for_a_worker_and_later_ones_do_not() {
        let q = LatestSlot::new();
        assert!(q.offer(1));
        assert!(!q.offer(2));
        assert!(!q.offer(3));
        // 기다리던 1·2는 덮였다 — 최신 하나만 나온다.
        assert_eq!(q.take(), Some(3));
        assert_eq!(q.take_replaced(), 2);
        assert_eq!(q.take_replaced(), 0);
    }

    #[test]
    fn empty_take_ends_the_worker_so_next_offer_spawns_again() {
        let q = LatestSlot::new();
        assert!(q.offer("a"));
        assert_eq!(q.take(), Some("a"));
        // 처리 중에 온 것은 같은 워커가 이어서 가져간다.
        assert!(!q.offer("b"));
        assert_eq!(q.take(), Some("b"));
        assert_eq!(q.take(), None);
        assert!(q.offer("c"));
    }

    #[test]
    fn release_lets_a_new_worker_start_and_keeps_the_pending_job() {
        let q = LatestSlot::new();
        assert!(q.offer(1));
        q.release(); // 스레드 생성 실패
        assert!(q.offer(2));
        assert_eq!(q.take(), Some(2));
        assert_eq!(q.take_replaced(), 1);
    }

    #[test]
    fn panicking_worker_releases_through_the_guard() {
        static Q: LatestSlot<u32> = LatestSlot::new();
        assert!(Q.offer(1));
        let r = std::thread::spawn(|| {
            let _g = WorkerGuard(&Q);
            let _ = Q.take();
            panic!("워커 패닉(시험)");
        })
        .join();
        assert!(r.is_err());
        assert!(Q.offer(2), "패닉 뒤에도 새 워커가 떠야 한다");
    }

    /// 여러 스레드가 몰아넣어도 워커는 동시에 하나 · 나오는 순서는 넣은 순서(단조 증가).
    #[test]
    fn burst_runs_one_worker_at_a_time_in_order() {
        static Q: LatestSlot<usize> = LatestSlot::new();
        let live = Arc::new(AtomicUsize::new(0));
        let peak = Arc::new(AtomicUsize::new(0));
        let seen = Arc::new(Mutex::new(Vec::new()));
        let mut workers = Vec::new();
        for i in 1..=200usize {
            if Q.offer(i) {
                let (live, peak, seen) = (live.clone(), peak.clone(), seen.clone());
                workers.push(std::thread::spawn(move || {
                    let _g = WorkerGuard(&Q);
                    while let Some(j) = Q.take() {
                        let n = live.fetch_add(1, Ordering::SeqCst) + 1;
                        peak.fetch_max(n, Ordering::SeqCst);
                        std::thread::yield_now();
                        seen.lock().expect("seen 잠금").push(j);
                        live.fetch_sub(1, Ordering::SeqCst);
                    }
                }));
            }
        }
        for w in workers {
            w.join().expect("워커 합류");
        }
        let seen = seen.lock().expect("seen 잠금");
        assert_eq!(peak.load(Ordering::SeqCst), 1);
        assert_eq!(seen.last(), Some(&200), "마지막 작업은 반드시 처리된다");
        assert!(
            seen.windows(2).all(|w| w[0] < w[1]),
            "순서 역전 없음: {seen:?}"
        );
    }
}
