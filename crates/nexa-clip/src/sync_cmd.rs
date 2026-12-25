//! ★ M2 동기화 러너(09-03 기반 3/3) — 신원 키 + 릴레이 접속 상주 스레드.
//!
//! 1단 범위: **접속 기반**까지 — 기기 신원(NCK1) 생성/로드 · 서버 핀(TOFU) ·
//! 기기 RID(3) + ★ 페어링 RID(3 · 핸들+패스프레이즈 파생 — docs/09 §6) 동시 등록 ·
//! 하트비트/재접속 백오프 · 인바운드 랑데부 감지 로그.
//! 종단 승인(DeviceList)·클립보드 전파는 다음 단(docs/07 §2-2 · ADR-0007 v2).

use std::time::Duration;

/// ★ 재시도 정책(09-04 사용자 — "실패 횟수에 비례해 지수적으로"): **실패 n회째 대기 = base × 2^(n−1)**,
/// 상한 `cap`, ±20% 지터(여러 기기가 같은 순간에 몰리지 않게). 성공하면 0으로 초기화.
/// 릴레이 재접속 · 알려진 기기 재다이얼 · 페어링 탐색 · LAN 직결 다이얼이 **같은 규칙**을 쓴다.
/// 설정 `sync.retry`: normal(5s→5분) · patient(15s→15분) · eager(2s→1분).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Backoff {
    pub base: Duration,
    pub cap: Duration,
}

impl Backoff {
    pub(crate) const NORMAL: Self = Self {
        base: Duration::from_secs(5),
        cap: Duration::from_secs(300),
    };
    pub(crate) const PATIENT: Self = Self {
        base: Duration::from_secs(15),
        cap: Duration::from_secs(900),
    };
    pub(crate) const EAGER: Self = Self {
        base: Duration::from_secs(2),
        cap: Duration::from_secs(60),
    };

    /// 설정값 → 정책(미지 값 = 표준).
    pub(crate) fn from_setting(v: &str) -> Self {
        match v {
            "patient" => Self::PATIENT,
            "eager" => Self::EAGER,
            _ => Self::NORMAL,
        }
    }

    /// 실패 `failures`회 뒤 대기(지터 없음 — 테스트·표시용). 0회 = base.
    pub(crate) fn wait_raw(&self, failures: u32) -> Duration {
        let n = failures.saturating_sub(1).min(16);
        self.base.saturating_mul(1u32 << n).min(self.cap)
    }

    /// 실패 `failures`회 뒤 대기(±20% 지터).
    pub(crate) fn wait(&self, failures: u32) -> Duration {
        let raw = self.wait_raw(failures);
        // 값싼 무작위 — 시각 나노초 하위 비트(암호학적일 필요 없음).
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0);
        let pct = 80 + (nanos % 41); // 80..=120 %
        raw.mul_f64(f64::from(pct) / 100.0)
    }
}

static POLICY: std::sync::Mutex<Backoff> = std::sync::Mutex::new(Backoff::NORMAL);

/// 현재 재시도 정책.
pub(crate) fn policy() -> Backoff {
    POLICY.lock().map(|g| *g).unwrap_or(Backoff::NORMAL)
}

/// 설정에서 정책 갱신(부팅·변경 즉시).
pub(crate) fn set_policy(v: &str) {
    if let Ok(mut g) = POLICY.lock() {
        *g = Backoff::from_setting(v);
    }
}
/// 기본 릴레이 — beep 공식 서버(같은 서버 공유 · DP-1 · 포트 기본 47300).
const DEFAULT_RELAY: &str = "beepd.sosomlab.com";

/// ★ 연결 해제 요청(09-03 — 설정 창 Disconnect) · 현재 연결 여부(표시·판정용).
static STOP_REQ: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static CONNECTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// 러너 스레드 생존 여부 — 재기동(Test 성공) 때 이중 접속을 막는다(09-03).
static RUNNING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// ★ 러너 상태(09-03 사용자 — "실행 시 자동으로 Test가 눌린 것처럼"): 설정 창이 폴링해
///   Test 행 노트를 자동 갱신한다. 동기화 꺼짐 = 러너 없음 = `Off`(노트 없음).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SyncStatus {
    Off,
    /// ★ 릴레이 사용 안 함(09-04) — 같은 네트워크 직결만.
    LanOnly,
    Connecting,
    Connected,
    /// 접속 실패 — ★ 11-08 구조화(와이어 v2 후속): 사유를 **종류**로 들고 문구는 설정 창이 i18n으로 만든다
    ///   (종전 한국어 고정 문자열). `retry_secs`/`failures` = 백오프 안내.
    Failed(SyncFailure),
    Stopped,
    /// ★ 핸들·페어링 암호 중 하나라도 비어 있다(09-04 사용자) — 릴레이·LAN 어느 쪽도 접속하지 않는다.
    Unconfigured,
}
static STATUS: std::sync::Mutex<SyncStatus> = std::sync::Mutex::new(SyncStatus::Off);

/// 접속 실패 사유(설정 창 노트 · 콘솔 공용) — 와이어 v2(ADR-0016)가 준 "세대 불일치·거절"을 **말로** 가른다.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SyncFail {
    /// 기기 신원 키 파일 실패.
    Identity(String),
    /// 릴레이 주소 해석 실패(형식·DNS).
    Resolve(String),
    /// ★ 서버 와이어 세대 불일치 — `server_major` 0 = 프리앰블 없음(v1 서버 또는 beepd 아님).
    WireMismatch { server_major: u16 },
    /// 서버가 Hello를 거절(앱 이름공간 금지 등).
    Rejected { code: u16, reason: String },
    /// 서버 키가 핀과 다르다(DR-28 시끄럽게).
    PinMismatch,
    /// Noise 핸드셰이크 실패(세대는 같은데 키/프로토콜 문제).
    Handshake,
    /// TCP 연결·소켓 실패.
    Io(String),
    /// 등록 응답 없음·형식 오류.
    Protocol,
}

/// [`SyncStatus::Failed`] 본문 — 사유 + 재시도 안내.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SyncFailure {
    pub(crate) fail: SyncFail,
    /// 다음 재시도까지(초 · 0 = 재시도 없음).
    pub(crate) retry_secs: u64,
    /// 연속 실패 횟수(0 = 해당 없음).
    pub(crate) failures: u32,
}

impl SyncFailure {
    fn once(fail: SyncFail) -> Self {
        Self {
            fail,
            retry_secs: 0,
            failures: 0,
        }
    }
    /// 콘솔용 한 줄(한국어 · 진단 로그) — 화면 문구는 설정 창 i18n.
    pub(crate) fn log_line(&self) -> String {
        match &self.fail {
            SyncFail::Identity(e) => format!("신원 키 실패({e})"),
            SyncFail::Resolve(r) => format!("릴레이 주소 해석 실패 — {r}"),
            SyncFail::WireMismatch { server_major: 0 } => {
                "서버 세대 불일치 — 서버가 프리앰블 없음(v1 또는 beepd 아님) · 서버/앱 업데이트 필요".to_string()
            }
            SyncFail::WireMismatch { server_major } => format!(
                "서버 세대 불일치 — 서버 와이어 v{server_major} · 앱 v{} · 앱 업데이트 필요",
                nclip_sync::proto::PROTO_MAJOR
            ),
            SyncFail::Rejected { code, reason } => format!("서버 거절(코드 {code}) — {reason}"),
            SyncFail::PinMismatch => "서버 키가 핀과 다름 — 접속 거부(server.pin 확인)".to_string(),
            SyncFail::Handshake => "서버 핸드셰이크 실패".to_string(),
            SyncFail::Io(e) => format!("연결 실패({e})"),
            SyncFail::Protocol => "등록 응답 없음/형식 오류".to_string(),
        }
    }
}

