# 22 · `nexa-beep` 전달 원장 — 서버·와이어 변경 연락 창구

> **사용자 지시(2026-08-26)**: *"서버의 구동 방식이나 메시지 규약 변경이 필요한 상태가 되면 `nexa-beep`에 반영할 수 있도록 해당 내용을 전달해야 한다. 관련 내용을 정리해 두고 **모든 변경 사항 반영 시 검토 대상**으로 넣어라."*
>
> ★ **왜 필요한가** — nexa-clip은 릴레이 서버(`nexa-beepd`)와 와이어(`nbeep-relay`)를 **beep과 공유**한다([05 §3](05-multi-device-sharing.md#3-별도-릴레이-서버를-만들어야-하는가--아니다) · DP-1).
> 우리 쪽 사정으로 **서버가 바뀌어야 하는 상황**이 오면, 그건 **beep의 결정 영역**이다.
> 여기에 모아 두지 않으면 *"clip이 필요해서 서버를 고쳤는데 beep이 모른다"* 가 된다.

---

## 1. ★ 변경 반영 시 필수 점검 (체크리스트)

> **모든 커밋·설계 변경에서 이 세 줄을 통과시킨다.**

```text
[ ] 이 변경이 nexa-beepd(서버)의 코드·설정·기동 방식을 바꾸는가?
[ ] 이 변경이 nbeep-relay 와이어(C2s/S2c·상수·포트)를 바꾸는가?
[ ] 이 변경이 beep이 알아야 할 공유 규약(도메인 문자열·타이브레이크 등)을 건드리는가?
      → 하나라도 예 : §3 원장에 항목을 추가하고 상태를 [작성] 으로 둔다
      → 전부 아니오 : 그냥 진행
```

## 2. 판정 기준 — 무엇이 "전달 대상"인가

| 구분 | 내용 | 예 |
|---|---|---|
| **🔴 반영 필요**(beep이 고쳐야 함) | 서버 코드·상태 모델·와이어 메시지·상수·포트·운영 정책 | RID 맵을 1:N으로 바꾸기 · 새 `C2s` 메시지 · 포트 변경 · 상한/타임아웃 조정 |
| **🟡 공유 필요**(beep이 알아야 함) | 서버는 안 바뀌지만 **양쪽이 어긋나면 깨지는 규약** | 랑데부 도메인 문자열 · Noise prologue 규칙 · glare 타이브레이크 |
| **🟢 무관** | 클라이언트 내부 · UI · 저장 · 도메인 로직 | 보기 모드 · 설정 항목 · 리치텍스트 렌더러 |

> ★ **🟡을 빠뜨리는 것이 가장 위험하다.** 서버가 안 바뀌니 아무도 신경 쓰지 않는데,
> **한쪽이 나중에 값을 바꾸면 조용히 못 만나게 된다.**

## 3. 원장

> 상태: **[작성]** 초안 · **[전달]** beep에 알림 · **[반영]** beep에서 처리됨 · **[보류]** 지금은 불필요

| # | 항목 | 구분 | 상태 | 내용 |
|:--:|---|:--:|:--:|---|
| **I-1** | **앱 격리 — 랑데부 도메인 분리 + Noise prologue** | 🟡 공유 | **[반영]**(09-05 · beep `78a4035` 08-26 `rid_for` 주석 7줄 + beep `docs/44 §1` · 회신 44 §7-3 · prologue는 beep 미사용 — 채택은 X-11과 묶어 major) · ★ **clip 구현 반영**(09-03 — `nclip-sync`: 도메인 `nclip-rid-v1` · 종단 prologue `nexa-clip/1` · 서버 세션엔 미적용) | clip은 RID를 `"nclip-rid-v1"`, prologue를 `"nexa-clip/1"`로 쓴다. beep은 `"nbeep-rid-v1"` 유지. ★ **beep이 나중에 도메인 문자열을 바꾸면 격리가 깨지거나 충돌**하므로 *"이 문자열은 앱 식별자다 — 임의로 바꾸지 않는다"* 를 beep 쪽에도 남겨야 한다 → [07 §3-4](07-device-rendezvous.md#3-4--애플리케이션-격리--beep과-clip은-서로를-못-본다-사용자-확정-2026-08-26) · [DR-23](10-decision-record.md) |
| **I-2** | **공유 URID(한 RID에 기기 N대 등록)** | 🔴 반영 | **[보류]** | `nexa-beepd`의 `rids: HashMap<Rid, ConnId>`가 **1:1**이라 뒤 등록이 앞을 덮는다. 채택하려면 `HashMap<Rid, Vec<ConnId>>` + `Open` 팬아웃이 필요. ★ **지금은 기기별 RID로 회피**했으므로 서버 변경 없음 → [07 §3-1](07-device-rendezvous.md#3-1--결정적-제약--서버의-rid-맵은-1-rid--1-연결이다) · D-14 |
| **I-3** | **오프라인 큐(컨텐츠 서버 모드 ②)** | 🔴 반영 | **[보류]** | 릴레이는 *"버퍼가 아니라 파이프"* 라 **양쪽 동시 접속일 때만** 흐른다. 꺼진 기기가 나중에 받으려면 ADR-0013 모드 ②가 필요하고 **beep에서도 미구현**이다. clip이 먼저 필요해지면 **beep의 D-29 확정이 선행**돼야 한다 → [05 §2-2](05-multi-device-sharing.md#2-2-현재-상태--nexa-beep에서도-미구현) · D-11/D-16 |
| **I-4** | **glare 타이브레이크(양쪽 동시 `Open`)** | 🟡 공유 | **[전달]**(09-05 · **beep X-11 사용자 결정 대기** · beep 44 §7-2: 앱 계층 가드 `conversations.contains_key`는 "둘 다 죽고 다시" 비결정 — clip 규칙이면 `peer < me` 한 줄로 결정적 수렴) | 실코드 확인 범위에서 **beep 릴레이에 규칙이 없다**. clip은 *"`PeerId` 바이트 사전순으로 작은 쪽이 initiator"* 로 정한다(추가 왕복 0). **beep도 같은 문제를 갖고 있으므로** 같은 규칙을 쓰는 편이 낫다 → [07 §4-3](07-device-rendezvous.md#4-3--동시-상호-open-glare--타이브레이크가-필요하다) · D-15 |
| **I-5** | **`nbeep-relay` 크레이트 결합 방식** | 🟡 공유 | **[반영]**(09-05 · beep `92c92ab` nbeep-relay 머리말 고지 + 44 §7-4 절차 = 와이어 변경 커밋에 `[clip-sync]` 표식 · §7-5 공유 코드 변경 이력) · ★ **clip 내부 결정(09-03): 사본 채택** — CI 단독 빌드 때문에 path 의존 불가. `nclip-sync/*` 머리말에 "와이어 규약 공유 · beep과 동기 필수" 명기. beep 쪽 고지 완료(09-05) | UI 계층은 포크로 흡수했지만([DR-17](10-decision-record.md)), **relay는 와이어라 포크하면 갈라지는 순간 통신이 깨진다.** UI와 다른 판단이 필요하다 — path 의존 / 공유 크레이트 승격([DR-18](10-decision-record.md)) 중 택일 → D-8(relay 부분 미정) |
| **I-6** | **앱/버전 태그를 와이어에 싣기** | 🔴 반영 | **[보류]** | 서버가 앱별 통계·상한을 갖게 하려면 `C2s::Register`에 태그가 필요하다. ★ **지금은 불필요** — 격리는 I-1(도메인 분리)로 충분하고, 태그를 실으면 **서버가 앱 신원을 알게 되어** 봉투 원리가 한 겹 얇아진다 |
| **I-7** | ★ **공용 크레이트 `nexa-conf` — 설정 파일 권한(0600)** | 🟡 공유 | **[반영]**(beep `92c92ab` 09-05 · `nexa-conf` 0600 + beep 자체 `trust.seg`·`keys.seg` 등 7경로 확대) · clip 반영(09-05) · 전달문 [32 A-1](32-beep-handover.md) | `write_atomic`이 `fs::File::create`로 temp를 만들어 **umask 기본(0644/0664)** 그대로 rename된다 — 설정에 비밀이 실리면 같은 PC의 다른 계정·백업 도구에 노출. clip은 페어링 패스프레이즈가 평문으로 들어 실측 **664**였고 temp를 `mode(0o600)`으로 열도록 고쳤다(rename이 모드를 나른다 · Windows는 프로필 ACL이 같은 역할). ★ **beep 사본에도 같은 코드가 그대로**이고(`crates/nexa-conf/src/lib.rs`), 실측상 `settings.cfg`·`profile.sec`·`server.pin`·`trust.seg`·`keys.seg`가 **664**다 — beep이 그 파일들에 비밀을 담는지 판단해 이식 여부를 정하면 된다 |
| **I-8** | ★ **공용 크레이트 `nexa-conf` — 미지 키가 known이 되면 한 줄만** | 🟡 공유 | **[반영]**(beep `92c92ab` 09-05 · `serialize` known 우선 + 회귀 테스트) · clip 반영(09-05) · 전달문 [32 A-2](32-beep-handover.md) | `serialize`가 미지 키를 **무조건 뒤에 재방출**한다. 어떤 키가 나중에 등재되면(구버전이 미지 키로 보존 → 신버전이 known으로 씀) **같은 키가 파일에 두 줄** 남는다(clip 실측 5키 중복 · 마지막 줄이 이기는 파서라 값 자체는 무해하지만 파일이 계속 자란다). clip은 `known`에 있는 키의 unknown 줄을 건너뛰게 고쳤다. ★ **beep 사본도 동일** — 키를 새로 등재할 때 같은 증상이 난다 |
| **I-9** | ★ **beep → clip · `nbeep-relay` 선택적 PSK 경로(XXpsk3)** | 🟡 공유 | **[보류]**(09-06 · 와이어 무변경 → 사본 동기 **불요**) | beep ADR-0015(`feat/userid-handle` 병합 `1cfb9ff` 09-06)가 `connect_via_rids_first` · `hs_initiate(psk: Option)` · `accept_any → via_psk` 를 추가했다. **`C2s`/`S2c`·kind·상수·핸드셰이크 순서·`"nbeep-rid-v1"`·prologue 전부 그대로**(PSK는 Noise 패턴 내부 · 서버 통과) · beepd-v0.2.5 그대로 → `nclip-sync`가 맞출 것 없음. 흡수는 "승인 0회" 용도라 DR-39([09 §6-3](09-identity-and-pairing.md) 기기별 승인 유지)와 방향이 다르다 → T-45 사용자 결정 |
| **I-10** | **beep → clip 회신 대기 — ADR-0015 3건** | 🟡 공유 | **[전달]**(beep → clip 방향 · 09-06 beep journal "회신 예정" · 44 §7에 아직 미기재) | beep이 clip에 회신하겠다고 적은 것: ① `sync.passphrase` **평문 저장**(clip `settings.cfg` — beep은 KDF·래핑으로 감쌈) ② **도메인 등재** — beep `nbeep-user-*` 계열을 [07 §3-4](07-device-rendezvous.md) 앱 식별자 표에 나란히 ③ **XXpsk3 채택** 권유. 회신이 오면 이 행을 갱신하고 T-45에서 판단 |
| **I-11** | ★ **beep → clip · 보안 프로그램(AV·EDR·IDS) 탐지 가능성 검토(R-22)** | 🟡 공유 | **[수신]**(09-13 · beep `1d5428d` 09-10 검토 + `478c659` mac `arp -an` 스폰 폐지 · clip 대응 = **T-54**) | beep이 코드 전수 조사로 *"개별이 아니라 **조합**이 RAT 모양"* 을 정리했다(무서명 + 자동 실행 + 고정 리스너 + 고정 호스트 아웃바운드 + AMSI 동적 로드 · 순위 8건 · 지렛대 = 서명). ★ **clip 대조 결과**: 네트워크 축은 **clip이 더 조용**(멀티캐스트·ARP 이웃 유니캐스트·원시 소켓·AMSI·Toolhelp **전부 없음** · LAN = 브로드캐스트 비콘 47301/5초 · 릴레이 47300)이지만, **clip 고유 축**(클립보드 상시 감시 T1115 · 전역 단축키 · **키 입력 주입** · 포커스 창 조작)이 EDR 기준 **키로거/RAT 모양을 더 강하게** 만든다. ★ 또 beep R-22 ③(mac `arp -an` 13초 스폰)의 **clip 판이 더 심하다** — Linux Wayland에서 `wl-paste`를 **500ms~2s마다** 스폰(하루 4만~17만 exec). 서명 결정(T-48)은 두 제품 공통 지렛대 → **beep에 되돌려 줄 것 없음**(clip 내부 과제) |
| **I-12** | 🔴 **beep → clip · 와이어 v2 전환(ADR-0016 · 호환 포기) — 운영 서버 이미 v2** | 🔴 반영 | **[완료 · v0.2.7]**(11-08 · clip `e84a31a` → main `--no-ff` 병합 `32ac5ca` · 실서버 v2 접속 ✓ 16:20 · beep 44 §7-4 `[clip-sync]` 회신 해시 = `e84a31a` · **clip v0.2.7 배포 ✓** 07:32Z(release `42458959776` · 태그 = `42ad62f`) · beep 재최신화 `f683296` = 문서만 · 사본 바이트 동일) | beep `7d8e9c3`(11-08 15:25 KST · BEEPD-2 · `nbeep-relay` 어댑터 v2 코덱 교체 · v1 `C2s/S2c` 코덱 삭제) → 태그 **`beepd-v1.0.0`**(`146676f`) · release-server run `42457379431` ✓(07:05Z) → **`beepd.sosomlab.com` 운영 서버 v2 실측 ✓**(beep `950bc37` 16:12 · 서버 키 동일 = **핀 불변** · caps 0x5 · Welcome.limits 기본). clip `nclip-sync/relay.rs`(v1 사본)는 v2 서버에 **못 붙음** → 설치본 0.2.6의 원격 동기화는 전환 시각부터 끊김(11-08 이 Mac 설치본 = beepd TCP 연결 없음 관찰) · LAN 직결은 별도 경로. clip 할 일 = beep [docs/56 §5](../../nexa-beep/docs/56-adr-0016-beepd-wire-v2.md) — `nbeep-relay-proto` 사본 이식(골든 벡터 통과) · 서버 Noise prologue `b"nexa-beepd/2"`(종단 `nexa-clip/1` 유지) · `Hello{app="nexa-clip", app_version, caps}` · `Welcome.limits` 준수 · `Register{rids, ExclusiveLastWins}` · Reject(VersionMismatch)/Noise 실패 = "서버 세대 불일치 — 앱 업데이트 필요" 표시 · Error/Goaway 반영 · RID 도메인 `nclip-rid-v1` 유지 → **clip v0.2.7 재배포**(사용자 지시 11-08). 회신 = beep [docs/44 §7-4](../../nexa-beep/docs/44-nexa-clip-liaison.md) `[clip-sync]` 절차 · beep 44 §7-5에는 11-08 현재 전환 행 미기재(11-07 사전 고지 `f7354ac`까지) · 미결 = UDP 관측 프로브 `NBOB` v2 형식(56 §7) |
| **I-13** | **beep → clip · Goaway/Reject `retry_after_s` 재접속 힌트 이식(T-90)** | 🟢 clip만 | **[보류]**(11-14 · 전달 불요) | beep `fc64da9`(ADR-0016 다듬기 · 서버 `Goaway{retry_after_s}` 반영)를 clip `nclip-sync/relay.rs`에 이식(`ff254d7` · `goaway_retry_after()`) + clip은 `Reject`의 `retry_after_s`도 대기 하한으로(`RelayError::Rejected.retry_after_s` · `sync_cmd.rs` `hinted_wait`). ★ **와이어 무변경**(v2 코덱 사본의 기존 필드를 읽기만 · `C2s`/`S2c`·kind·prologue·RID 도메인 그대로) · 서버(`nexa-beepd`) 무관 · beep 공유 규약 무관 → beep에 되돌려 줄 것 없음 · clip v0.2.9 배포(11-14) |
| **I-14** | **clip → beep · 릴레이 클라이언트 내부 큐 상한(T-96)** | 🟡 공유 | **[작성]**(12-13) | clip `nclip-sync/relay.rs`(= `nbeep-relay` 사본)에 클라이언트 내부 큐 상한 추가(`de5a031` · 액터 `Cmd::Send` 송신 역압 `SendGauge` = min(2MiB, `limits.queue_bytes`) · 대기 ≤30초 · `ChEvent` 채널별 수신 상한 `RX_QUEUE_CAP` 64MiB(넘으면 그 채널 닫기) · 드레인 예산 `DRAIN_BUDGET` 256KB). **와이어·서버 동작·상수 변경 없음.** beep 원본에도 같은 무한 큐(액터 명령 채널 · 채널별 수신 채널)가 있을 가능성 — beep 쪽 판단 필요. 서버가 `rate_bps`/`queue_bytes` 초과 시 역압·버림·끊기 중 무엇을 하는지 clip에서는 미확인. beep 저장소는 건드리지 않음(사용자 승인 대상). |
|  | ↳ I-14 참고 — 릴레이 경로 실측(12-13 6차) | 🟢 clip만 | **[기록]**(전달 불요) | 릴레이 경로 실측 = **와이어·서버 무변경** · 공식 서버(beepd.sosomlab.com · Relay v1.1.0)로 시험 트래픽 ≈16MB(8MB × 2회) 보냄 · 8MB ≈7.1초(≈서버 기본 1MiB/s 한도)로 손실·끊김 없이 완주 · `SendGauge` 역압 동작 확인 · `RX_QUEUE_CAP` 초과 미관찰 — [journal 12-13 6차](journal/2026-12-13.md) |

---

## 4. 전달 방법

> ★ **전달할 내용은 [32 전달문](32-beep-handover.md)에 한 장으로 정리돼 있다**(09-05) — beep 담당자가 그대로 읽고
> 판단할 수 있게 항목별 *무엇 · 왜 · beep 어디 · 정할 것*을 자립적으로 적었다. 이 원장은 **추적(상태·이력)** 이 몫이다.


| 단계 | 내용 |
|---|---|
| 1 | 이 문서 §3에 항목 추가(상태 **[작성]**) · 근거 문서 링크 |
| 2 | ★ **beep 저장소에 전달** — `../nexa-beep/docs/10-decision-record.md`(결정) 또는 해당 ADR에 항목 추가. 상태를 **[전달]** 로 |
| 3 | beep 쪽에서 처리되면 **[반영]** 으로 바꾸고 **beep 커밋 해시**를 적는다 |
| 4 | clip journal에 한 줄 남긴다(무엇을·왜 전달했는지) |

> ⚠️ **beep 저장소를 직접 고치는 것은 사용자 승인 대상**이다 — 다른 프로젝트다.
> 이 문서에 정리해 두고 **사용자에게 알리는 것까지**가 우리 몫이다.

---

## 5. 지금 상태 — ✅ 전달 완료(09-05) · 남은 것

> ★ **[32 전달문](32-beep-handover.md)은 09-05에 beep에 건네졌고 beep `docs/44 §7`(09-05)이 항목별로 처리했다**(09-06 확인). 회신표 = beep 44 §7-3 · 공유 코드 변경 이력 = 44 §7-5 · 와이어 변경 고지 절차 = 44 §7-4(`[clip-sync]` 표식).

| 항목 | 결과 | 남은 것 |
|---|---|---|
| **I-1** 도메인 분리 | ✅ [반영] `78a4035` | — |
| **I-5** relay 사본 고지 | ✅ [반영] `92c92ab` | 와이어 변경 시 beep이 `[clip-sync]`로 알림 → 이 원장에 행 추가 · `nclip-sync` 사본 맞춤 |
| **I-7 · I-8** `nexa-conf` | ✅ [반영] `92c92ab` | — |
| **I-4** glare | ⏸ [전달] | **beep X-11 사용자 결정** — 채택 시 clip 규칙(PeerId 사전순 · D-15)과 같은지 확인 → [반영] |
| **I-9** relay PSK 경로 | [보류] | 동기 불요. 흡수 여부 = T-45 |
| **I-10** beep 회신 3건 | [전달](beep→clip) | 회신 도착 시 갱신 → T-45 |
| **I-11** R-22 탐지 가능성 | [수신](beep→clip) | clip 판 조사 완료(09-13) → **T-54**(Wayland `wl-paste` 스폰 축소 · 실측 · 서명 T-48) |

> 🟢 **clip 쪽 사용자 확인 대기는 없다**(09-06). 다음 사용자 결정은 T-45(beep 회신 후).