impl From<&nclip_sync::RelayError> for SyncFail {
    fn from(e: &nclip_sync::RelayError) -> Self {
        use nclip_sync::RelayError as R;
        match e {
            R::Io(e) => Self::Io(e.to_string()),
            R::Handshake => Self::Handshake,
            R::PinMismatch { .. } => Self::PinMismatch,
            R::Protocol => Self::Protocol,
            R::VersionMismatch { server_major } => Self::WireMismatch {
                server_major: *server_major,
            },
            R::Rejected { code, reason, .. } => Self::Rejected {
                code: *code,
                reason: reason.clone(),
            },
        }
    }
}

/// ★ 접속 중인 서버 요약(11-08 · Welcome) — 설정 › 동기화 "서버" 보고 행이 보여 준다. `None` = 미접속.
static SERVER_INFO: std::sync::Mutex<Option<ServerSummary>> = std::sync::Mutex::new(None);

/// 서버 요약(표시용 사본 — `nclip_sync::relay::ServerInfo`에서 뽑는다).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ServerSummary {
    pub(crate) addr: String,
    pub(crate) server_type: String,
    pub(crate) version: String,
    pub(crate) proto_major: u16,
    pub(crate) proto_minor: u16,
    pub(crate) caps: u64,
    pub(crate) max_rids: u16,
}

pub(crate) fn server_info() -> Option<ServerSummary> {
    SERVER_INFO.lock().ok().and_then(|g| g.clone())
}

fn set_server_info(v: Option<ServerSummary>) {
    if let Ok(mut g) = SERVER_INFO.lock() {
        *g = v;
    }
}

/// 마지막으로 **기록한** 접속 실패 사유(S9 · 11-08 D2) — `STATUS`와 따로 둔다: 재시도 루프가 매번 `Connecting`을 먼저
/// 넣어 직전 상태와 비교하면 늘 "다르다"가 되어 같은 사유가 재시도마다 쌓였다. 성공·중단·꺼짐에서 비운다.
static LAST_FAIL: std::sync::Mutex<Option<SyncFail>> = std::sync::Mutex::new(None);

/// 접속 실패를 로그에 남길지 — 직전 기록 사유와 다를 때만(같은 사유의 백오프 재시도는 쌓지 않는다). 남기면 `last`를 갱신.
fn fail_should_record(last: &mut Option<SyncFail>, now: &SyncFail) -> bool {
    if last.as_ref() == Some(now) {
        return false;
    }
    *last = Some(now.clone());
    true
}

fn set_status(st: SyncStatus) {
    // ★ 로그 기록(S9 · 11-08) — 접속 실패는 **첫 실패 또는 사유가 바뀔 때만**(백오프 재시도마다 쌓지 않는다).
    match &st {
        SyncStatus::Failed(f) => {
            let record = LAST_FAIL
                .lock()
                .ok()
                .is_some_and(|mut g| fail_should_record(&mut g, &f.fail));
            if record {
                use nclip_core::Msg;
                let action = match &f.fail {
                    SyncFail::WireMismatch { .. } => Msg::DiagActSyncUpdate,
                    SyncFail::PinMismatch => Msg::DiagActSyncPin,
                    SyncFail::Resolve(_) | SyncFail::Rejected { .. } => Msg::DiagActSyncAddr,
                    _ => Msg::DiagActSyncRetry,
                };
                // 원인은 화면 언어로 · **사유만**(11-08 사소 ② — 종전 `log_line()`은 콘솔용 한국어 고정 · 조치만 i18n이라
                //   섞여 보였다 · 재시도 꼬리는 첫 실패 값이 영구히 남아 틀린 정보가 되므로 뺀다).
                crate::diag::record(
                    nclip_core::diag::Level::Warn,
                    Msg::DiagWhatSync,
                    None,
                    crate::settings_win::sync_fail_reason_text(&f.fail),
                    action,
                );
            }
        }
        // 재시도 직전의 `Connecting`은 사유 기억을 건드리지 않는다(그래야 같은 사유가 이어진 것을 안다).
        SyncStatus::Connecting => {}
        _ => {
            if let Ok(mut g) = LAST_FAIL.lock() {
                *g = None;
            }
        }
    }
    if let Ok(mut g) = STATUS.lock() {
        *g = st;
    }
}

/// 현재 러너 상태.
pub(crate) fn status() -> SyncStatus {
    STATUS.lock().map(|g| g.clone()).unwrap_or(SyncStatus::Off)
}

/// ★ 기기 표시 이름 원시값(설정 `sync.device_name` — 비면 호스트명 정제/지문 라벨).
static DEVICE_NAME: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// 설정에서 이름이 바뀔 때(다음 세션부터 반영 — 기존 세션은 재접속 때).
pub(crate) fn set_device_name(raw: &str) {
    if let Ok(mut g) = DEVICE_NAME.lock() {
        *g = raw.to_string();
    }
}

/// 지금 쓸 표시 이름 — 설정값 무해화, 실패/빈 값이면 호스트명 정제 → `clip-{지문4}`.
pub(crate) fn display_name(me: &nclip_sync::PeerId) -> nclip_sync::name::DisplayName {
    let raw = DEVICE_NAME.lock().map(|g| g.clone()).unwrap_or_default();
    if let Ok(n) = nclip_sync::name::DisplayName::parse(&raw) {
        return n;
    }
    let base = nclip_sync::name::default_display_name(nclip_plat::host::hostname().as_deref(), me);
    // ★ 프로필 실행(09-04) — 같은 PC의 두 인스턴스가 같은 이름으로 보이지 않게 접미를 붙인다.
    match crate::conf::profile() {
        Some(p) => nclip_sync::name::DisplayName::parse(&format!("{base}-{p}")).unwrap_or(base),
        None => base,
    }
}

/// 이 기기의 PeerId 16진(설정 창 "이 기기" 표시) — 러너가 신원을 읽은 뒤 채운다.
static MY_HEX: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// 이 기기의 PeerId 16진(아직 모르면 빈 문자열).
pub(crate) fn my_hex() -> String {
    MY_HEX.lock().map(|g| g.clone()).unwrap_or_default()
}

/// 이 기기의 표시 이름(신원을 아직 모르면 빈 문자열).
pub(crate) fn my_display_name() -> String {
    nclip_sync::relay::parse_peer_hex(&my_hex())
        .map(|p| display_name(&p).to_string())
        .unwrap_or_default()
}

/// 피어 세션 세대 — 러너가 끊기거나 재접속하면 올린다(옛 세션 스레드가 스스로 물러난다).
static PEER_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// 동시 다이얼 상한(스레드 폭주 방지).
static DIALING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// 다이얼 루프 점검 주기(백오프 자체는 [`Backoff`] 정책이 정한다).
const DIAL_EVERY: Duration = Duration::from_secs(10);
/// 인바운드 랑데부 동시 핸드셰이크 상한(폭주 시 나머지는 버림 — 상대가 다시 연다).
const INBOUND_MAX: usize = 4;
/// 피어별 수신 예산 — 10초 창에 24MB(항목 상한 32MB와 별개 · 홍수 차단).
const RX_WINDOW: Duration = Duration::from_secs(10);
const RX_BUDGET: usize = 24 * 1024 * 1024;
/// 같은 페이로드 재전송 억제 창(승격 에코·연타).
const DEDUPE_WINDOW: Duration = Duration::from_secs(2);
static INBOUND_HS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static LAST_SENT: std::sync::Mutex<Option<(u64, std::time::Instant)>> = std::sync::Mutex::new(None);
/// 세션 핑 주기 · 무응답 한계.
const PEER_PING: Duration = Duration::from_secs(15);
const PEER_DEAD: Duration = Duration::from_secs(45);

/// 세션 스레드에 미는 명령(09-05) — ★ 이름 재소개(Hello 재전송) · 승인 목록 · 파일 프레임.
///   ★ 항목 페이로드는 여기 싣지 않는다(T-96 · 12-13) — [`PeerTx::item`] 한 칸에 둔다. 채널에 실으면
///   세션 스레드가 송신에 막혀 있는 동안(TCP 쓰기 · UDP 역압 ≤30초) 서로 다른 캡처의 페이로드(≤32MB)가
///   **상한 없이** 줄을 섰다 — 어차피 꺼낼 때 최신 하나만 보내던 것이라 처음부터 한 칸이면 된다.
pub(crate) enum PeerCmd {
    Hello,
    /// ★ 승인 목록 재알림(10-15 · T-80) — 승인된 상대에게만 실제로 나간다(세션 스레드가 판정).
    Peers,
    /// ★ 파일 전송 프레임(09-12 · DR-30) — 요청/데이터/끝/오류/취소. 합치지 않고 순서대로 보낸다.
    File(nclip_sync::hello::PeerMsg),
}

/// ★ 피어별 송신 채널(09-04) — 세션 스레드가 등록·해제, `broadcast`/`announce_name`이 밀어 넣는다.
pub(crate) struct PeerTx {
    cmd: std::sync::mpsc::Sender<PeerCmd>,
    /// 보낼 항목 — **최신 한 칸**(DR-41 · 마지막이 곧 현재). 세션 스레드가 루프마다 꺼낸다.
    item: std::sync::Arc<crate::outq::Latest<std::sync::Arc<Vec<u8>>>>,
}

impl PeerTx {
    fn send(&self, cmd: PeerCmd) -> Result<(), std::sync::mpsc::SendError<PeerCmd>> {
        self.cmd.send(cmd)
    }
}
static PEER_TX: std::sync::Mutex<Vec<(String, PeerTx)>> = std::sync::Mutex::new(Vec::new());
static ITEM_SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);

/// 보낼 수 있는 기기(승인 + 온라인)가 하나라도 있는가 — UI 스레드가 워커를 띄울지 판정(값싼 검사).
pub(crate) fn has_peers() -> bool {
    PEER_TX.lock().is_ok_and(|g| {
        g.iter()
            .any(|(hex, _)| crate::devices::is_approved(hex) && crate::devices::is_online(hex))
    })
}

/// ★ 클립보드 항목 전파(DR-6) — **승인된** 온라인 기기 전부에 보낸다. 반환 = 보낸 기기 수.
pub(crate) fn broadcast(payload: Vec<u8>) -> usize {
    // ★ 같은 내용 연타 억제(09-04 과다 트래픽 예방) — 승격 에코·앱의 반복 게시가 같은 바이트를 만든다.
    let h = crate::syncitem::hash(&payload);
    if let Ok(mut g) = LAST_SENT.lock() {
        if let Some((lh, t)) = *g {
            if lh == h && t.elapsed() < DEDUPE_WINDOW {
                return 0;
            }
        }
        *g = Some((h, std::time::Instant::now()));
    }
    let arc = std::sync::Arc::new(payload);
    let Ok(g) = PEER_TX.lock() else {
        return 0;
    };
    g.iter()
        .filter(|(hex, _)| crate::devices::is_approved(hex) && crate::devices::is_online(hex))
        .inspect(|(_, tx)| tx.item.put(arc.clone()))
        .count()
}

/// ★ 파일 전송 프레임을 특정 기기 세션에 민다(09-12) — 세션이 없으면 `false`(펌프가 오프라인 전이).
pub(crate) fn send_file(hex: &str, msg: nclip_sync::hello::PeerMsg) -> bool {
    let Ok(g) = PEER_TX.lock() else {
        return false;
    };
    g.iter()
        .find(|(h, _)| h == hex)
        .is_some_and(|(_, tx)| tx.send(PeerCmd::File(msg)).is_ok())
}

/// ★ 기기 이름 재소개(09-05 사용자 — "저장 시점에 바뀐 이름을 연결된 기기에 다시 소개"):
///   지금 살아 있는 **모든** 세션(릴레이·LAN · 승인 여부 무관 — 미승인 기기도 최신 이름을 보고
///   승인할 수 있어야 한다)에 Hello를 다시 보낸다. 받는 쪽은 PeerId 기준으로 이름을 갱신한다.
///   반환 = 요청을 넣은 세션 수. 끊긴 기기는 다음 접속의 첫 인사가 새 이름을 나른다.
pub(crate) fn announce_name() -> usize {
    let Ok(g) = PEER_TX.lock() else {
        return 0;
    };
    g.iter()
        .filter(|(_, tx)| tx.send(PeerCmd::Hello).is_ok())
        .count()
}

/// ★ 승인 목록 재알림(10-15) — 기기를 승인한 직후 살아 있는 세션 전부에(승인된 상대만 실제 송신).
///   새로 승인된 기기는 내 다른 기기들을, 다른 기기들은 새 기기를 힌트로 알게 된다.
pub(crate) fn announce_peers() -> usize {
    let Ok(g) = PEER_TX.lock() else {
        return 0;
    };
    g.iter()
        .filter(|(_, tx)| tx.send(PeerCmd::Peers).is_ok())
        .count()
}

/// ★ 기기 다시 찾기 요청(10-15 · 설정 "기기 목록 갱신" · T-80) — 릴레이 러너는 다음 틱(≤1s)에
///   알려진 기기·힌트 백오프를 비우고 바로 걸며 페어링 랑데부도 1회 강제로 연다 · LAN은 비콘 즉시.
///   반환 = (알려진 기기 수, 힌트 수) — 노트용.
static RESCAN_REQ: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub(crate) fn request_rescan() -> (usize, usize) {
    RESCAN_REQ.store(true, std::sync::atomic::Ordering::Relaxed);
    crate::lan::probe_now();
    (
        crate::devices::known_hex().len(),
        crate::devices::hint_count(),
    )
}

/// 내 승인 목록 프레임(상대는 제외) — 비어도 보낸다(상대가 "교환 지원"을 안다).
fn peers_frame(except: &str) -> nclip_sync::hello::PeerMsg {
    let list = crate::devices::approved_hex()
        .iter()
        .filter(|h| h.as_str() != except)
        .filter_map(|h| nclip_sync::relay::parse_peer_hex(h))
        .collect();
    nclip_sync::hello::PeerMsg::Peers(list)
}

fn wake(proxy: &winit::event_loop::EventLoopProxy<crate::tray_cmd::ShellEvent>) {
    let _ = proxy.send_event(crate::tray_cmd::ShellEvent::SyncTick);
}

/// ★ 종단 세션 하나의 수명(09-03) — 인사 교환 → 목록 등재 → 핑/퐁 상주 → 종료 시 오프라인.
///   같은 기기와 세션이 이미 있으면 새 것을 버린다(글레어·중복 다이얼 흡수).
pub(crate) fn run_peer(
    mut s: nclip_sync::NoiseSession<Box<dyn nclip_sync::Link>>,
    me: nclip_sync::PeerId,
    gen_slot: &'static std::sync::atomic::AtomicU64,
    gen: u64,
    proxy: winit::event_loop::EventLoopProxy<crate::tray_cmd::ShellEvent>,
    dir: std::path::PathBuf,
    via: &'static str,
) {
    use nclip_sync::hello::{Hello, PeerMsg};
    use nclip_sync::session::{Session as _, SessionError};
    let hex = nclip_sync::relay::peer_hex(&s.peer());
    if hex == nclip_sync::relay::peer_hex(&me) {
        return; // 자기 자신(서버가 막지만 이중 방어)
    }
    if crate::devices::is_online(&hex) {
        println!("동기화: 기기 {}… 세션 중복 — 새 것을 버림", &hex[..8]);
        return;
    }
    let hello = Hello::local(display_name(&me));
    if s.send(&PeerMsg::Hello(hello).encode()).is_err() {
        return;
    }
    // ★ 송신 채널 등록(09-04) — 셸의 broadcast가 여기로 항목을 민다.
    let (tx, rx) = std::sync::mpsc::channel::<PeerCmd>();
    let item_slot = std::sync::Arc::new(crate::outq::Latest::new());
    if let Ok(mut g) = PEER_TX.lock() {
        g.retain(|(h, _)| h != &hex);
        g.push((
            hex.clone(),
            PeerTx {
                cmd: tx,
                item: item_slot.clone(),
            },
        ));
    }
    s.set_recv_timeout(Some(Duration::from_millis(250)));
    let devices_path = dir.join("devices.txt");
    let mut last_ping = std::time::Instant::now();
    let mut last_rx = std::time::Instant::now();
    let mut greeted = false;
    let mut peer_name = String::new();
    let mut asm = nclip_sync::hello::Assembler::default();
    // ★ 수신 예산(09-04 과다 트래픽 예방) — 창 안에서 예산을 넘긴 조각은 조립하지 않는다.
    let mut rx_win = std::time::Instant::now();
    let mut rx_bytes = 0usize;
    let mut rx_warned = false;
    'session: loop {
        if gen_slot.load(std::sync::atomic::Ordering::Relaxed) != gen {
            break;
        }
        match s.recv() {
            Ok(m) => {
                last_rx = std::time::Instant::now();
                match PeerMsg::decode(&m) {
                    Some(PeerMsg::Item {
                        seq,
                        idx,
                        total,
                        data,
                    }) => {
                        if rx_win.elapsed() > RX_WINDOW {
                            rx_win = std::time::Instant::now();
                            rx_bytes = 0;
                            rx_warned = false;
                        }
                        rx_bytes += data.len();
                        if rx_bytes > RX_BUDGET {
                            if !rx_warned {
                                eprintln!(
                                    "동기화: {}({}…) 수신 예산 초과({}MB/10s) — 이 창의 나머지는 버림",
                                    peer_name,
                                    &hex[..8],
                                    RX_BUDGET / 1_048_576
                                );
                                rx_warned = true;
                            }
                            continue;
                        }
                        if let Some(payload) = asm.push(seq, idx, total, data) {
                            if crate::devices::is_approved(&hex) {
                                // ★ 디코드·OS 표현 변환(PNG 디코드 포함)·에코 지문은 **여기(세션 스레드)**서 —
                                //   UI 스레드는 이력 등재·게시만 한다(09-04 사용자 요구).
                                match crate::syncitem::decode(&payload) {
                                    Some(parts) => {
                                        let reps = crate::syncitem::to_local_reps(
                                            &parts,
                                            Some((&hex, &peer_name)),
                                        );
                                        if reps.is_empty() {
                                            eprintln!("동기화: {peer_name}의 항목에 이 OS로 옮길 표현이 없음 — 버림");
                                        } else {
                                            // ★ 파일 약속은 지금 게시하지 않는다(붙여넣을 때 받는다) — 에코도 없다.
                                            let skip_hash = if crate::syncitem::has_promise(&reps) {
                                                None
                                            } else {
                                                crate::syncitem::from_reps(&reps)
                                                    .map(|p| crate::syncitem::hash(&p))
                                            };
                                            let _ = proxy.send_event(
                                                crate::tray_cmd::ShellEvent::SyncItem {
                                                    from: peer_name.clone(),
                                                    summary: crate::syncitem::describe(&parts),
                                                    // 섬네일은 여기(동기화 스레드)서 만든다 — 화면 스레드가 기다리지 않게.
                                                    pre: crate::tray_cmd::pre_thumb(&reps),
                                                    reps,
                                                    skip_hash,
                                                },
                                            );
                                        }
                                    }
                                    None => {
                                        eprintln!("동기화: {peer_name}의 항목 형식 오류 — 버림")
                                    }
                                }
                            } else {
                                println!(
                                    "동기화: {}({}…)의 클립보드 항목 — 승인 전이라 버림(설정 → 동기화 → 승인)",
                                    peer_name,
                                    &hex[..8]
                                );
                            }
                        }
                    }
                    Some(PeerMsg::Hello(h)) => {
                        // ★ 세션 중 재인사(09-05) = 상대가 이름을 바꿨다 — PeerId 기준 갱신(승인 무관).
                        let renamed = greeted && peer_name != h.name.as_str();
                        let old_name =
                            std::mem::replace(&mut peer_name, h.name.as_str().to_string());
                        let new = crate::devices::upsert_online(&hex, h.name.as_str(), &h.os, via);
                        if let Err(e) = crate::devices::save(&devices_path) {
                            eprintln!("동기화: 기기 목록 저장 실패({e})");
                        }
                        if greeted {
                            if renamed {
                                println!(
                                    "동기화: 기기 이름 갱신({via}) — {old_name} → {} ({}…)",
                                    h.name,
                                    &hex[..8]
                                );
                            }
                        } else {
                            println!(
                                "동기화: ★ 기기 연결({via}) — {} ({}… · {}){}",
                                h.name,
                                &hex[..8],
                                h.os,
                                if new { " · 새 기기" } else { "" }
                            );
                        }
                        greeted = true;
                        // ★ 기기 목록 교환(10-15 · T-80) — 승인된 상대에게 내 승인 목록을 알린다.
                        if crate::devices::is_approved(&hex)
                            && s.send(&peers_frame(&hex).encode()).is_err()
                        {
                            break;
                        }
                        wake(&proxy);
                    }
                    // ★ 상대가 알려 준 "같은 사용자의 다른 기기"(10-15) — 승인된 상대 것만 힌트로.
                    //   힌트는 다이얼 대상일 뿐이다 — 세션이 서면 여느 새 기기처럼 승인 대기로 뜬다.
                    Some(PeerMsg::Peers(list)) => {
                        if crate::devices::is_approved(&hex) {
                            let me_hex = nclip_sync::relay::peer_hex(&me);
                            let n = crate::devices::add_hints(
                                list.iter().map(nclip_sync::relay::peer_hex),
                                &peer_name,
                                &me_hex,
                            );
                            if n > 0 {
                                println!(
                                    "동기화: {peer_name}이(가) 알려 준 기기 {n}개 — 힌트로 다이얼 예정",
                                );
                                RESCAN_REQ.store(true, std::sync::atomic::Ordering::Relaxed);
                                crate::lan::probe_now();
                            }
                        }
                    }
                    Some(PeerMsg::Ping) => {
                        if s.send(&PeerMsg::Pong.encode()).is_err() {
                            break;
                        }
                    }
                    // ★ 파일 내용 공유(09-12 · DR-30) — 보내는 쪽: 승인된 기기의 블록 요청만 서빙.
                    Some(PeerMsg::FileReq {
                        req,
                        offset,
                        len,
                        path,
                    }) => {
                        let frames = if crate::devices::is_approved(&hex) {
                            crate::xfer::with(|x| x.serve(req, &path, offset, len))
                                .unwrap_or_default()
                        } else {
                            vec![PeerMsg::FileErr {
                                req,
                                code: nclip_sync::hello::FileErrCode::NotOffered,
                                msg: "device not approved".into(),
                            }]
                        };
                        for f in frames {
                            if s.send(&f.encode()).is_err() {
                                break 'session;
                            }
                        }
                    }
                    // 받는 쪽: 세션 스레드가 `.part`에 붙인다(UI는 진행률만 본다).
                    Some(PeerMsg::FileData { req, offset, data }) => {
                        let _ = crate::xfer::with(|x| x.on_data(&hex, req, offset, &data));
                    }
                    Some(PeerMsg::FileEnd { req, size, mtime }) => {
                        if let Some(Some(item_id)) =
                            crate::xfer::with(|x| x.on_end(&hex, req, size, mtime))
                        {
                            let _ =
                                proxy.send_event(crate::tray_cmd::ShellEvent::XferDone { item_id });
                        }
                    }
                    Some(PeerMsg::FileErr { req, code, msg }) => {
                        eprintln!("동기화: {peer_name} 파일 블록 거절 — {code:?} {msg}");
                        if let Some(Some(item_id)) =
                            crate::xfer::with(|x| x.on_err(&hex, req, code, &msg))
                        {
                            let _ =
                                proxy.send_event(crate::tray_cmd::ShellEvent::XferDone { item_id });
                        }
                    }
                    Some(PeerMsg::FileCancel { .. }) => {} // 블록 단위 서빙이라 남은 것이 없다.
                    Some(PeerMsg::Pong) | None => {}
                }
            }
            Err(SessionError::TimedOut) => {}
            Err(_) => break,
        }
        // ★ 송신 — 셸이 민 항목을 조각내 보낸다(승인 판정은 broadcast가 이미 했다).
        // ★ 송신 합치기(09-04) — 밀린 항목은 **가장 최신 하나만** 보낸다(클립보드 의미: 마지막이 곧 현재).
        //   T-96: 항목은 채널이 아니라 한 칸(`PeerTx::item`)에서 꺼낸다 — 밀려도 한 벌만 쥔다.
        let (latest, skipped) = item_slot.take();
        let mut reintroduce = false;
        let mut repeers = false;
        let mut files = Vec::new();
        while let Ok(cmd) = rx.try_recv() {
            match cmd {
                PeerCmd::Hello => reintroduce = true,
                PeerCmd::Peers => repeers = true,
                PeerCmd::File(m) => files.push(m),
            }
        }
        for m in files {
            if s.send(&m.encode()).is_err() {
                break 'session;
            }
        }
        // ★ 승인 목록 재알림(10-15) — 승인된 상대에게만.
        if repeers
            && crate::devices::is_approved(&hex)
            && s.send(&peers_frame(&hex).encode()).is_err()
        {
            break 'session;
        }
        // ★ 전송 중엔 폴링을 촘촘히(09-12) — 블록 요청이 채널에 앉아 있는 시간이 곧 처리량 상한이다.
        //   평소 250ms(상주 비용 최소) · 전송 중 20ms.
        s.set_recv_timeout(Some(if crate::xfer::has_active() {
            Duration::from_millis(20)
        } else {
            Duration::from_millis(250)
        }));
        // ★ 이름 재소개(09-05) — 바뀐 표시 이름으로 Hello를 다시 보낸다(승인 무관 · 릴레이/LAN 공통).
        if reintroduce {
            let hello = Hello::local(display_name(&me));
            println!(
                "동기화: → {}({}…) 이름 재소개 — {}",
                peer_name,
                &hex[..8],
                hello.name
            );
            if s.send(&PeerMsg::Hello(hello).encode()).is_err() {
                break 'session;
            }
        }
        if let Some(payload) = latest {
            let seq = ITEM_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            for m in PeerMsg::chunks(seq, &payload) {
                if s.send(&m.encode()).is_err() {
                    break 'session;
                }
            }
            println!(
                "동기화: → {}({}…) 항목 {}KB{}",
                peer_name,
                &hex[..8],
                payload.len() / 1024,
                if skipped > 0 {
                    format!(" (밀린 {skipped}개 건너뜀)")
                } else {
                    String::new()
                }
            );
        }
        if last_ping.elapsed() >= PEER_PING {
            if s.send(&PeerMsg::Ping.encode()).is_err() {
                break;
            }
            last_ping = std::time::Instant::now();
        }
        if last_rx.elapsed() > PEER_DEAD {
            break;
        }
    }
    if let Ok(mut g) = PEER_TX.lock() {
        g.retain(|(h, _)| h != &hex);
    }
    if greeted {
        crate::devices::set_offline(&hex);
        let _ = crate::devices::save(&devices_path);
        println!("동기화: 기기 {}… 세션 종료", &hex[..8]);
        wake(&proxy);
    }
}

/// 다이얼 스레드 하나(상한 안에서) — 성립하면 세션 상주로 이어진다.
fn spawn_dial<F>(label: String, f: F)
where
    F: FnOnce() -> Option<nclip_sync::NoiseSession<Box<dyn nclip_sync::Link>>> + Send + 'static,
    F: FnOnce() -> Option<nclip_sync::NoiseSession<Box<dyn nclip_sync::Link>>>,
{
    if DIALING.load(std::sync::atomic::Ordering::Relaxed) >= 4 {
        return;
    }
    DIALING.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let _ = std::thread::Builder::new().name(label).spawn(move || {
        let out = f();
        DIALING.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
        drop(out);
    });
}

/// 러너 스레드가 살아 있는가(테스트가 RID 충돌을 피해 기다리는 데 쓴다).
pub(crate) fn is_running() -> bool {
    RUNNING.load(std::sync::atomic::Ordering::Relaxed)
}

/// 러너 생존 표시 해제 가드 — 어떤 return 경로로 나가도 반드시 내린다.
struct RunGuard;
impl Drop for RunGuard {
    fn drop(&mut self) {
        RUNNING.store(false, std::sync::atomic::Ordering::Relaxed);
    }
}

/// 지금 릴레이에 연결돼 있는가.
pub(crate) fn is_connected() -> bool {
    CONNECTED.load(std::sync::atomic::Ordering::Relaxed)
}

/// 마지막 접속 성공 정보(주소, 서버 핀 앞 8자) — 설정 창 노트 시드(09-03).
static LAST_OK: std::sync::Mutex<Option<(String, String)>> = std::sync::Mutex::new(None);

/// 마지막 성공 정보 기록(러너·테스트 공용).
pub(crate) fn note_last_ok(addr: &str, pin8: &str) {
    if let Ok(mut g) = LAST_OK.lock() {
        *g = Some((addr.to_string(), pin8.to_string()));
    }
}

/// 마지막 성공 정보 조회.
pub(crate) fn last_ok() -> Option<(String, String)> {
    LAST_OK.lock().ok().and_then(|g| g.clone())
}

/// 마지막 성공 정보 삭제 — 해제(Disconnect·설정 변경) 때 Connected 노트 시드를 지운다.
pub(crate) fn clear_last_ok() {
    if let Ok(mut g) = LAST_OK.lock() {
        *g = None;
    }
}

/// ★ 연결 해제 요청 — 러너가 세션을 끊고 스레드를 마친다(재연결 = 다음 시작).
pub(crate) fn request_disconnect() {
    STOP_REQ.store(true, std::sync::atomic::Ordering::Relaxed);
    crate::lan::bump(); // LAN 직결도 함께 내린다(설정 변경 = 태그 변경).
}

/// ★ 동기화 전부 끔(09-04 사용자 "동기화 사용을 끄면 동기화 자체가 꺼진다") — 릴레이·LAN·세션 모두 내리고
///   상태를 `Off`로(노트 없음).
pub(crate) fn stop_all() {
    request_disconnect();
    set_status(SyncStatus::Off);
}

/// 릴레이 러너만 내린다(LAN 유지 — 릴레이 `None` 전환).
fn request_disconnect_relay_only() {
    if RUNNING.load(std::sync::atomic::Ordering::Relaxed) {
        STOP_REQ.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

/// LAN 세션이 하나라도 있는가(해제 판정에 릴레이와 함께 본다).
pub(crate) fn has_lan_peers() -> bool {
    crate::devices::online_via("LAN") > 0
}

/// `sync.enabled`가 켜져 있으면 접속 스레드를 띄운다(부팅 시 1회 — 동적 반영은 후속).
pub(crate) fn spawn_if_enabled(
    conf: &crate::conf::Settings,
    proxy: winit::event_loop::EventLoopProxy<crate::tray_cmd::ShellEvent>,
) {
    // ★ 수신 파일 정책(09-12)은 동기화 on/off와 무관하게 먼저 박아 둔다 —
    //   세션 스레드가 읽는 값이라 나중에 켜질 때 이미 제자리에 있어야 한다.
    crate::syncitem::set_files_as_text(conf.state.get("sync.files_paste") == "text");
    if conf.state.get("sync.enabled") != "on" {
        return;
    }
    let handle = conf.state.get("sync.handle").trim().to_string();
    let pass = conf.state.get("sync.passphrase").trim().to_string();
    set_device_name(conf.state.get("sync.device_name"));
    set_policy(conf.state.get("sync.retry"));
    // ★ 핸들·페어링 암호가 하나라도 비면 **접속하지 않는다**(09-04 사용자 — 09-03의 "접속만 유지"를 뒤집음):
    //   RID·LAN 태그가 둘에서 나오므로 빈 값으로는 어떤 기기와도 만날 수 없고, 서버에 빈 신원으로 붙어 있을 이유가 없다.
    if handle.is_empty() || pass.is_empty() {
        set_status(SyncStatus::Unconfigured);
        println!("동기화: 핸들·페어링 암호가 비어 있어 접속하지 않습니다 — 설정 → 동기화에서 채우고 Test");
        return;
    }
    let relay_raw = {
        let r = conf.state.get("sync.relay").trim().to_string();
        let a = if r.is_empty() {
            DEFAULT_RELAY.to_string()
        } else {
            r
        };
        let p = conf.state.get("sync.port").trim().to_string();
        if p.is_empty() || a.contains(':') {
            a
        } else {
            format!("{a}:{p}")
        }
    };
    let dir = crate::conf::data_dir();
    // ★ 신원은 여기서 **한 번** 로드(09-04) — 릴레이 러너와 LAN 직결이 같은 키를 쓴다
    //   (각자 load_or_generate하면 첫 실행에 서로 다른 키를 만들 수 있다).
    let key_path = dir.join("identity.key");
    let id = match nclip_sync::keyfile::load_or_generate(&key_path) {
        Ok((id, fresh)) => {
            let me = nclip_sync::relay::peer_hex(&id.peer_id());
            if let Ok(mut g) = MY_HEX.lock() {
                *g = me.clone();
            }
            println!(
                "동기화: 기기 신원 {}{} — {} · 표시 이름 {}",
                &me[..16],
                if fresh { " (새로 생성)" } else { "" },
                key_path.display(),
                display_name(&id.peer_id())
            );
            std::sync::Arc::new(id)
        }
        Err(e) => {
            eprintln!("동기화: 신원 키 실패({e}) — 중단");
            set_status(SyncStatus::Failed(SyncFailure::once(SyncFail::Identity(
                e.to_string(),
            ))));
            wake(&proxy);
            return;
        }
    };
    crate::devices::load(&dir.join("devices.txt"));
    // ★ 같은 네트워크 직결(09-04) — 릴레이와 독립(서버 없이도 만난다).
    // ★ 시험(12-13 · T-96 릴레이 경로 실측) — `NEXA_CLIP_TEST_NO_LAN`이 있으면 LAN 직결을 띄우지 않는다:
    //   같은 PC의 두 프로필은 LAN으로 먼저 붙어 릴레이 경로를 탈 수 없다(`scripts/sync-cmd-e2e.sh` 릴레이 모드).
    if std::env::var_os("NEXA_CLIP_TEST_NO_LAN").is_some_and(|v| !v.is_empty()) {
        println!("시험: LAN 직결 끔(NEXA_CLIP_TEST_NO_LAN) — 릴레이 경로만");
    } else {
        crate::lan::spawn(&handle, &pass, id.clone(), proxy.clone(), dir.clone());
    }
    // ★ 릴레이 `off`(09-04 사용자 실기 절차) — 서버 없이 LAN만. 러너는 띄우지 않고 상태만 알린다.
    if relay_raw == "none" || relay_raw.starts_with("none:") {
        println!("동기화: 릴레이 None — 같은 네트워크 직결만");
        request_disconnect_relay_only();
        set_status(SyncStatus::LanOnly);
        wake(&proxy);
        return;
    }
    std::thread::Builder::new()
        .name("nclip-sync".into())
        .spawn(move || {
            // ★ 재기동(09-03 — Test 성공이 다시 부른다): 이전 러너가 살아 있으면
            //   끊고 비켜줄 때까지 잠깐 기다린다(1 RID = 1 연결 — 이중 접속 금지).
            if RUNNING.load(std::sync::atomic::Ordering::Relaxed) {
                STOP_REQ.store(true, std::sync::atomic::Ordering::Relaxed);
                for _ in 0..50 {
                    if !RUNNING.load(std::sync::atomic::Ordering::Relaxed) {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
            if RUNNING.swap(true, std::sync::atomic::Ordering::Relaxed) {
                eprintln!("동기화: 이전 세션이 아직 정리 중 — 재접속 포기(다음 시작 때)");
                return;
            }
            let _alive = RunGuard;
            run(&relay_raw, &handle, &pass, &dir, &proxy, id);
        })
        .ok();
}

/// 상주 루프 — 실패는 백오프 후 재시도(상주 앱: 조용히 버티고 로그로 알린다).
fn run(
    relay_raw: &str,
    handle: &str,
    pass: &str,
    dir: &std::path::Path,
    proxy: &winit::event_loop::EventLoopProxy<crate::tray_cmd::ShellEvent>,
    id: std::sync::Arc<nclip_sync::Identity>,
) {
    // ★ 연결 상태 통지(09-03) — 트레이 녹색 점·메인창 인디케이터가 이 신호를 그린다.
    let notify = |on: bool| {
        CONNECTED.store(on, std::sync::atomic::Ordering::Relaxed);
        let _ = proxy.send_event(crate::tray_cmd::ShellEvent::SyncState(on));
    };
    // 상태만 바뀐 경우(접속 중·실패·중단) 이벤트 루프를 깨워 설정 창이 폴링하게 한다.
    let tick = || {
        let _ = proxy.send_event(crate::tray_cmd::ShellEvent::SyncTick);
    };
    STOP_REQ.store(false, std::sync::atomic::Ordering::Relaxed);
    // ① 기기 신원은 spawn_if_enabled가 로드해 넘겼다(릴레이·LAN 공용).
    let me = nclip_sync::relay::peer_hex(&id.peer_id());

    // ② 서버 주소·핀 준비.
    let Some((addr_str, addr)) = nclip_sync::relay::resolve_server(relay_raw) else {
        eprintln!("동기화: 릴레이 주소 해석 실패 — {relay_raw}");
        set_status(SyncStatus::Failed(SyncFailure::once(SyncFail::Resolve(
            relay_raw.to_string(),
        ))));
        tick();
        return;
    };
    let pin_path = dir.join("server.pin");

    // ③ 등록할 RID — 기기 3(에폭 오차) + ★ 페어링 3(같은 핸들·암호 기기가 만나는 지점).
    let mut failures = 0u32;
    let mut pending_wait: Option<Duration> = None;
    // 서버 Goaway 재접속 힌트(T-90) — 끊긴 세션이 남긴 값 · 다음 대기 계산에서 한 번 쓴다.
    let mut server_hint: Option<Duration> = None;
    loop {
        set_status(SyncStatus::Connecting);
        tick();
        let mut rids: Vec<nclip_sync::relay::Rid> =
            nclip_sync::relay::rids_around(&id.peer_id()).to_vec();
        if !handle.is_empty() && !pass.is_empty() {
            rids.extend_from_slice(&nclip_sync::rid::rids_around(handle, pass));
        }

        let expected = nclip_sync::relay::pinfile::lookup(&pin_path, &addr_str);
        match nclip_sync::relay::RelayClient::connect(addr, &id, &rids, expected) {
            Ok(client) => {
                failures = 0;
                set_status(SyncStatus::Connected);
                notify(true);
                note_last_ok(
                    &addr_str,
                    &nclip_sync::relay::peer_hex(&client.server_peer())[..8],
                );
                let info = client.register_info();
                let si = client.server_info();
                set_server_info(Some(ServerSummary {
                    addr: addr_str.clone(),
                    server_type: format!("{:?}", si.server_type),
                    version: si.version.clone(),
                    proto_major: nclip_sync::proto::PROTO_MAJOR,
                    proto_minor: si.proto_minor,
                    caps: si.caps,
                    max_rids: si.limits.max_rids,
                }));
                println!(
                    "동기화: 릴레이 접속 ok — {addr_str} · 서버 {:?} v{}(와이어 v{}.{} · 능력 {:#x} · RID 상한 {}) · 관측 주소 {:?} · UDP 포트 {}",
                    si.server_type,
                    si.version,
                    nclip_sync::proto::PROTO_MAJOR,
                    si.proto_minor,
                    si.caps,
                    si.limits.max_rids,
                    info.observed_tcp,
                    info.udp_port
                );
                if expected.is_none() {
                    if let Err(e) = nclip_sync::relay::pinfile::store(
                        &pin_path,
                        &addr_str,
                        &client.server_peer(),
                    ) {
                        eprintln!("동기화: 서버 핀 저장 실패({e}) — 다음 접속도 TOFU");
                    } else {
                        println!("동기화: 서버 핀 고정(TOFU) — {}", pin_path.display());
                    }
                }
                // ④ 상주 — ★ 인바운드 수락(종단 세션 → 이름 교환) + 알려진 기기 다이얼 +
                //   페어링 랑데부 탐색(09-03). 승인(DeviceList)·클립보드 전파는 다음 단.
                let client = std::sync::Arc::new(client);
                let gen = PEER_GEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                let me_peer = id.peer_id();
                let pair_rids: Vec<nclip_sync::relay::Rid> = if handle.is_empty() || pass.is_empty()
                {
                    Vec::new()
                } else {
                    nclip_sync::rid::rids_around(handle, pass).to_vec()
                };
                let mut last_dial = std::time::Instant::now() - DIAL_EVERY;
                // ★ 백오프 상태(09-04 과다 트래픽 예방) — 기기별 다음 시도 시각·간격, 페어링 탐색 간격.
                let mut dial_next: std::collections::HashMap<String, (std::time::Instant, u32)> =
                    std::collections::HashMap::new();
                let mut pair_fail = 0u32;
                let mut pair_next = std::time::Instant::now();
                // ★ 갱신 요청(10-15)이 랑데부를 1회 강제한다(온라인 기기가 있어도).
                let mut force_pair = false;
                loop {
                    if let Some(inc) = client.accept_incoming(Duration::from_secs(1)) {
                        if INBOUND_HS.load(std::sync::atomic::Ordering::Relaxed) >= INBOUND_MAX {
                            eprintln!(
                                "동기화: 인바운드 랑데부 폭주 — 동시 {INBOUND_MAX} 초과분은 버림"
                            );
                            drop(inc);
                            continue;
                        }
                        println!(
                            "동기화: 인바운드 랑데부(src RID {:02x}{:02x}…) — 종단 수락 시도",
                            inc.src[0], inc.src[1]
                        );
                        let (c, i, p, d) =
                            (client.clone(), id.clone(), proxy.clone(), dir.to_path_buf());
                        INBOUND_HS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let _ = std::thread::Builder::new()
                            .name("nclip-peer-in".into())
                            .spawn(move || {
                                struct Dec;
                                impl Drop for Dec {
                                    fn drop(&mut self) {
                                        INBOUND_HS
                                            .fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
                                    }
                                }
                                let _dec = Dec;
                                match nclip_sync::relay::accept_via(
                                    &c,
                                    inc,
                                    &i,
                                    true,
                                    Duration::from_secs(10),
                                ) {
                                    Ok(via) => run_peer(
                                        via.session,
                                        me_peer,
                                        &PEER_GEN,
                                        gen,
                                        p,
                                        d,
                                        "relay",
                                    ),
                                    Err(e) => eprintln!("동기화: 인바운드 수락 실패({e:?})"),
                                }
                            });
                    }
                    // ★ 갱신 요청(10-15 · 설정 "기기 목록 갱신" · 힌트 도착) — 백오프를 전부 비우고
                    //   지금 걸며, 페어링 랑데부도 1회 강제로 연다.
                    if RESCAN_REQ.swap(false, std::sync::atomic::Ordering::Relaxed) {
                        dial_next.clear();
                        last_dial = std::time::Instant::now() - DIAL_EVERY;
                        pair_next = std::time::Instant::now();
                        pair_fail = 0;
                        force_pair = true;
                        println!(
                            "동기화: 기기 다시 찾기 — 알려진 {} · 힌트 {} 즉시 다이얼 · 랑데부 1회 강제",
                            crate::devices::known_hex().len(),
                            crate::devices::hint_count()
                        );
                    }
                    if last_dial.elapsed() >= DIAL_EVERY {
                        last_dial = std::time::Instant::now();
                        let now = std::time::Instant::now();
                        // 알려진 기기 — 오프라인이고 **내 키가 작은 쪽**만 건다(글레어 회피 타이브레이크).
                        //   ★ 기기별 지수 백오프(10s → … → 5분) — 꺼진 기기에 매 10초 릴레이 Open을 던지지 않는다.
                        // ★ 힌트(10-15 · T-80) — 승인된 기기가 알려 준 PeerId는 **타이브레이크 없이** 건다
                        //   (상대가 구버전이면 나만 안다 · 글레어는 run_peer의 중복 세션 폐기가 흡수).
                        let targets = crate::devices::known_hex()
                            .into_iter()
                            .map(|h| (h, true))
                            .chain(crate::devices::hint_hex().into_iter().map(|h| (h, false)));
                        for (hex, known) in targets {
                            if crate::devices::is_online(&hex) {
                                dial_next.remove(&hex); // 붙었다 = 백오프 초기화
                                continue;
                            }
                            if known && me >= hex {
                                continue;
                            }
                            // 기기별 실패 횟수 → 정책 대기(성공 = 목록 초기화).
                            let (next, fails) = dial_next.get(&hex).copied().unwrap_or((now, 0u32));
                            if now < next {
                                continue;
                            }
                            let wait = policy().wait(fails + 1);
                            dial_next.insert(hex.clone(), (now + wait, fails + 1));
                            let Some(peer) = nclip_sync::relay::parse_peer_hex(&hex) else {
                                continue;
                            };
                            let (c, i, p, d) =
                                (client.clone(), id.clone(), proxy.clone(), dir.to_path_buf());
                            spawn_dial(format!("nclip-peer-dial-{}", &hex[..8]), move || {
                                match nclip_sync::relay::connect_via(
                                    &c,
                                    &i,
                                    &peer,
                                    true,
                                    Duration::from_secs(3),
                                ) {
                                    Ok(via) => run_peer(
                                        via.session,
                                        me_peer,
                                        &PEER_GEN,
                                        gen,
                                        p,
                                        d,
                                        "relay",
                                    ),
                                    Err(nclip_sync::relay::ViaError::NotFound) => {}
                                    Err(e) => {
                                        eprintln!("동기화: 기기 {}… 다이얼 실패({e:?})", &hex[..8])
                                    }
                                }
                                None
                            });
                        }
                        // 페어링 랑데부 — 만남 지점을 연다(서버는 최신 등록자에게 잇고, 내가 등록자면
                        //   "대상 없음"으로 돌아온다). 아무와도 안 붙었으면 지수 백오프로 자주 ·
                        //   ★ 누군가 붙어 있어도 **정책 상한 주기**(normal 5분)로 계속 연다(10-15 · T-80 —
                        //   3대째 기기가 지점에 서 있을 수 있다 · 아는 기기에 걸리면 run_peer가 중복으로 버린다) ·
                        //   갱신 요청은 1회 즉시.
                        let any_online = crate::devices::list().iter().any(|d| d.online);
                        if any_online {
                            pair_fail = 0; // 누군가 붙어 있으면 다음 탐색은 처음부터
                        }
                        // ★ 페어링 탐색도 같은 정책 — 상대가 없을 때 릴레이에 Open을 연타하지 않는다.
                        let pair_due = std::time::Instant::now() >= pair_next;
                        let forced = std::mem::take(&mut force_pair);
                        if !pair_rids.is_empty() && (pair_due || forced) {
                            pair_next = std::time::Instant::now()
                                + if any_online {
                                    policy().wait(u32::MAX) // = 상한(±지터)
                                } else {
                                    pair_fail += 1;
                                    policy().wait(pair_fail)
                                };
                            let (c, i, p, d) =
                                (client.clone(), id.clone(), proxy.clone(), dir.to_path_buf());
                            let rids = pair_rids.clone();
                            spawn_dial("nclip-peer-pair".into(), move || {
                                for rid in rids {
                                    match nclip_sync::relay::connect_rid(
                                        &c,
                                        &i,
                                        rid,
                                        Duration::from_secs(3),
                                    ) {
                                        Ok(session) => {
                                            run_peer(
                                                session, me_peer, &PEER_GEN, gen, p, d, "relay",
                                            );
                                            break;
                                        }
                                        Err(nclip_sync::relay::ViaError::NotFound) => {}
                                        Err(e) => {
                                            eprintln!("동기화: 페어링 랑데부 실패({e:?})");
                                            break;
                                        }
                                    }
                                }
                                None
                            });
                        }
                    }
                    // ★ 사용자 해제(09-03) — 세션을 버리고 스레드를 마친다.
                    if STOP_REQ.swap(false, std::sync::atomic::Ordering::Relaxed) {
                        set_server_info(None);
                        drop(client);
                        PEER_GEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        crate::devices::all_offline_via("relay");
                        set_status(SyncStatus::Stopped);
                        notify(false);
                        println!("동기화: 사용자 요청으로 연결 해제 — 다음 시작 때 재연결");
                        return;
                    }
                    if !client.is_alive() {
                        set_server_info(None);
                        server_hint = client.goaway_retry_after();
                        match server_hint {
                            Some(h) => eprintln!(
                                "동기화: 서버 종료 통지(Goaway) — {}s 뒤 재접속 힌트",
                                h.as_secs()
                            ),
                            None => eprintln!("동기화: 릴레이 세션 끊김 — 재접속"),
                        }
                        PEER_GEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        crate::devices::all_offline_via("relay");
                        notify(false);
                        break;
                    }
                }
            }
            Err(e) => {
                failures += 1;
                // ★ 서버 거절의 재접속 힌트(T-90 · 11-14)는 대기의 하한 — 서버가 부른 시간보다 일찍 두드리지 않는다.
                let hint = match &e {
                    nclip_sync::RelayError::Rejected {
                        retry_after_s: Some(s),
                        ..
                    } => Some(Duration::from_secs(u64::from(*s))),
                    _ => None,
                };
                let wait = hinted_wait(policy().wait(failures), hint);
                // ★ 와이어 v2(11-08 · ADR-0016): 세대 불일치·거절은 **말로** 알린다 — v1처럼 조용히 기능만 빠지는 길을 없앤다.
                //   화면 문구는 설정 창이 i18n으로(SyncFail 종류) · 콘솔은 한국어 한 줄.
                let failure = SyncFailure {
                    fail: SyncFail::from(&e),
                    retry_secs: wait.as_secs(),
                    failures,
                };
                eprintln!(
                    "동기화: 접속 실패({}) — {}s 뒤 재시도(실패 {failures}회 · 지수 백오프)",
                    failure.log_line(),
                    wait.as_secs()
                );
                set_status(SyncStatus::Failed(failure));
                notify(false);
                pending_wait = Some(wait);
            }
        }
        if STOP_REQ.swap(false, std::sync::atomic::Ordering::Relaxed) {
            println!("동기화: 사용자 요청으로 중단");
            set_status(SyncStatus::Stopped);
            tick();
            return;
        }
        // 끊김(성공 뒤 종료)도 한 번의 실패로 세어 같은 규칙을 탄다.
        let wait = pending_wait.take().unwrap_or_else(|| {
            failures += 1;
            hinted_wait(policy().wait(failures), server_hint.take())
        });
        std::thread::sleep(wait);
    }
}

/// 재시도 대기 = 백오프와 서버 힌트(`retry_after_s`) 중 긴 쪽(T-90 · 11-14 — 힌트는 하한 · 없으면 백오프 그대로).
fn hinted_wait(backoff: Duration, hint: Option<Duration>) -> Duration {
    hint.map_or(backoff, |h| backoff.max(h))
}

#[cfg(test)]
mod backoff_tests {
    use super::*;

    /// ★ D2(11-08) — 같은 사유의 재시도는 한 번만 · 사유가 바뀌면 다시 · 비운 뒤(성공) 같은 사유도 다시.
    #[test]
    fn same_failure_is_recorded_once_until_reason_changes_or_reset() {
        let mut last = None;
        let io = SyncFail::Io("Connection refused".into());
        assert!(fail_should_record(&mut last, &io), "첫 실패");
        assert!(!fail_should_record(&mut last, &io), "같은 사유 재시도");
        assert!(!fail_should_record(&mut last, &io));
        let pin = SyncFail::PinMismatch;
        assert!(fail_should_record(&mut last, &pin), "사유가 바뀜");
        assert!(!fail_should_record(&mut last, &pin));
        last = None; // 성공·중단 뒤
        assert!(
            fail_should_record(&mut last, &pin),
            "비운 뒤 같은 사유 = 새 사건"
        );
    }

    #[test]
    fn doubles_per_failure_and_caps() {
        let p = Backoff::NORMAL;
        assert_eq!(p.wait_raw(1).as_secs(), 5);
        assert_eq!(p.wait_raw(2).as_secs(), 10);
        assert_eq!(p.wait_raw(3).as_secs(), 20);
        assert_eq!(p.wait_raw(7).as_secs(), 300, "5×2^6 = 320 → 상한 300");
        assert_eq!(p.wait_raw(40).as_secs(), 300, "시프트 과다도 상한");
        assert_eq!(Backoff::EAGER.wait_raw(9).as_secs(), 60);
        assert_eq!(Backoff::from_setting("patient"), Backoff::PATIENT);
        assert_eq!(Backoff::from_setting("???"), Backoff::NORMAL);
        let w = p.wait(2).as_millis();
        assert!((8_000..=12_000).contains(&w), "±20% 지터 안: {w}");
    }

    /// ★ T-90(11-14) — 서버 힌트는 대기의 하한: 백오프보다 길면 힌트 · 짧으면 백오프 · 없으면 백오프.
    #[test]
    fn server_hint_is_lower_bound_of_wait() {
        let s = Duration::from_secs;
        assert_eq!(hinted_wait(s(5), Some(s(60))), s(60), "힌트가 길다");
        assert_eq!(hinted_wait(s(20), Some(s(5))), s(20), "백오프가 길다");
        assert_eq!(hinted_wait(s(5), None), s(5), "힌트 없음");
    }
}
