# STATUS — 지금 상태 한 장

> 시간 역순. 상세는 [journal](journal/), 여기는 요약.

---

## 2026-12-27 1차 (mac) — v0.2.17 실기 1차: RDP 복사·붙여넣기 체감 양호 · 확정은 아님(T-111 🔶)

**상태**: 최신 배포 **v0.2.17** · 이 mac 설치본 **0.2.17**(Homebrew) · 두 Windows의 판은 미확인.
**결과**: 맥에서 RDP 두 대에 붙어 화면 캡처와 글을 복사·붙여넣기 → 사용자 "큰 문제없이" · 새 크래시 없음.
**남은 것**: 두 Windows 판 확인 · 진단 로그를 켜고 P2-33 · P2-34의 남은 항목 · P2-30 · P2-32 · Windows·Linux 회귀 · 장시간 메모리 → [journal 12-27](journal/2026-12-27.md).

---

## 2026-12-26 2차 (mac) — ★ v0.2.17 배포됨: 원격 데스크톱 복사·붙여넣기 멈춤 수정(Windows · 맥) · 실기 대기

**상태**: 최신 배포 **v0.2.17**(태그 `v0.2.17` = `c551dd0` · release `51877063520` 12/12 ✓(macos-x64 패키지 잡만 러너 미배정 뒤 2번째 시도) · 자산 15 · 공개 12-26 10:45 KST) · 맥 수정 병합 `ef4fe36`(코드 14 + 기록 7커밋) · ci `51876248127` ✓ 3 OS(macOS 488/0/3) · 이 mac 설치본은 (당시) 0.2.16.
**채널**: brew `03f7d60` ✓ · pkg.sosomlab.com APT·RPM ✓(linux-repo `51879459923`) · choco 설치본·포터블 = skip(0.2.15 우리 조치 대기 T-110) · winget = skip(0.2.11 PR 대기) → Windows는 GitHub Release 설치 파일로.
**12-26 2차 내용**: 맥 감시가 답 없는 앱을 기다리는 동안에도 고른 항목이 바로 붙고, 그동안의 복사도 이력에 들어온다 · 맥 순차 붙여넣기를 화면 스레드 밖으로(T-107) · RDP 그림은 동기화를 4초까지 먼저 기다림 · 3-OS 공통 = 섬네일을 화면 스레드 밖에서 만들기 · 큰 그림 저장 때 멈춤 줄이기 · 같은 그림을 다시 저장하지 않기 → 전체 표 [36 §4-2](36-clipboard-freeze-handover.md).
**검증 요약**(맥 Intel · `a4848a5`): test 488/0/3 · check-3os ✓ · mac-clip 11/0 · sync 11/0 · popup 8/0 · settings 9/0 · 25분 소크 = 글 유실 0/569 · 메모리 36.5~78.8MB에서 오르내림(개발 세션 측정).
**v0.2.17에 든 것**: 12-25 원격 멈춤 2단계와 나머지(`02fae1c`·`ee8ac8e`·`2f3e011`·`03fc9ac`) + 12-26 RDP 그림(`1fa1b31`) + 이 병합.
**남은 것**: 🔴 실제 RDP 효과 미확인 = [21 §15](21-manual-test.md) **P2-33 · P2-34**(+ P2-30 · P2-32) · 3-OS 공통 변경이 들어가 **Windows · Linux 회귀 확인 필요**(이 두 OS에서 e2e는 안 돌림) · 몇 시간 이상 켜 둔 메모리 미확인 → [journal 12-26](journal/2026-12-26.md) 2차.

---

## 2026-12-26 1차 (windows · LAPTOP-V3NOGHF6) — RDP에서 그림 복사 때 멈춤 수정 main 병합 · 미배포(v0.2.17 후보) · 실기 대기

**상태**: 병합 `1fa1b31` · ci `51814037677` ✓ 3 OS(macOS 478/0/5 · 1차) · 최신 배포 **v0.2.16** · 이 PC 설치본 0.2.16(이 수정 없음).
**내용**: 원격 데스크톱에서 같은 그림을 여러 형식으로 읽지 않음 · 동기화로 받은 그림이 RDP로 돌아와도 새 항목으로 넣거나 전파하지 않음(`af89532`·`831a7aa`·`20989e1`·`c78ba53`).
**검증 요약**: test 476/0/3 · check-3os ✓ · popup 8/0 · settings 9/0 · sync 11/0 · 격리 측정 = 비트맵은 한 번만 · Excel 셀 범위는 0번.
**남은 것**: 🔴 실제 RDP 효과 미확인 = [21 §15](21-manual-test.md) **P2-33**(맥과 두 Windows 모두 main 빌드 또는 v0.2.17 필요) · 한계 5가지 · T-112 → [journal 12-26](journal/2026-12-26.md). 그 밖의 채널·실기·다음 할 일은 아래 12-25 마감 그대로.

---

## 2026-12-25 마감 (windows · LAPTOP-V3NOGHF6) — ★ 최신 배포 v0.2.16 · 원격 멈춤 2단계와 후속 3건은 main에만(v0.2.17 후보) · 실기 대기

**상태**: 세 저장소 main = origin · nexa-ui `9e336cc` · nexa-license `f33ebef` · 최신 배포 **v0.2.16**(태그 `bbfdc71` · 자산 15) · 이 PC 설치본 **0.2.16**(20:53 교체) · mac 등 다른 PC 설치본은 미확인.
**미배포(v0.2.17 후보)**: 원격 세션 멈춤 2단계 `02fae1c` + 후속 `ee8ac8e` + 키 직후 여유·입력란 쓰기·choco 설명 `2f3e011` + 남은 UI 스레드 쓰기·응답 없는 창·압축 동기화 `03fc9ac` — 471/0/3 · check-3os ✓ · e2e 3종 ✓ · ci `51802489501` ✓ 3 OS(macOS 473/0/5 · 러너 미배정 1회 뒤 2번째 시도).
**채널**: brew ✓ · pkg.sosomlab.com APT·RPM ✓ · choco 설치본·포터블 🔴 0.2.15 = 우리 조치 대기(T-110 · 설명 문장은 main 반영 · **재제출·답글은 사용자 보류** · 무응답이면 ≈ 2027-01-25 자동 반려) · winget 0.2.11 PR #503763·#503764 모더레이터 승인 대기.
**사용자 실기**: P2-31(재기동 뒤 이력 유지 · 지금 가능) · P2-30(원격 세션 · mac도 0.2.16 필요) · P2-32(2단계 · 다음 릴리스 또는 main 빌드) · 그 밖의 적체 = [21 §15](21-manual-test.md) P2-18~29.
**🔶 진행 중 · 다음은 맥/리눅스**: 멈춤·대기 현상(**T-111**) — Windows 몫은 main 반영 · 실제 원격 세션 효과는 미확인 → ★ [36 인계 문서](36-clipboard-freeze-handover.md) · 할 일 = [TODO §0-1](TODO.md#0-1-진행-중--t-111-멈춤대기-현상).
**개발 다음**: T-111(맥/리눅스) · T-107(순차 붙여넣기만 남음) · T-103(본문 없는 항목 79개) · T-104(choco 하향 막기 · pin 안 걺 = 사용자 결정) · T-30 → [journal 12-25](journal/2026-12-25.md) 7차.

---

## 2026-12-25 4차 (windows · LAPTOP-V3NOGHF6) — 원격 세션 멈춤 2단계 후속 main 병합 · 미배포(v0.2.17 후보)

**상태**: nexa-clip main = origin(이 커밋 push 뒤) · 병합 `ee8ac8e` · ci `51784170009` ✓ 3 OS(macOS 472/0/5 · 러너 미배정 1회 뒤 2번째 시도) · 최신 배포 = v0.2.16 · 이 PC 설치본 0.2.16.
**내용**: `a6edc7b` 고른 항목의 게시는 버리지 않고 순서대로(T-106) · 붙여넣기 키를 보낼 때까지 다음 게시가 기다림 · 입력란 읽기 시한 700ms.
**검증 요약**: test 470/0/3 · check-3os ✓ · popup 8/0 · settings 9/0 · sync 11/0 · 격리 스테이션 = 글이 1.5초 늦게 오면 709ms에 포기(종전 1502ms).
**남은 것**: 🔴 P2-32 실기(T-106 판정 포함) · T-109(주입 직후 틈) · T-107(남은 UI 스레드 쓰기) · T-108 → [journal 12-25](journal/2026-12-25.md).

---

## 2026-12-25 3차 (windows · LAPTOP-V3NOGHF6) — 원격 세션 멈춤 2단계 main 병합 · 미배포(v0.2.17 후보)

**상태**: nexa-clip main = origin(이 커밋 push 뒤) · 병합 `02fae1c` · ci `51783146480` ✓ 3 OS(macOS 472/0/5 · 1차) · 최신 배포 = v0.2.16.
**내용**: 입력란 붙여넣기·우클릭은 평문만 읽음(`597faf5`) · 팝업 선택·메인 창 복사·트레이 최근 항목의 게시는 UI 스레드 밖에서, 붙여넣기 키는 게시가 끝난 뒤(`01ebe23`) · Windows 쓰기 열기 재시도 합 140ms.
**검증 요약**: test 470/0/3 · check-3os ✓ · popup 8/0 · settings 9/0 · sync 11/0 · 격리 스테이션 = 그림이 1.5초 늦게 오는 앱에서 1504ms → 0.2ms.
**남은 것**: 🔴 P2-32 실기(붙여넣기 순서 · 원격 세션) · T-106(→ 4차에서 수정) · T-107(남은 UI 스레드 쓰기) · T-108 → [journal 12-25](journal/2026-12-25.md).

---

## 2026-12-25 2차 (windows · LAPTOP-V3NOGHF6) — ★ v0.2.16 배포됨: 이력이 옛 상태로 되돌아가던 것 수정 + 감시 읽기 줄이기

**상태**: nexa-clip main = origin(이 커밋 push 뒤) · 태그 `v0.2.16` = `bbfdc71` · release `51754444156` 12/12 ✓(brew 잡만 러너 미배정 3회 뒤 4번째 시도) · 자산 15 · nexa-ui `9e336cc` · nexa-license `f33ebef` · 이 PC 설치본 = (당시) 0.2.11 → 20:53에 0.2.16 교체.
**내용**: `58e59e0` 색인의 찢긴 레코드 하나 때문에 그 뒤 기록이 전부 사라지던 것(저장 형식 변경 없음 · 이미 지워진 기록은 복구 안 됨) + `aaa087a` 감시 읽기 시간·횟수 줄이기(1차).
**채널**: brew `14703da` ✓ · pkg.sosomlab.com ✓ · choco 설치본·포터블 skip(0.2.15 미승인 · 우리 조치 대기 T-110) · winget skip(0.2.11 PR OPEN).
**검증 요약**: 새 시험 3(수정 전 3/3 실패 확인) · test 470/0/3 · check-3os ✓ · popup-cmd-e2e 8/0 · CI 3-OS ✓(mac 감시 시험 첫 실행 포함).
**남은 것**: P2-31(재기동 뒤 이력 유지) · P2-30(원격 세션) · T-103~T-105 → [journal 12-25](journal/2026-12-25.md).

---

## 2026-12-25 1차 (windows · LAPTOP-V3NOGHF6) — 원격 세션 복사·붙여넣기 멈춤: 감시 읽기 0·1단계 · Windows 검증 ✓ · 효과 미확인

**상태**: 브랜치 `fix/clip-read-yield-12-25`(`aaa087a` 개발 · `a5803e0` fmt 협업 · 기록) · main 병합 `a29f732` · v0.2.16 배포(2차).
**내용**: 남의 복사는 100ms 양보 뒤 1회만 읽음 · 자리 잡기는 재읽기 대신 번호 비교 · 우리 쓰기는 즉시 1회 · 빈 클립보드 하트비트 후퇴 · 읽기 소요 시간 줄(300ms 이상이면 항상) · mac 재게시 폭주 물러서기(T-99).
**검증 요약**: test 467/0/3 · 3-OS clippy ✓ · popup-cmd-e2e 8/0 · sync-cmd-e2e LAN 11/0 · 격리 윈도 스테이션에서 복사당 읽기 1회.
**남은 것**: 🔴 P2-30 실기(원격 세션에서 멈춤이 줄었는지 · 재적재 승격 · mac 실행) → [journal 12-25](journal/2026-12-25.md).

---

## 2026-12-22 1차 (mac · MacBookPro16) — ★ v0.2.15 배포됨: 고정 항목 내용이 바뀌던 것 수정 + 12-13 대기분

**상태**: nexa-clip main = origin(이 커밋 push 뒤) · 태그 `v0.2.15` = `9139bd3` · release `50832174053` 12/12 ✓ · 자산 15 · 미커밋 0 · 이 mac 설치본 = **0.2.14 실행 중**(0.2.15 교체 대기).
**내용**: `1345a4e` 맨 앞 항목(고정 포함)을 같은 앱의 다른 내용이 덮던 것 — 다음 장면 교체에 시간 창(2초)·고정 보호·내용 확인 · 전부 0바이트인 캡처는 넣지 않음 + 12-13 대기분(T-100 · T-96 · T-101 1차 · 시험 스위치 2종 · `clip.pushn` · 스크립트).
**채널**: brew `1773f69` ✓ · pkg.sosomlab.com 발행 `50832934303` ✓ · choco 설치본·포터블 **0.2.15 제출**(검수 대기) · winget skip(0.2.11 PR #503763·#503764 OPEN).
**검증 요약(12-22)**: 재현 시험 4(수정 전 실패 확인) · test 465/0/2 · check-3os ✓ · ci `50832166933` ✓ · 실기 ☐.
**남은 것**: P2-29 실기(사용자 · 설치본 교체 뒤) · **T-102** "고정 해제" 미재현(Windows 색인 로그 확인) · P2-28 눈 판정 · T-98 · T-30 → [journal 12-22](journal/2026-12-22.md).

---

## 2026-12-13 9차 (windows · LAPTOP-V3NOGHF6) — 마감: 세 저장소 origin 일치 · CI ✓ · 설치본 0.2.14 · 남은 것 = P2-28 · T-98

**상태**: nexa-clip main = origin(이 커밋 push 뒤) · nexa-ui `6d7d7f5` · nexa-license `f33ebef` · 미커밋 0 · 오늘 브랜치 3개 = main에 반영(test-isolate는 rebase 해시 `6822a28`) · 실행 중 = 설치본 **0.2.14**(PID 22316 · ⚠ 협업이 재기동해 승격·VS Code Job 상속 → VS Code 종료 뒤 트레이 종료 → 시작 메뉴 재실행 권장).
**다음 릴리스 대기분(v0.2.15 후보)**: T-100 · T-96 · T-101 1차 + 시험 스위치 2종(`NEXA_CLIP_TEST_ISOLATE` · `NEXA_CLIP_TEST_NO_LAN`) · 기동 명령 `clip.pushn` · `scripts/sync-cmd-e2e.sh`(LAN·릴레이·④) · `scripts/win-e2e.ps1` 승격 셸 처방(keybd_event · Alt 탭 재시도).
**검증 요약(12-13)**: test 462/0/3 · check-3os ✓ · sync-cmd-e2e LAN 10~11/0 · relay 10/0 ×2 · win-e2e **8/8** · CI 전부 ✓.
**남은 것**: P2-28 팝업 깜빡임 눈 판정(사용자 · 포커스 정상 확인됨) · T-98 메인 창 소크(다른 PC Linux VM) · T-30 착수(사용자 결정) → [journal 12-13 9차](journal/2026-12-13.md).

---

## 2026-12-13 8차 (windows · LAPTOP-V3NOGHF6) — Windows E2E 8/8 ✅ · 입력 수단 수정 `a1e9879` · S5 `9d39bfc`

**Windows E2E**: 실행 4회 · 원인 = **승격 셸**(elevated=True)에서 SendKeys가 전역 단축키·winit 팝업 Enter를 못 보냄(확인) → `keybd_event` 화음으로 S3 0.19s · S4 붙여넣기 ✓ ×2 · 팝업 전면·활성·포커스 정상(v0.2.14 포커스 회귀 아님) · S5 포그라운드 잠금 = 우리 창 전면일 때만 Alt 탭 재시도(`9d39bfc`) → ✅ **12-13 단일 실행 8/8**(02:46 · 승격 셸).
**설치본**: 0.2.14 · PID 22316(실행마다 재기동) · HKCU Run 설치본.
**다음**: push ✓(`76cb247..4b74de5` · ci `49006209557` ✓) · P2-28 눈 판정 · T-98(다른 PC) → [journal 12-13 8차](journal/2026-12-13.md).

---

## 2026-12-13 7차 (windows · LAPTOP-V3NOGHF6) — 큰 폭주 ④ · T-100 종결(안전망) · main 병합 `6ebbdd1` · push `85d95aa..86751fd`

**변경**: `sync-cmd-e2e.sh` 판정 ④ 큰 폭주(LAN · 1MB×12) — `cf6e59e`(스크립트만).
**검증**: CI `85d95aa` `49002345027` ✓ · LAN **11/0 ×2**(④ 수신 4건 · 마지막 도착 · 셸 생략 0).
**판정**: T-100 셸 대기 칸 덮어쓰기는 어떤 폭주에서도 0 → 폭주는 T-96 1/3이 흡수 · T-100은 broadcast가 막힐 때의 안전망(단위 시험 6건) = **종결** · T-96 3/3도 단위 시험으로 종결 제안.
**남은 것**: win-e2e 재실행(설치본 잠시 종료 + 관리자 pwsh 없음) · T-98(다른 PC Linux VM · 이 PC는 WSL·VM 없음) · P2-28 눈 판정 · push = 사용자 확인 대기 → [journal 12-13 7차](journal/2026-12-13.md).

---

## 2026-12-13 6차 (windows · LAPTOP-V3NOGHF6) — 릴레이 경로 실측 ✅ · 설치본 0.2.14 · main 병합 `007b56b` · push `22ac5d6..85d95aa`

**변경**: LAN 끄기 시험 스위치 `NEXA_CLIP_TEST_NO_LAN` · `sync-cmd-e2e.sh` 릴레이 모드(`SYNC_E2E_RELAY=<서버>` · 8MB) · 시각 정규식 수정 — `7ba4a31` · `dba1129`.
**검증**: test 462/0/3 · check-3os ✓ · LAN 10/0 · **relay 10/0 ×2**(beepd.sosomlab.com · 폭주 최신 도착 · 8MB ≈7.1초 · 손실·끊김 0).
**설치본**: **0.2.14**(0.2.13에서 교체 · PID 21620 · HKCU Run 설치본) · win-e2e = S1·S2 ✓ / S3 안전 중단(관리자 pwsh가 앞) / S4~S8 미실행.
**다음 릴리스 대기분(v0.2.15 후보)**: T-100 · T-96 · T-101 1차 + 시험 스위치 2종(`NEXA_CLIP_TEST_ISOLATE` · `NEXA_CLIP_TEST_NO_LAN`) · `clip.pushn` · `sync-cmd-e2e.sh`(LAN·릴레이).
**남은 것**: P2-28 눈 판정(사용자) · win-e2e 재실행(관리자 창 없을 때) · T-98(Linux VM) · `RX_QUEUE_CAP` 초과·T-100 덮어쓰기 실측 미관찰 · push = 사용자 확인 대기 → [journal 12-13 6차](journal/2026-12-13.md).

---

## 2026-12-13 5차 (windows · LAPTOP-V3NOGHF6) — 동기화 비접촉 실측 ✅(LAN) · main 병합 `feb8fcf`

**변경**: 시험 격리 스위치 `NEXA_CLIP_TEST_ISOLATE`(감시 스냅숏 버림 · 수신·사전 캐시 게시 생략) · 기동 명령 `clip.pushn:<바이트>` · `scripts/sync-cmd-e2e.sh`(격리 프로필 2개 LAN 직결 · 10판정) — `6822a28`.
**검증**: test 462/0/3 · check-3os ✓ · sync-cmd-e2e **10/0 ×2**(단건 · 폭주 30건 → 3 보냄·27 건너뜀·최신 도착 · 3MB 조립) · popup 8/0 · settings 9/0 · 사용자 클립보드·설치본 접촉 0.
**다음 릴리스 대기분(v0.2.15 후보)**: T-100 · T-96 · T-101 1차(12-13 3차) + 시험 격리 스위치·sync-cmd-e2e.sh(5차).
**남은 것**: 릴레이 경유 실측(선행 = LAN 끄기 시험 스위치 · 사용자 결정) · T-100 덮어쓰기 경로 실측 미관찰(단위 시험만) → [journal 12-13 5차](journal/2026-12-13.md).

---

## 2026-12-13 3~4차 (windows) — T-100 · T-96 동기화 큐 상한 코드 ✅ · 병합 `fb0eafb` · push `f010cc3..fb0eafb` · ci `48999157960` ✓ · `db0bc8e` ci `48999215575` ✓ · 미배포 = v0.2.15 후보

**변경**: 전파 워커 동시 1개·최신 한 건(`05afff8`) · 피어별 최신 한 칸(`0512387`) · 릴레이 액터 송신 역압·채널별 수신 상한 64MiB(`de5a031`) · T-101 1차(`b5a057b`).
**검증(Windows)**: test 462/0/3 · fmt · check-3os ✓ · Release 2.54 MB · E2E 3종 ✓ · 유휴 WS 9.8 MB.
**남은 것**: 동기화 2-인스턴스 폭주 실측 · 릴레이 큰 항목 실기(이 PC 불가 — 수신이 사용자 클립보드를 덮음) · [22 I-14](22-upstream-beep-liaison.md) beep 판단.
**상세**: [journal 12-13 3차](journal/2026-12-13.md).

---

## 2026-12-13 2차 (windows) — Windows 시험 전 단계 통과(v0.2.14 상당 · 설치본 비접촉)

**결과**: test 451/0/3 · fmt ✓ · check-3os ✓(rustc 1.100.1) · Release 2.53 MB · popup-cmd-e2e 8/0 · settings-cmd-e2e 9/0 · endsession ✓ · 콜드 스타트 56~156 ms · 유휴 WS 9.7~11.1 MB.
**보류**: `win-e2e.ps1`(실제 클립보드·전역 단축키) · P2-28 눈 판정 = 설치본 종료/교체 사용자 결정 대기.
**상세**: [journal 12-13 2차](journal/2026-12-13.md).

---

## 2026-12-13 1차 (windows) — 세션 재편 · 저장소 최신화 · 착수 후보·외부 상태 점검

**상태**: clip `90b5df0` → `f010cc3`(126 ff) · nexa-ui `6d7d7f5`(+14 · 빌드 미확인) · nexa-dir3 +58 · nexa-beep +158 · 시험 실행 없음.
**외부**: choco 포터블 0.2.12 Pending Automated Review(0.2.11까지 Approved) · 설치본 0.2.10 Approved(11-18) · 0.2.11 "Ready" · winget #503763·#503764(0.2.11) 병합 대기 · ci ✓ · release v0.2.14 ✓.
**이 PC**: 설치본 0.2.10 실행 중(최신 0.2.14) → 교체 + **P2-28 Windows 팝업 깜빡임 실기** = 사용자 결정 대기.
**상세**: [journal 12-13](journal/2026-12-13.md).

---

## 2026-12-12 7차 (mac) — ★ **v0.2.14 배포됨**(release `48986946654` 12/12 ✓ · 자산 15 · 태그 `9406cff`) · 팝업 앞 빈 창 깜빡임 수정

**상태**: main = origin(+ 이 기록) · ci `48986751016` ✓ · GitHub Release v0.2.14(12-12 14:45Z) · 1차에 전부 성공.
**내용**: 사용자 신고("팝업 띄울 때 창 하나가 떴다 사라진 뒤 팝업이 뜬다" · Windows) → `fbf957f`(병합 `543a874`) 팝업을 **숨긴 채 만들고 첫 그리기 뒤에 보임**(`popup_win::open` · Windows만 한 번 더 그리기) · 원인은 **추정**(창 표시 → 투명도 적용 → 첫 그리기 사이 빈 구간 · v0.2.6부터) · mac에서는 수정 전에도 재현 안 됨.
**검증**: mac 녹화 = 한 프레임 완성 · popup-cmd-e2e 8/8 · test workspace 450/0/2 · check-3os ✓ · ⚠️ **Windows 해소 여부 미검증**.
**채널**: brew `97e8d46` ✓ · pkg.sosomlab.com APT + RPM 0.2.14 ✓(linux-repo `48987293935`) · choco 설치본(0.2.11 미승인)·포터블(0.2.12 미승인)·winget(0.2.11 PR 병합 대기) = skip.
**☐ 다음**: Windows 실기 [21 §15](21-manual-test.md) P2-28(팝업 깜빡임) · X11 실기 · 설치본 0.2.14 교체 · choco·winget 검수 · P2-26·27 · T-94 실기 → [journal 12-12 7차](journal/2026-12-12.md).

---

## 2026-12-12 6차 (mac) — ★ **v0.2.13 배포됨**(release `48983423433` 12/12 ✓ · 자산 15 · 태그 `464de84`) · 창 캡처 진짜 원인 = 창 투명도

**상태**: main = origin(+ 이 기록) · ci `48983190614` ✓ · GitHub Release v0.2.13(12-12 14:09Z) · 1차에 전부 성공.
**내용**: 사용자 재신고("0.2.12에서 최상위 고정을 꺼도 Shottr 창 캡처가 안 잡힌다") → 실측(Dock on/off × 투명도 5/0)으로 **원인 = 창 투명도**(`NSWindow` alphaValue < 1 → `kCGWindowAlpha` < 1 → 캡처 도구가 후보에서 뺌 · Dock·최상위 고정 무관) → `68e8a03`(병합 `babb5ea`) mac 창 알파 1.0 고정 + 창 틀 뷰 알파 · 수정 후 투명도 40에서 Shottr가 우리 창 캡처 ✓ · Windows·X11 변경 0 · `2290b16`(창 층 · v0.2.12)은 원인이 아니었음(유지 · 필요 여부 미검증).
**검증**: test workspace 450/0/2(클립보드 시험 제외) · check-3os ✓ · popup-cmd-e2e 8/8.
**채널**: brew `4ec30ff` ✓ · pkg.sosomlab.com APT + RPM 0.2.13 ✓(linux-repo `48983796451`) · choco 설치본(0.2.11 미승인)·포터블(0.2.12 미승인)·winget(0.2.11 PR 병합 대기) = skip.
**☐ 다음**: 사용자 실기 = 화면 투명 효과·그림자([21 §15](21-manual-test.md) P2-26) · 설치본 0.2.13 교체 · choco·winget 검수 · T-94 "Windows App" 상주 실기 → [journal 12-12 6차](journal/2026-12-12.md).

---

## 2026-12-12 5차 (mac) — ★ **v0.2.12 배포됨**(release `48980539374` 12/12 ✓ · 자산 15 · 태그 `2c136f6`)

**상태**: main = origin(+ 이 기록) · ci `48980320023` ✓ 3-OS · GitHub Release v0.2.12(12-12 13:38Z) · 1차에 전부 성공.
**내용**: `2290b16`(mac 최상위 고정 창 캡처 — 포커스 동안 일반 층) + `92b6df7`(팝업 보기 전환 키 · `ui.popup_view` 저장) · 검증 = test workspace 450/0/2(클립보드 시험 제외 · T-101) · check-3os ✓ · popup-cmd-e2e 8/8.
**채널**: brew `5d4b80e` 0.2.12 ✓ · pkg.sosomlab.com APT + RPM 0.2.12 ✓(linux-repo `48980836769`) · choco **포터블 0.2.11 승인(12-12)** → 0.2.12 제출(스캔 대기) · choco 설치본 0.2.11 = 스캔 "Flagged as a Note" · 미승인 → 0.2.12 skip · winget 0.2.11 PR #503763·#503764 병합 대기 → 0.2.12 skip.
**☐ 다음**: 이 mac 설치본(0.2.11 실행 중) 0.2.12 교체 + 실기 P2-26·27 · choco 설치본 0.2.11 승인 · winget 병합 · T-94 "Windows App" 상주 실기 → [journal 12-12 5차](journal/2026-12-12.md).

---

## 2026-12-12 4차 (mac) — mac 최상위 고정 창 캡처 수정 · 팝업 보기 전환 키 → main 로컬 병합 `8e5f288`(**미push**)

**상태**: main = origin보다 앞섬(병합 `8e5f288` + 이 기록 · **push는 사용자 지시 대기**) · 미배포 = v0.2.12 후보.
**내용**: ① `2290b16` mac에서 `ui.always_on_top`=on인 우리 창이 창 캡처 도구(Shottr)에 안 잡히던 것 — macOS는 창 레벨 = 창 층이라 floating(층 3)을 건너뜀 → 우리 창 묶음에 포커스가 있는 동안은 일반 층(실측 layer 0 ↔ 3) · Windows·X11 무관 ② `92b6df7` 팝업에서도 보기 전환 키(`key.view_*` · 기본 Alt+1/2/3) · 바꾼 보기는 `ui.popup_view`에 저장 · popup-cmd-e2e 8/8.
**검증**: `cargo test -p nexa-clip` 84/0/1 · check-3os ✓(전체 workspace 시험은 T-101 때문에 생략).
**☐ 다음**: push(사용자 지시) · 사용자 실기 [21 §15](21-manual-test.md) P2-26(Shottr · "아무 창" 호버 모드 미확인) · P2-27(팝업 Alt+숫자) · 3차 잔여(winget 병합 · choco 스캔·승인 · mac 0.2.11 "Windows App" 실기) → [journal 12-12 4차](journal/2026-12-12.md).

---

## 2026-12-12 3차 (mac) — v0.2.11 게시 검수 진행 재조회 · 정리 · 문서만

**상태**: main = origin(+ 이 기록) · 코드 변경 0 · 시험 인스턴스·임시 파일 0 · 이 mac 설치본 = brew 0.2.11 · 미실행.
**채널**: winget **#503763·#503764 OPEN · `Validation-Completed`**(검사 01~07·09·10 + cla 전부 pass · `Azure-Pipeline-Passed` · `New-Package` · 설치 검증 통과 — 0.1.3 때의 Executable-Error 재발 없음) · choco 설치본·포터블 **0.2.11 = 자동 검증·패키지 시험 통과 · 스캔 대기**(댓글 없음 · 미승인) · brew `6d4a1ba` · pkg.sosomlab.com APT + RPM 0.2.11 = 변동 없음.
**기타**: T-101 = 원인 확정(`nclip-plat` clipboard 왕복 시험이 실제 클립보드를 덮음) · 사용자 고지함.
**☐ 다음**: winget 모더레이터 병합 · choco 스캔·승인 · 이 mac 설치본 0.2.11 재가동 + "Windows App" 실기(T-94 잔여) → [journal 12-12 3차](journal/2026-12-12.md).

---

## 2026-12-12 2차 (mac) — ★ **v0.2.11 배포됨**(release `48827916693` 12/12 ✓ · 자산 15 · 태그 `e2477f7`)

**상태**: main = origin(+ 이 기록) · GitHub Release v0.2.11(12-11 17:05Z) · 1차 실행은 macos-arm64 러너 미배정 → 실패 잡 재실행으로 12/12.
**채널**: brew `6d4a1ba` cask 0.2.11 ✓ · pkg.sosomlab.com APT + RPM 0.2.11 ✓(linux-repo `48832424903`) · choco 설치본·포터블 **0.2.11 Submitted**(Pending · 댓글 없음) · winget 새 PR **#503763·#503764 OPEN**(Manifest Validation ✓ · 05~10 진행 중 · 1.28.0 첫 제출 · header 최근 병합분과 동일).
**내용**: 11-16 대기분 5 + `b383250`(T-93) + `188742b`(T-94 mac 228GB 폭주 수정).
**☐ 다음**: winget PR 라벨·병합 · choco 0.2.11 승인 · 이 mac 설치본(brew 0.2.11로 교체됨 · 미실행) 재가동 + "Windows App" 실기 → [journal 12-12 2차](journal/2026-12-12.md).

---

## 2026-12-12 (mac · MacBookPro16) — ★ mac 설치본 0.2.10 메모리 폭주(228GB) 원인 확정·수정(`188742b`) · ★ **v0.2.11 태그**(`e2477f7` · release 진행 중)

**상태**: main `e2477f7`(chore(release) v0.2.11 · push ✓ · ci `48824726116` ✓ 3-OS) + 이 기록 · 태그 `v0.2.11` push → **release 워크플로 진행 중** · 개발 보고 `cargo test --workspace` 454/0/2 · check-3os ✓ · 시험 인스턴스·임시 파일 정리 완료 · 설치본은 꺼진 상태.
**원인**: 19일 누적이 아니라 **12-11 00:52~01:54 1시간 단일 폭주**(≈64MB/초) — "Windows App"(원격 데스크톱) 클립보드 공유가 같은 그림(PNG 0.47MB + TIFF 32.9MB)을 내용 변화 없이 계속 재게시 → 감시 전달(≈3.4건/초) > 메인 처리(≈1.6건/초) → winit 이벤트 큐(상한 없음)에 스냅숏 적체. T-93(검색 색인)과 별개.
**수정**: `2911f11` 캡처 대기 줄 상한(8개/64MB · `capq.rs`) + 맨 앞과 같은 내용 재캡처 건너뜀 · `7a6df9a` 빈 클립보드 재시도 후퇴 · `be5ada3` data_dir 검사 캐시 · `95af507` store_dump.
**실측(협업)**: 조건 A(html 30MB + text 10MB · 100ms · 120초) 수정 전 main **7MB → 2.8GB**(≈23MB/초) → 수정 후 14 → 16MB 평탄 · 작은 내용(글·3MB 이미지·창/팝업 100회·빈 클립보드)은 수정 전에도 평탄 · 회귀 (가)(나)(다) ✓ · 부하 중 SIGTERM 0.7초 ✓ → [journal 12-12](journal/2026-12-12.md).
**사고**: 수정 전 빌드 부하 시험 중 트레이가 멎어 사용자가 강제 종료(01:14) → 수정 전 부하 시험은 ≤60초.
**게시 사전 조사**: choco 설치본 **0.2.10 승인(11-18 · T-78 해소)** · 포터블 0.2.10 승인(trusted) · 🔴 winget 0.1.6 PR 2건 Stale로 닫힘(미병합) → 이번이 1.28.0 첫 제출 · brew·pkg 0.2.10.
**☐ 다음**: release 결과 · 채널별 사후 확인(2차) · 설치본 0.2.11 교체 · mac 실기("Windows App" 연 채 상주 · T-94 잔여) · T-99~101.

---

## 2026-12-11 2차 (linux · VM) — ★ 장기 실행 메모리 증가: 3-OS 공통 검색 색인 누수 수정(`b383250` · v0.2.11 후보) · Linux 소크 실측

**상태**: main `b383250`(+ 이 기록) · ci `48803395789` ✅ 3 OS · nexa-ui `6d7d7f5` · V1 453/0 · check-3os ✓ · 설치본 0.2.10 PID 3455 1h15m RSS 12.4MB(증가 없음).
**원인·수정**: 상한 축출 때 `search_idx`(항목당 ≤256KB)·thumbs·xfer 행 미정리 → `3d47b17` `forget_side_tables` · 조건부 `1711b48` imgdec·Linux 클립보드 자식 회수 · 소크(c′) 기준선 **+325MB/1000복사 → 수정본 ≈0** · (a)(b)(c) 평탄 → [journal 2차](journal/2026-12-11.md).
**mac(미확정)**: softbuffer #333 Surface drop 레이어 잔존(수정 PR #355 미릴리스) · winit 0.30 핸들러 autoreleasepool 없음 · 판정 = 사용자 실기.
**v0.2.11 후보**: 11-16 대기분 5건 + `b383250`.
**☐ 다음**: T-94 mac 실기(사용자) · T-95 softbuffer · T-96 큐 상한 · T-97 Wayland 소크 · T-98 메인 창 소크.

---

## 2026-12-11 (linux · VM) — 저장소 최신화(168커밋 뒤 → `e2b021f`) · 진행사항 최신화 · 코드 변경 0

**상태**: main `e2b021f` → 이 차수 문서 병합 · nexa-ui `6d7d7f5`(⚠️ 11-18 기록 `71b72b6` 뒤 **39커밋** · textbox 긴 줄 성능 · clip 빌드 미확인) · nexa-license `f33ebef` · CI `44120580908` ✓ · 이 VM 설치본 **0.2.10** 상주 · VM의 옛 미커밋 3파일 = origin 반영분이라 stash 보관.
**☐ 다음**: nexa-ui 반영 뒤 clip V1 · 스토어 규칙 A 확인(T-78) · 11-18 보류 그대로 → [journal 12-11](journal/2026-12-11.md).

---

## 2026-11-18 (win · LAPTOP-V3NOGHF6) — 상태 점검 · 콘솔 창 조사(nexa-clip 아님) · 코드 변경 0

**상태**: main `ff9e34e` = origin · clean · nexa-ui `71b72b6` · nexa-license `f33ebef` · CI `43746510365` ✓ · 실행 중 = 설치본 **0.2.10**(PID 13404) · HKCU Run = 설치본 경로(보류 해소) · 다음 릴리스 대기분 5건(11-16) 그대로.
**스토어(규칙 A)**: ★ choco 포터블 **0.2.10 승인(11-15)** · 설치본 `nexa-clip` 0.2.10 = 검수 중(Validation Passed · Scan "Flagged as a Note" · moderation 대기) · winget 0.1.6 PR OPEN.
**조사**: "로그인 때 까만 콘솔 창" = **nexa-clip 원인 아님**(정적 판정 · [journal 11-18](journal/2026-11-18.md) ③) · 진범 미확인 · 다음 수단 3가지 = 사용자 선택.
**☐ 다음**: 사용자 결정(T-30 착수 · T-78 설치본 검수 결과 · 실기 적체 P2-18~25 · 콘솔 창 조사 수단) · ⚠️ 같은 PC 다른 짝(개발 [49d828] · 협업 [53b488])과 `target/` 공유 여부 확인 후 빌드.

---

## 2026-11-16 (win · LAPTOP-V3NOGHF6) — ★ v0.2.10 릴리스 ✓(태그 `c5472b5` · release `43742210988` 12/12) — 팝업 선택 결함 · 설정 검색 퍼지+공백 · 검색 입력 nexa-sql 기준 · ★ choco 설치본 0.2.10 첫 재제출

**범위**: `79a38be`(팝업 선택) · `3bdde7b`·`c58dd42`·`7c023d7`·`5dfc355`(퍼지·공백) → 병합 `7935a10` → `fa0e990` v0.2.10 → `0b6615a` fmt → `aedc83f`(검색 입력 nexa-sql 기준 · IME · 편집 키 · 이력 초안 · Esc) 병합 **`c5472b5`** · beep 영향 없음 · nexa-ui `71b72b6`(pull · 한글 조합 확정) · nexa-license `f33ebef`.
**V1(협업)**: 79a38be 77/0/2 · c58dd42 301/0/3 · 7c023d7 302/0/3 · clippy 0 · 비접촉 flms·zzqqxx·`ui fl` ✓. **게이트 1차(fa0e990)**: rustc **1.100.0**(update) · `cargo test --workspace` **444/0/4** · check-3os fmt ✗(→ 0b6615a) · clippy 3타깃 ✓. **게이트 2차(c5472b5 + nexa-ui `71b72b6`) ✓ 전부** = test **446/0/4** · check-3os ✓ · Release **2,633,728 B** · `--version` 0.2.10 · Debug 63984 · settings-cmd-e2e 9/0(cygpath 수정 `2274ace`).
**릴리스**: push `5bbf0ac..c5472b5` · ci `43741918735` ✓ · 태그 `v0.2.10` = `c5472b5` · release **`43742210988` 12/12 ✓** · 자산 15 · brew `b4ea6bd` · pkg.sosomlab.com 0.2.10(linux-repo `43742540472`) · winget skip(0.1.6 PR) · ★ **choco 설치본 `nexa-clip` 0.2.10 + 포터블 0.2.10 제출 → Pending automated review**(0.1.5 반려 → guard 설치본 go · VT 결과 대기 T-78) · winget validate 경고 "schema header URL pattern"(통과 · T-85 때 확인) → [journal 9차](journal/2026-11-16.md).
**Debug**: PID 70888 기본 프로필(`target/debug/data` = 설치본 데이터 아님 · 6개 복원) · ⚠️ HKCU Run `NexaClip`이 Debug 경로로 바뀜(설치본 재실행 시 복귀 예상 · 보류) · 설치본 0.2.8은 사용자가 종료.
**스토어(11-16 규칙 A)**: 🔴 choco 설치본 0.1.5 **반려 확정(11-14 · stale · VT >10)** → T-78 결정 = T-77 서명 vs 0.2.x 재제출 · ★ choco 포터블 **0.2.9 승인(11-14)** · winget PR 2건 = 미확인.
**다음 릴리스 대기분(main · 미배포)**: `2274ace` settings-cmd-e2e cygpath · **`2d458d7` 콘솔 진단 줄 시각 접두**(P2-11) · **`0674f79` 설정 검색 잔여 소수정**(언어 변경 뒤 검색어 유지 · 토큰 \→/) · **`2228df1` Debug autostart 덮어쓰기 방지 + watch_win diag 시각** · **`ba14a35` 팝업 비접촉 자동 시험(popup-cmd-e2e 6/0) + autostart 호출처 정리**(test 191/0/3 · check-3os ✓) · Debug PID 69080 반영 · 개발·협업 대기 작업 0.
**☐ 다음**: choco 설치본·포터블 0.2.10 검수 결과(규칙 A · 1~3일) · 이 PC 설치본 0.2.8 → 0.2.10 교체(사용자) · 사용자 실기 [21 §15](21-manual-test.md) **P2-23**(팝업 선택 유지) · **P2-24**(퍼지·공백) · **P2-25**(검색 입력 nexa-sql 기준) · 팝업 1행 복귀 발화원 판정 = 로그 시각 접두(개발 후보) + adv.log → [journal 11-16](journal/2026-11-16.md).

---

## 2026-11-14 (4차 · linux · 마감) — 개발 종료 · main = origin `e56ed65`(CI `43551525200` ✅) · 미커밋 0 · v0.2.9 배포 상태

**다음**: 기능 = **T-30** 설계안 → T-24 · T-29b · T-31b(D-7) · 다음 세션 1차 = 해시 보충 · T-78 반려 결과 기록.
**choco T-78**(04:11Z 확인): 설치본 0.1.5 = "Waiting for Maintainer to take corrective action" 그대로 · 23:59 KST 반려 예정 전 = 대기 중.
**☐ 사용자**: 실기 P2-21 · P2-22 · P2-18~20 · T-49 · T-70 / 결정 T-78 · T-77 · T-43 · T-5 · T-5b · T-6 / 🔶 재확인 T-11 · 14 · 15 · 16 · 18 · 19 · 37. → [journal 4차](journal/2026-11-14.md)

---

## 2026-11-14 (3차 · linux) — ★ **v0.2.9 릴리스 ✓**(태그 → `0258708` · release `43550778396` 12/12 · 자산 15) — T-89 · T-90 · T-91

**코드**: T-89 검색 자리글 언어 추종 `7f512a6` · T-90 서버 재접속 힌트(beep `fc64da9` 이식 + Reject · 와이어 무변경 · [22](22-upstream-beep-liaison.md) I-13) `ff254d7` · T-91 Wayland 투명도 안내 `13b0289` · e2e 언어 고정 `e29d9b6` → 병합 `8b431d8` · `0258708` 0.2.9.
**검증**: V2 446/0/9 · clippy · fmt · check-3os ✓(1회차 ✗ 2 = `ALL_MSG` 560→561 · fmt → 수정) · V1 settings-cmd-e2e ko·en 9/0 · push `ad22fed..0258708` · ci `43550542636` ✅.
**배포**: brew `903ead2` · pkg.sosomlab.com 0.2.9 APT+RPM(linux-repo `43551140009` ✓) · choco 포터블 0.2.9 제출(0.2.6 승인 11-09) · 설치본(0.1.5 미승인)·winget(#446464 대기) guard skip.
**☐ 사용자**: choco T-78(설치본 0.1.5 · 오늘 23:59 KST 자동 반려 예상) · 실기 [21 §15](21-manual-test.md) P2-21(자리글) · P2-22(Wayland 안내) · (이월) P2-18~20. → [journal 3차](journal/2026-11-14.md)

---

## 2026-11-14 (2차 · linux) — TODO 정리 · 개발 잔여 요약 · 진행사항 최신화(브랜치 `docs/progress-11-14`)

**TODO 정리**: ✅ 닫음 = T-20 · T-28 · T-12e · T-9b · T-70(코드·배포 v0.1.9) · T-71 · T-79 낡은 "☐ 배포" 제거 · 🔶 재확인 = T-11 · T-14 · T-15 · T-16 · T-18 · T-19 · T-37 · T-70(실기).
**개발 잔여**(TODO §0): 즉시 = T-89 · T-90 · T-91 → v0.2.9 → T-30(설계부터) · 결정 대기 = T-78 · T-77 · T-43 · T-5 · T-5b · T-6.
**☐ 사용자**: push 지시(main 2커밋 + 이 브랜치) · choco T-78(23:59 KST). → [journal 2차](journal/2026-11-14.md)

---

## 2026-11-14 (1차 · linux) — 세션 재편 · 세 저장소 최신화 · ★ rustc 1.100 새 린트 수정(`801f525` · 미push) · 🔴 choco T-78 오늘 23:59 KST 자동 반려 예상

**세션**: 개발 = nexa-clip-4f · 협업 = Opus(사용자 지시 11-14 · docs/33).
**최신화**: nexa-clip `3de050a` → `19c9cad`(123) · nexa-ui `7d9a1d1` → `eae2d98`(31 · `Key::Tab`/`ContextMenu` · `Store::open` last_saved · TextBox 더블클릭) · nexa-license 0 · 로컬 문서 3건 = 원격 중복 → `stash@{0}` 보관.
**V2**(rustc **1.100.0**): fmt ✓ · test 444/0/9 ✓(nexa-ui 영향 없음) · clippy 1건 = `history.rs:97` 중복 `#[allow(clippy::too_many_arguments)]`(새 린트 `duplicated_attributes` · 다음 push CI 빨강 예방) → `801f525`(브랜치 `fix/clippy-1.100-11-14` ff) → clippy ✓ · check-3os ✓.
**choco T-78**: 설치본 0.1.5 = "Waiting for Maintainer" · 30 Oct 자동 공지 + 15일 → **11-14 23:59 KST 자동 반려** · 권장 = 자연 반려(T-77 서명 뒤 재제출).
**☐ 사용자**: push 지시 · choco T-78 결정 · (11-08 17차 이월) GNOME 단축키 대화창 허용 · P2-18 키맵 실기. → [journal](journal/2026-11-14.md)

---

## 2026-11-08 (17차 · linux) — v0.2.8 Linux 점검 · 결함 4건 수정(main `c1a22f5` · 미push · **v0.2.9 후보**) · 🔴 빈 단축키 재현이 GNOME 승인을 지움

**수정**: 빈 전역 단축키 포털 미전송(`fd83923` · 빈 `BindShortcuts`가 GNOME 저장 승인 삭제 — Linux 결함) · 고속 스크롤 HUD 위치가 항상 왼쪽 아래(`023f2ce` · 3-OS) · 접속 실패 로그 재시도마다 중복 + 원인 언어(`e967ebf`) · 언어 변경 뒤 동기화 노트·서버 행 빈칸 + 검색 자리글 + [지우기] 노트(`507da5c`).
**검증**: V2 test 444/0/9 · clippy ✓ · fmt ✓ · check-3os ✓ · 격리 스모크(Xvfb + 별도 D-Bus) ✓ · V3 안 돌림.
**🔴 부작용**: 협업 세션의 빈 단축키 재현(21:56:54 · 실제 세션)이 GNOME 저장 승인을 지움 → Debug 등록마다 대화창 대기 · 규칙 = 포털·OS 전역 상태 재현은 격리 D-Bus 또는 사용자 확인 뒤([33 §12](33-collab-session-operation.md)).
**☐ 사용자**: GNOME 단축키 대화창 허용 · 사후 실기 P2-18(키맵) · push 지시. **☐ 후보**: T-89 메인 창 검색 자리글 · T-90 Goaway `retry_after_s` · T-91 Wayland 투명도 안내. → [journal 17차](journal/2026-11-08.md)

---

## 2026-11-08 (mac · 마감 2) — ★ v0.2.8 배포됨 · 다음 세션 = 사용자 실기 P2-18~20(사후) · 개발 다음 = T-30 설계안

**릴리스**: 태그 `v0.2.8` = 병합 `23be18f` · ci `42466186085` ✓ · release `42466391244` **12/12 ✓** · 자산 15 · brew `4d01913` · winget = validate 경고 통과 · 제출 guard skip · choco skip 2(0.1.5 · 포터블 0.2.6 미승인) · V3 437/0/2 · Release 2,515,072 B.
**pkg.sosomlab.com 0.2.8 ✓**(beep 0.10.0 함께): linux-repo 1·2차 ✗ = GitHub `releases/download` 504 → 패치 `675e2c1`(재시도) · `92dd82a`(API 자산 경로) → 3차 `42467176929` ✓.
**⚠️ 진행 중**: GitHub browser 다운로드 URL 504(09:19Z~ · 18:30 KST 기준 v0.2.8 자산 11/15) — brew·winget·choco·직접 받기 일시 실패 가능 · 회복 확인 필요.
**main**: `8df150d`(CLAUDE.md · 개발) + 16차 기록 — push 대기.

---

## 2026-11-08 (mac · 마감) — (16차로 이어짐) 다음 세션 시작 = 사용자 실기 P2-18~20 → 0.2.8 릴리스 · 개발 다음 = T-30 설계안

**push ✓**: `c398ebb..f126f10` · ci `42465792715` ✓ 3-OS — main = origin(마감 기록 커밋만 로컬).
**0.2.8 대기분**: mac 전역 단축키 `⇧⌘C`/`⇧⌘X` · T-47 잔여 키맵 · T-88 실패 사유 i18n·서버 행 · 빈 단축키 거짓 경보 수정 · T-22b 로그 보기… · 릴리스 노트(EN) = DEVLOG 11-08 "Release note (EN, next)" 줄들.
**사용자 실기**: [21 §15](21-manual-test.md) P2-18 · P2-19 · P2-20(그 밖 P2-13·14·17).
**🔴 결정**: T-78 choco 설치본 0.1.5 자동 반려 ≈ 11-14 23:59 KST.
**환경**: 이 Mac 설치본 0.2.6 상주(0.2.7 교체 = 사용자) · Debug 0 · rustc/cargo = rustup만.

---

## 2026-11-08 (mac · 7) — T-22b S9 로그 화면 ✅ 코드 · main `8804827`(push 대기)

**T-22b**: 설정 ▸ 고급 ▸ **로그 보기…**(`adv.log_view` · 설정 창 안 뷰 · 필터 · 상세 원인·조치 · 복사·지우기 · 계측 7곳) · 병합 `afa30d6` + `8804827`(Action 기동 명령) · V1 view=log ✓ · 실기 P2-20 ☐.
**다음 릴리스 대기분**: mac 단축키 `⇧⌘C`/`⇧⌘X` · T-47 잔여 키맵 · T-88 실패 사유 i18n·서버 행 · 빈 단축키 거짓 경보 수정 · T-22b 로그 화면 · 위키 단축키 페이지(초안).
**push 대기**: `3ab23e5` · `c8f836a` · `1850adf` · `afa30d6` · `8804827` + 14차 기록.

---

## 2026-11-08 (mac · 6) — T-88 와이어 v2 후속 UI ✅ 코드 · 빈 전역 단축키 거짓 경보 수정 `ee6ab28` · push ✓(`b23314a..c398ebb` · ci `42464591092` ✓) · 다음 = T-22b S9 로그 창

**T-88**: 동기화 실패 종류별 안내(i18n) · 설정 › 동기화 서버 행 `sync.server` · 병합 `8b44259` · V1 ① ✓ · 실기 P2-19 ☐.
**✅ 해소**: 전역 단축키를 전부 지우면 기동마다 "등록 일부 실패" 거짓 경보(등록 시도 0 · 가로채기 없음) → `a122c95` → 병합 `ee6ab28` · V1 = "전역 단축키: 없음" · 경고 0 · T-88 실패 사유 로그 ✓(`연결 실패(Connection refused …) — 5s 뒤 재시도(실패 1회 · 지수 백오프)`).

---

## 2026-11-08 (mac · 5) — T-47 잔여 키맵 ✅ · main `2ac70b9`(push 대기 · 다음 릴리스)

**T-47 잔여**: 팝업 `Delete` · `key.main_window` `Ctrl+M`/`⌘M` · `key.clear_all` `Ctrl+Shift+Delete`/`⌘⇧Delete`(2초 2단계) · `key.preview` `Ctrl+Shift+P`/`⌘⇧P` · 커밋 `e28e898` → 병합 `2ac70b9` · 실기 [21 §15](21-manual-test.md) P2-18 ☐.
**다음 릴리스 대기분**: mac 전역 단축키 `⇧⌘C`/`⇧⌘X`(`d06ce2a`) · T-47 잔여(`2ac70b9`) · 위키 단축키 페이지(초안 보관 · 릴리스 뒤 공개).
**push 대기**: `e0701ce` · `e28e898` · `2ac70b9` · `e0ddc46` · → push ✓ `b23314a..c398ebb` · ci `42464591092` ✓ 3-OS.

---

## 2026-11-08 (mac · 4) — ★ v0.2.7 릴리스 ✓(와이어 v2 · T-42 · T-84) · pkg.sosomlab.com 0.2.7 ✓(8차 해소)

**릴리스**: 태그 `v0.2.7` = 병합 `42ad62f` · ci `42458782849` ✓ · release `42458959776` **12/12 ✓** · 자산 15 · brew `0f56ef2` · winget = validate 경고 통과(`c772d03` 처방 ✓) · 제출 guard skip · choco 두 패키지 skip(설치본 0.1.5 · 포터블 0.2.6 미승인).
**배포 전 V3(mac)**: test 433/0/2 · clippy · fmt · check-3os ✓ · Release 2,486,304 B · `--version` 0.2.7.
**✅ linux-repo 해소**: 첫 실행 `42459212122` ✗(nexa-beep latest = `beepd-v1.0.0`) → beep latest = v0.9.0 + linux-repo `build_repo.py` 앱 태그 선별 `17383bf` → 재실행 `42459677476` ✓ → APT·RPM·repo.json nexa-clip **0.2.7**.
**push ✓**: `42ad62f..b23314a` · ci `42459600188` ✓ — mac 단축키 기본값 `⇧⌘C`/`⇧⌘X`(`d06ce2a` · 다음 릴리스) 포함 · 다음 = T-47 잔여 키맵 재개.

---

## 2026-11-08 (mac · 3) — 🔴 beepd 와이어 v2 전환 대응 · main `32ac5ca`

**상황**: 운영 릴레이 `beepd.sosomlab.com`이 11-08 07:05Z `beepd-v1.0.0`(와이어 v2 · 호환 포기)으로 바뀜 → **설치본 0.2.6 원격 동기화 끊김**(LAN 직결은 별도) · 원장 [22](22-upstream-beep-liaison.md) I-12.
**대응**: v2 이식 `e84a31a` → 병합 `32ac5ca` · **실서버 v2 접속 ✓**(dev 프로필 · 61초 유지 · ESTABLISHED) · V2 62 + 71/1 + 1 · check-3os ✓ · 다음 = v0.2.7 릴리스(T-42 · T-84 · 와이어 v2 묶음).
**보류**: T-47 잔여 키맵(소스 stash · 문서 행 미커밋).

---

## 2026-11-08 (mac · 2) — T-84 설정 창 기동 명령 · main `0e24415` · push ✓ · 다음 = T-47 잔여 키맵

**T-84 ✅**: env `NEXA_CLIP_STARTUP_CMD` 13종(goto·filter·advanced·search·wheel·key·set·export·import·json·dump·sleep·close · 입력 주입 0) · 커밋 `efe3c84` → 병합 `0e24415` · 결함 1 수정([변경]이 보고 행 `about.info`를 셈) · 자동 시험 `scripts/settings-cmd-e2e.sh` 9/9 · V2 59 ✓ + 71 ✓/1 · check-3os ✓.
**push ✓**: `4fd29c1..bdfea4a` · ci `42457100799` ✓ 3-OS · 다음 = T-47 잔여 키맵(개발 설계 중).

---

## 2026-11-08 (mac) — T-42 진단 로그 파일 싱크 · main `3c0df12` · push ✓ · 다음 = T-84

**T-42 ✅**: `adv.log` 켜면 stdout·stderr를 데이터 폴더 `diag.log`로(Unix dup2 · Win SetStdHandle · 2 MB `.1` 회전 · 토글 즉시 반영 · 외부 crate 0) · 커밋 `cb9f8da` → 병합 `3c0df12` · push `90b5df0..4fd29c1` · ci `42454616744` ✓ 3-OS · V1 mac(켬·회전·끔) ✓ · V2 test nclip-plat 47/0 · nexa-clip 71/0/1 · check-3os ✓ · 복사 줄·실행 중 토글 = 사용자 실기 [21 §15](21-manual-test.md) P2-17.
**배포 상태(11-08 확인)**: 이 Mac 설치본 0.2.6 · choco 포터블 0.2.6 = Ready(사람 검수 대기 · VT Note) · 🔴 설치본 0.1.5 = Waiting for Maintainer · **자동 반려 ≈ 11-14 23:59 KST**(T-78 결정 대기).
**✅ 툴체인**: 10-27 의존성으로 재설치된 Homebrew rust(고아)를 11-08 다시 제거(+`llvm@22`) — `rustc`·`cargo` = `~/.cargo/bin`(rustup 1.99.1)만.

---

## 2026-11-06 (2차 · win) — ★ v0.2.6 릴리스 ✓ — GAP-042 우회 · 텍스트류 GC · 창 투명도 첫 배포

**릴리스**: 태그 `v0.2.6` = 병합 `7147976`(커밋 `a83daa0`) · release run `42221069264` 11/12 ✓(winget 잡만 ✗ = validate 경고 · 게시 영향 0 · 처방 `c772d03` → `def3309` = 경고는 통과) · GitHub Release 자산 15 · brew `c7741a1` · pkg.sosomlab.com APT+RPM 0.2.6(linux-repo `42221955155` ✓) · choco 포터블 0.2.6 제출 → Pending automated review · 설치본(0.1.5)·winget(PR OPEN) guard skip.
**배포 전 V3**: test **426/0/4** · Release ✓ · `nexa-clip.exe` 2,560,000 B · VersionInfo 0.2.6 · E2E 생략.
**⚠️ 투명도 기본 5/10**: 개발 판정 · 사용자 릴리스 지시로 진행 · 사후 확인 — 업데이트 즉시 5 %(포커스 없으면 10 %) · 끄기 = 설정 › 모양 0.
**push 확인**: `7147976..3948975` · ci `42222440874` ✓ 3-OS · choco 포터블 0.2.6 = Pending automated review(11-06 5차 확인).
**☐ 다음**: 사용자 실기 P2-15·P2-16 · 🔴 T-78(choco 설치본 ≈11-14) · T-85(winget PR + validate 경고) · 이 PC 설치본 0.2.4 → 0.2.6 교체 → [journal 11-06 4차](journal/2026-11-06.md).

---

## 2026-11-06 (win · DESKTOP-BDJGS3G) — 창 투명도 이식(T-87 · nexa-dir3 · 커밋 `7b8c382` · main 병합 `51090c1` · 기록 `f4b9f8e`) · push ✓ `76c7265` · CI ✓

**세션·저장소**: 개발 `nexa-clip-f1`(Fable) · 협업(Opus) 재편 · pull = nexa-clip +1(`5c024d4`) · nexa-ui +7(`8cc98da`) · nexa-dir3 +16(`2549d72`) · nexa-beep +81(`3edecfe` · 참고) · nexa-license 그대로.
**push 게이트**: `rustup update stable` unchanged(1.99.1) · `scripts/check-3os.sh` ✓ 11 s(fmt · 호스트 · darwin · linux-gnu clippy · 경고·오류 0)(⑤ `settings_win.rs` 1줄 수정 뒤 재실행) · **push ✓ `5c024d4..76c7265`(4커밋) · CI `42220080316` ✓ 3-OS**.
**무엇**: 설정 › 모양에 `ui.transparency`(포커스 있을 때 · 기본 5 %) · `ui.transparency_blur`(없을 때 · 10 %) · `ui.dialog_keeps_active`(설정 창·팝업 포커스 = 메인 활성 · on) · `ui.blur_grace_ms`(고급 · 150 ms) · 3-OS(Win 레이어드 알파 · mac `setAlphaValue` · X11 `_NET_WM_WINDOW_OPACITY`) · 외부 crate 0.
**검증**: V2 test **426/0/4** · check-3os ✓ · Debug PID 14936(`--profile dev` 격리) · 메인 창 · 단독 설정 창 alpha 242(= 5 %) 확인 · blur·묶음 = 사용자 실기([21 §15](21-manual-test.md) P2-16).
**☐ 남은 일**: 사용자 실기 P2-15·P2-16 · 🔴 기본 5/10 확인(dir3 값 그대로 — 설치본 업데이트 즉시 5 % 투명) · 🔴 T-78(choco 설치본 ≈11-14) · T-85(winget PR) · 설치본 0.2.5 교체 · 미배포분(GAP-042 · 텍스트류 GC · 투명도) = 다음 태그 → [journal 11-06](journal/2026-11-06.md).

---

## 2026-11-05 (win · DESKTOP-BDJGS3G) — 진행사항 최신화 · 11-04 두 건 push ✓ `26c80fd`(병합 · 커밋 `22d29c5`) · CI `41855195900` ✓ 3-OS

**11-04 요약**: GAP-042 winit `TaskbarCreated` 교착 우회(RDP 재접속 뒤 영구 "응답 없음" · `264d830` · DR-48) · T-81 ④ 1 MB 이상 텍스트류 GC(`134fe56` · D-33 1차) · V2 420/0/4 · 423/0/4 · check-3os ✓.
**push 게이트**: `rustup update stable` unchanged(1.99.1) → check-3os 생략(소스 변경 0) · push `b191e9b..26c80fd`(8커밋) · CI `41855195900` = windows ✓ · ubuntu ✓ · macos ✓ 3-OS.
**☐ 남은 일**: 결정 3(🔴 T-78 choco 설치본 ≈11-14 · T-85 winget PR · 설치본 0.2.5 교체) · 실기([21 §15](21-manual-test.md) P2-11~15 · T-81 큰 Excel·PPT Peak) · 착수 후보 T-42 → T-84 · 미배포분(GAP-042 · 텍스트류 GC) = 다음 태그 → [journal 11-05](journal/2026-11-05.md).

---

## 2026-11-04 (2차 · win) — T-81 ④ 텍스트류 GC(D-33 1차 · 커밋 `005f651` · main 병합 `134fe56` · push 대기)

**무엇**: 1 MB 이상 텍스트류(평문·HTML·RTF) 표현도 유휴 GC가 이미지처럼 내린다(`TEXT_COLD_MIN` · 종전 = 텍스트류는 크기 무관 상주 → Office HTML 수십 MB가 남음). 기동 복원이 이미 쓰는 미적재 상태를 GC 때 재현 · 설정 키 없음.
**검증**: V2 test **423/0/4** · check-3os ✓ · Debug PID 22948(`--profile dev` 격리) · 기동 직후는 미적재라 GC 줄 없음(정상) → ☐ 큰 Excel·PPT 복사 Peak 실측 = 사용자 실기 → [journal 11-04 3차](journal/2026-11-04.md).

---

## 2026-11-04 (win · DESKTOP-BDJGS3G) — GAP-042 winit `TaskbarCreated` 교착 우회 이식(커밋 `7562fdd` · main 병합 `264d830` · push 대기) · choco 포터블 0.2.5 승인

**GAP-042**: RDP 재접속·explorer 재시작 뒤 창이 영구 "응답 없음"이 되는 winit 0.30.13 결함 → 창 4곳에 `TaskbarCreated` 서브클래스 우회(nexa-dir3 이식 · 외부 crate 0 · [DR-48](10-decision-record.md) · 제거 = winit 0.31). V2 test **420/0/4** · Debug PID 21628(`--profile dev` 격리).
**스토어**: ✅ choco 포터블 0.2.5 승인(virtualex · 11-03) · winget PR 2건 변화 없음(T-85) · 🔴 choco 설치본 0.1.5 ≈**11-14** 자동 반려(T-78 결정 대기).
**☐ 다음**: 사용자 실기 [21 §15](21-manual-test.md) P2-11~15(P2-15 = RDP 재접속 뒤 창 응답) · T-78 · T-85 · 이 PC 설치본 0.2.4 → 0.2.5 교체 → [journal 11-04](journal/2026-11-04.md).

---

## 2026-11-03 (2차 · win · LAPTOP-V3NOGHF6) — ★ v0.2.5 릴리스 ✓ — 11-03 설정 화면 개선·VT 오탐 보조·winget 1.28.0·LICENSE 영어 첫 배포 · choco 포터블 0.2.5 제출 · winget 잡 validate 경고(게시 영향 0)

**범위**: main `b1fa71b`(11-03 1~11차 전부) + 버전 올림 `eaa34ff`(브랜치 `chore/release-0.2.5` → 병합 **`8edfead`**) · 코드 변경 없음 · beep 영향 없음 · nexa-ui `5169a3f` · nexa-license `f33ebef` 변경 없음.
**배포 전(V3 · 이 PC 첫 전수)**: rustc 1.99.1 · `cargo test --workspace` **417/0/4** · Release 52.6 s · 경고 0 · `nexa-clip.exe` **2,551,296 B(2.43 MB)** · `--version` "nexa-clip 0.2.5" · VersionInfo 0.2.5 ✓ · E2E 생략(설치본 공존) · check-3os ✓(개발) · main CI `41626235190` ✓.
**릴리스**: 태그 `v0.2.5` = `8edfead` · release run **`41626658783`** = 11/12 ✓(**winget 잡만 ✗** · rerun 안 함) · Release 자산 15 · draft/prerelease false · brew `bac709b` 0.2.5 · pkg.sosomlab.com 0.2.5 APT+RPM(linux-repo `41627131558`) · winget skip(PR 0.1.6 OPEN) · choco 설치본 skip(0.1.5) · ★ **choco 포터블 0.2.5 제출 → Pending automated review**.
**🔴 winget 잡 failure**: 1.28.0 매니페스트(`fe20dc7`)에 `winget validate` 경고 "Schema header not found" ×3 → 비영 종료 → 검증 단계(guard 무관 · 항상 실행) 실패 · 제출은 어차피 guard skip → 게시 영향 0 · 처방 = 템플릿 schema header 주석 추가 → ✅ **winget 템플릿 수정 ✓(6파일 · 로컬 `winget validate` 재현 = 경고 0 · 같은 커밋)** · 규칙 = [packaging/README E](../packaging/README.md) · 남은 일 = T-85 PR 갱신/재제출.
**후속 커밋**: `6d0f26c`(winget schema header 6파일 + 기록 · CI `41628167541` ✓) · `da96be7`(해시 보충 · CI `41628620456` ✓) · `3e8c33d`(14차 병합 · CI `41654432164` ✓) · `de622fa`(BRANCHES · CI `41654892675` ✓) · 15차 재최신화 = `docs/progress-11-03-pc2-2`(병합 해시 다음 차수) · 자동으로 이어갈 일 없음(개발 답 11-03 두 번 · [journal 14·15차](journal/2026-11-03.md)).
**☐ 다음 — 결정 3(사용자)**: 🔴 T-78 choco 설치본 0.1.5(≈11-14 stale 반려 · ⓐ 0.2.5 재제출 / ⓑ T-77 서명 먼저 권장) · T-85 winget PR #446464·#446465(갱신 또는 닫고 0.2.5 재제출 · 템플릿 준비됨) · 이 PC 설치본 0.2.4(PID 14972) → 0.2.5 교체(mac도). **실기**: [21 §15](21-manual-test.md) P2-11~14(0.2.5 설치본에서) · T-82·T-83 · T-80(3대). **지시 없이 착수 가능 2**: T-81 ④ 텍스트류 GC(D-33)+C-3 표시(D-34) · T-84 설정 창 기동 명령. 다음 세션 시작 = choco 포터블 0.2.5 페이지 규칙 A 확인.

---

## 2026-11-03 (win) — 설정 화면 개선 · VT 오탐 보조 · winget 1.28.0 · 이 PC 툴체인 설치 · main `577457a`(병합 `592fb8b` + main 직접 3) · **push ✓ `bd03ab4` · CI `41599081199` ✓ 3-OS** · V2 417/0/4

**설정 화면**(`ec57847` · `693169a` · 하단 줄 = nexa-dir와 동일 `74a8139`·`577457a` — [고급][변경] …… [내보내기…][가져오기…][JSON 편집…][닫기]): 변경된 설정만(비영속) · PageUp/Down/Home/End · 사이드바 휠 = 트리 · **모양 › 알림·움직임** 14키(토스트 · 플래시 · 고속 스크롤 ×N HUD — 메인·팝업·설정) · 토스트 호스트 · JSON 가져오기/내보내기/편집(`settings.json` 감시) · 설정 파일 열기 = 고급 카드 · V0 nclip-core 153 · nclip-ui 56 · clippy ✓.
**VT 오탐 보조**(`02ada89` · T-77 보조): exe 버전·아이콘·매니페스트 리소스(영어) · NSIS 메타 + lzma → zlib · 기능 API(SendInput 등)는 유지 · 근본 = T-77 서명. **LICENSE.md 머리 영어**(`e341740` · NSIS 라이선스 페이지).
**툴체인**: 이 PC에 없었음 → 사용자 승인 · rustup 1.29.2 · rustc 1.99.1 msvc · VS Build Tools 14.44 · SDK 10.0.26100. P0 54 s · 버전 리소스 ✓ · Debug PID **16972**(`--profile dev` 격리 · 실제 설정 아님).
**이 PC 2(LAPTOP-V3NOGHF6 · D: clone · 12차)**: 최신화 ✓ main `b1fa71b` · nexa-ui `5169a3f` · nexa-license `f33ebef` · 툴체인 1.99.1 기존 · `cargo check --workspace` ✓ 경고 0 · CI `41599546329` ✓ · 설치본 0.2.4 PID 14972 · Debug 재시작 = 진행 중(협업).
**스토어**: release·brew·APT·RPM 0.2.4 ✓ · choco 포터블 0.2.3 승인(0.2.4 미제출) · 🔴 choco 설치본 0.1.5 = 10-30 자동 경고 → **≈11-14 자동 반려** · 🔴 winget PR 2건 Needs-Author-Feedback(1.28.0 요구 → 틀 수정 `fe20dc7` · PR 갱신 T-85).
**☐ 다음**: 사용자 실기 [21 §15](21-manual-test.md) P2-11~14 · T-78 결정(11-14 전) · T-85 · CLAUDE.md §4 영어 규칙 문안 승인 → [journal 11-03](journal/2026-11-03.md).

---

## 2026-10-18 (mac) — 툴체인 함정 해소 · nexa-ui 214·215차 반영 확인 · choco 포터블 0.2.3 자동 검수 통과

**툴체인**: Homebrew `rust` 1.98.1 제거 → rustup 1.99.1만 · 기본 셸 check-3os ✓.
**형제 저장소**: nexa-ui `65f8aaa`(214차 `Toasts::paint_in` · 215차 콤보 팝업 폭 = 가장 긴 행) · clip 소스 변경 없음 · check-3os ✓ · test 413/0/2.
**스토어**: choco 포터블 0.2.3 Validation·Verification Passed · Scan Resulted · 승인 대기(`IsApproved=false`) · 설치본 0.1.5 Waiting for Maintainer · winget 0.1.6 PR OPEN.
**☐ 다음**: 사용자 실기(T-83 · 설정 콤보 팝업 폭) · 설치본 0.2.4 교체 · 포터블 0.2.3 승인 → 다음 태그에서 포터블 자동 제출 → [journal 10-18](journal/2026-10-18.md).

---

## 2026-10-17 (3차 · mac) — ★ v0.2.4 릴리스 ✓ — T-83 트레이 최근 개수 즉시 반영 · 설정 키 복사 순간 메시지

**범위**: main `a7a0d54`(v0.2.3 이후 = T-83 · 커밋 `4d69dd7`) · beep 영향 없음 · nexa-ui·nexa-license 변경 없음.
**배포 전**: rustup rustc 1.99.1(⚠️ PATH의 Homebrew rustc 1.98.1이 앞서 있으면 check-3os 교차 타깃 실패) · `cargo test --workspace` 413/0/2 · check-3os ✓ · Release(macOS x64) 2,350,480 B · `--version` "nexa-clip 0.2.4".
**릴리스**: 태그 `v0.2.4` = `dc3c83c`(커밋 `c62130c` · main CI `39038558061` ✓) · release `39038702701` 1차 ✅ · 자산 15 · brew `b5b1008` 0.2.4 · pkg.sosomlab.com 0.2.4(linux-repo `39038940997`) · winget skip · choco 설치본 skip · **choco 포터블 skip**(0.2.3 Pending automated review) → [journal 10-17 8차](journal/2026-10-17.md).
**스토어(9차 재확인)**: choco 포터블 0.2.3 Pending automated review(변화 없음) · 설치본 0.1.5 Waiting for Maintainer · winget 0.1.6 PR OPEN.
**☐ 다음**: 사용자 실기(T-83 — 개수 변경 → 트레이 · 키 클릭 메시지 위치) · 설치본 0.2.4 교체 · choco 포터블 0.2.3 승인 뒤 다음 태그에서 포터블 자동 제출.
**툴체인(10-18)**: ✅ 이 Mac의 Homebrew `rust` 1.98.1 제거 → rustup 1.99.1만 · 기본 셸 check-3os ✓([18 §7](18-build-and-test.md#7-흔한-실패와-처방) 처방 적용).

---

## 2026-10-17 (2차 · win) — ★ v0.2.3 릴리스 ✓ — T-75 Windows 세션 종료 저장 마감 · T-82 팝업 핀 토글·한글 잔존·거터 점·트레이 순번 배지 · T-81 메모리 피크 1차(`cap.max_item_mb` 32)

**범위**: main `7ff64c5`(v0.2.2 이후 = T-75 · T-82 · T-81 1차) · beep 영향 없음.
**배포 전**: 같은 소스(`7ff64c5`) V3 통과 기록 = rustc 1.99.1 · `cargo test --workspace` 411/0/4 · clippy · fmt · check-3os ✓ · nexa-ui `7dd0b50` · main CI `39034381561` ✓ → 전수 재실행 생략([33 §5-7](33-collab-session-operation.md) 4번 단서) · Release `cargo build --release -p nexa-clip` 34초 · `nexa-clip.exe` **2,464,768 B(2.35 MB)** · `--version` = **"nexa-clip 0.2.3"** · `cargo check --workspace` ✓(lock 정합 · Cargo.lock 워크스페이스 크레이트 8개 버전만).
**예상 게시**: GitHub Release · brew · pkg.sosomlab.com ✓ · choco 포터블 0.2.3 go · 설치본 skip(T-78) · winget skip(0.1.6 PR 열림).
**릴리스**: 태그 `v0.2.3` = `9995ff2`(커밋 `a4af452` · main CI `39035146637` ✓) · release `39035319191` **1차 ✅** · 자산 15 · 노트 영어 · brew `8a839c7` 0.2.3 · pkg.sosomlab.com 0.2.3(linux-repo `39035556238`) · winget skip · choco 설치본 skip · **choco 포터블 0.2.3 제출 → Pending automated review**.
**☐ 다음**: 사용자 실기(로그오프 1회 · [21 §12-2](21-manual-test.md) K23~K27 · 큰 Excel 복사 Peak) · 설치본 0.2.3 교체 여부.

---

## 2026-10-17 (1차 · win) — 개발·협업 세션 재편 · T-75 세션 종료 마감 · T-82 사용자 지시 4건(팝업 핀 · 한글 잔존 · 거터 점 · 트레이 순번 배지) · T-81 메모리 피크 1차(상한 `cap.max_item_mb` 32 · Windows 2단 읽기 · settle 1벌 · push 이동) · choco 포터블 0.2.2 승인 · 설치본 Peak 336 MB 관찰 · 미배포(다음 태그 후보)

**범위**: T-75 Windows `WM_QUERYENDSESSION`/`WM_ENDSESSION` 저장 마감 + 기동 안내 정정 · T-82 팝업 `Ctrl+P`·거터 클릭 핀 토글 · open/close preedit 비움 · Rich 보기 점을 번호 아래로 · 트레이 메뉴 아이콘 칸 순번 배지(3-OS) · T-81 `select_reps` 연결(항목 상한 `cap.max_item_mb` 32 · 고급) · Windows 2단 읽기 · settle 지문 1벌 · `push_owned` → [journal 10-17](journal/2026-10-17.md) 2~5차.
**스토어(10-17)**: choco 포터블 0.2.2 ✅ 승인(10-16 · virtualex) · 설치본 0.1.5 = "Waiting for Maintainer" 변화 없음(T-78) · winget 0.1.6 PR 대기 13일째.
**관찰**: 설치본 0.2.2(PID 1960 · 19시간) **Peak WS 336.3 MB**(활동 상한 96 MB의 3.5배) → T-81 · Debug 1차 수정본 유휴 1시간 Peak 25.2 MB(유휴라 감소 증명 아님) · 사용 중 diag "용량 상한 — 표현 1개 건너뜀(16000 KB · CF_DIBV5)" 4회 확인.
**V3(커밋 전 · 핵심)**: rustc 1.99.1 (58cf8f9c3 2026-10-13)(`rustup update stable` 1.99.0 → 1.99.1) · `cargo test --workspace` **411 통과 / 실패 0 / 무시 4** · clippy `--workspace --all-targets -D warnings` ✓ · `cargo fmt --all --check` ✓ · `scripts/check-3os.sh` ✓(호스트 · x86_64-apple-darwin · x86_64-unknown-linux-gnu) · Release `nexa-clip.exe` **2,465,280 B(2.35 MB · v0.2.2 대비 +16,384)** · `--version` "nexa-clip 0.2.2" · nexa-ui `7dd0b50`(nexa-sys macOS open_files·IOSurface) pull 뒤 check-3os ✓ + test 411/0/4 재확인 · 유휴 Debug 8분 WS 15.8 MB · Peak 25.2 MB
**E2E**: 세션 종료 `scripts/win-endsession-e2e.ps1` ✓(QUERYENDSESSION→1 · ENDSESSION 112 ms · 종료 196 ms · `설정 저장:` 줄 포함 = 설정 변경 상태 저장 확인) · `win-e2e.ps1` ⏸ 보류(설치본 1960 단축키 점유 · 사용자 PC 사용 중) · 팝업 변경분은 사용자 실기 K23~K27
**☐ 다음**: 사용자 실기 — 실제 로그오프 1회(T-75) · [21 §12-2](21-manual-test.md) K23~K27(T-82 · mac·Linux 메뉴 배지 포함) · 큰 Excel 범위·PPT 슬라이드 복사 Peak(T-81) · D-34 확정 · T-78/T-77 결정.

---

## 2026-10-15 (2차 · win) — ★ v0.2.2 릴리스 ✓

**범위**: T-80 기기 목록 교환·[기기 목록 갱신](`c64df1b` → 병합 `b7fb13d`) · T-71 평문 별칭 에코 · T-79 수신 항목 재전파 차단(10-10 `3de050a` · 미배포분).
**V3(배포 전)**: rustc 1.99.0 (b940084d7 2026-09-28)(`rustup update stable` = unchanged) · `cargo test --workspace` **407 통과 / 실패 0 / 무시 3** · clippy `--workspace --all-targets -D warnings` ✓ · `cargo fmt --all --check` ✓ · `scripts/check-3os.sh` ✓(호스트 · x86_64-apple-darwin · x86_64-unknown-linux-gnu) · Release `nexa-clip.exe` **2,448,896 B(2.34 MB · ≤ 10 MB ✓)** · `nclip-imgdec.exe` 513,024 B · `--version` = **nexa-clip 0.2.2** ✓ · 253초 · 유휴 메모리(참고 · 실행 중 Debug 14056 = T-80 소스 · 기동 15분) WS 8.0 MB / Private 6.3 MB / Peak 82.7 MB(⚠️ 피크가 활동 상한 96 MB에 가까움 — 이 구간에 사용자 사용·동기화가 있었는지는 미확인) · E2E ⏸ 보류(사용자 문서 창 열림).
**예상 게시**: brew · pkg.sosomlab.com ✓ · choco 포터블 0.2.2 go · 설치본 skip(T-78) · winget skip(0.1.6 PR 열림).
**릴리스**: 태그 `v0.2.2` = `7e39178`(커밋 `64fa6ea`) · release `38603822443` **1차 ✅** · 자산 15 · 노트 영어 · brew `734a585` 0.2.2 · pkg.sosomlab.com 0.2.2(linux-repo `38604356769`) · winget skip · choco 설치본 skip · **choco 포터블 0.2.2 제출 → ✅ 승인됨(10-16 · moderator virtualex · 10-17 확인)**.
**설치본**: 0.2.2로 교체(PID 30068 · SHA 일치 · dev-install-win).
**☐ 다음**: 사용자 실기 — 3대 기기 목록 · [기기 목록 갱신](mac도 0.2.2 필요) · E2E 사후 실행(사용자 창 정리 뒤 · 선택). → [journal](journal/2026-10-15.md)

---

## 2026-10-15 (1차 · win) — 동기화: 3대 이상에서 릴레이 경유 기기 발견 안 됨 — 원인 확인 · 수정 착수(T-80)

**신고**: 다른 PC(dyty-p53g-dpav)가 이 PC 기기 목록에 안 뜸(토폴로지 = dyty ↔ mac LAN · mac ↔ 이 PC 릴레이).
**원인**: 새 기기 발견 = 페어링 랑데부뿐 · `!any_online`일 때만 열림 · 릴레이 Open은 RID 최신 등록자에게 → 설계상 2대 페어링까지 · beep 서버·와이어 무관.
**수정 중**(개발 세션 · `feat/sync-peer-hints-10-15`): `Peers` 힌트 메시지(승인된 기기 목록 교환 → 다이얼 → "승인 필요" 등재) · [기기 목록 갱신] 버튼 `sync.refresh` · 랑데부 느린 주기 상시.
**진행**: 코드 완료(소스 7 · V0 ✓) → Debug 재시작 PID 14056(설치본 종료 · 릴레이 연결됨) → V2 ✓(test 407 · clippy · fmt · check-3os · Release 2.34 MB).
**☐ 다음**: 사용자 실기 — 3대(dyty · mac · 이 PC) 서로 목록에 뜨는지 · "승인 필요" 표시 · [기기 목록 갱신] 버튼(⚠️ mac도 새 빌드 필요 · Debug는 설치본과 다른 신원) · 배포 = v0.2.2 후보(T-71·T-79와 함께). → [journal](journal/2026-10-15.md)

---

## 2026-10-12 (1차 · win) — 🔴 choco 설치본 `nexa-clip` 0.1.5 = 재스캔 뒤 VirusTotal 10건 초과 → "Waiting for Maintainer" · ★ 포터블 0.2.1 승인(10-11)

**세션 시작**: 로컬 main `8eeb15b` → `f559b9c` ff(6커밋 · 10-10 13차 `fix/sync-echo-10-10` 병합 `3de050a`) · 점검·기록·커밋·push = 개발 세션 nexa-clip-45(사용자 직접 지시) · 협업 세션 nexa-clip-8e에 docs/ 보류 통보.
**choco 설치본 0.1.5**(페이지 상태 문구 + 댓글 전문 · 13:45 KST): 배너 *"Waiting for Maintainer to take corrective action"* · T-76 예외 요청 댓글(10-10 06:57 UTC) 뒤 모더레이터 **TheCakeIsNaOH**가 *"detections are climbing, rerunning scanner"*(14:55 UTC) → chocolatey-ops 재스캔 = **VirusTotal 10건 초과**(14:56 UTC · *"provide an updated package, or send a message in the package review box"*) → **예외 거부 셈 · 우리 차례로 멈춤**(10-10 12차 "검수 중 · 예외 대기"에서 악화) · Validation·Verification은 Passed · 플래그 = `nexa-clip-0.1.5-windows-x64-setup.exe`(미서명 NSIS) · CPMR0041(projectSourceUrl) Guideline 반복.
**★ choco 포터블 0.2.1 승인**(*"approved by moderator Windos on 11 Oct 2026"* · 제출 10-10 07:56 UTC → 약 1일 · Scan 0~5건 주의만) · 버전 이력 0.1.5·0.2.1 Approved → 포터블은 guard 패키지별 판정(`c7fb80d`)대로 다음 릴리스 자동.
**winget 0.1.6**: #446464·#446465 OPEN · Validation-Completed · 모더레이터 대기 그대로(8일째).
**판정**: 0.1.5 설치본은 그대로 두면 진전 없음 → ⓐ 0.2.x 설치본 재제출(같은 미서명 NSIS면 재검출 가능성 큼) / **ⓑ Windows 코드 서명(T-77 · P2 → P1) 먼저**(권장) · 어느 쪽이든 0.1.5 리뷰 박스에 철회·대체 메시지 + unlist 권고.
**문서**: journal 10-12 1차 · TODO T-78(🔴 유지관리자 조치 대기) · T-77 P1 · T-76 결과 · MILESTONES v0.2.1 · BRANCHES(`fix/sync-echo-10-10` 병합 `3de050a` 보충 · `docs/progress-10-12`) · CLAUDE.md 현 단계 · 커밋 = `docs/progress-10-12` `619f35c` → main 병합 `3fc0f05` → push `f559b9c..3fc0f05` · ✅ CI `38206781732`(check 3-OS) · 후속 커밋 = BRANCHES 해시(협업 세션 작성) + 이 줄.
**☐ 결정 대기(사용자)**: T-77 코드 서명(ⓑ) 또는 ⓐ 재제출 · 0.1.5 unlist + 리뷰 박스 메시지 · 10-10 13차 ☐(설치본 `kiros33@lin.debug` 승인 · mac 유출 · S1~S3 · T-71·T-79 실기 · v0.2.2). → [journal](journal/2026-10-12.md)

---

## 2026-10-10 (13차 · linux) — Linux v0.2.1 첫 Debug 빌드 · ★ T-71 수정(받은 글 한 번 더 New) · ★ T-79 수신 항목 재전파 차단 · 같은 PC 전파 시험 · dev-restart.sh 개선

**세션 시작**: 로컬 main `f3a6781` → `8eeb15b` ff(27커밋) · `../nexa-ui` `a29102a` · `../nexa-license` `bcf6830`(v0.2.1 기준).
**Linux 첫 nexa-ui Debug 빌드** ✓(2m 28s · 경고 0) · 트레이·감시 정상 · 설치본(0.1.9)과 공존(잠금 = 데이터 폴더 기준).
**T-71**: 원인 = 원격 글(`text/plain;charset=utf-8`)과 Linux 되읽기(`text/plain`)를 이름 정확 일치로 비교 → 에코로 안 잡힘 · 수정 = `history.rs` `canon_format()`(개발 세션) · V0 history 16 ✓ · P1 `-p nclip-core -p nexa-clip` 221 ✓ · clippy ✓ · Debug PID 172857.
**실기**: 1차 판정 보류 — Debug ↔ 설치본 LAN 연결은 됐으나 양쪽 미승인이라 전파 0 · Debug 쪽은 `devices.txt` 승인(A) 처리 완료 · 설치본 쪽 승인은 사용자 결정 대기.
**★ T-79**(사용자 신고 — Windows(릴레이)에서 복사 → mac·Linux 수신 뒤 mac↔Linux가 한 번씩 더 주고받음): 종전 가드는 바이트 일치에서만 막음 → `dedup.rs` `payload_key()` + `tray_cmd.rs` 가드 = 같은 내용의 수신(⇄) 항목이 이력 최근 200에 있으면 전파 안 함(개발 세션) · test 222 ✓ · clippy ✓ · Debug PID 178679.
**같은 PC 전파 시험**: `scripts/linux-sync-e2e.sh`(S1 글 x11 · S2 글 wayland · S3 그림 · 표식 문자열 + 로그 키워드 + 오프셋/시각 자르기) · 하네스 실측 ✓(승인 전이라 FAIL = 예상) · 🔴 설치본이 시험 표식을 실기기 mac으로 전파함 → 경고 지표 추가.
**dev-restart.sh**: 이 트리 Debug만 종료(설치본 보존 · `--all` 예외) · 직전 로그 보관.
**V3**(`[V3 · 핵심]` · Linux · 커밋 전): fmt ✓ · clippy ✓ · test `--workspace` 412 / 0 / 무시 8 · check-3os ✓ · Release 5.08MB · 유휴 RSS 8.2MB.
**커밋**: 브랜치 `fix/sync-echo-10-10` → main 병합 `3de050a`(`eb1f1ad` · `f59c101` · `6e19dee` · `173b273`) · push `8eeb15b..3de050a` · CI `38053009657` ✅ 3 OS · 미배포(**v0.2.2 후보** = T-71 · T-79).
**☐ 결정 대기**: 설치본에서 `kiros33@lin.debug` 승인 · 시험 중 mac 유출 수용 여부(수용 / mac 앱 끄기 / 설치본 mac 연결 일시 해제).
**☐ 남은 것**: S1~S3 실행 · mac · Windows 실기(T-71 · T-79) · 설치본 0.1.9 → 0.2.1(사용자 sudo) · v0.2.2 릴리스 판단. → [journal](journal/2026-10-10.md)

---

## 2026-10-10 (3차 마감 · win) — choco T-76 완료 · 🔴 E2E 사고·수정 · 재실행 8/8 · v0.2.1 검토

**커밋**: `a734abd..95c24cc` **7건** — `bcccbd8` · `fdfa500` · `5936661`(문서) · `7a62590`(E2E 전용 대상 창) · `a6056d1`(키 전송 `Send-To` — 우리 창이 포그라운드일 때만) · `15e3c61`(사고 기록) · `95c24cc`(재실행 결과) · CI 전부 ✅.
**choco**(T-76 ✅): 두 패키지 0.1.5에 maintainer 댓글 게시(사용자 · 10-10 06:57 / 07:00 UTC) → **Responded** · 모더레이터 답변 대기 · 참고 = API 키는 push·unlist만 가능 · choco CLI는 검수 중 버전이 안 보임 → 상태는 OData Id+Version 조회로 확인.
**🔴 사고**: E2E(`win-e2e.ps1`)가 사용자의 **미저장 메모장 문서**에 시험 글자를 넣고 메모장을 종료(원인 = Win11 메모장 한 프로세스·탭 + 제목 패턴 식별 + 시작 시각 범위 종료 · 내용은 탭 상태에 보존) → 조치 `7a62590`(전용 창 · 자기 PID만) · `a6056d1`(포그라운드 확인 뒤에만 키 전송) · [33 §12](33-collab-session-operation.md) 상충 기록 · [journal 11차](journal/2026-10-10.md).
**재실행**(16:32 · 사용자 확인 뒤): **8/8 PASS** · notepad 0 → 0 · 전용 창·nexa-clip 잔존 0 · 붙여넣기(S4) ✓ + 사용자 실기 "정해진 위치에 붙음"(P5-1 ✓).
**v0.2.1 검토**(개발 세션): **릴리스 권고** — v0.2.0 이후 코드 변경 = `ed494f3`(Windows 붙여넣기 settle) · `bd11001`(영어 CLI) · NSIS 재시도(워크플로) · 형제 저장소 변경 없음 · 절차 = `rustup update` → check-3os → `cargo test --workspace`(V3) → 0.2.1 → 태그.
**지금**: Debug PID 12276(`15e3c61` 소스) 상주.
**✅ v0.2.1 릴리스**(사용자 지시 "새 버전 릴리즈 및 게시 진행" · 태그 `596e968` · V3 = test 403 · clippy 3타깃 ✓ · release `38035574119` **1차 ✅** · 자산 15 · 릴리스 노트 영어 · brew 0.2.1 · pkg.sosomlab.com 0.2.1 · winget·choco guard skip) · ★ **choco `nexa-clip-portable` 0.1.5 승인**(moderator Windos · 10-10) — 설치본 `nexa-clip` 0.1.5는 아직 검수 중 → ✅ **처리됨**: guard 패키지별 판정(`c7fb80d`) → run `38036119249`로 **포터블 0.2.1만 choco 제출**(pushed · 검수 큐 Pending) · 설치본은 승인 뒤 자동(T-78) · [journal 12차](journal/2026-10-10.md).
**☐ 결정 대기**: ~~T-74 v0.2.1 릴리스~~(진행 중) · T-77 Windows 코드 서명 · choco 답변(2~3일 뒤 페이지 확인). → [journal](journal/2026-10-10.md)

---

## 2026-10-10 (마감 종합 · win) — ★ v0.2.0 릴리스 · nexa-ui 전환 · 전반 점검 · 붙여넣기 결함 수정 · 영어 규칙 확대 · 스토어 대응

**커밋**: main `f3a6781..a734abd` **15커밋**(nexa-ui 전환 · 설정 카드 · 라이선스·파일 대화상자 · Debug 제목 · [닫기]/시스템 라벨 · 시험 언어 경합 · v0.2.0 버전 · NSIS 재시도 · 붙여넣기 settle `ed494f3` · 메모장 정리 규칙 `958d9d8` · CLI·릴리스 노트 영어화 `bd11001` · 문서 `a734abd`) · CI 전부 ✅(마지막 `38009415936`) · ★ choco 0.1.5 페이지 재점검(10차) = Ready for Review · VT 6~10건 예외 필요 · 댓글 게시 ✅(사용자 10-10 · 두 패키지 Responded · 답변 대기).
**릴리스**: **v0.2.0**(`d66a002` · release `37964721378` attempt 2 · 자산 15 · brew ✓ · pkg.sosomlab.com ✓ · winget·choco guard skip).
**전반 점검**(8차 · v0.2.0 포터블): 콜드 스타트 평균 **105 ms** · 설정 창 184 ms · CPU 유휴 0.008 % · 유휴 WS **13.4 → 13.5 MB**(10분 · 누수 징후 없음) · 메인창 24.3 MB(예산 40/96 ✓) · exe 2.32 MB · 오류·패닉 0 · E2E(`scripts/win-e2e.ps1` · 메모장 정리 규칙 포함) 수정 빌드 8/8.
**결함 1 수정**: Windows 팝업 Enter 붙여넣기가 글 있는 대상 앱에서 사라짐 → 포그라운드 전환 대기(`ed494f3`) — **v0.2.0 미포함 → v0.2.1 후보**(T-74).
**영어 규칙 확대**(사용자 · 9차): 패키지에 실리는 프로그램 내부 정보(`--help` · `status` · `--license` 출력 · 릴리스 노트 · 패키지 설명)도 영어 · UI = i18n · 로그·문서·주석 = 한국어(CLAUDE.md §4 · [18 §10](18-build-and-test.md) B).
**스토어 대응**(9차 조사): winget 0.1.6 PR 2건 = **정상 대기**(최근 New-Package 병합 중앙값 29일 · 같은 게시자 첫 등록 17~18일 · 지금 6일째) · choco nexa-clip 0.1.5 설치본 = VirusTotal 6~10건 → **사용자 계정으로 패키지 페이지에 예외 요청 댓글**(영문 초안 = journal 9차 · T-76) · 포터블 = 사람 검수 대기 · CPMR0041(projectSourceUrl)은 Guideline이라 nuspec 유지.
**지금**: ~~Debug PID 27984~~ → 3차 마감 기준 Debug PID 12276(위 절).
**☐ 결정·행동 대기**: ① ✅ choco 예외 요청 댓글 게시(사용자 · T-76 · 10-10 06:57/07:00 UTC · Responded) ② v0.2.1 패치 릴리스 여부(T-74) ③ Windows 코드 서명 결정(T-77 · VirusTotal 근본 대응) ④ 실기 잔여([21 §15](21-manual-test.md) · 실사용 편집기 붙여넣기 P5-1 · 트레이 아이콘 · 동기화) · 그 밖 T-72 · T-73 · T-75. → [journal](journal/2026-10-10.md)

---

## 2026-10-10 (8차 · win) — ★ v0.2.0 전반 점검(기능 · 속도 · 메모리)

**기준**: Release v0.2.0 windows-x64 포터블(공식 산출물) · 데이터 = Debug 복사본(222개) · sync off.
**기능**: `--version` · `status` · `peek` · `--license` 3종 · `settings` · `demo` · 단일 인스턴스 위임 ✓ · 10분 상주 stderr 0 · ⚠️ `taskkill`(WM_CLOSE)로 종료 안 됨(트레이 숨김과 같은 길 · 판정 = 개발 세션).
**E2E**(개발 세션 `scripts/win-e2e.ps1`): 수정 빌드 **8/8** · 공식 0.2.0 7/8 → ★ **결함 = Windows 팝업 Enter 붙여넣기가 글이 있는 대상 앱에서 사라짐**(`paste.rs` `restore`가 포그라운드 전환을 안 기다림 → 최대 250ms 폴링 + 60ms로 수정) · 설정 [닫기] 클릭 자동 검증 ✓.
**속도**: 콜드 스타트 평균 **105 ms**(Debug 233 ms) · 설정 창 184 ms · CPU 유휴 0.008 %.
**메모리**: 유휴 WS **13.4 → 13.5 MB**(10분 · 누수 징후 없음) · 메인창 24.3 MB · 예산 40/96 MB 안 ✓ · exe 2.32 MB.
**☐ 남은 것**: 붙여넣기 수정 커밋·push(다음 릴리스 대상) · 실사용 편집기에서 붙여넣기 재확인 · 트레이 아이콘·동기화 경로 실기. → [journal](journal/2026-10-10.md)

---

## 2026-10-10 (7차 · win) — ★ v0.2.0 릴리스 ✓

**릴리스**: 태그 `v0.2.0`(`d66a002`) · release `37964721378` — 1차 ✗(windows-arm64 "NSIS 설치" = Chocolatey 피드 **504** 일시 장애 · 아무것도 공개 안 됨) → 실패 잡 재실행 **attempt 2 ✅** · 자산 15 · brew 0.2.0(`4fa269e`) · pkg.sosomlab.com 0.2.0(linux-repo `37965742121` · APT + RPM).
**스토어**: winget **skip**(0.1.6 PR 검수 대기) · choco **skip**(0.1.5 미승인 — `IsApproved` 판정 첫 실전 정상).
**☐ 남은 것**: NSIS 설치 재시도(개발 세션) · Node 20 경고 · 실기 [21 §15](21-manual-test.md) · choco 설치본 결정 · T-72 · T-73. → [journal](journal/2026-10-10.md)

---

## 2026-10-10 (6차 · win) — ★ v0.2.0 릴리스 준비 · 배포 전 V3

**버전**: 0.1.9 → **0.2.0**(브랜치 `chore/release-0.2.0` · 의존 구조 변경 = 마이너) · 범위 = nexa-ui 전환 · 설정 카드 · 라이선스·파일 대화상자 · Debug 제목 · [닫기]/시스템 라벨.
**V3**: `rustup update stable` = unchanged · rustc 1.99.0 (b940084d7 2026-09-28) · fmt ✓ · clippy `--workspace --all-targets -D warnings` ✓ · test **403 통과 / 실패 0 / 무시 3** · `scripts/check-3os.sh` ✓(호스트 · x86_64-apple-darwin · x86_64-unknown-linux-gnu) · Release `nexa-clip.exe` **2,436,096 B(2.32MB · ≤ 10MB ✓)** · `nclip-imgdec.exe` 513,024 B · `--version` = **nexa-clip 0.2.0** · `packaging/render-manifests.sh` 영어 게이트 ✓(v0.1.9 실제 자산 15개로 렌더 · exit 0 · winget `locale.en-US` 생성) · 렌더 게이트 = 별도 없음 · 166초.
**게시**: winget 0.1.6 PR 2건 모더레이터 대기 → v0.2.0 **skip** 예상 · choco 0.1.5 설치본 = 예외 필요 · 포터블 = 사람 검수 대기 → **skip** 예상 · brew·pkg.sosomlab.com 자동.
**☐ 다음**: 버전 커밋 → push → 태그 `v0.2.0` → release 감시(7차). → [journal](journal/2026-10-10.md)

---

## 2026-10-10 (5차 · win) — push · CI 빨강(Ubuntu 시험 언어 경합) → 수정 · 설정 [닫기]·시스템 라벨

**CI**: `34890a4` run `37960530868` ✗(ubuntu 시험 2건 · 전역 언어 경합 · windows·macos ✓) → `f8a4ff4` 시험 직렬화(`lang_test_lock`) + 실기 2건(설정 [닫기]·Esc 무반응 · 테마/언어 "시스템 (현재값)" 표기) · push 전 check-3os ✓ · push `f8a4ff4` · CI run **`37961839033`** ✅(macos · ubuntu · windows — 형제 체크아웃 포함 첫 녹색).
**☐ 실기**: [21 §15](21-manual-test.md) P2-9 · P2-10. → [journal](journal/2026-10-10.md)

---

## 2026-10-10 (종합 · win) — ★ nexa-ui 전환 · 설정 카드 · 라이선스 · 파일 대화상자 · Debug 제목 (브랜치 `feat/nexa-ui` 5커밋 → main)

**커밋 5**: `566c541` P1-c′ nexa-ui 의존 전환(사본 nclip-gfx·nclip-ctl·nexa-conf 삭제 → `../nexa-ui` path · [DR-47](10-decision-record.md)) · `c240402` P2′ 설정 카드(그룹 트리 · 고급 9키 · 종속 잠금 9쌍 · 카드 · 자모 검색 · `app.lang = system` · [14 §7](14-settings-registry.md)) · `f224b05` P3′·P4′ 파일 대화상자(nexa-dlg) + 라이선스(`nclip-license` · `--license` CLI) · `9fe5d52` Debug 창 제목 "(Debug)" · `fa37a03` 4차 문서·[21 §15](21-manual-test.md).
**형제 저장소**: nexa-ui **192차**(`61e3073` · DR-46 컬러 이모지 이식 · 원격이 191을 먼저 써 번호 조정) · nexa-license(`e8cca60` · `bcf6830` · clip 분기) — **main에 push 완료**(push 순서 nexa-ui → nexa-license → nexa-clip · 새 규칙 = 수정 전 fetch · 기능 단위 커밋 + 즉시 push).
**검증**: 단계마다 V2(test 367 → 378 → 401 · check-3os ✓) · push 전 게이트 = `rustup update stable`(rustc 1.99.0 unchanged) + check-3os ✓(`fa37a03`) · Release 2.32MB · 유휴 WS 19.5MB(Debug).
**검수**(10-10 조회): winget 0.1.6 #446464·#446465 모더레이터 대기(10-04 뒤 무변화) · choco nexa-clip 0.1.5 = VirusTotal 6~10건 → **모더레이터 예외 없이 승인 불가** · nexa-clip-portable 0.1.5 = 1~5건(막힘 없음 · 사람 검수 대기).
**☐ 남은 것**: 사용자 실기 [21 §15](21-manual-test.md)(P1-1 · P2-1~8 · P4-1~6 · D1) · choco nexa-clip 0.1.5 대응 결정(VirusTotal 6~10건 → 모더레이터 예외 필요) · T-72 라이선스 발급 왕복 · T-73 nexa-font 중복 face(nexa-ui 과제). → [journal](journal/2026-10-10.md)

---

## 2026-10-10 (4차 · win) — 디버그 빌드 창 제목 "(Debug)"(`9fe5d52`)

**바꾼 것**(개발 세션): nexa-dir3 10-06 규칙 이식 — Debug 빌드면 메인 · 팝업 · 설정 창 제목이 "Nexa Clip (Debug)…"(릴리스 무변경). **☐ 실기**: Debug 재시작 뒤 제목([21 §15](21-manual-test.md) D1). → [journal](journal/2026-10-10.md)

---

## 2026-10-10 (3차 · win) — ★ P3′ 파일 대화상자 · P4′ 라이선스(브랜치 `feat/nexa-ui` · 미커밋)

**바꾼 것**(개발 세션): `crates/nclip-license`(nexa-license 어댑터 · Feature 0 · `--license` CLI 5종) · `license_win.rs` · `picker_win.rs`(nexa-dlg) · 설정 정보 › 라이선스 카드(Action + Info 4행) · 창 하나 보기 전환(설정 → 라이선스 → 파일 선택기) · 외부 crate = ed25519 계열 4(검증 전용 · [10 §3](10-decision-record.md)) · DR-47 ⑦ · [14 §7-9](14-settings-registry.md).
**검증**(협업 세션 · V2): fmt ✓ · clippy `--workspace --all-targets -D warnings` ✓ · test **401 통과 / 실패 0 / 무시 3**(378 + 23) · `scripts/check-3os.sh` ✓(호스트 · x86_64-apple-darwin · x86_64-unknown-linux-gnu) · Release `nexa-clip.exe` **2,432,000 B(2.32MB)**(≤ 10MB ✓ · P2′ 2.03MB 대비 +304KB — 서명 검증 코드) · Debug PID 39100 · 유휴 WS **19.5MB** / Private 4.7MB(≤ 40MB ✓) · CLI 스모크 4종 ✓.
**☐ 남은 것**: 사용자 실기 T-P4 7항목 · T-72 발급 왕복(발급기 = 사용자 PC) · T-P1·T-P2 실기 · P5′ 마감. → [journal](journal/2026-10-10.md)

---

## 2026-10-10 (2차 · win) — ★ P2′ 설정 카드 개편(브랜치 `feat/nexa-ui` · 미커밋)

**바꾼 것**(개발 세션): 그룹 트리(일반 · 클립보드 · 모양 · 동기화 · 고급) · 고급 9키 · 종속 잠금 9쌍 · 카드(키 ⧉ 복사 · [초기화] · 기본값) · 하단 [고급 스위치][설정 파일 열기…][닫기] · 자모 검색(`jamo.rs`) + 이력 · `app.lang = system`(nexa-sys) · [14 §7](14-settings-registry.md) 확정 · DR-47 ⑥.
**검증**(협업 세션 · V2): fmt ✓ · clippy `--workspace --all-targets -D warnings` ✓ · test **378 통과 / 실패 0 / 무시 3**(367 + 11 = card_tests 9 · jamo 2) · `scripts/check-3os.sh` ✓(호스트 · x86_64-apple-darwin · x86_64-unknown-linux-gnu) · Release `nexa-clip.exe` **2,128,384 B(2.03MB)**(≤ 10MB ✓ · P1-c′ 2.01MB 대비 +16KB) · Debug PID 31168 · 유휴 WS **18.9MB** / Private 4.7MB(≤ 40MB ✓).
**☐ 남은 것**: 사용자 실기 T-P2 9항목(그룹 · 고급 배너 · 종속 잠금 · 초기화 · 키 복사 · 자모 검색 · 설정 파일 열기 · 시스템 언어 · Switch/Combo) · P3′ → P4′ → P5′ · nexa-ui push(사용자). → [journal](journal/2026-10-10.md)

---

## 2026-10-10 (1차 · win) — ★ P1-c′ nexa-ui 의존 전환(브랜치 `feat/nexa-ui` · 미커밋)

**바꾼 것**(개발 세션): 사본 `nclip-gfx`·`nclip-ctl`·`nexa-conf` 삭제 → `../nexa-ui` path 의존(nexa-gfx · nexa-ctl · nexa-conf · nexa-font) · `nclip-plat/font.rs` → nexa_font · `memmap2` 제거 · hangul → `nexa_ctl::hangul` · ★ 설정 MouseUp을 잠긴 행 빼고 전 컨트롤에 · CI 형제 체크아웃 · [DR-47](10-decision-record.md)(DR-17 정정).
**검증**(협업 세션 · V2): rustc 1.99.0(`rustup update stable` = unchanged) · fmt ✓ · clippy `--workspace --all-targets -D warnings` ✓ · test **367 통과 / 실패 0 / 무시 3**(종전 578 − 삭제 크레이트 몫 211) · `scripts/check-3os.sh` ✓(호스트 · x86_64-apple-darwin · x86_64-unknown-linux-gnu) · Release `nexa-clip.exe` **2,112,000 B(2.01MB)**(≤ 10MB ✓ · 종전 10-04 0.1.6 Release 1,848,832 B) · `nclip-imgdec.exe` 513,024 B · Debug PID 4592 · 유휴 WS **19.3MB** / Private 4.6MB(DR-42 ④ ≤ 40MB ✓(Debug 빌드 · 기동 27초 · Peak 26.9MB)) · 글꼴 폴백 줄 = **종전과 다름** — 10-10 `Segoe UI Symbol → Segoe MDL2 Assets → Segoe Fluent Icons → Segoe UI Emoji → seguisym → seguiemj → arialuni → JetBrainsMono Nerd Font`(커버 ✓·🎉 true) vs 10-04 `Segoe UI Symbol → Segoe UI Emoji → JetBrainsMono Nerd Font` — nexa-font의 기호 폴백 후보가 늘어난 것으로 보임(판정 = 개발 세션).
**☐ 남은 것**: 사용자 실기 ①(설정 Switch·Combo 클릭) · nexa-ui `feat/bitmap-glyph` push(사용자 · 그 전엔 clip CI 빨강) · nexa-license clip 분기 커밋(사용자) · P2′ 설정 카드(진행 중) → P3′ → P4′ → P5′. → [journal](journal/2026-10-10.md)

---

## 2026-10-05 (26차 · linux) — ★ v0.1.9 릴리스 · .rpm · pkg.sosomlab.com dnf 저장소 첫 발행 ✓

**릴리스**: 태그 `v0.1.9`(`274273f`) · release `37264209908` ✅ · 자산 15(`.rpm` 추가 · `nexa-clip 0.1.9-1 x86_64` · 의존 glibc 계열) · brew 0.1.9 ✓.
**pkg.sosomlab.com**: linux-repo `37264409796`("외부 요청 · nexa-clip v0.1.9") → APT·**RPM** 둘 다 0.1.9 · `rpm/sosomlab.repo` · repomd 서명 검증 Good · `.rpm` 302 → GitHub.
**스토어**: winget·choco = guard skip(예측대로).
**☐ 남은 것**: Fedora/Rocky `dnf install` 실기(사용자 환경) · dnf5 `repo_gpgcheck` 확인 · 404.html · 이 VM 설치본 0.1.9 · winget·choco 검수 · Windows·mac 실기. → [journal](journal/2026-10-05.md)

---

## 2026-10-05 (25차 · linux) — ★ .rpm 산출물 추가 · v0.1.9 준비

**변경**(개발 세션): `packaging/linux/nexa-clip.spec` + `release.yml` "Linux 설치본(.rpm)" 스텝(러너 rpmbuild · 자산 `nexa-clip-{version}-linux-x64.rpm`) · 버전 0.1.9 · 새 버전 이유 = v0.1.8에 `.rpm`만 얹으면 `.deb` 재업로드로 해시가 바뀌어 저장소 전제를 깸.
**검증 방침**: 로컬 빌드 금지(사용자) → V3·check-3os 생략(Rust 소스 = V3 통과분 · 바뀐 것 = 버전·워크플로·포장) · CI·release run으로 판정.
**linux-repo**: `[rpm]` 수신 준비 끝(자산 없으면 경고만 · 사이트 dnf 안내는 RPM 저장소가 생길 때만) · v0.1.9가 RPM 첫 실동작 · ⚠️ dnf5 `repo_gpgcheck` 지원 미확인.
**☐ 남은 것**: push → CI → 태그 v0.1.9 → release·linux-repo·`rpm/sosomlab.repo` 확인 · Fedora/Rocky `dnf install` 실기(사용자 환경). → [journal](journal/2026-10-05.md)

---

## 2026-10-05 (24차 · linux) — ★ v0.1.8 릴리스 · pkg 자동 갱신 첫 실동작 ✓

**릴리스**: 태그 `v0.1.8`(`98ab8f0`) · release `37263475999` ✅(잡 전부) · 자산 14 · brew 0.1.8 ✓ · ★ `linux-repo` 잡 → linux-repo publish `37263714314`("외부 요청 · nexa-clip v0.1.8") → **pkg.sosomlab.com 0.1.8**(공개 약 10초 뒤 갱신 시작).
**스토어**: winget·choco = guard skip(예측대로 · 직전 검수 대기).
**관찰**: pkg.sosomlab.com은 없는 경로도 200 HTML(최상위 `404.html` 없음) → linux-repo 세션 전달 거리.
**☐ 남은 것**: 이 VM 설치본을 저장소 0.1.8로(사용자 sudo) · winget·choco 검수 · Windows·mac 실기 · RPM · T-68 · T-71. → [journal](journal/2026-10-05.md)

---

## 2026-10-05 (23차 · linux) — ★ v0.1.8 릴리스 준비

**포함**: T-70 VMware 파일 복사 되풀이 수정 · T-69 로그 미리보기 제거 · pkg.sosomlab.com 발행 신호(v0.1.8이 첫 실동작) · 버전 0.1.8(`chore/release-0.1.8` = `4bd5ee5`).
**게시 상태**(13:19 KST): winget 0.1.6 PR 2건 OPEN · Validation-Completed · 모더레이터 대기 · choco 0.1.5 in moderation(Verification·Scan Pending · 새 댓글 0) · brew 0.1.7 · pkg 0.1.7.
**v0.1.8 판정**: winget·choco = guard skip(검수자 차례 · 사용자 조치 없음) · brew·Release·pkg = 자동.
**V3**: ✓(rustc 1.99 · check-3os · test 578 · Release 4.6 MB ≤ 10 MB · Debug 유휴 15 MB ≤ 40 MB · 렌더 게이트 · E2E 생략) · ⚠️ Debug 최고 메모리 208 MB 관찰(Release 대표값 아님).
**☐ 다음**: 커밋 → 병합 → push → CI → 태그 v0.1.8 → release·brew·pkg 확인. → [journal](journal/2026-10-05.md)

---

## 2026-10-05 (22차 · linux) — ★ T-69: 로그에서 항목 미리보기 제거 · 서명 키 사본 삭제

**수정**(개발 세션 · `fix/log-no-preview`): 앱 로그의 항목 표기 = 종류만(`<글>` 등) · 미리보기는 `NEXA_CLIP_DIAG`에서만.
**검증**: Debug PID 10859(진단 모드 없음) · 실기 = 시험 문자열 복사 → 로그에 `<글>`만 · 문자열 0건 ✓ · V2 ✓(check-3os · test 578 · Release).
**정리**: VMware 캐시의 서명 키 zip 사본 21벌 삭제(사용자 지시) · ⚠️ 휴지통 원본 1개 · 과거 시스템 로그의 토큰 앞부분은 남아 있음(사용자 결정).
**☐ 남은 것**: 커밋·push(T-70과 함께) · 설치본 교체 · T-71. → [journal](journal/2026-10-05.md)

---

## 2026-10-05 (21차 · linux) — ★ T-70 수정: 가상 머신 다리 파일 타깃 되풀이 요청 차단

**수정**(개발 세션 · `fix/vm-bridge-file-recopy`): 소유자가 VMware 다리이고 파일 타깃이면 내용 요청 0회 · VMware 임시 경로가 보이면 멈춤 · settle은 파일 목록이면 다시 읽지 않고 표현 이름만 비교 · 폴링도 다리 파일이 그대로면 안 읽음.
**검증**: Debug PID 7490(진단 모드 · 12:49:27) · V2 ✓(check-3os · test 577 · Release) · 실기 = ✅ 통과(다리 파일 타깃 "읽지 않는다" 4건 · VMware 캐시 새 파일 0 · mac↔Linux 동기화 정상) · 관찰 = 받은 글이 한 번 더 New(T-71).
**질의 답**: "파일 이름+해시 동일성" 단독으론 부족(전송은 요청만으로 시작 · 해시는 내용 읽기 = 전송 대기·DR-6 충돌) · 후속 후보 = 이력 중복 판정에 이름+크기.
**☐ 남은 것**: 커밋·push · 설치본 교체 · 키 zip 사본 정리(사용자). → [journal](journal/2026-10-05.md)

---

## 2026-10-05 (20차 · linux) — 트레이 아이콘 재부팅 뒤 보임 · ★ VMware 파일 복사 되풀이(T-70)

**T-68**: 리부팅하니 보임(재로그인 때만 안 보였음) · 로그인 직후 등록 경합 추정 · 원인 미확정.
**★ T-70(새 문제 · P1)**: 호스트→게스트 파일 복사 한 번에 VMware가 같은 파일을 약 20번 전송(캐시에 같은 zip 21벌 · 10-04에도 265벌 · 캐시 237 MB) — 추정 원인 = 우리 감시가 한 복사에 스냅숏을 최대 5번 읽으며 매번 파일 타깃까지 요청 → VMware가 요청마다 새 전송. 수정 방향(파일 타깃 1회 · settle 재읽기 제외 · vmblock 임시 경로 제외) = 사용자 확인 대기. 🔴 캐시에 서명 키 zip 사본 남음(정리 = 사용자).
→ [journal](journal/2026-10-05.md)

---

## 2026-10-05 (19차 · linux) — 발행 신호에 요청 정보 싣기

**변경**: linux-repo(별도 세션 `linux-repo-b7` · `389fa3c`)가 publish 실행에 요청 기록·진행 기록 Summary를 남기게 됨 → nexa-clip `release.yml` `linux-repo` 잡의 `client_payload`를 `app · tag · repo · run_url`로(개발 세션 · `ci/linux-repo-dispatch-payload`). 확인 = YAML 파싱 + 모의 실행 · check-3os 생략(Rust 무변경 · 1.99 통과분 유효) · 실동작은 다음 정식 태그.
**push**: `756f0b6..0ec5066`(병합 `9bcda57`) · ✅ CI `37260345888`.
**☐ 남은 것**: linux-repo SETUP §7(linux-repo 세션 몫) · T-68 · T-69. → [journal](journal/2026-10-05.md)

---

## 2026-10-05 (18차 · linux) — 진행사항 최신화 · 트레이 아이콘 미표시 조사 · 로그 미리보기 관찰

**7단계**: `5da60d5`(`ci/linux-repo-dispatch` · `release.yml` `linux-repo` 잡 + 17차 문서) · push 전 rustc 1.99 · check-3os ✓ · 실동작은 다음 정식 태그.
**트레이 아이콘 미표시**(사용자 문의): apt 직접 원인 아님(파일 교체만) · 재로그인 뒤 등록·아이콘·메뉴 모두 정상인데 안 보임 · 원인 미확정(로그인 직후 등록 경합 추정 · [T-68](TODO.md)).
**관찰**: 앱 로그가 항목 미리보기(앞 약 30자)를 시스템 journal에 남겨 복사한 비밀 문자열 일부가 들어감 → 가림/축소 결정 대기([T-69](TODO.md)).
**pkg.sosomlab.com**: 배포마다 최신 릴리스로 전체 재생성 · 안내 화면 패키지 표도 생성 때 자동 채움 · 손댈 것 = 새 앱 toml · 안내 문구.
**push**: `be76985..756f0b6`(병합 `1108a41`) · ✅ CI `37259467475`.
**☐ 남은 것**: linux-repo SETUP §7 · T-68(Beep 아이콘 여부 · 재시작 복귀 여부) · T-69 결정 · 발행 신호 실동작. → [journal](journal/2026-10-05.md)

---

## 2026-10-05 (17차 · linux) — ★ Linux 서명 APT 저장소 `pkg.sosomlab.com` 가동 · Clip 발행 신호

**가동(사용자 지시 · T-67 1단계)**: `pkg.sosomlab.com`(Cloudflare Pages `linux-repo` · 소스 [`SosomLab/linux-repo`](https://github.com/SosomLab/linux-repo)) — 색인·서명만 Pages, `.deb`는 GitHub Release 302 · 키 RSA 4096 `…8FD6`(만료 2028-10-04) · 앱 등록 = `apps/<패키지>.toml`(다른 앱도 같은 방식) · 이 VM 설치본 = 저장소의 **0.1.7**(apt 출처 확인).
**설치(사용자 안내)**: 키링 → `/usr/share/keyrings/` · `sosomlab.sources` → `/etc/apt/sources.list.d/` · `sudo apt install nexa-clip` · 이후 `apt upgrade`로 갱신.
**Clip 연동(개발 세션 · `ci/linux-repo-dispatch` · 미커밋)**: `release.yml`에 `linux-repo` 잡 — 릴리스 공개 뒤 `app-released` dispatch(토큰 등록됨) · 실동작은 다음 정식 태그에서 확인.
**☐ 남은 것**: 발행 신호 실동작 · RPM · AUR · 설치 스크립트 · 다른 앱 등록 · 위키·홈페이지 apt 안내. → [journal](journal/2026-10-05.md) · [35 §0-1](35-linux-distribution-channels.md)

---

## 2026-10-05 (13~16차 · mac) — 협업 운영 규칙 · Linux 배포 채널 보충 · 진행사항 최신화(문서만)

**문의**: "우측 아래 노란 동그라미" = 트레이 아이콘 **우하단 주황 점 = 파일 받는 중**(DR-44) · 메인창 상태줄 점에는 노란색 없음.
**★ 운영 규칙(사용자)**: 두 세션 모두 **상대 요청에 응답할 수 있게 수신을 늘 열어 둔다** — 긴 명령 백그라운드 · 매 차례 도착 메시지 먼저 · 바로 못 하면 "받음·언제" · 쉬기 전 미답 0 · 권한 모드 맞춤 → [33 §9-0](33-collab-session-operation.md) · CLAUDE.md §4.
**T-67 보충**: Cloudflare Pages로 APT·RPM 호스팅 검토([35 §3-14](35-linux-distribution-channels.md) — 한도 충분 · 저장소 경로 캐시 규칙 금지 · 색인만 Pages + 패키지는 Release 302 · apt 리다이렉트 실기 선행) · 중앙 목록 후보 deb-get·AM(§3-15 · 미확인).
**push**: `0ac1789..42d2980`(13·14차) · ✅ CI `37252733397` 3잡 success · mac Homebrew `cargo` PATH 함정 → [18](18-build-and-test.md) 문제 해결 한 행.
**☐ 남은 것**: T-67 결정(사용자) · winget 0.1.6 모더레이터 → 0.1.7 · choco 0.1.5 승인 · Windows·mac 0.1.7 실기 · Linux 21 §14 · Actions Node.js 20 경고 · 두 세션 권한 모드 맞춤. → [journal](journal/2026-10-05.md)

---

## 2026-10-05 (12차 · linux) — ★ v0.1.7 릴리스

**릴리스**: 태그 `v0.1.7`(`a623d45`) · release `37224752162` ✅(잡 전부 · 약 4분) · 자산 14 · 노트 영어 라이선스 줄 ✓ · brew 탭 0.1.7 ✓.
**스토어**: winget = guard skip(0.1.6 PR #446464·#446465 모더레이터 대기 · 새 PR 없음) · choco = guard skip("마지막 제출 버전 0.1.5 미승인" — 10-05 수정 guard 동작 확인 · 0.1.7 피드 항목 0).
**☐ 남은 것**: winget 0.1.6 병합 → 0.1.7 · choco 0.1.5 승인 → 다음 릴리스 자동 · Windows·mac 0.1.7 실기 · Linux 21 §14 · Linux 설치본을 0.1.7로 맞출지 · Actions Node.js 20 경고. → [journal](journal/2026-10-05.md)

---

## 2026-10-05 (11차 · linux) — ★ v0.1.7 릴리스 준비 · 배포 전 V3 ✓

**게시 상태**(03:10 KST): winget 0.1.6 #446464·#446465 = OPEN · Validation-Completed · 모더레이터 대기(사람 댓글 0) · choco 0.1.5 = in moderation · Validation Passed · Verification·Scan Pending · 검수자 새 요구 0 · brew = 0.1.6.
**판정**: v0.1.7 태그 = winget skip(열린 PR · 닫지 않고 대기) · choco skip(0.1.5 검수 중) · brew 자동. ★ choco guard 결함(직전 git 태그 기준 → 0.1.6 미제출이라 영구 skip) → **"choco에 마지막으로 낸 버전" 기준으로 수정**(개발 세션 · 음성·양성·이력 없음 대조).
**V3**(협업 세션): rustc 1.99 · check-3os ✓ · test 574 ✓ · Release ✓ `nexa-clip 0.1.7` 4.6MB ≤ 10MB · 유휴 메모리 최고 20.7MB ≤ 40MB · 렌더 게이트 ✓(영어 전용 · copyright) · E2E 생략(wl-copy·xclip 미설치) · Windows·mac 실기 미실시.
**☐ 다음**: 커밋 → 병합 → push → CI → 태그 v0.1.7 → release 감시 · 저장소 변수 확인(사용자). → [journal](journal/2026-10-05.md)

---

## 2026-10-05 (10차 · linux) — 진행사항 최신화

**상태**: main `3cc703d` · push `d2d3dbd..3cc703d`(문서) · CI `37221297704` ✅ · **설치본 PID 589231**(`aa383cd` 빌드 · 동작 = 최신 소스) · Debug 없음 · 로컬 rustc 1.99.0 · ★ v0.1.7 후보 누적(10-04 15~22차 + 10-05 1~9차 · 배포 전 V3 필요).
**오늘(10-05) 고친 것**: 단축키 유지 1회(T-57) · 트레이 점 가독성 · Linux 플랫폼 결함 묶음(T-41 · T-15c · T-63 · T-64 · T-38) · 단축키 조합 변경(id) · 붙여넣기 워커 · 컬러 이모지(DR-46) · 표 격자 · 폴링 도구 실행 축소 · 검색창 진단 · Linux 배포 채널 조사(35) · CI 빨강 수습 + 재발 방지(V2 앞 `rustup update stable`).
**☐ 남은 것** — 사용자 실기: 21 §14 ☐(제외 앱 · 터미널 · SNI · 감시 재연결 · 테마 · 붙여넣기 3종) · 설치본 단축키 조합 변경 · 재로그인 뒤 SNI·자동 시작 · Windows·mac 전부(트레이 점 · mac 이미지로 복사 · mac 종료 신호·둘째 실행) · 결정 대기: T-67 · v0.1.7 시점 · 이모지 순서 · T-54 ⓐⓑ · T-48 · 검수 대기(재점검 안 함): winget 0.1.6 · choco 0.1.5. → [journal](journal/2026-10-05.md)

---

## 2026-10-05 (9차 · linux) — ★ 남은 Linux 업무 통합(컬러 이모지 · 표 · 실행 횟수 · 진단 · 붙여넣기 워커) (브랜치 · 병합 전)

**사용자 결정 5건**: 컬러 이모지 = 시스템 글꼴 PNG 해석 예외([DR-46](10-decision-record.md)) · T-54 = 실행 횟수만 줄이기 · T-58 = 진단 추가 · 표 = 열 폭 + 테두리 · 마무리 = push + 설치본 교체.
**수정**(개발 세션 · `fix/linux-leftovers-10-05`): Linux 컬러 이모지(CBDT) · 서식 보기 표 격자·열 폭·채움색 · Wayland 폴링 도구 실행 1+N → 2 · 검색창 글자 진단 · 남은 붙여넣기 3종 워커화.
**검증**: Debug PID 585003(글꼴 진단 🎉=true) · 실기 ✓ 이모지(🎉·🚀 컬러 · 👍 흑백 = 한계) · 표 · V2 ✓(check-3os · test 574 · Release 4.9MB) · ☐ 붙여넣기 3종 · KDE·Sway.
**병합·push**: main `aa383cd` · push `1e41bf6..aa383cd`(19커밋) · ✗ CI `37219040880`(1.99 린트 `suspicious_runtime_symbol_definitions` · `console.rs` read/write 서명) → 수정 `d2d3dbd` push → ✅ **CI `37219898252`** · 재발 방지 = V2 앞 `rustup update stable`(로컬 1.99.0).
**설치본**: PID 589231 · SHA `164d3dd3…` = `target/release`(V2 산출물과 SHA 다름 = 재컴파일 · 원인 미확인) · 252개 복원 · 🎉=true · 단축키 ok · 키 주입 ok · LAN 직결.
**☐ 남은 것**: 설치본 앱 ID에서 단축키 조합 변경 재확인 · 재로그인 뒤 SNI·자동 시작 · 21 §14 ☐ · T-67 · v0.1.7. → [journal](journal/2026-10-05.md)

---

## 2026-10-05 (7차 · linux) — ★ 단축키 다른 조합으로 변경 미적용 수정(T-38) (미커밋)

**원인**: GNOME이 (앱, 단축키 id)별로 승인한 조합을 기억 → 같은 id로 다시 등록하면 새 조합을 무시(승인 창도 없음).
**수정**(개발 세션 · `tray.rs`): 기본이 아닌 조합은 id에 조합 포함(`a1_shift_alt_v`) → 승인 창 → 적용 · 기본 조합은 종전 id(재승인 없음).
**검증**: Debug PID 562307 · ✅ 사용자 실기("단축키 변경 정상 동작" · C→V) · V2 ✓(check-3os · test 565 · Release).
**☐ 남은 것**: 커밋 · 설치본 교체 · 설치본 앱 ID에서도 조합 변경 확인. → [journal](journal/2026-10-05.md)

---

## 2026-10-05 (6차 · linux) — UI 스레드 블로킹 잔여(T-41 ④) · Linux 결함 묶음 현황 (미커밋)

**수정**(개발 세션): 팝업 선택 붙여넣기(포커스 복원 + 키 주입)를 워커에서 · OS 테마 선호 캐시.
**검증**: Debug PID 558107 · E2E ✓(팝업 Enter → ONLYOFFICE 시트에 붙음 · 주입 로그가 워커에서) · V2 ✓(check-3os · test 564 · Release) · ☐ 테마 전환 실기.
**묶음 현황**(4~6차): 끝냄·실기 ✓ 9건 · 코드만(실기 ☐) 7건 · 단위 테스트만 3건 · 남음 = 스택/평문/전송 완료 붙여넣기의 UI 스레드 실행 · 승인 창 대기 · 결정 대기 = T-18f · T-54 · T-58.
**☐ 남은 것**: 커밋 · 설치본 교체 · 21 §14 실기. → [journal](journal/2026-10-05.md)

---

## 2026-10-05 (5차 · linux) — 단축키 런타임 재등록(T-38) · 고착 풀기 헛 주입 조정(T-66) (미커밋)

**수정**(개발 세션): Linux에서도 설정의 단축키 변경을 재시작 없이 다시 등록(포털 세션 세대 교체) · 고착 모양이 200ms 이어질 때만 풀기 주입.
**검증**: Debug PID 554359 · 하네스 ✓(기동 등록 · `c-first` 고착 풀림 · 길게 쥔 정상 순서에서 헛 주입 없음) · V2 ✓(check-3os · test 564 · Release) · ☐ 설정 창 단축키 변경 즉시 적용(사용자 · 21 §14 L8).
**☐ 남은 것**: 커밋 · 설치본 교체 · T-41 ④ 잔여 · 결정 대기 T-18f · T-54 코드 후보 · T-58 미상. → [journal](journal/2026-10-05.md)

---

## 2026-10-05 (4차 · linux) — ★ Linux 플랫폼 결함 묶음(T-41 잔여 · T-15c · T-63 · T-64) (미커밋)

**수정**(개발 세션 · `fix/linux-audit-10-05`): 감시 재연결 · 재복사 승격(같은 출처 앱일 때만) · 출처 앱 · SIGINT/SIGTERM 정상 종료 · 둘째 실행 열기 위임 · SNI 재등록 · INCR 해제 · 순수 Wayland 안내 · `.desktop` 이스케이프 · UI 스레드 블로킹 일부 · Wayland 메인창 토큰 · 터미널 Ctrl+Shift+V · 자동 시작 로그 경로 · 서식 보기 표(칸·색).
**검증**: Debug PID 550441 · 실기 ✓ = 재복사 · 출처 앱 · 종료 신호 · 열기 위임 · 표 표시 · 자동 시작 로그 / ☐ = 감시 재연결 · SNI 재등록 · 터미널 · Wayland 메인창(이 환경 불가) · V2 ✓(check-3os · test 564 · Release) · "키 주입 권한" 대기 = 앱 ID 차이 토큰(소스 무관 확정).
**☐ 남은 것**: 커밋 · 설치본 교체(지금 Debug만 가동) · 21 §14 실기 · 결정: T-18f 컬러 이모지(PNG 해석기 ↔ 격리 원칙) · T-54 코드 후보. → [journal](journal/2026-10-05.md)

---

## 2026-10-05 (3차 · linux) — ★ 트레이 LAN 점 가독성 · ★ 설치본 교체 · 진행사항 최신화

**상태**: main `1e41bf6` · push `606be27..1e41bf6` · CI `37213062951` ✅ · **설치본 PID 539964 가동**(`/usr/bin/nexa-clip` = `target/release` SHA `67308950…` · 251개 복원 · 단축키 ok · LAN 직결 연결됨) · Debug 없음 · ★ 10-04 17차부터 보류였던 **설치본 교체 해소**(사용자 직접 지시 · 개발 세션 수행) · v0.1.7 후보 누적.
**수정**(개발 세션): 트레이 점 세 개 = 흰 테두리 · 크기 7/32×0.9(종전 5/32) · LAN 점 `0x0000FF`(사용자 지정) — 원인 = 점은 그려졌지만 바탕과 대비 부족(사용자 판정) · 3-OS 공통([DR-44](10-decision-record.md) ⑥).
**검증**: V2 ✓(check-3os · test 562 · Release = 설치본 SHA 동일) · ☐ 사용자 실기(최종 빌드 점 가독성 · Windows).
**☐ 남은 것** — 사용자 실기: 트레이 점 · T-57 · T-66 실사용 · 이미지로 복사(Linux) · 그림 상한(Windows) · 잘라내기 · 알림 제목 · mac 이미지로 복사 · 결정 대기: 서식 글 아이콘 · T-48 · T-63 · T-64 · v0.1.7 · 검수 대기(재점검 안 함): winget 0.1.6 · choco 0.1.5. → [journal](journal/2026-10-05.md)

---

## 2026-10-05 (2차 · linux) — 진행사항 최신화

**상태**: main `606be27` · push `26bfff3..606be27`(7커밋) · CI `37211805083` ✅ · V2 ✓(test 562 · check-3os · Release) · **Debug PID 536582 가동 중** · ⏸ **설치본 미교체**(권한 거부 · 사용자 pkexec 필요 · 지금 내려가 있음) · ★ v0.1.7 후보 누적(10-04 15~22차 + T-57).
**21차 push 뒤 고친 것**: 단축키 글자 고착 재발(T-66 · 한글 시작 4회 ✓) · 하네스 옵션 · T-55 실기 ✓ · 단축키 길게 쥐면 토글 반복(T-57 · 하네스 ✓).
**☐ 남은 것** — 사용자 실기: T-57 · T-66 실사용 · 이미지로 복사(Linux) · 트레이 LAN 파랑 점 · 그림 상한(Windows) · 잘라내기 · 알림 제목 · mac 이미지로 복사 · 결정 대기: 서식 글 아이콘 · T-48 · T-63 · T-64 · v0.1.7 · 검수 대기(재점검 안 함): winget 0.1.6 #446464·#446465 · choco 0.1.5. → [journal](journal/2026-10-05.md)

---

## 2026-10-05 (1차 · linux) — ★ 팝업 단축키 길게 쥐면 토글 반복(T-57) 수정 (미커밋)

**원인**(실측): 단축키를 쥐고 있으면 mutter가 포털 `Activated`를 500ms 뒤부터 약 30ms 간격으로 계속 보내고 `Deactivated`는 안 보냄 → 신호마다 열기/닫기.
**수정**(개발 세션 · `hotkey_linux.rs`): 키 반복 지연(+120ms) 안의 둘째 신호부터 반복으로 보고 200ms 안에 이어지는 동안 버림 · 뜸을 두면 새 누름(토글 유지) · 한계 = 띄운 뒤 약 0.6초 안의 빠른 두 번은 한 번.
**검증**: Debug PID 536582 · 하네스 ✓(2.5초 유지 = 열기 1회 · 다시 누르면 닫기) · V2 ✓(check-3os · test 562 · Release) · ☐ 사용자 실기.
**☐ 남은 것**: 사용자 실기 · 커밋 · 설치본 교체(10-04 17차부터 보류). → [journal](journal/2026-10-05.md)

---

## 2026-10-04 (22차 · linux) — ★ 팝업 단축키 글자 고착(T-15d) 재발 수정 (미커밋)

**근인**: 09-27 잔향 게이트가 키 이벤트에만 걸려, 한글 입력 상태에서는 고착된 `c`의 반복이 입력기 이벤트("ㅊ")로 새어 들어옴 + 고착 자체를 풀지 않았음.
**수정**(개발 세션): 잔향 중 입력기 이벤트 버림 · 고착이 보이면 포털로 그 키 누름+뗌 주입해 풂 · 입력기 이벤트를 버렸으면 BackSpace 한 번으로 조합 자모 정리.
**검증**: Debug PID 530629 · 하네스 ✓(`c-first` 2회 = 고착 해소 · 검색창 "rk"만 · 한/영 전환 정상) · V2 ✓(check-3os · test 561 · Release) · ✅ **한글 시작 상태 하네스 4회**(사용자 지시 · 검색창 "가"만 · 한/영 유지) · ☐ 사용자 실기.
**덤**: T-55 실기 ✓(Nautilus 파일 복사 → 파일 항목).
**커밋**: main `cd3d614`(push 안 함).
**☐ 남은 것**: 사용자 실기 · 설치본 교체(17차부터 보류). → [journal](journal/2026-10-04.md)

---

## 2026-10-04 (21차 · linux) — 진행사항 최신화

**상태**: push `11dff8e..26bfff3`(19커밋) · CI `37208872295` ✅(ubuntu · windows · macos) · V2 = `d0eb320` 기준 ✓(test 560 · check-3os · Release) · **Debug PID 525060 가동 중** · ⏸ **설치본 미교체**(권한 거부 · 사용자 pkexec 필요 · 지금 설치본 내려가 있음) · ★ 미릴리스 수정 누적(15~20차) = **v0.1.7 계기**.
**오늘 Linux 고친 것**: 서식 글 대표 순위 · 축출 로그 · Nautilus 평문 표식 → 파일 · 잘라내기 미전파 · 트레이 점 3개 · 알림 제목 버전 제외 · 그림 상한 설정 · 클립보드 다리 되쓰기 흡수 · 이미지로 복사 표현 이름 · ONLYOFFICE 개체 미리보기·원래 배치(실기 ✓).
**☐ 남은 것** — 사용자 실기: 이미지로 복사 붙여넣기(Linux) · 트레이 LAN 파랑 점 · 그림 상한 설정(Windows) · 잘라내기 미전파 · 알림 제목 · T-55 · mac 이미지로 복사 · 결정 대기: 서식 글 아이콘 · T-48 · T-63 · T-64 · v0.1.7 · 검수 대기(재점검 안 함): winget 0.1.6 #446464·#446465 · choco 0.1.5. → [journal](journal/2026-10-04.md)

---

## 2026-10-04 (20차 · linux) — ★ ONLYOFFICE 개체 여러 개의 원래 배치 복원 (T-65 · 미커밋)

**신고**(사용자 실기): 개체 3개 복사 → 개체 인식·미리보기 ✓ · 도형 붙여넣기 ✓ · 그러나 미리보기·"이미지로 복사"가 가로로 나란함.
**수정**(개발 세션): HTML `pptData` 이진에서 도형 자리(EMU)를 읽어(`onlyoffice_shape_rects`) 배율이 맞으면 원본 배치로 합성(`place_shapes` · `compose_at`) · 안 맞으면 종전 가로 배치 · 문서화 안 된 형식 = 휴리스틱.
**검증**: Debug PID 525060 · V2 ✓(check-3os · test 560 · Release) · ✅ **사용자 실기**("슬라이드는 정상 동작!" — 개체 미리보기·원본 배치).
**커밋**: main `d0eb320`(push 안 함).
**☐ 남은 것**: 설치본 교체(17차부터 보류) · 미확인 = 이미지로 복사 Linux 실기 · 다리 되쓰기 흡수 실기 · mac/Windows. → [journal](journal/2026-10-04.md)

---

## 2026-10-04 (19차 · linux) — ONLYOFFICE 프레젠테이션 개체 "[image]" → 그림 개체 (미커밋)

**원인**(실측): 프레젠테이션 복사 = `text/html` 하나뿐(슬라이드 = 인라인 PNG `<img>` 한 개 · 평문·그림 표현 없음) → 서식 글 · "미리보기 없음"/"[image]…".
**수정**(개발 세션): 글 없이 인라인 그림뿐인 HTML → 종류 개체 + "[이미지] W×H" + 섬네일 · 개체도 "이미지로 복사" 가능. 여러 개체의 원래 배치는 HTML에 위치가 없어 미해결(T-65).
**검증**: Debug PID 521581 · V2 ✓(check-3os · test 557 · Release) · ☐ 사용자 실기.
**☐ 남은 것**: T-65 결정 · 사용자 실기 · 커밋 · 설치본 교체(17차부터 보류). → [journal](journal/2026-10-04.md)

---

## 2026-10-04 (18차 · linux) — ONLYOFFICE 시트 표 붙여넣기 · 클립보드 다리 되쓰기 흡수 (미커밋)

**원인**(실측): 시트 복사 = 평문 + `text/html` 9KB + `image/png`(원본 그림) → `vmware-user`가 2~3초 안에 평문만으로 다시 쥐어 평문 항목이 대표(옛 설치본) · "이미지로 복사" 게시를 `vmware-user`가 18개 표현으로 다시 쥐어 그림 항목 2개.
**수정**(개발 세션 · `tray_cmd.rs`): 5초 안 직전 서식 글의 평문판 · 우리가 방금 게시한 그림의 되쓰기 → 이력에 넣지 않음.
**검증**: Debug PID 515200(LAN 직결 로그 ✓ · 단축키 ok) · 실기 = 표 서식 그대로 붙음 ✓ · 흡수 경로·이미지로 복사 = 미확인/사용자 실기 대기 · V2 ✓(check-3os · test 557 · Release).
**관찰**: Rich 보기 표 칸 구분 없음·다크 테마 색 묻힘(T-63) · 로그인 자동 시작은 Debug를 띄워도 `/usr/bin/nexa-clip` 그대로(설계).
**☐ 남은 것**: 커밋 · 설치본 교체(사용자 · 17차부터 보류) · 이미지로 복사 사용자 실기 · T-63. → [journal](journal/2026-10-04.md)

---

## 2026-10-04 (17차 · linux) — Linux QA 묶음 · V2 ✓ (미커밋)

**수정**(개발 세션 · 브랜치 `fix/linux-qa-10-04b`): T-62 대표 순위·수신 가드(15차) · **T-61 축출 로그**("이력 축출: N건 — 용량 예산 · 개수 상한 · 보관 기한 · 남은 이력") · **T-55** Nautilus 평문 표식 → 파일 항목 · **T-53 ⓐ** 잘라내기 미전파([DR-45](10-decision-record.md)) · **T-59** 트레이 점 3개 — 좌상단 녹 = 릴레이 · 좌하단 파랑 = LAN 직결 · 우하단 주황 = 파일 받는 중([DR-44](10-decision-record.md)) · 알림 제목·포털 단축키 설명에서 버전 제외 · 그림 상한 설정 3키(`cap.cell_pic_rows`·`cols`·`cells`).
**검증**(협업 세션 · V2): check-3os ✓(fmt · clippy linux·windows·mac) · test **557 통과 / 실패 0 / 무시 9** · Release ✓(4.7MB).
**운영**: V3 주기 = **1일**(사용자 · [33 §5-7](33-collab-session-operation.md)).
**☐ 남은 것**: 커밋 → 설치본 교체(pkexec = 사용자) · 실기(축출 로그 · Nautilus 레거시 복사 · 잘라내기 미전파 · 트레이 점 3개 · 알림 제목 · Windows Excel 상한 설정) · 결정 대기 = 서식 글 아이콘 · T-48. → [journal](journal/2026-10-04.md)

---

## 2026-10-04 (15차 · linux) — ★ 서식 글 붙여넣기 서식 사라짐 수정 · Debug 실기

**원인**(실측): ONLYOFFICE 복사는 표현 2개로 정상 캡처 → 약 2초 안에 VMware 클립보드 다리(`vmware-user`)가 평문만으로 다시 쥐어 같은 글의 평문 항목이 생김(매번은 아님) → 중복 제외 대표 = "가장 최근 로컬"이라 평문이 대표 → 팝업에서 골라도 평문이 붙음 · 추가 경로 = mac이 평문으로 되돌려 보내면 수신 게시가 덮음.
**수정**(개발 세션 · 4파일 · 미커밋): 대표 순위 핀 > 서식 > 로컬(`dedup.rs` · 테스트 2) · 수신 항목이 맨 앞 서식 항목의 평문판이면 클립보드 게시 생략(`tray_cmd.rs` · 이력에는 들어감).
**검증**: Debug PID 503158(협업 세션 · 단축키 ok) · clippy 지적 1건 → 별칭 수정 ✓ · dedup 4 통과 · 실기 (a) 복사 → 팝업 Enter = 표현 2개 · 서식 유지 ✓ (b) 더 최근 평문이 있어도 서식 항목이 대표 · 서식 유지 ✓. 미확인 = 수신 가드 실기 · mac 왕복 · Windows/mac · V2.
**사용자 실기 ✓**("팝업으로 선택해서 서식있는 텍스트 붙는 것 확인").
**☐ 남은 것**: V2 · 설치본 교체(pkexec = 사용자 · 지금 설치본 내려가 있음 · Debug만 떠 있음). → [journal](journal/2026-10-04.md)

---

## 2026-10-04 (14차 · linux) — 저장소 최신화 · 변경사항 분석

**상태**: clip main = origin/main = `11dff8e`(이미 ff돼 있었음 · 10-03 기준점 `28d08da` 이후 비병합 17커밋 · `v0.1.6`) · 설치본 dpkg 0.1.6 = `target/release`와 SHA 같음(트레이 버전 포함 · PID 487039 · RSS 11.2MB · 18:13 교체는 기록 누락 보충 · 주체 미확인) · beep `97706b7`(문서만 · 와이어 변경 0 → 동기 불요) · dir2 변경 없음 · 빌드·시험 안 돌림(소스 = 원격과 같음).
**Linux 영향**: 공통 적용 = 핀 대표 유지 · 핀 구분선 · 파일 항목 전체 경로 · 종류 아이콘 · 원격 게시 전용 스레드 · 트레이 버전(SNI·알림 제목에도) / Windows 전용 = Excel 그림 정책 · EMF 게시 · beep 연락 점검 = 해당 없음.
**☐ 남은 것** — Linux 실기: 핀 고정 구획 · 트레이 메뉴 버전 · Rich 종류 아이콘 · 파일 항목 Shift+Enter 전체 경로 · 결정: 알림 제목 버전. → [journal](journal/2026-10-04.md)

---

## 2026-10-04 (13차 · win) — 진행사항 최신화 · 오늘 마감

**상태**(18:08): `424a548` CI ✓ · 설치본 PID 22548(같은 소스) · v0.1.6 공개(brew ✓).
**☐ 남은 것** — 검수 대기: winget 0.1.6 #446464·#446465 = OPEN · `REVIEW_REQUIRED` · 라벨 New-Package뿐(Validation-Completed 아직 없음) · 자동 검증 진행 중 · choco 0.1.5 = in moderation · Validation Passed(06:16Z · "No required changes") · Verification·Scan Pending · 사람 댓글 0 · 0.1.6 미제출 · 사용자 실기: ① Excel 일반 범위 복사 → 이력에서 골라 그림판 붙여넣기(⑩ · 17:23 이후 새로 복사한 항목) ② "이미지로 복사" 모양(⑧⑨) ③ 행/열 전체 복사 → 오류 없음 ④ Rich 보기 종류 아이콘(⑦) ⑤ Linux/mac 핀 ⑥ mac 멈춤 · Finder 파일 평문 경로 ⑦ 트레이 메뉴 버전 표시 · 결정 대기: V3 주기 "7일" · 서식 글 아이콘 다듬기 · 그림 상한(200·50·5,000) 설정 항목화 · **Linux 알림 제목에 버전이 붙는 것을 둘지** · 기존 T-53 · T-59 · T-48. → [journal](journal/2026-10-04.md)

---

## 2026-10-04 (12차 · win) — 트레이 메뉴 버전 표시 · 진행사항 최신화

**수정**(개발 세션): 트레이 우클릭 메뉴 머리줄 = **"Nexa Clip v0.1.6"**(`TrayContent.name` · Linux는 SNI 제목·알림 제목에도 붙음) · **v0.1.6에는 미포함**(다음 릴리스).
**검증**(협업 세션): 설치본 PID 22548(17:59 · SHA 일치) · V2 = 18:02 = fmt ✓ · clippy `--workspace --all-targets -D warnings` ✓ · test **547 통과 / 실패 0 / 무시 4** · check-3os ✓(호스트 · x86_64-apple-darwin · x86_64-unknown-linux-gnu).
**상태**: `e0d1f23` CI ✓ · winget 0.1.6 #446464·#446465 OPEN · choco 0.1.5 검수 중 · 0.1.6 미제출.
**☐ 남은 것**: 사용자 실기(Excel ⑧⑨⑩ · Rich 아이콘 · 핀 · mac · 트레이 버전) · 결정 대기(V3 7일 · 서식 글 아이콘 · 그림 상한 설정화) · choco·winget 검수. → [journal](journal/2026-10-04.md)

---

## 2026-10-04 (11차 · win) — ★ v0.1.6 릴리스

**릴리스**: 태그 `v0.1.6`(`6b03f22`) · release `37189464160` 10/11 ✅ · 자산 14 · Windows DLL 게이트 통과 · brew 탭 `6b44911`.
**winget**: 0.1.4 PR #434300·#434302 닫음 → **0.1.6 en-US** 새 PR [#446464](https://github.com/microsoft/winget-pkgs/pull/446464) · [#446465](https://github.com/microsoft/winget-pkgs/pull/446465)(OPEN · 검수 대기).
**choco**: ✗ 잡 실패 — guard 결함: guard는 `api/v2/Packages()?$filter=Id eq <pkg> and Version eq <직전>` 응답에 `<entry>`가 있으면 "공개됨"으로 보는데, 이 API는 **승인 전 패키지도 돌려준다** — 10-04 확인: `nexa-clip`·`nexa-clip-portable` 0.1.5 둘 다 entry 1 · `IsApproved=false` · `PackageStatus=Submitted`. → guard가 0.1.5를 공개된 것으로 오판해 0.1.6 push를 시도 → Chocolatey가 **403 (Forbidden)** 으로 거부(0.1.5 검수 중이라 새 버전 거부로 추정 · 응답 본문은 로그에 없음). 0.1.6은 제출되지 않음 · run은 빨강으로 둠. → ✅ **guard 수정**(`IsApproved=true` 판정 · 음성 clip 0.1.5 skip / 양성 beep 0.2.2 go).
**☐ 남은 것**: choco 0.1.5 검수 → 승인 뒤 0.1.6 · winget 0.1.6 검수 · 사용자 실기(⑧⑨⑩ 등 · 결과 없이 릴리스). → [journal](journal/2026-10-04.md)

---

## 2026-10-04 (10차 · win) — 진행사항 최신화 · ★ v0.1.6 릴리스 재개

**커밋 범위**: ⑦ Rich 보기 종류 아이콘 · ⑧ Excel 범위 그림 정책(`Link`) · ⑨ 이미지로 복사 = 원본 그림 · ⑩ EMF 핸들 게시 + 셀 범위 `CF_DIB` 합성 · 버전 0.1.6(되돌리지 않음 — 설치본과 맞춤 · 릴리스는 태그가 일으킴).
**검증(배포 전)**: 15:21 V3 ✓ · ⑦~⑩마다 V2 · 마지막 17:28 ✓(test 547 · check-3os) · 예산 재계측 17:32 = `target/release/nexa-clip.exe` **1,848,832 B(1.76MB)** ≤ 10MB ✓ · 설치본 PID 35912 유휴 WS **28.5MB** / Private 9.3MB(기동 5분 · 40MB ✓) · Peak WS 56.4MB(활동 상한 96MB 이내). ⚠️ **한계**: ⑧⑨⑩의 실제 Excel·그림판 왕복은 사용자 실기 결과를 아직 받지 못한 채 릴리스한다(사용자 지시) — "확인됨"이 아니다.
**배포**: 🚧 **v0.1.6 릴리스 진행(재개 · 사용자 10-04 "새 버전으로 릴리즈하고 Winget/Choco 게시도 판단해서 진행")** — 순서: main push → CI green 확인 → 태그 `v0.1.6`(개발 세션) · 채널 = brew 자동 · winget = 열린 0.1.4 PR #434300·#434302(ko-KR · 09-14 이후 무변화)를 태그 직전에 닫고 v0.1.6 **en-US** 자동 제출(`WINGET_PUBLISH=true`) · choco = **이번엔 skip**(guard 자동 · force 안 씀 — 0.1.5가 "in moderation" · Validation Passed 06:16Z · Verification·Scan Pending · 재제출 뒤 새 댓글 0 · 피드 0 · `CHOCO_PUSH=true` 그대로).
**설치본**: 0.1.6 로컬 Release PID 35912.
**☐ 남은 것** — main push → CI → 태그 → release 감시(11차) · 사용자 실기: ① Excel 일반 범위 복사 → 이력에서 골라 그림판 붙여넣기가 그림으로(⑩ · 17:23 이후 새로 복사한 항목) ② "이미지로 복사" 결과가 Excel 모양(⑧⑨) ③ 행/열 전체 복사 → 오류 대화상자 없음 ④ Rich 보기 종류 아이콘(⑦) ⑤ Linux/mac 핀이 고정 구획에 남는지 ⑥ mac 멈춤 · mac Finder 파일 평문 경로 · 결정 대기: V3 주기 "7일" · 서식 글 아이콘 다듬기 · 그림 상한(200·50·5,000) 설정 항목화 · choco 0.1.5 재검토 · winget 0.1.4 모더레이터. → [journal](journal/2026-10-04.md)

---

## 2026-10-04 (9차 · win) — ⑧ Excel 셀 범위 그림 정책 재수정 · ⑨ 이미지로 복사 = 원본 그림 · ⑩ Excel 항목 그림 게시 · 설치본 교체

**수정**(개발 세션 · 미커밋): 7차 ①("셀 범위면 그림 없음")이 일반 범위 그림까지 잃음 → Excel `Link`(R1C1 범위 주소)를 먼저 읽어 **행 ≤ 200 · 열 ≤ 50 · 셀 ≤ 5,000**이면 벡터 그림 `CF_ENHMETAFILE` 하나만 · 행/열 전체·상한 초과·`Link` 없음 = 그림 없음 · 비트맵은 언제나 안 청함 · ⚠️ `Link` 형식 미확정(틀리면 그림 없음 = 안전 · 오류 대화상자 안 뜸) · ⑨ "이미지로 복사"가 복사 때 받은 원본 그림(PNG → DIB → EMF)을 먼저 씀 · 그림 없는 항목만 직접 렌더(표 선·셀 색·병합이 사라지던 문제) · ⑩ 이력에서 고른 Excel 항목이 그림판에 안 붙음 → EMF를 진짜 핸들로 게시(종전 결함) + 셀 범위는 게시 시점에 `CF_DIB` 합성(⚠️ 17:23 이전 항목은 EMF 없음 → 새로 복사해야 함).
**검증**(협업 세션): 설치본 **PID 35912**(17:27 · ⑩ 포함 · SHA 일치) · ⑩ 뒤 V2 = 17:28 = fmt ✓ · clippy `--workspace --all-targets -D warnings` ✓ · test **547 통과 / 실패 0 / 무시 4** · check-3os ✓(호스트 · x86_64-apple-darwin · x86_64-unknown-linux-gnu) · (⑨ 뒤 V2 = 17:23 = fmt ✓ · clippy `--workspace --all-targets -D warnings` ✓ · test **547 통과 / 실패 0 / 무시 4** · check-3os ✓(호스트 · x86_64-apple-darwin · x86_64-unknown-linux-gnu — `cfg(windows)` EMF 가지가 mac/linux 타깃에서도 컴파일됨)).
**☐ 남은 것**: 사용자 실기(일반 범위 → 이미지로 복사 = Excel 모양 · 행/열 전체 → 오류 없음) · 상한 설정 항목화 · mac Excel 미확인 · ⏸ 배포 중지 그대로(재개는 사용자 지시). → [journal](journal/2026-10-04.md)

---

## 2026-10-04 (8차 · win) — ★ v0.1.6 릴리스 준비 → ⏸ 배포 중지

**버전**: 0.1.5 → 0.1.6(Cargo.toml · lock) · 범위 = 사용자 QA 수정 6건 + 스토어 제출물 전부 영어(+게이트) + ⑦ Rich 보기 종류 아이콘(수정 중).
**V3(배포 전)**: 15:21 통과(⑦ 전) → ⑦ 뒤 V2 재확인 15:24 ✓(test 546 · check-3os) · fmt ✓ · clippy `--workspace --all-targets -D warnings` ✓ · test **546 통과 / 실패 0 / 무시 4** · check-3os ✓(호스트 · x86_64-apple-darwin · x86_64-unknown-linux-gnu) · Release ✓ · 예산 = `nexa-clip.exe` **1.76MB**(게이트 ≤ 10MB ✓) · 설치본 유휴 WS **23.5MB**(DR-9/42 유휴 40MB ✓ · Private 5.3MB · 기동 4분 뒤) · E2E = 이 OS(Windows)용 스크립트 없음(mac·linux 전용).
**설치본**: `e4ea380` Release로 교체(15:16 · PID 30868) → ⑦ 포함 0.1.6으로 재교체(15:23 · **PID 27364** · SHA 일치 · 설치본 보기 = Compact라 ⑦은 사용자 확인 필요).
**채널**: brew 자동 · winget = 열린 PR #434300·#434302(0.1.4 · ko-KR) 태그 직전 닫고 v0.1.6 en-US 자동 제출 · choco = 이번엔 skip(0.1.5 재검사 Pending · force 안 씀).
****배포 중지(사용자 10-04)** — 태그·winget PR 닫기 미실행 · 재개는 사용자 지시 대기**: 태그 안 밀었음 · 커밋·push 안 함 · winget PR #434300·#434302 닫지 않음(OPEN 그대로) · 변수 변경 없음 · 워크플로 실행 없음 · 설치본 PID 27364(0.1.6 표식 로컬 빌드)는 그대로 둠. 미커밋 = Cargo 2 + UI 2 + 문서. **☐ 남은 것**: 재개 여부(사용자) · 7차·⑦ 사용자 실기(Rich 보기 아이콘 포함) · winget 열린 PR 결정은 재개와 함께. → [journal](journal/2026-10-04.md)

---

## 2026-10-04 (7차 · win) — ★ 사용자 실기 신고 수정 6건

**수정**(개발 세션 · 8파일): ① Excel 행·열 전체 복사 그림 오류(셀 범위면 그림 표현 미요청) ② mac 멈춤(원격 게시 전용 스레드 · ⚠️ 원인 추정) ③ 핀 대표 유지(dedup) ④ 파일 항목 평문·경로만 = 전체 경로 ⑤ 종류 아이콘 도형 ⑥ 핀 구분선 조건.
**검증**(협업 세션): Debug PID 27240 · V2 = fmt ✓ · test **546** ✓ · check-3os ✓ · V3 = 기록 없음 → **배포(v0.1.6) 전 1회** · 메인창 캡처 `target/capture/main-1004-kindicon.png`(Rich 보기라 아이콘 안 보임 → Alt+1/2 확인 필요).
**관찰**: Debug 저장소 284 → 217(유력 = 용량 예산 453/500MB 축출 · 미확정 · 설치본 무관) → 축출 로그 TODO.
**☐ 남은 것**: 사용자 실기(Excel · mac · Linux 핀 · Finder 경로 · 아이콘) · ★ **v0.1.6 계기 생김**(코드 수정) · ⚠️ 설치본 꺼져 있음(실기 뒤 다시 띄우기) · winget 열린 PR 결정 · V3 7일 확인 · choco 재검토. → [journal](journal/2026-10-04.md)

---

## 2026-10-04 (6차 · win) — 진행사항 최신화 · 오늘 마감

**오늘 확정**: ① 협업 세션 운영 기준([33](33-collab-session-operation.md)) ② choco 0.1.5 검수자 수정 요청 대응 → 같은 버전 재제출 ③ winget·choco 제출 내용 전부 영어 + 게이트 ④ V3 시점 개정 ⑤ Rust 코드 변경 0(v0.1.6 계기 = 코드 수정).
**게시 상태**(14:50경 · 페이지 문구·댓글 전문 확인): choco 0.1.5 = "Updated" · in moderation · Validation/Verification **Pending**(재검사) · 새 댓글 0 · 피드 0 → 설치 불가 · winget 0.1.4 PR 2건 OPEN · `REVIEW_REQUIRED`(09-14 무변화) → 설치 불가 · CI ✓ · brew 0.1.5(오늘 재확인 안 함).
**☐ 남은 것**: 🔴 사용자 결정 — winget 열린 PR 닫고 0.1.5 영어판 재제출(개발 세션 권장) · V3 주기 7일 확인 · ⏳ choco 재검토(다음 점검 = 페이지 문구 + 댓글 전문 · winget PR 댓글) · T-53 · T-59 · T-48. → [journal](journal/2026-10-04.md)

---

## 2026-10-04 (5차 · win) — 전수 시험(V3) 시점 개정

**규칙**(사용자): V3는 기본은 안 돌림 — ① 최근 기록 없음 ② 핵심 로직 수정(`[V3 · 핵심]` · 판정 = 개발 세션) ③ 7일 경과 + 소스 수정 있음(7일 = 세션 제안) ④ 배포 전 1회(같은 소스 통과분 재실행 안 함) · 그날 최초·마지막·3시간 간헐 규칙 삭제 → [33 §5-7](33-collab-session-operation.md). → [journal](journal/2026-10-04.md)

---

## 2026-10-04 (4차 · win) — ★ push · CI ✓ · Chocolatey 0.1.5 재제출 완료

**push**: main `f58ed64..702053f`(4커밋 · 10-03 원격 병합 + 문서 충돌 해소 포함) · CI `37180571155` ✅ ubuntu·windows·macos.
**재제출**: `WINGET_PUBLISH=false` → `publish-windows-packages` `tag=v0.1.5 force=true`(run `37180572461` ✅) → 복구 — choco 2개 페이지 상태 "Waiting for Maintainer" → **"Updated"** · 영어 설명 · Copyright 확인 · winget은 의도대로 PR 없음(열린 0.1.4 PR 그대로).
**☐ 남은 것**: ⏳ choco 자동 검사 → 검수자 재검토(점검 = 페이지 문구 + 댓글 전문) · winget 열린 PR(0.1.4 · ko-KR) 교체 = 사용자 결정 · 로컬 브랜치 삭제. → [journal](journal/2026-10-04.md)

---

## 2026-10-04 (3차 · win) — ★ 스토어 제출물 전부 영어 규칙

**규칙**(사용자): winget·choco 제출 틀(`packaging/winget/**` · `packaging/choco/**`)은 설명·주석·`Write-Host`·YAML 주석까지 **전부 영어 · 한국어 병기 없음** · 나머지 저장소는 한국어 그대로 · Homebrew 대상 아님 · 강제 = `render-manifests.sh` 게이트(ASCII 밖 글자 → exit 1 · BOM 예외).
**수정**(개발 세션 · 미커밋): nuspec 2 영어만 · choco ps1 4 영어 · winget 틀 6 `ko-KR` → `en-US` + 영어 설명·라이선스 문장 · 검증 = render · `choco pack` 2 · `winget validate` 2 · 음성 3건 exit 1 · 첫 판 게이트의 BOM 실수는 양성 대조로 잡음.
**☐ 남은 것**: 커밋·push → choco 0.1.5 재제출(둘 다 승인됨) · winget 열린 PR(0.1.4 · ko-KR) 영어 교체 = 사용자 결정 대기. → [journal](journal/2026-10-04.md)

---

## 2026-10-04 (2차 · win) — ★ Chocolatey 0.1.5 검수자 수정 요청 대응 · 재발 방지

**사실**: choco 0.1.5(설치본·포터블) = **"Waiting for Maintainer"**(09-28부터 · **우리 차례**) — 검수자 댓글(09-28 11:47 UTC): 설명이 한국어뿐 · 비상업 제한이 영어로 안 읽힘 · `<copyright>` 없음 → 같은 버전 재제출 요청. winget 0.1.4 PR 2건 무변화(09-14).
**수정**(개발 세션 · 미커밋): nuspec 2개 = 영어 먼저(비상업 제한 영어 문장) → 한국어(→ 3차에서 영어만) · `<copyright>` · jsdelivr 아이콘 · `render-manifests.sh` 게이트 3개(copyright · 영어 첫 줄 · 영어 License 줄 · 음성 대조 2건 확인) · 릴리스 노트 영어 라이선스 줄.
**정정**: ★ [09-29](journal/2026-09-29.md) "Passed → 사람 모더레이터 대기"는 **오판** — 배지·피드만 보고 페이지 상태 문구·댓글을 안 읽어 6일 허비. 재발 방지 = 상태 점검은 페이지 문구 + 댓글 전문([18 §10](18-build-and-test.md) 규칙 A~D).
**☐ 남은 것**: 커밋·push(요청 대기) → choco 0.1.5 재제출(승인 대기 · `WINGET_PUBLISH=false` → `force=true` → 복구) · ⚠️ winget 매니페스트도 `ko-KR` 단일 로캘(같은 지적 위험 · T-50 → 3차에서 틀은 `en-US`). → [journal](journal/2026-10-04.md)

---

## 2026-10-04 (1차 · win) — ★ 협업 세션 운영 기준 도입

**문서**: [33 협업 세션 운영](33-collab-session-operation.md) — nexa-sql `docs/102` 동일 적용(Fable 개발 × Opus 협업 · 파일 소유 · 커밋 한 곳 · [P0] 빌드+Debug 재시작 최우선 · 검증 V0~V3) · §0-0 이식 절차(이미 정리돼 있으면 "이미 정리된 상태"라고 답함). → [journal](journal/2026-10-04.md)

---

## 2026-10-03 (1차 · linux) — 최신화(11 ff · v0.1.5) · ★ Linux 설치본 0.1.5 교체 · ★ 트레이 연결 배지 미표시 원인 확인

**최신화**: `46a06be` → `28d08da`(11 ff · 태그 `v0.1.5`) — 코드 = 버전 올림뿐 · 나머지 문서 · 22 원장 불요.
**설치본**: dpkg **0.1.4 → 0.1.5** — 로컬 `.deb`(스크립트 `--deb` 절차 · 설치만 `pkexec`) 재설치로 실행 파일 2·`.desktop`·아이콘·doc 전부 교체 · SHA-256 일치 · 앱 스코프 재기동 pid 61607.
**배지**: ★ **코드 결함 아님** — 트레이 배지·툴바 아이콘은 [09-04 ①](journal/2026-09-04.md) 사용자 지시로 **릴레이 연결 기준**(LAN 직결 = `Some(false)` · 상태줄 파랑 점만) · 이 PC `sync.relay=none` + LAN 세션 0. 주석 2곳은 옛 판정("LAN 피어 연결 ∨")이라 모순 · `SyncStatus`에 LAN 세션 변형 없음 → 🔴 **T-59 결정**(ⓐ 유지+주석 정정 · ⓑ LAN 세션도 배지).
**☐ 남은 것**: T-59 결정 · `Shift+Alt+C` `c` 스톰 소멸 실기 · choco·winget 모더레이터 대기 · T-53. → [journal](journal/2026-10-03.md)

---

## 2026-09-29 (1차 · win) — 진행사항 최신화 · 새 버전 배포 검토

**점검**: ★ choco 0.1.5(설치본·포터블) **Validation·Verification Passed** → 사람 모더레이터 대기 · winget 0.1.4 PR 2건 그대로(09-14 이후 무변화) · CI main ✓.
**배포 검토**: **불필요** — `v0.1.5..HEAD` 4커밋 전부 문서 · winget/choco는 어차피 guard skip · Release·brew는 이미 0.1.5. 다음 계기 = 코드 수정(T-53/T-55 파서 결정 · T-57 · T-54 ⓐ) 들어갈 때 v0.1.6.
**☐ 남은 것**: choco·winget 모더레이터 대기 · Linux 설치본 0.1.5 실기 · T-53 결정. → [journal](journal/2026-09-29.md)

---

## 2026-09-28 (3차 · win) — ★ Chocolatey 첫 제출(v0.1.5)

**제출**: `WINGET_PUBLISH=false` → `publish-windows-packages` `tag=v0.1.5 force=true`(run `36364532264` success) → `nexa-clip`·`nexa-clip-portable` 0.1.5 **push 성공** → `WINGET_PUBLISH=true` 복구. 패키지 페이지 생성 · Validation/Verification Pending.
**☐ 남은 것**: choco 자동 검사 결과 메일 → 사람 모더레이션(수 주 예상) · winget 0.1.4 머지 대기 · Linux 설치본 0.1.5 실기. → [journal](journal/2026-09-28.md)

---

## 2026-09-28 (2차 · win) — 답변 한글 규칙 · winget/choco 점검

**규칙**: CLAUDE.md §4 첫 줄 = **답변은 한글로**(진행 알림 포함).
**winget**: 0.1.4 PR 2건 OPEN · `REVIEW_REQUIRED` · 09-14 모더레이터 안내 뒤 2주째 무변화 · 매니페스트 미반영(설치 불가) — beep도 첫 등록 3회 미머지(0.2.16 #436462 OPEN). 할 일 없음.
**choco**: 미제출(피드 0 · 페이지 404 · 수동 실행 0회) — 첫 제출 force 실행 ☐ 사용자 승인 대기. → [journal](journal/2026-09-28.md)

---

## 2026-09-28 (1차 · win) — 진행사항 최신화 · 위키 v0.1.5 반영

**점검**: winget #434300/#434302 = 그대로 OPEN(`Validation-Completed` · 모더레이터 대기) · choco 피드 0건(첫 제출 전) · 변수 `WINGET_PUBLISH=true` · `CHOCO_PUSH=true` · brew 탭 `c9f5bdf` = 0.1.5 ✓.
**위키**: Home 최신 버전 v0.1.5 · 설치(winget 최종 검수 중 · choco 구성 완료·첫 제출 예정) · 문제 해결(Linux 글자 고착 v0.1.5 수정 · 알려진 한계).
**☐ 남은 것**: choco 첫 제출(`WINGET_PUBLISH=false` → `publish-windows-packages` `tag=v0.1.5 force=true` → `WINGET_PUBLISH=true` 복구 — 사용자 실행/승인) · winget 머지 대기 · Linux 설치본 0.1.5 실기. → [journal](journal/2026-09-28.md)

---

## 2026-09-27 (2차 · win) — ★ v0.1.5 릴리스 · choco 켬

**최신화**: `26e3379` → `46a06be`(4 ff · Linux `c` 스톰 수정). Windows 영향 = 잔향 게이트가 합성 집합 기반으로 좁고 정확해짐 · mac 무동작 · 서버/와이어 변경 없음. **설치본** 교체 pid 11892 · SHA-256 일치.
**릴리스 ✅ v0.1.5**(판단 = Linux 팝업 결함 수정은 릴리스로만 전달) — 3타깃 clippy+fmt ✓ · 543 테스트(Windows 호스트) ✓ · release run `36327096120` 11잡 success · 자산 14 · brew 탭 갱신 · CI `36327093211` ✓.
**winget**: 0.1.4 PR 2건 **Validation-Completed**(정적 CRT 진단 검증 ✓) · 모더레이터 대기 → 0.1.5는 guard skip(의도대로). **choco**: beep 0.2.2 validator·verifier Passed 확인 → **`CHOCO_PUSH=true`** · 첫 제출은 guard가 skip하므로 force 수동 실행 필요(☐ 사용자 승인). → [journal](journal/2026-09-27.md)
---

## 2026-09-27 (1차 · Linux VM) — ★ 팝업 단축키 `c` 스톰(T-15d) **근인 확정·수정** · 자동 재현 하네스 신설

**최신화**: `4157203` → `26e3379`(4 ff · v0.1.4 = Windows 정적 CRT · Linux 코드 변경 0).
**제보**: Linux에서 팝업을 열면 **종종** 손을 뗀 뒤에도 `c`(`ㅊ`)가 끝없이 입력(mac·Windows 없음). 09-05 완화(`4e52c4e`)는 "리피트"만 봤고, 이번 증상은 **키 고착**이라 코드만으로는 못 갈라 **사람 없이 재현하는 하네스**(`scripts/linux-keyprobe` — 포털로 단축키 누름·유지·해제 순서 제어 + XI2 raw 키 로그 + `QueryKeymap` + 팝업 스크린샷)를 만들어 X 서버 사실을 찍었다.
**★ 근인(실측 · mutter 50.1 · XWayland 24.1.10)**: ① 팝업(XWayland 창)이 포커스를 받는 순간 X 서버에 `Shift·Alt·c`가 눌림으로 등록(raw 이벤트 없이) ② **수식키를 쥔 채 `c`를 먼저 떼면 mutter가 그 해제를 삼킨다** → `c` 영구 고착 → 서버 오토리피트 무한. 수식키 먼저 떼면 정상(T4) · 포커스 전 다 떼면 정상(T5 = "종종"의 정체 · 이 VM은 포커스까지 ~330ms) · 포털로 해제만 주입해도 안 풀림(T2) · 팝업이 닫혀야 풀림(T3). winit X11 repeat 판정이 소프트웨어라 첫 리피트가 `repeat: false`로 와 `fresh_press`를 켜 버린 것이 종전 게이트가 뚫린 이유.
**★ 전제를 뒤집은 앱 계측**(`NEXA_CLIP_KEYDIAG=1` 신설): 1차 수정(winit 합성 Pressed 집합 기반)이 하네스에서 그대로 실패 → 계측하니 **합성 Pressed 0건**(X 서버 등록이 FocusIn 뒤) · 첫 팬텀 `c`가 등록 +500ms 뒤 `repeat=false`로 옴(winit 소프트웨어 판정) → 종전 `fresh_press` 게이트가 뚫린 이유.
**수정(확정)**: 잔향 원천 = **X 서버 키 상태**(`nclip-plat::keystate_x11::keys_down` = `QueryKeymap`) — 팝업이 `Focused(true)`부터 **800ms 프로브 창** 동안 틱·뗌·수식키·IME마다 30ms 간격으로 되물어 눌린 키를 `keys::FocusResidue`에 묶고 **해제가 올 때까지 통째로 무시**(3-OS 공통 코드 · 다른 OS는 합성 집합만 · mac 무동작). 알려진 한계 = 고착 중 `c` 재입력 첫 글자 손실. `remote_input_linux::key_seq`(진단) · 단위 테스트 5 · [18 §9-12](18-build-and-test.md).
**수정 후 실기(F3)**: 프로브 t+57ms 잔향 +3 → 팬텀·리피트 85건 전부 차단 → 검색창 **`ac`**(a·c·c 타이핑) ✓ · 대조(mods-first) 회귀 없음. 부수 관찰 → **T-57**(단축키 500ms 이상 쥐면 컴포지터 리피트로 팝업 토글) · **T-58**(`*` 글리프 회차).
**게이트**: **548 테스트**(신규 5) · 3타깃 clippy + fmt ✓ · 설치본 교체(release · `/usr/bin` · pid 380635) → 설치본 하네스 I1 재확인(검색창 `ac`) ✓ · main 병합 `cbbf5b6` · push `d8169fb` · **CI run `36326134340` success** · push 뒤 설치본 재교체 pid 380990. → [journal](journal/2026-09-27.md)

---

## 2026-09-14 (1차 · win) — ★ **winget 검수 실패의 진짜 원인 = `VCRUNTIME140.dll` 동적 링크** · 정적 CRT 전환 · v0.1.4 릴리스

**점검**: ★ **winget PR 2건이 09-11에 실패로 갈렸다** — #431182(설치본)·#431183(포터블) 둘 다 `Validation-Executable-Error` + 검수기 댓글 `exit -1073741515 = 0xC0000135 STATUS_DLL_NOT_FOUND`(두 실행 파일 모두). 09-08에 "봇 지적 0 · 대응 불요"로 닫아둔 갈래가 나쁜 쪽으로 정해졌다. **choco**: 피드 0건(미제출) · 09-08이 켜짐 조건으로 건 선행 관찰이 아직 안 끝나 **보류 유지**(T-50).
**★ 원인**: 산출물 임포트 테이블 실측 — `nexa-clip.exe`·`nclip-imgdec.exe`가 **`VCRUNTIME140.dll`**(+`api-ms-win-crt-*`)을 요구한다. 이건 Windows 구성요소가 아니라 **VC++ 재배포 패키지**로만 깔린다. Rust msvc 기본값이 CRT 동적 링크라 우리는 *"VC++ 재배포가 이미 깔린 PC에서만 도는 앱"* 을 배포해 왔고, 개발·실기 PC는 전부 그 조건을 만족해 **한 번도 안 드러났다**. 검수 문제가 아니라 **깨끗한 Windows에서 실행 즉시 죽는 사용자 결함**(DR-1 단일 바이너리 전제 위반).
**수정**: `.cargo/config.toml`에 두 windows-msvc 타깃 `+crt-static` · ★ **`release.yml`의 env `RUSTFLAGS` 제거**(env가 config의 target rustflags를 **통째로 덮어써** 릴리스 산출물만 조용히 동적 CRT로 나갔을 자리 — 경고 게이트는 ci.yml·check-3os가 이미 맡는다) · ★ **Windows DLL 게이트 신설**(glibc 심볼 게이트의 짝 — `vcruntime*`/`msvcp*`/`msvcr*` 임포트가 보이면 배포 중단).
**검증**: 두 실행 파일 임포트에서 **VCRUNTIME·UCRT 전부 사라짐**(남은 것은 전부 OS 기본 DLL) · 크기 +104KB/+95KB(10MB 게이트 여유) · **539 테스트 · 3타깃 clippy + fmt ✓** · arm64는 컴파일 ✓(`/defaultlib:libcmt` 확인) · 링크는 CI 검증(이 PC에 MSVC arm64 크로스 도구 없음).
**winget PR**: 0.1.3 PR 2건은 이미 공개된 산출물을 가리켜 고칠 수 없다 → **닫고 v0.1.4로 재제출**(사용자 결정 · guard가 "열린 PR = 대기"라 닫아야 자동 제출이 나간다).
**게이트·병합**: 539 테스트 · 3타깃+fmt ✓ → 병합 `d880f8e` · push · **CI run `34808275267` 3잡 success**.
**릴리스 ✅ v0.1.4**: 범위 = v0.1.3 이후 **29커밋**(파일 경로 전파 · 파일 내용 공유 · 연쇄 수정 + 구조 가드 · 붙여넣기 3결함 · 전송 패널 토글 · `sync.file_dir` · About 화면 · 정적 CRT). release run `34808488187` **11잡 전부 success** · 자산 **14** · **brew 탭 `adf164b` 0.1.4** · ★ **Windows DLL 게이트가 x64·arm64 둘 다 통과**(신설 게이트 첫 실전 · arm64는 이 PC에 크로스 도구가 없어 CI가 처음 링크까지 검증) · ★ **winget 재제출 [#434300](https://github.com/microsoft/winget-pkgs/pull/434300)(설치본)·[#434302](https://github.com/microsoft/winget-pkgs/pull/434302)(포터블)** — guard가 열린 PR 0을 보고 통과시켰다(닫기가 재제출의 전제였다) · choco는 예정대로 skip.
**⏳ 남은 것**: winget 새 PR 검수(정적 CRT가 들어갔으니 `Validation-Executable-Error`가 안 나와야 한다 — **이번 판정이 곧 원인 진단의 검증**) · 설치본 교체 후 3-OS 실기([21 §6](21-manual-test.md) S13·S16 후반·S17·S19~S21 · 팝업 `Alt+Enter`·`Shift+Enter`) · choco 보류(T-50). → [journal](journal/2026-09-14.md)

---

## 2026-09-13 (7차 · Linux VM) — 갈라진 main 병합 · ★ 병합이 드러낸 모순 2건 정리

**병합**: `origin/main`(mac 1~3차 · 5커밋)과 내 문서 2커밋이 **갈라져** 병합 2회 — 문서 7건 충돌 해소 · ★ 내 기록을 **4·5차(Linux VM)** 로 재번호(차수 = 기계 무관 하루 통짜 · 09-05 선례) · **코드는 자동 병합**(mac의 `on_xfer_done`·`publish_cached`와 내 `resolve_remote_files`·`reps_for_mode`가 안 겹침).
**★ 모순 ①**: mac이 신설한 `publish_cached`가 `as_ != Object`로만 갈라 **평문·경로만에도 파일 표현을 게시** = 5차에서 고친 결함과 **같은 모양 2호** → 게시 표현 조립을 순수 함수 `cached_reps`로 빼고 `is_text_only()`로 통일 + 회귀 1.
**★ 모순 ②**: 09-12 4차 "사전 캐시 완료 = 게시 없음"(내가 4차에서 6회 실측해 S22 ✓)을 mac 2차가 **"맨 앞이면 게시"로 되살렸는데 [21 §6](21-manual-test.md)은 안 고쳐졌다** → **S22 개정**(맨 앞이면 게시 / 아니면 불변 · 둘 다 연쇄 없음) · **S18 개정**(최신 항목은 저속 상한 없음 → 저속은 뒤 항목에서 관찰).
**게이트**: **543 테스트** · 3타깃 clippy + fmt ✓. **설치본 교체** = 병합본 **pid 61389**(SHA-256 release 동일 · RSS 12.2MB) — 기동 로그에 mac 2차의 새 동작 `최신 항목이 아니라 게시 없음`이 찍혀 **개정한 S22의 "맨 앞이 아니면 불변" 갈래가 Linux에서 실측**됐다. MILESTONES M2 전파 행에 두 기기 실기 1차 통과 등재. ★ **push ✅ `21a7338..a9594e6`(9커밋) · CI run `34751056163` 3잡(ubuntu·macos·windows) 전부 success** — 병합 브랜치 `fix/paste-mode-file-items-09-13` 삭제(이력은 [BRANCHES](BRANCHES.md)). ⏳ 사용자 실기(팝업 `Alt+Enter`·`Shift+Enter` · S13·S16 후반·S17·S19~S21). → [journal](journal/2026-09-13.md)

---

## 2026-09-13 (6차 · Linux VM) — ★ 파일 항목 붙여넣기 **3결함 수정**(T-56)

**신고**: "팝업에서 파일 선택 후 `Shift+Enter`가 안 된다" → "**`Alt+Enter`로도 안 된다**".
**원인 셋**: ⓐ [`resolve_remote_files`](../crates/nexa-clip/src/tray_cmd.rs)가 `경로만`만 텍스트로 갈라내고 **`평문`은 `원본`과 같은 가지** → 파일 표현이 만들어지고 Linux는 표현 하나만 게시(`pick_rep`)라 텍스트가 사라짐(+평문인데 원격 내용을 끌어옴) · ⓑ 경로 합성 폴백이 **`CF_HDROP` 전용** → Linux·**mac**은 빈 표현 = 무반응 · ★ ⓒ **`selection_x11` 게시가 별칭(`UTF8_STRING`·`STRING`·`TEXT`)을 `"text/plain"` 정확 일치일 때만** 달아, 합성 텍스트(`text/plain;charset=utf-8` — 경로만·평문·편집)가 **별칭 없이** 나갔다 = "게시·주입 성공인데 안 붙는"의 **진범**(09-05 감사 **T-41 ③ 해소** — 그때는 원인을 도구 파이프로 오인).
**수정**: `PasteAs::is_text_only()` 신설 · 폴백을 `capture::paths_of`로(3-OS 공통) · 게시 평문 판정을 두 철자 다 받게(`is_plain_text_format`) · `reps_for_mode`를 **순수 함수**로(결함 ⓑ가 테스트 없이 산 이유).
**증명**: 실 X 서버 왕복 테스트 — 수정 전 TARGETS `text/plain;charset=utf-8` **하나뿐**(사용자가 겪던 목록 · FAILED) → 수정 후 `UTF8_STRING`·`STRING`·`text/plain` 광고(ok). **538 테스트 · 3타깃+fmt ✓** · 설치본 교체 `pid 44323`. 브랜치 `fix/paste-mode-file-items-09-13` · ⏳ 사용자 실기(팝업 `Alt+Enter`·`Shift+Enter`). → [journal](journal/2026-09-13.md)

---

## 2026-09-13 (5차 · Linux VM) — 저장소 최신화 · Linux 게이트 · 설치본 0.1.1 → 0.1.3 · ★ 잘라내기 3-OS 비대칭 발견

**최신화**: clip `4224133` → `9ad8f78`(**32 ff** · v0.1.2·v0.1.3) · beep `5537f5c` → `1d5428d`(**66 ff** · v0.2.14·v0.2.15). 이 PC는 09-05 이후 방치돼 **두 릴리스 + 09-12 미릴리스 9커밋**이 빠져 있었다.
**beep 점검**: clip → beep 영향 **0**(09-12 와이어는 세션 안 · 릴레이에 불투명). beep은 I-9 판정 기준점 `1cfb9ff` 이후 `nbeep-relay` **변경 0** → 동기 불요 유지 · `docs/44` 최종 수정 **09-05** → **I-10 회신 미도착**(T-45 대기). ★ 새로 **I-11 신설** — beep R-22(보안 탐지) clip 판 → **T-54**: 네트워크 축은 clip이 더 조용(멀티캐스트·ARP·원시 소켓·AMSI·Toolhelp 0)이나 **클립보드 감시(T1115)+전역 단축키+키 주입** 조합이 더 RAT 모양 · ★ **Wayland `wl-paste` 500ms~2s 스폰 = 하루 4만~17만 exec**(beep의 `arp -an` 13초보다 6~25배).
**게이트**: `cargo test --workspace` **533 passed · 0 failed · 8 ignored** · `check-3os.sh` 3타깃 **warning 0**(09-12 코드가 Linux에서 처음 돈 자리).
**설치본**: `dev-install-linux.sh`(release · pkexec) — `3262`(9h27m) 종료 → `/usr/bin` 교체 → 런처 재시작 **pid 11976** · SHA-256 `e7c9c763…` = release 빌드 동일. 기동 = 감시 ok · 트레이 ok · **키 주입 ok** · **전역 단축키 등록 ok**(`<Shift><Alt>c`) · ★ **mac(`kiros33@mac`)과 LAN 직결 즉시 성립** + 텍스트 왕복 ✓. ⚠️ 이 VM은 `wl-clipboard`/`xclip` 시스템 부재 → 감시가 **X11Native**(T-54 ⑤ 미재현).
**실기**: **S12 송신 ✓**(파일 2개 → `s12-a.txt 외 1개` → mac 전파). ★ **S15 ❌ — 잘라내기가 전파된다**: `capture::paths_of`가 `cut`/`copy` 동사 줄을 버리고 URI만 취한다(ports.rs 주석에 의도 명기) · Windows는 HDROP 부재라 자연히 안 감 → **3-OS 비대칭 · T-53 결정 대기**. ★ **mac이 이미 09-12 빌드였다**(파일 약속 매니페스트가 도착해서야 확인 — 와이어에 버전 필드 없음) → **수신 축이 조작 없이 성립 · 6회 반복**: 약속 등재 → **저속 사전 캐시**(S18 ✓) → `사전 캐시 완료 — 게시 없음`(S22 전반 ✓) → **완료 뒤 새 항목·전파 0**(S22 핵심 ✓ = 09-12 4차 핑퐁 수정이 Linux에서도 성립) · 캐시 실체화 `<열쇠>/<원본 이름>`(`canvas.png` 5,902B 등 648KB) · 유휴 **RSS 10.5MB**(DR-42 40MB 여유). 남은 S13·S16 후반·S17·S19~S21은 **GUI 조작 필요**.
**사용자 검토(09-13)**: ① **mac 파일 붙여넣기 ✅** — 캐시 13개 전부 완전한 이미지(`.part` 0) · 앱 게시 페이로드를 그대로 소비해 실제 파일 생성 · **SHA-256 동일**(EXIF 온전) · 그 게시를 앱이 `Promoted — 캐시 게시 에코(전파 안 함)`로 흡수(**S22 핵심 실황 재확인**). ② ★ **`x-special/nautilus-clipboard` = 우리 표기가 아니라 Nautilus 레거시 `text/plain` 표식**(이 자리에선 VMware Tools 브리지 `vmtoolsd -n vmusr`가 mac 복사를 게스트로 옮기며 낸다) — clip이 그 표식을 **형식 이름으로만** 알아 내용에 든 것은 못 읽는다 → 생 문자열 항목이 남고 **그대로 상대에 전파**(재현 ✓) → **T-55**(T-53과 같은 파서라 함께 결정). → [journal](journal/2026-09-13.md)

## 2026-09-13 (4차 · win) — 저장소 최신화(mac 5커밋 ff) · 변경사항 분석 · 진행사항 최신화

**최신화**: origin/main 5커밋 앞 · 로컬 변경 0 → ff `9ad8f78 → f47856a`(충돌 0) · beep/dir2 변동 0.
**분석**: ① 전송 패널 토글 버튼 ② 설정 설명 단위 ③ ★ `sync.file_dir`(기본 OS 다운로드/`Nexa Clip` · 옛 폴더 캐시 판정 유지 = 연쇄 가드 보존) ④ ★ 다른 PC 파일 즉시 반영(`boost` + 맨 앞이면 `publish_cached`) — 09-12 4차가 껐던 게시를 **5차 구조 가드 위에서** 조건부 복원(안전 판단 타당) ⑤ CI win 절대 경로 판정 수정.
**검증**: win 534 테스트 ✓ · CI 3잡 success. **설치본**: 이 PC 아직 `9ad8f78`(`#15028`) — 교체 뒤에야 반영. **⏳ 실기**(mac 3차 목록): 양쪽 설치본 `f47856a` 교체 → A 복사 → B 즉시 Ctrl+V(핑퐁 없음) · 토글/자동 열림·닫힘 · 폴더 변경 뒤 저장 위치. → [journal](journal/2026-09-13.md)

---
## 2026-09-13 (2차 · mac) — ★ 다른 PC 파일이 바로 붙여넣기되지 않던 문제 수정(사용자 실기)

**증상**: 다른 PC에서 복사한 파일이 Ctrl+V에 바로 안 붙고, 목록에서 다시 고른 뒤에야 붙음. **원인**: 약속은 게시하지 않고(09-12 2차) 사전 캐시 완료도 게시하지 않아(4차 핑퐁 조치) 클립보드가 옛 내용 그대로 — DR-28이 파일에서만 빠짐. **수정**: 받은 약속을 즉시 `boost`(Fg · 저속 상한 없음 · 자동 캐시 상한은 그대로) + 완료 시 **이력 맨 앞이면** `publish_cached`(맨 앞이 아니면 덮지 않음) — 5차 구조 가드 덕에 캐시 게시가 안전. 537 테스트 ✓ · 3-OS ✓ · **병합·push 09-13 3차** · ⏳ 두 기기 실기(양쪽 설치본 교체 뒤). → [journal](journal/2026-09-13.md)

---

## 2026-09-13 (1차 · mac) — ★ 전송 패널 토글 버튼 · 설정 설명 단위 · ★ 받은 파일 저장 폴더 설정(기본 = OS 다운로드)

**요청**: ① 전송창 토글 버튼을 툴바 하단 연결표시/⚙ 위에 ② 설정 설명란에 단위 ③ 받은 파일 저장 폴더 설정(기본 = 운영체제 사용자 다운로드 폴더 아래 프로그램 폴더).
**구현**: `Tool::Xfer`(바닥 구역 3번째 칸 · `download` 벡터 아이콘 · 열림 accent · 닫힌 채 진행 중이면 점) — 새 전송 = 자동 열림 · 자동 열린 패널은 비면 자동 닫힘 · 직접 연 것은 유지. 설명 단위 9항목(`store.max_items` 개 · `max_age_days` 일 · `max_total_mb` MB · `ui.tray_recent_n` 개 · `sync.files_max` 개 · `file_auto_mb`/`file_max_mb`/`file_cache_mb` MB · `file_bg_kbps` KB/s) × 4언어. ★ `sync.file_dir`(Text · 빈 값 = `<OS Downloads>/Nexa Clip` · Linux XDG `user-dirs.dirs` · 없으면 `<data>/cache/files`) — 부팅·변경 즉시 `xfer::set_cache_dir` · **옛 폴더는 `prev_dirs`로 캐시 판정 유지**(2PC 연쇄 가드 보존).
**검증**: 536 테스트 ✓(+3) · 3-OS clippy ✓ · beep 변경 0. **⏳ 실기**(버튼·패널 자동 열림/닫힘 · 폴더 변경 후 전송 위치 · mac `~/Downloads/Nexa Clip`). → [journal](journal/2026-09-13.md)

---

## 2026-09-12 (6차 · win) — ★ **정보(About) 화면**(설정 → 정보) — 실행 파일 SHA-256으로 빌드 식별

**요청**: "설치본은 두고 실행 파일만 바꿨을 때 어느 버전인지 알 수 있게 — About + 파일 해시".
**구현**: 새 카테고리 **정보** — 보고 행(버전·`(release)` · **git 짧은 SHA+dirty · 빌드 시각** ← 신설 `build.rs` · 실행 파일 경로 · 크기 · 수정 시각 · **SHA-256 두 줄(강조)** · OS/arch · 데이터 폴더) + [복사](평문 · 버그 보고용). 해시는 부팅 때 워커 한 번(`OnceLock` · sha2 = 기존 판 · 새 crate 0) · 설정 창은 폴에서 읽기만(DR-41). 530 테스트 · 3-OS ✓ · 설치본 `#32340`(바이너리에 `6306e04+dirty` 표식 확인). → [journal](journal/2026-09-12.md)

---

## 2026-09-12 (5차 · win) — 텍스트 가드가 파일에서 무력했던 이유(사용자 질문) · ★ 구조 가드(`from_reps` 캐시 경로 금지) + 단위 테스트 · 진행사항 정리

**답**: 09-04 텍스트 에코 가드 3종(`sync_skip` 지문 · `front_remote` ⇄ 승격 · `expect_echo` 부분집합)과 실기 왕복 테스트는 전부 **"게시한 표현 = 받은 표현"** 전제. 파일 내용 공유는 받은 것(A 경로 매니페스트)과 게시(B 캐시 경로 `CF_HDROP`)가 설계상 달라 셋 다 미적중 · 검증은 등식이 성립하는 경우만 검사 · 가드가 사는 `Shell`엔 테스트가 없고 테스트가 사는 `xfer`엔 가드가 없었다 · 사전 캐시 완료 게시가 조작 없는 방아쇠.
**조치**: `syncitem::from_reps_limited`에 **캐시 경로면 페이로드 없음**(테스트 가능한 층) + `own_cache_paths_never_become_a_payload` · 교훈을 journal·메모리(`echo-guard-precondition`)에. **527 테스트 ✓** · 3-OS ✓ · main `1d57d52` · CI success · 설치본 `#17144`.
**오늘 마감 상태**: main = 파일 경로 전파(DR-6) + 파일 내용 공유(DR-30/43) + 연쇄 수정 2건. 자동 검증 전부 green. **⏳ 사용자 실기** [21 §6 S12~S22](21-manual-test.md)(mac 설치본 교체 뒤 · S22 = 연쇄 없음 확인). → [journal](journal/2026-09-12.md)

---

## 2026-09-12 (4차 · win) — ★ **2PC 연쇄 반응(핑퐁) 수정**(사용자 실기)

**원인**: 캐시 실체화 뒤 `CF_HDROP` 게시 → 감시 되읽음 → 표현이 약속(매니페스트)과 달라 에코 규칙 미적중 → **새 로컬 파일 항목** → 상대 전파 → 상대가 우리 캐시 경로를 약속으로 캐시·게시 → 무한. 사전 캐시 완료도 게시해 조작 없이 자동으로 돌았다.
**수정 세 겹**: ① 사전 캐시 완료는 **게시 안 함**(붙여넣기 대기 시만 · 실패 알림도) ② `on_captured` **캐시 에코 흡수** — 경로 전부 우리 캐시면 약속 항목 **승격**(`History::promote`) · 전파 안 함 ③ `maybe_broadcast` 캐시 경로 파일 항목 **전파 금지**(이중). `Manager::is_cache_path` + 테스트. **526 테스트 ✓** · 3-OS ✓ · 설치본 재교체 · main 병합·push.
**답**: 붙여넣기 파일 이름 = **원본 base name 그대로**(캐시 `<열쇠>/<이름>` · OS 금지 글자만 `_`). → [journal](journal/2026-09-12.md)

---

## 2026-09-12 (3차 · win) — 설치본 교체·재시작 · 진행사항 최신화 · main 병합·push

**설치본**: `dev-install-win.ps1` — 구버전 `#26600`(09-10부터) 종료 → `%LOCALAPPDATA%\Programs\NexaClip` 교체 → `#23728` 재실행(WS 15.1MB) · SHA-256 = release 빌드와 동일. **파일 내용 공유가 든 첫 설치본**.
**오늘 정리**: ① 파일 경로 전파(DR-6 완성 · 설정 3종) ② ★ 파일 내용 공유(DR-30 본 구현 · ★ DR-43 캐시 우선 · 설정 5종 · 전송 패널/배지/트레이) ③ 설치본 교체. 자동 검증 = **525 테스트**(관리자 전 구간 루프백 · 실제 클립보드 왕복) · 3-OS clippy · beep 와이어 0.
**⏳ 실기(사용자)**: [21 §6 S12~S21](21-manual-test.md) — 두 기기(mac은 `dev-install-mac.sh`로 같은 빌드 교체 뒤). **병합**: `feat/sync-file-paths` → main(`--no-ff`) · push · CI ⏳. → [journal](journal/2026-09-12.md)

---

## 2026-09-12 (2차 · win) — ★ **파일 내용 공유**(DR-30 본 구현 · T-31c) — 붙여넣을 때 받기 · 캐시 · 저속 사전 캐시 · 이어 받기 · 패널/배지/트레이 · 설정 5종

**요청**: "복사 시가 아니라 **실제 붙여넣기를 시도할 때** 전송 · 한 번 붙여넣은 것은 **로컬 보관·재사용** · 저속 백그라운드 다운로드(용량 상한 설정) · **이어 받기** · 캐시 여부 구별 · beep처럼 메인창에 **파일 단위 진행률·중지** · 같은 사용자라 인증 불요 · **트레이 표시**" → "개발 후 테스트".
**결정 ★ DR-43 캐시 우선**: docs/26의 `IDataObject` 지연 렌더링 대신 **받아서 캐시에 실체화한 뒤 `CF_HDROP` 게시**(3-OS 같은 길) — 사용자 요구의 절반이 "보관·재사용"이라 캐시가 어차피 필요하고, COM 제공 측은 dir2 X-42 함정을 반대편에서 다시 밟는 큰 작업 · D-64가 Linux를 이미 사전 다운로드로 확정. 규약 = **당겨 받기(pull)** `FileReq{offset,len}` → `FileData`×n + `FileEnd{size,mtime}` — 흐름 제어·이어 받기·저속·우선순위가 전부 "다음 블록을 언제 청하느냐"로 귀결.
**구현**: `nclip-sync` `PeerMsg` +5(세션 안 · 서버 무관) · `nclip-core::remote_files` 약속 매니페스트(`x-nclip/remote-files` — 이력 표현 한 개 · origin은 **세션 PeerId**로 받는 쪽이 채움) · `nexa-clip::xfer` 관리자(인스턴스 기반 · 펌프 100ms · Fg 2/Bg 1 · Bg `256KiB/속도상한` 대기 · 20s×3 타임아웃 · 오프라인↔대기 자동 · `.part` 길이 = 다음 offset · 크기/시각 불일치 = 실패+파편 소거 · rename 실체화 · 캐시 용량 초과 = 오래된 디렉터리부터 · 보내는 쪽은 **제안한 경로만** 서빙) · 세션 arms(승인 기기만 서빙 · 전송 중 폴링 250→**20ms**) · 셸 `resolve_remote_files`(팝업·메인·트레이 공통: 캐시 적중 즉시 / 미캐시 Fg+알림 / 상한·끔·오프라인 = 경로 텍스트 + 원인·조치 로그 · `경로만`은 안 받음) · 완료 = 캐시에서 게시 + **3초 안이면 주입**, 늦으면 알림 · 수신 약속 = 상한 이하면 Bg 사전 캐시 · 부팅 재제안/재큐 · 삭제 = 전송 잊기 · 메인창 **전송 패널**(머리 [모두 중지][지우기] · 행 이름—출처 · 받은/전체 · 막대 · % · 상태+속도 · [중지]/[재시도]) + 행 배지(`[캐시됨]`/`[받는 중 n%]`/`[원본 오프라인]`/`[실패]`/`[원격]`) · 트레이 파랑 점 + 툴팁 + 알림 3종 · 설정 `sync.file_contents`(on)·`file_auto_mb`(50)·`file_bg_kbps`(1024)·`file_max_mb`(1000)·`file_cache_mb`(2000) 즉시 반영 · i18n 27키×4언어.
**검증**: **525 테스트 ✓**(+12 — 와이어 5종 · 매니페스트 · ★ 관리자 **전 구간 루프백**: 요청→블록→실체화→캐시 적중→내용 동일 · 이어 받기 2MiB부터 · 제안 없는 경로 거부 · 상한/오프라인/끔은 한 바이트 전 · Bg 양보+속도 대기 · 원본 변경 = 실패 · LRU) · `check-3os` ✓ · beep 와이어·서버 변경 0.
**⏳ 실기**(GUI 두 인스턴스 필요 — [21 §6 S16~S21](21-manual-test.md)): 실제 세션 전송·패널·트레이·알림·이어 받기·저속. **후속**: 팝업 배지 · 원본 변경 자동 재시작 · `IDataObject` 스트리밍(필요 시 캐시 위에). → [journal](journal/2026-09-12.md)

---

## 2026-09-12 (1차 · win) — ★ **기기 간 파일 전파**(경로 목록 · 적응형 수신) + 설정 3종

**요청**: "파일 복사 시 파일이 복사되는 기능 구현 상태 확인" → "**기기간 전파 기능 구현 · 제약·설정은 옵션으로**" → "가능한 테스트는 전체 자동으로".
**확인**: 로컬 왕복(복사 → 목록 → 붙여넣기 = 진짜 파일)은 Win/mac 완비. 빠진 자리는 **전파** 하나 — `syncitem::from_reps`가 `Files`면 `None`(09-04 1단 "후속").
**구현**: 파트 `x-nclip/paths`(**NUL 구분 원본 경로** — URI 아님: OS 경로로 실재 판정 · Windows 드라이브 왕복 손실 회피 · `\0`만이 3-OS 공통 금지 바이트) + `text/plain`(경로 줄) → **구버전(≤0.1.3)은 미지 파트를 버리고 텍스트만 붙인다**(앞뒤 호환). 수신 = **적응형**(docs/08 §3-1 "다"): 세션 스레드에서 실재 확인 → 전부 실재 **파일 표현**(P-2) / 하나라도 부재 **경로 텍스트**(P-3) / **항상 로그**(P-4) · UI 스레드는 파일 시스템을 안 만진다(DR-41). `nclip_plat::clipboard::file_reps` 신설(Win `CF_HDROP`+`Preferred DropEffect` · mac `NSFilenamesPboardType`+`public.file-url` · Linux `gnome-copied-files`+`uri-list`) · ★ Linux `pick_rep` 1순위 = `x-special/*-copied-files`(하나만 게시되므로 "붙여넣으면 파일이 생기는가"가 여기서 갈린다). 탐색기 **잘라내기**(HDROP 없음)는 보내지 않는다(지어내기 금지).
**설정**(동기화): `sync.files` on · `sync.files_paste` adaptive/text · `sync.files_max` 1000(100·1000·10000) · i18n 8키×4언어 · 수신 정책은 부팅+변경 두 자리에서 전역 스위치(`set_policy` 화법).
**검증**: 워크스페이스 **512 ✓**(신규 11) · ★ **실제 클립보드 전 구간 왕복 ✓**(송신 → 수신 변환 → `set_reps` → `read_snapshot` → 경로 동일 · **에코 지문 동일** — `--ignored real_clipboard`) · 기존 ignored 왕복 ✓ · `check-3os` 3타깃 ✓ · beep 와이어·서버·규약 변경 **0**(페이로드는 릴레이에 불투명).
**후속(T-51)**: mac 다중 파일 게시 실기 · 목록 행 배지(`⚠` 이 PC에 없음) · 실재 확인은 수신 시 1회(P-1 문자 그대로의 "붙여넣기 직전"은 UI 스레드 차단 위험으로 보류) · 원격 파일 **내용**은 여전히 DR-30/T-31c. → [journal](journal/2026-09-12.md)

---

## 2026-09-08 (3차 · win) — ★ **v0.1.3 릴리스** · winget 첫 제출 · choco 보류 · 문서·위키 최신화

**요청**: "문서·위키 최신화 → push · 새 버전 릴리스 · winget/choco 진행 상태 점검해 포함 여부 결정 · brew는 바로".
**점검**: clip = winget PR 0 · choco 피드 0(둘 다 미제출). 토큰 실적 = `SosomLab.NexaDir` PR 1시간 내 MERGED(기존 패키지 자동 검수) · **새 패키지**는 수동 검수 — beep 0.2.14 PR #427125/6이 09-01부터 OPEN(첫 제출 `Validation-Executable-Error` 라벨 이력) · beep choco 08-21 push가 **18일째 피드 미노출**(모더레이션 불투명).
**결정**: **winget 포함**(`WINGET_PUBLISH=true` — 큐에 들어가는 것 자체가 진행 · guard가 열린 PR 동안 후속 제출을 막는다) · **choco 보류**(같은 구성의 beep 결과를 본 뒤 · 켤 때는 guard가 직전 버전 부재로 건너뛰어 `force=true` 필요 → **T-50**) · brew = 릴리스 뒤 `homebrew` 잡 자동.
**병합**: 원격 mac 09-07 3차(`d042630` 권한 유령 항목 정리)와 문서 5건 충돌 → 양쪽 보존 · ⚠️ **T-48 번호 충돌**(mac 세션이 먼저) → 내 항목 **T-49**로 재번호. 병합 트리 테스트·3타깃 clippy ✓ · CI green.
**위키**: Home(v0.1.3 · 페이지 표) · 설치(winget 검수 중 · choco 보류 사유) · 시작하기(★ 스택 절 신설 — 담기·4변형 표 · `Ctrl+1~9` · 보기 `Alt+1/2/3` · 메인창 키) · 설정 항목(단축키 **전역/창 안** 두 그룹 · 고정 키). 캡처는 v0.1.2 것 그대로(설정 → 단축키 화면은 갱신 대상 · T-44).
**winget 점검(4차 · 제출 +8분)**: #431182/#431183 = `New-Package` · 검증 01~06 SUCCESS · 07~10 진행 중 · 봇 지적 0 → **대응 불요**. 갈래 = `Azure-Pipeline-Passed`(수동 검수 대기 · 할 일 없음) vs `Validation-Executable-Error`(beep 선례 · 무서명 스캔 플래그 → PR 댓글 대응 · 근본 = 서명 T-48). 1시간 뒤 재점검.
**릴리스 ✅**: `Cargo.toml` 0.1.3 · 범위 = v0.1.2 이후 15커밋(스택 4변형 · 창 안 단축키 14종 · mac 권한 정리 · 09-07 키맵). 태그 `v0.1.3` → release run `34186690679` **11잡 success** · 자산 14 · **brew 탭 0.1.3** · **winget PR #431182/#431183 OPEN(수동 검수 ⏳ · T-50)** · choco 건너뜀. 위키 4페이지 push `41bcb87`(SSH 별칭).

## 2026-09-08 (1차 · win) — ★ 스택 순차 붙여넣기 4변형 · ★ 창 안 단축키 14종 설정 승격(T-49)

**요청**(사용자): "Ctrl로 담고 Enter = 순차 · **`Alt+Enter` = 항목 사이 `\n`** · `Shift+Enter` 평문이니 **평문 순차+`\n` = `Shift+Alt+Enter`** · 각 단축키 설정 가능 · 내장 단축키도 전부 단축키 항목에".
★ **줄바꿈 = Enter 키 주입**(`PasteInjector::send_newline` — Win `SendInput` · mac `CGEvent` · Linux XTest/포털 `KEY_ENTER`): 클립보드에 `"\n"`을 올려 Ctrl+V 하면 이력에 공백 항목이 잡힌다. 마지막 항목 뒤엔 없음 · 평문 표현이 없는 항목(이미지)은 원본으로(건너뛰지 않는다).
★ **창 안 단축키 14종 → 설정**(`nclip_core::hotkey::WINDOW_ACTIONS` · 설정 → 단축키 → 하위 그룹 **전역**/**창 안**): 선택/평문/N번째(`Ctrl+1` 패턴)/스택 담기/순차 4변형/고정/삭제/설정/보기 3. 판정은 `nexa-clip::keys::Keymap`(물리 키 자리 · 수식 키 넷 **정확 일치** — AltGr 자연 배제) · 캡처 규칙 분리(전역 = 수식 필수 · 창 안 = 글자·숫자·`,`만) · `KeyCode` +`Backspace`·`,`.
★ **표시도 설정값**: 번호 배지 · 상태줄 `Alt+1/2/3`(수식 공유 시 접기) · 툴바 툴팁(📌 🗑 복사/평문 ⚙) · 팝업 푸터(스택 시 **2줄**: 개수·순차·+줄바꿈 / 평문·평문+줄바꿈·담기). 지운 키 = 배지·괄호 빠짐.
**실측**: 워크스페이스 테스트 ✓(core 135 · ui 165 · nexa-clip 36 — `hotkey_rows_match_core`로 레지스트리 기본값 = core 원천 강제) · 3타깃 clippy(check-3os) ✓ · 릴리스 설치본 교체·재시작(2회 · #8648). **병합** `eb0dcb4`(main) · push · CI ⏳. **⏳ 실기** [21 §12-1 K12~K22](21-manual-test.md).

---

## 2026-09-07 (3차 · mac) — 저장소 최신화 · ★ brew 업그레이드 뒤 손쉬운 사용 권한 "유령 항목" 자동 정리 · T-48 배포 서명 신원 결정 등재

**clip**: win 키맵 2커밋 ff(`35b568a`) · mac 호스트 3-OS ✓ · ⏳ mac 실기 K1~K11. **beep**: 5커밋 ff(v0.2.15 · 메인 창 한눈 식별 · **`nbeep-relay`/`beepd` 변경 0** → 사본·서버 불요 · clip 회신 I-10 아직 없음 · T-45 그대로). **dir2**: 변동 0.
★ **사용자 실기(brew 0.1.2)**: upgrade 뒤 손쉬운 사용 토글 ON인데 붙여넣기 불가 · 껐다 켜고 재시작해도 그대로 · **−로 지우고 다시 켜니 정상** = TCC 옛 항목(애드혹 서명 → 요구사항 `cdhash`)이 새 바이너리와 불일치. 처방은 항목 삭제뿐이라 **앱이 시작 때(`paste::warm_up`) · Cask가 설치 때(postflight) `tccutil reset Accessibility io.github.sosomlab.nexa-clip`을 자동으로** → 첫 실행 대화상자에서 [켜기]만(− 불필요). **다음 릴리스부터 brew upgrade에 자동 반영**(브랜치 `fix/mac-ax-upgrade-reset` · 3-OS ✓).
**근본**(T-48 🔴 결정): 안정 서명 신원 — ⓐ Developer ID+공증(연 99$ · 권한 유지 + xattr 우회 제거) ⓑ 자체 서명 인증서 CI 서명(무료 · 다른 PC 1회 실측 필요 · 신원 교체 첫 설치 1회 켜기).
**⏳ 실기**: 다음 릴리스 `brew upgrade` 뒤 [21 §13 AX1~AX2](21-manual-test.md) · mac 키맵 K1~K11. → [journal](journal/2026-09-07.md)

---

## 2026-09-07 (2차 · win) — ★ 창 안 키맵 정비(T-47) — 항목 선택 `Ctrl/⌘+1~9` · 보기 `Alt/⌥+1/2/3` · 적용 단축키를 화면에 표시

유사 제품 조사(**Maccy** `⌘1~9` · **CopyQ**·**Ditto** `Ctrl+1~0` · Alfred/Raycast `⌘숫자`) → **주 수식 키+숫자 = 보이는 N번째**가 표준(사용자 기준선 둘이 정확히 이 조합) → 사용자 확정.
★ **항목 선택** `Ctrl+1~9` / mac `⌘1~9` — 팝업·메인 공통 · **보이는 순서**(필터 후·핀 구획 포함) · **붙여넣기 모드는 원본 고정** · **물리 키 자리**로 매칭(AZERTY 숫자=Shift · mac `⌥1`=`¡` · 한글 자판 · AltGr 배제).
★ **보기 3모드** `Ctrl+1/2/3` → **`Alt+1/2/3`**(mac `⌥1/2/3`) 이동 — `Ctrl+숫자`는 항목 선택 관례라 충돌 해소. 기각: `Shift+숫자`(검색창이 `!@#` 먹음) · `Ctrl+Shift+숫자`(mac `⇧⌘3/4/5` 스크린숏 충돌).
★ **보이게 하기**(사용자 요청 "적용된 단축키가 보이게"): 1~9행 우측 **번호 배지** · 상태줄 우측 **"보기 이름 · Alt+1/2/3"** · ⚙ 툴팁 **"설정 (Ctrl+,)"** · i18n 2건 추가(4언어 · `ALL_MSG` 236).
**실측**: `check-3os.sh` fmt ✓ · win ✓ · mac ✓ · linux ✓ · i18n 4/4 ✓. **잔여**(T-47): docs/04 키맵의 미구현 키(`Ctrl+Enter` 메인창 · `Ctrl+Alt+Delete` 전체 비우기 · 팝업 `Ctrl+P`/`Delete`) · 위키 단축키 페이지 반영.
**⏳ 사용자 실기** → 점검표 [21 §12 K1~K11](21-manual-test.md) (설정 바로가기 · 번호 선택 · 보기 전환 · 배지/상태줄/툴팁 · AltGr·한글 자판).
**★ 다음 작업 추천**(변동 없음): ① T-43 홈페이지(결정 3건) → ② 두 PC 실기 S4~S7 → ③ T-26 → ④ T-42 → ⑤ T-41. → [journal](journal/2026-09-07.md)

---

## 2026-09-07 (1차 · win) — 저장소 최신화(29 커밋 ff · v0.1.2) · ★ 설정 바로가기 `Ctrl+,`/`⌘,`(창 안 · 메인창+팝업)

**clip**: `fff555a` → `917309d` ff(충돌 0 · 코드는 Linux 결함 5 + 3-OS 공통 4 · T-40 스크립트 · 캡처 20장) · beep·dir2 원격 일치 · **Windows 호스트 clippy ✓ · 3-OS ✓**.
Windows에 실제 적용되는 변경 = 미지 키 중복 차단 · `ui.set_*` 등재 · **T-15d 팝업 잔향 수정(Windows 같은 구조 · ⏳ 실기)** · `warm_up` 토큰 Linux 전용.
★ **설정 바로가기**: docs/04 키맵 `Ctrl+, / ⌘,`를 메인창·팝업 **창 안 단축키**로 구현(전역 아님 — 다른 앱 Ctrl+, 가로채기 방지). 팝업은 닫고(포커스 복원) 설정 창.
**⏳ 사용자 실기**: T-15d 단축키 글자 잔향 없음 · 설정 바로가기는 [21 §12 K1~K3](21-manual-test.md). → [journal](journal/2026-09-07.md)

---

## 2026-09-06 (1차 · mac) — 저장소 최신화 · ★ beep이 전달문 32를 09-05에 이미 처리했음을 확인 → 원장 22 회신 반영 · 릴레이 와이어 호환 유지

**clip**: 원격 변동 0(`0bcaccf` = origin · v0.1.2 · CI 5/5 green · 트리 clean). **참조 저장소**: `nexa-dir2` 80커밋 ff(clip 관련 = `nexa-gui/widgets/rows.rs` 오버레이 스크롤바 1건 → T-46) · `nexa-beep` 09-06 **ADR-0015 UserId 사용자 관리(Handle+Passphrase · Noise XXpsk3) 28커밋 병합** `1cfb9ff`.
★ **와이어 판정**: `nbeep-relay`에 **선택적 PSK 경로만 추가**(`connect_via_rids_first`·`accept_any`) — `C2s`/`S2c`·kind·상수·도메인 `nbeep-rid-v1`·prologue **무변경** · beepd-v0.2.5 그대로 → **`nclip-sync` 사본 동기 불요 · 서버 재배포 불요**.
★ **전달문 32 = 처리 완료**(beep `docs/44 §7` · 09-05): A-1/A-2 `nexa-conf` 이식 `92c92ab`(beep 자체 7경로 확대) · B-1 도메인 = 이미 반영 `78a4035` · B-3 사본 고지 수용(`[clip-sync]` 표식 절차 · 44 §7-4) · B-2 glare = **beep X-11 사용자 결정 대기** → [22 §3](22-upstream-beep-liaison.md) I-1·I-5·I-7·I-8 **[반영]** · I-4 **[전달]** · §5 "사용자 확인 필요" 해소(09-05 ⏳ 결정 ② 닫힘).
**⏳ 사용자 결정**: ① T-43 홈페이지 3건(언어 · 호스팅 · Win/Linux 캡처 병치) ② D-80 포털 세션 수명 ③ **T-45** beep ADR-0015 연동 — beep 회신 3건(패스프레이즈 평문 저장 · `nbeep-user-*` 도메인 등재 · XXpsk3 채택 · 원장 I-10) 받은 뒤 clip이 흡수할지. **권장 = 만남(RID 파생)만 공유 유지 · 신뢰 계층은 DR-39(기기별 승인) 그대로**(XXpsk3 = 승인 0회용이라 [09 §6-3](09-identity-and-pairing.md)과 충돌).
**2차(mac)**: 재점검 — clip·beep·dir2 전부 원격 일치(변동 0). ⚠️ **beep User 검증 결함 관측**(같은 `super`/`abcd-abcd-abcd`인데 mac ID `62e252eb` ≠ win ID `89ddf617` · Verify 뒤 서버 연결 테스트 "Not verified"로 초기화 · 릴레이 연결 중에도 같은 사용자로 수렴 안 함) → **beep 몫 · 사용자 결정 = 이 세션에서 다루지 않음**. clip에는 T-45 판단 근거로만 기록(beep 수렴 실증 전 흡수 보류).
**★ 다음 작업 추천**(변동 없음): ① T-43 홈페이지 → ② 두 PC 실기 S4~S7 → ③ T-26 → ④ T-42 → ⑤ T-41. → [journal](journal/2026-09-06.md)

---

## 2026-09-05 (mac 마감) — ★ 하루 총정리: v0.1.2 배포 · 위키 전면 최신화(+캡처) · beepd 별도 실행 명기 → 다음 = 홈페이지

**오늘 mac 세션(12~15차 · 커밋 5 · 전부 green)**: ① Linux 세션분 19 커밋 ff + 설치본 갱신 ② **v0.1.2 릴리스**(brew만 · winget/choco guard false · 자산 14) ③ 위키 8→**10페이지**(단축키 기본값 등 낡은 사실 7건 정정 · 릴레이 서버 · 설정 항목) + **캡처 20장** ④ 매뉴얼에 **beepd = clip 미포함 · nexa-beep `beepd-v*` 별도 배포 · 따로 실행**(18 §10-2 · CLAUDE.md) ⑤ 결함 발견 T-42(진단 로그 토글 소비처 없음).

**지금 도는 것**: mac 설치본 v0.1.2(`/Applications` · Nexa Clip Dev 서명) · 기기 목록 win·win.dev·lin 승인됨 · `profiles/docs`는 재촬영용으로 보존.

**⏳ 사용자 결정**: ① T-43 홈페이지 3건(언어 · 호스팅 · Win/Linux 캡처 병치) ② [32 전달문](32-beep-handover.md) beep 전달 여부 ③ D-80 포털 세션 수명.
**⏳ 사용자 실기(Linux·Windows 설치본을 v0.1.2로)**: T-15d 검색창 · T-18g 2행 검색 · 설정 창 앞으로/위치 복원 · 두 PC S4~S7.

**★ 다음 작업 추천**: ① **T-43 홈페이지**(결정 3건 받는 즉시 · 소재 준비 완료) → ② 두 PC 실기 S4~S7로 M2 판정 → ③ T-26 인터페이스 열거 → ④ T-42 진단 로그 배선(설치본 로그 채널 부재 해소) → ⑤ T-41 HIGH.

---

## 2026-09-05 (15차 · mac) — ★ 위키에 화면 캡처 20장 반영 · `assets/screenshots/` 보관 → **다음 = 앱 홈페이지**

설치본을 `--profile docs`(한국어 UI · 샘플 8건 · 개인 데이터 0)로 띄워 팝업 2 · 메인창 7(상세/리치/평문/미리보기/우클릭/검색 방식/검색) · 트레이 메뉴 · 설정 10 카테고리를 자동 캡처(System Events + `screencapture -R` + `cliclick`).
위키 커밋 `e4288c0`: Home 히어로 · 시작하기 · 동기화 설정에 배치 + ★ **[설정 항목](https://github.com/SosomLab/nexa-clip/wiki/설정-항목)** 페이지 신설 · 이미지 = 위키 저장소 `images/`(raw URL 200).
저장소 `assets/screenshots/`(2.1MB + README)에 사본 — **홈페이지 소재**. 설치본 재가동 ✓ · 자동 시작 에이전트는 프로필 무관 ✓.
**⏳ 홈페이지 착수 전 결정**: 사용 언어(한/영 — 현재 캡처는 한국어 UI · 영문판은 `app.lang=en` 프로필로 같은 절차) · 호스팅(GitHub Pages `docs/` vs 별도 저장소) · 3-OS 동일 화면을 보여줄 Windows/Linux 캡처 추가 여부. → [journal 15차](journal/2026-09-05.md)

---

## 2026-09-05 (14차 · mac) — ★ 위키 최신화(v0.1.2 기준) · 릴레이 서버 "별도 실행 · nexa-beep 배포" 명기

위키 8페이지를 코드와 대조해 낡은 사실 7건 정정(단축키 기본 **Shift+Alt+C** · winget/choco **미제출** · 단축키 카테고리 · 검색 방식 · OS별 권한 · 데이터 위치 · 09-05 Linux 결함 안내) + **[릴레이 서버](https://github.com/SosomLab/nexa-clip/wiki/릴레이-서버) 페이지 신설**.
매뉴얼 쪽은 [18 §10-2](18-build-and-test.md)·CLAUDE.md §1에 **clip에 서버 없음 · `nexa-beep` `beepd-v*` 별도 배포 · 따로 띄워야 함 · 공식 `beepd.sosomlab.com:47300`** 을 박제.
⚠️ **발견**: 설정 → 고급 → 진단 로그 토글(`adv.log`)이 **레지스트리에만 있고 소비처가 없다**(`dev-install-mac.sh` 안내와 어긋남) → 후속 T 등재 대상. → [journal 14차](journal/2026-09-05.md)

---

## 2026-09-05 (13차 · mac) — ★ **v0.1.2 배포됨** — GitHub Release + brew 탭 · winget/choco 제외

**요청**: winget·choco에 나가지 않게 새 버전 릴리스. 저장소 변수 `WINGET_PUBLISH`·`CHOCO_PUSH`가 이미 `false`(09-04)라 바꿀 것 없이 태그만 밀었다.
**결과**: `chore(release)` `7c8833a` · 태그 `v0.1.2` · release run **33969299691 11잡 전부 success**(5타깃 패키지 · publish · brew tap · windows-packages guard →
`winget 제출: false` · `choco 제출: false`) · 공개 자산 **14** · brew 탭 `4b112cf nexa-clip 0.1.2`. 범위 = v0.1.1 이후 65 커밋(코드 36 · Linux 결함 5 · 0600 · 전역 단축키 설정 · 기기 이름 재소개).
**다음**: Linux VM·Windows 설치본을 v0.1.2로 올리고(`dpkg -i` · setup) 남은 실기(T-15d·T-18g·설정 창)를 **배포본에서** 한다 → [journal 13차](journal/2026-09-05.md)

---

## 2026-09-05 (12차 · mac) — 저장소 동기화 · mac 설치본 갱신 · 진행 점검

**한 일**: Linux VM 세션분 **19 커밋을 mac에 ff**(충돌 0 · 23파일 +1169/-51) · `scripts/dev-install-mac.sh`로 설치본 교체(릴리스 27.9s · Nexa Clip Dev 재서명 · 검증 ✓ · PID 36997).
mac에 실제 적용되는 변경은 4건(`nexa-conf` 0600 · 미지 키 중복 차단 · 설정 창 위치 키 · 팝업 단축키 유예) — 나머지는 Linux cfg 안이라 CI 3-OS green이 근거.

**실측**: 설치본 기기 목록 `win`·`win.dev`·`lin` **승인됨** · `lin.debug` 미승인(개발 빌드 별도 신원 ✓) → ★ **21 §6 S3은 통과 상태 · 두 PC 실기는 S4부터**.

**⏳ 사용자 결정 2**: ① [32 전달문](32-beep-handover.md)을 beep 저장소에 넣을지(회신 필요 = A-1/A-2 `nexa-conf` 이식 · B-1~B-3 규약 고지) ② [D-80](10-decision-record.md) 포털 세션 수명(권장 **상시**).
**⏳ 사용자 실기 5**(Linux 설치본): T-15d 검색창 비어 있는지(+Windows 대조) · T-18g 2행 검색 · 설정 창 앞으로+알림 없음 · 설정 창 위치 복원.

**★ 다음 작업**(변동 없음): ① **두 PC 실기 S4~S7**(텍스트 양방향 · 스크린숏 · 승격 · 중복 제외) → ② **T-26 인터페이스 열거**(비콘 /24만 · 지금은 mac 키가 작아 다이얼 차례라 우연히 성립) → ③ **T-41 HIGH** → ④ **T-24 DeviceList 서명 승인**. → [journal 12차](journal/2026-09-05.md)

---

## 2026-09-05 (11차 · Linux VM) — ★ **종결** 아이콘 하이재킹 근절 · 전역 단축키 정상화 (사용자 리부팅 후 확인)

**단축키 불능(10차)**: GNOME 전역 단축키는 **앱 이름 단위**인데, 에디터 통합 터미널에서 띄운 탓에 포털이 우리를 **VS Code(`code`)로 오인**해
그 이름으로 조합을 잡았다 → 정상 실행분이 충돌로 등록 실패 · 키를 눌러도 죽은 세션으로 갔다. 잘못 등록된 `code` 항목 제거 + 스크립트를
**앱 이름 스코프**로(하이픈은 `\x2d` 이스케이프 필수 — 생 하이픈은 `An app id is required`) + 포털 오류를 **로그에 남기도록**(종전 `Err(_)`로 버려 진단 불가).

**아이콘 하이재킹(11차)**: 앱이 시작마다 사용자 런처를 자기 경로로 덮어써 **개발 빌드를 한 번만 돌려도 아이콘·자동 실행이 넘어갔다**
(단축키 오염의 뿌리). → **패키지가 설치돼 있으면 그 자리를 건드리지 않는다**: 사용자 사본을 **지우지 말고 설치본을 가리키게 유지**하고,
자동 실행은 패키지 실행 파일을 가리킨다. (1차안 "사용자 사본을 지운다"는 ❌ — gnome-shell이 **삭제된 경로를 캐시**해 여전히 개발 빌드를 띄웠다.)

★ **마지막 한 조각 = 셸 재시작**: 파일을 옳게 고치고 `update-desktop-database`까지 돌려도 **이미 떠 있는 gnome-shell의 인메모리 캐시는 갱신되지 않는다**.
사용자가 **리부팅한 뒤 정상 동작**. → 런처 경로를 고친 뒤에는 **셸 재시작(재로그인·리부팅)까지가 절차**다.

**현재(리부팅 후 실측)**: 사용자 런처·자동 실행 `Exec="/usr/bin/nexa-clip"` · 실행 중 프로세스 `/usr/bin/nexa-clip`(**ppid = gnome-shell** = 아이콘/자동 실행 경로)
· 단축키 저장소 `nexa-clip`에 `a1=<Shift><Alt>c`·`a3=<Shift><Alt>x`(`code` 오염 없음) · **Shift+Alt+C 팝업 ✓**.

---

## 2026-09-05 (마감) — ★ Linux 세션 총정리 · 설치본 기준 실기 체제로 전환

**오늘 한 일**(Linux VM · 커밋 14 · 전부 main green): ① **Linux 전체 점검**(코드 감사 3축 + 자동 실기) → 결함 4건 수정
② 사용자 제보 3건 즉시 해결 — **붙여넣기 불능**(포털 세션 고착 → 자가 복구) · **창이 뒤에 뜨고 "준비됨" 알림**(EWMH 소스=1 → 페이저 소스)
· **승인이 매번**(토큰이 데이터 폴더 안 → 고정 자리) ③ **설치본 실기 체제**(배포 `.deb` 설치 + `dev-install-linux.sh` — 3-OS 스크립트 갖춤)
④ **다른 OS 파급 점검**(Windows 동일 결함 확인 · 부작용 1건 차단) ⑤ **beep 전달문**([32](32-beep-handover.md)) 분리.

**지금 도는 것**: `/usr/bin/nexa-clip`(설치본 · 릴리스) · 데이터 `~/.config/nexa-clip`(이력 38) · mac과 LAN 세션 · 단축키·키 주입 ok · RSS 12.4MB.
개발 빌드는 **별도 신원**(`kiros33@lin.debug`)으로 갈라 두어 PeerId가 겹치지 않는다.

**⏳ 사용자 실기(Linux · 설치본에서)**: ~~① 팝업 선택 → 붙여넣기~~ → **✓ 해소(09-05 리부팅 후 · 단축키·팝업 동작)**
② 단축키로 팝업 열 때 검색창 비어 있는지(T-15d) ③ 다중 행 항목 2행 단어 검색(T-18g) ④ 설정 창이 앞으로 오고 알림이 안 뜨는지
⑤ 설정 창 위치가 재시작 뒤 복원되는지.
**⏳ 사용자 결정**: [32 전달문](32-beep-handover.md)을 beep 저장소에 넣을지 · [D-80](10-decision-record.md) 포털 세션 수명(상시 vs 순간).

**★ 다음 작업 추천**: ① **두 PC 실기로 M2 판정 닫기**(21 §6 S3 승인 → S4~S7 전파·병합) → ② **T-26 인터페이스 열거**(비콘 한 방향 결함 · 실증됨)
→ ③ **T-41 감사 잔여**(XFIXES 감시 사망 · `UTF8_STRING` 별칭 · UI 블로킹) → ④ **T-24 DeviceList 서명 승인**.

---

## 2026-09-05 (9차) — ★ beep 전달문 분리([32](32-beep-handover.md))

beep 담당자가 **그대로 읽고 판단할 한 장**을 원장에서 떼어 냈다. A 공용 `nexa-conf` 2건(설정 0600 · 미지 키 중복 — clip 패치와 회귀 테스트를
그대로 실음 · beep 위치·권한 실측 명기) · B 공유 규약 3건(도메인/prologue · glare · relay 결합) · C 서버 변경 대기 3건(회신 불필요) · D 회신 요청.
대조 기준 = beep v0.2.13 `5537f5c`. ⏳ **사용자 결정**: 이 문서를 beep 저장소에 전달할지(다른 프로젝트라 승인 없이는 미수정).

---

## 2026-09-05 (8차 · Linux VM) — ★ 오늘 수정분의 다른 OS 파급 점검

**Windows**: 팝업 단축키 잔향(T-15d)이 **같은 결함**이다 — winit이 `WM_SETFOCUS`에서 눌린 키 전부를 합성 Pressed로 올린다(X11과 같은 구조).
코드가 3-OS 공통이라 **이미 고쳐져 있다**(⏳ 실기). **mac**: 합성 이벤트가 없어 무관 · 설정 0600은 `cfg(unix)`라 이미 적용.
⚠️ **부작용 1건 차단**: 승인 토큰 고정 자리 함수를 모든 OS에서 부르고 있어 Windows·mac이 쓰지도 않을 설정 폴더를 만들었다 → Linux로 좁힘.
★ **beep 전달 2건**(공용 `nexa-conf` 사본 동일 결함): I-7 설정 파일 0600 · I-8 미지 키 중복 → [22 원장](22-upstream-beep-liaison.md). beep 저장소는 미수정(승인 대상).

---

## 2026-09-05 (7차 · Linux VM) — ★ 설치본 가동 + 포털 승인 반복 해소

배포 `.deb` v0.1.1을 **pkexec**(sudo는 터미널 인증을 요구)로 설치 → `/usr/bin/nexa-clip` 가동 · 데이터 `~/.config/nexa-clip`(이력 37개 이전) ·
단축키·LAN 세션 ✓. 사용자 제보 "원격 데스크톱 승인이 매번" = **승인 토큰을 데이터 폴더에 두어** 빌드/설치본이 바뀔 때마다 새 승인이었다 →
`conf::portal_token_path()`로 **사용자 설정 폴더에 고정**(옛 자리 1회 이관). 실증: 설치본 0.57s · 데이터 폴더가 다른 개발 빌드도 0.55s에
**대화창 없이** 세션 확보. 스크립트는 `sudo -n` → 대화형 `sudo` → `pkexec` 순으로 승격(절대 경로 필수).

---

## 2026-09-05 (6차 · Linux VM) — ★ 설치본 자리에서 실기(`dev-install-linux.sh`) — 재설치 없이 갱신

배포된 v0.1.1 `.deb`를 기준선으로 삼아 **실제 설치 위치(`/usr/bin`)** 에서 실기하고, 이후 소스 수정은 릴리스 빌드 → 그 자리에 원자 교체 →
설치 `.desktop`을 **경로로 지정해** 재시작(직접 실행·`systemd-run`·`gtk-launch`는 전역 단축키 등록 실패 또는 개발 빌드 오기동 — 09-05 실측).
데이터는 `~/.config/nexa-clip`(개발 인스턴스와 별개) · 로그 `target/installed-nexa-clip.log`. 가짜 프리픽스로 전 과정 실측(교체 md5 일치 ·
단축키 등록 ✓). ⏳ **사용자 1회**: `sudo dpkg -i out/nexa-clip-0.1.1-linux-x64.deb`(대화형 인증 필요) — 그 뒤로는 스크립트 한 줄.

---

## 2026-09-05 (5차 · Linux VM) — ★ 창이 뒤에 뜨고 "준비됨" 알림 → 페이저 소스로 직접 올림(메인창·설정 창 공통)

사용자 제보 "설정 창이 뒤에 뜨고 확인 창(알림)이 먼저" = winit `focus_window()`가 `_NET_ACTIVE_WINDOW`를 소스=1(앱)로 보내 Mutter
포커스 탈취 방지에 막힌 것(붙여넣기 복원은 소스=2라 늘 통했다). `raise_x11_window`(페이저 소스)를 `bring_to_front` 공통 길목에 넣어 메인창·설정
창의 신규/재표시 전부 앞으로 오게 하고, X11 알림을 없앴다(T-41 ① 트레이 열기 동반 해소). ignored 테스트로 Mutter 존중 실증(before=B after=A).
3타깃 clippy ✓ · 테스트 501. ⏳ 사용자 실기(설정·메인 창이 앞으로 오고 알림이 안 뜨는지).

---

## 2026-09-05 (4차 · Linux VM) — ★ Linux 전체 점검 · 붙여넣기 불능 근인(포털 세션 고착) 수정 · 설정 파일 중복/664 · T-15d 완화

사용자 제보 "항목 선택해도 붙여넣기 안 됨" = 셸이 RemoteDesktop 세션을 닫은 뒤(상단 바 "화면 공유" 표시 소멸) 앱이 죽은 핸들로
`Invalid session`을 영영 반복 → **전송 실패 시 저장 토큰으로 재개설·1회 재시도**(재현 테스트 ✓ · 권한 재승인 불요). 부수: `ui.set_*`
등재 누락(설정 창 위치 복원 불능 + 파일 키 중복) · `settings.cfg` 664(패스프레이즈 평문) → 0600 · T-15d 합성/repeat 차단 · T-18g 근인 =
09-03 라벨만 필터(색인으로 해소). 자동 실기: 캡처→mac 전파 ✓ · SNI ✓ · 테마 추종 ✓ · 3타깃 clippy ✓ · 테스트 500.
⏳ 사용자 실기(Linux): ① 팝업 선택 → 붙여넣기 ② 단축키로 팝업 열었을 때 검색창 비어 있는지(T-15d) ③ 다중 행 항목 2행 단어 검색(T-18g)
④ 설정 창 위치가 재시작 뒤 복원되는지. 감사 잔여 결함 = **T-41**(트레이 열기 Wayland · XFIXES 사망 · UTF8_STRING 별칭 · UI 블로킹 …).
열린 결정 **D-80**: 포털 RemoteDesktop 세션 수명(상시 = 현행 · "화면 공유" 표시 상시 vs 붙여넣기 순간만) — 권장 상시 유지.

---

## 2026-09-05 (3차 · Windows) — ★ 최신화 뒤 빌드 실패 · CI 16회 연속 빨강(09-04 10:44~) = 3-OS `cfg` 모듈 경로 사슬 → 3타깃 복구

mac/Linux 21커밋 수신 뒤 디버그 빌드 `E0425`(`win` 모듈 `super::super::hotkeys()`). CI 이력: **`10f18a1`부터 16회 연속 실패** — Windows 세션이
mac(`mac::hotkey` 2단 → `super::` 오류)·Linux(`redundant_clone`)를 깨고, mac 5차가 mac을 고치며 Windows(`win` 1단)를 깨뜨린 사슬.
★ 수정: `win` `super::hotkeys()` 환원 + Linux `.clone()` 제거 · **3타깃 clippy `-D warnings` 로컬 통과**(타깃 std 설치돼 있음 · 링크 없이 26초) ·
fmt ✓ · 8 스위트 ✓ · 디버그 인스턴스 상주. 교훈 = `cfg` 모듈 깊이 + **CI를 본다**(T-40). ⏳ Windows 실기 4건(팝업 논리 px · None 자동 재기동 ·
이름 재소개 · 팔레트 PNG 섬네일) — 두 PC 실기(M2 판정)와 묶어서.

---

## 2026-09-05 (2차 · Linux VM) — ★ 호스트 mac과 LAN 직결 불능 = 게스트 러너 미기동 → 릴레이 None 자동 재기동

Linux 개발 PC = VMware Fusion 게스트(192.168.80.131) · 호스트 mac bridge101 192.168.80.1. 설정 창에서 릴레이 none → 핸들·암호 순으로 채우면
핸들·암호 변경이 재기동 계기가 아니라 **러너가 한 번도 서지 않았다**(비콘 소켓·identity.key 없음). 재시작으로 즉시 mac 접속 ✓(`기기 연결(LAN) — kiros33@mac`).
★ 수정: 핸들·암호 변경 시 none·켜짐·둘 다 있음이면 **800ms 디바운스 뒤 자동 재기동**(Test·재시작 불요 · 서버 릴레이는 종전 계약). 부수 발견: 비콘은
기본 경로 /24만 → 호스트 → 게스트 방향은 안 온다(**T-26 인터페이스 열거** 필요 · 지금은 mac이 다이얼 차례라 성립). 설정 저장은 이미 quiet 1s/최대 10s 스케줄러.
⏳ 사용자: 암호 지웠다 재입력 → 자동 재기동 확인 · 양쪽 승인 → 전파 실기.

---

## 2026-09-05 (mac 3차) — ★ T-40 `scripts/check-3os.sh` — push 전 3타깃 clippy(mac에서 Win·Linux 타깃 실측 ✓)

Windows 3차(CI 16회 빨강 · 사슬 ② = mac 5차 sed가 `win` 모듈까지 바꿈)를 받은 뒤 재발 방지 구현: 호스트 자동 판별 · fmt →
호스트 → 나머지 두 OS `--target` clippy `-D warnings` · 규약 16/18/CLAUDE.md 반영 · **현재 트리 3-OS green**.

---

## 2026-09-05 (2차 · macOS) — ★ 기기 이름 변경 재소개(저장 박자 · 릴레이/LAN 전 세션 · 미승인 포함 · PeerId 갱신)

`PeerCmd { Item, Hello }` + `announce_name()` — 이름 변경 1s 디바운스 뒤 살아 있는 세션 전부에 `NCH1` 재전송 · 상대는
`upsert_online`(PeerId 기준)으로 자동 갱신 + 저장 + UI 갱신(승인 무관 — 최신 이름으로 승인 판단). 와이어·서버 변경 0.
⏳ 두 PC 실기(이름 변경 → 1초 뒤 상대 목록 반영).

**★ 다음 작업 추천(09-05 정리)** — ① **두 PC 실기로 M2 판정 닫기**(21 §6 S3 승인 → S4~S7 전파·병합 → 이름 재소개 · 코드 0 ·
Windows/Linux는 `9080b57` 이후 빌드) → ② **T-26 인터페이스 열거**(비콘 /24 한 방향 결함 · beep `netif.rs` 재사용 · IPv6) →
③ **T-27 잔여**(리치 HTML 전파 + T-29b 헤더 정규화 · 파일 경로 · 덮어쓰기/되돌리기) → ④ **T-24 DeviceList 서명 승인**(ADR-0007 ·
DR-5 ① 자동 연동). 병행 소품: T-38 Linux 단축키 런타임 재등록(mac 방식) · mac 정식 알림 · 하네스 슬라이드 정리.

---

## 2026-09-05 (1차 · macOS) — ★ 수신 이미지 섬네일 불능 = 팔레트 PNG 거부 → 디코더 정규화

원격 수신 이미지(⇄ · `public.png` 한 표현)가 라벨만 — `nclip-imgdec`가 팔레트(colormap) PNG를 거부(`Indexed => None`).
Windows는 CF_DIB가 가려 줬다. `png` EXPAND|STRIP_16로 팔레트·16비트 정규화 + 회귀 테스트 · 진단 예제 `dump_item`(저장 바이트)·
`decode_probe`(격리 워커) 신설 · 실제 바이트 384×33 ✓ · 설치본 교체. 회신: 미리보기 ✓ · 섬네일 ✗ → ★ **섬네일 자가 치유**
(`pump_thumbs` — blob 참조 없는 이미지 항목을 본문에서 만들어 표시·PNG blob 영속) · "수신 표시 사라짐" = 검증 부산물(로컬 재캡처)
+ 중복 제외 로컬 우선 병합 — 결함 아님(덤프 확인). **다음 점검 = 두 PC LAN 직결(21 §6 S2 → S3~S7)**.

---

## 2026-09-04 (6차 · macOS) — ★ 붙여넣기 불능 근인 확정 · 자동 실기 3/3 · 사용자 ✅ "붙여넣기 정상"

근인 = **TCC 항목의 요구사항 고착**(최초 애드홉 cdhash — 토글 ON이어도 재서명 앱과 불일치 · 서명은 유효). 판정 도구 =
번들 신원 `open --args status` 자기 판정 + 같은 바이너리 터미널 권한 3/3 대조. 처방 박제 = `mac-grant-accessibility.sh`
(리셋→재시작→토글→검증) · 기동 시 `AXIsProcessTrustedWithOptions` 대화상자 · PKCS12 OpenSSL 3 호환 · ★ `mac-paste-e2e.sh`
(설정의 실제 단축키 · 팝업 Enter/⇧Enter/전역 평문 → TextEdit 검증). 결과: 설치본 `paste inject: ok` · **3/3**.
mac 실기 사슬 마감: 트레이·단축키·붙여넣기·PPT 서식·전파 전부 설치본에서 동작.

---

## 2026-09-04 (5차 · macOS) — ★ 설치본 실기 체계 · 단축키 부팅 순서(3-OS) · 즉시 재등록 · ★ PPT HTML · ★ PPT 자동 실기 12/12

Windows 5~17차 수신 뒤 brew 설치본에서 연속 실기 — 제보 9건 전부 근인·수정: ★ `dev-install-mac.sh`(빌드→교체→재서명→재시작) +
`mac-dev-cert.sh`(TCC는 서명 식별 → 애드혹은 교체마다 손쉬운 사용 권한 리셋 · 안정 신원 1회) · main 빌드 복구 ·
★ **단축키 부팅 순서 결함**(`tray::spawn`이 목록 전달보다 앞 → mac·Linux 빈 등록 · Windows만 가려짐 → 3-OS 수정) ·
★ **즉시 재등록**(사용자 ✅) · 평문 주입 ⌘V 통일(⇧Enter·⇧⌥X) · 팝업 **논리 px**(저장값 1374×1126 증식 발견) + `cursor_pos` ·
★ PPT 텍스트 평문 = `richtext` HTML 판별에 **`public.html` 누락** + 색 이름 + mac HTML 정제 배선 ·
★ **`mac-ppt-e2e.sh` 12/12**(AppleScript · 물리 키 코드 — 서식 텍스트 색 보존 · 글상자 2개 Object 붙여넣기).
**실측**: clippy 0 · 20 스위트 · 설치본 재기동. ⏳ 사용자: 안정 신원 1회 생성 · PPT 텍스트 재복사(색 표시) · Presentation1 슬라이드 정리.

---

## 2026-09-04 (4차 · macOS) — 승격 확정 · ★ mac 자동 왕복 검사 · ★ set/read 공용 직렬화(SIGSEGV 근절)

16차(Windows): ★ **v0.1.0 첫 릴리스 → v0.1.1 재배포**(brew 포함 · winget/choco 제외 · 5타깃 14자산 · 둘 다 전부 녹색 · brew 탭 0.1.1) · ★ **리치 2단** — Outlook Wingdings 불릿 ■ · 목록·들여쓰기·배율 · 인라인 `data:` 이미지 미리보기 · ★ **터미널 복사 색/글꼴/배경**(블록 pre · 고정폭 Mono 슬롯 `ui.font_mono` = Nerd Font 폴백) · ★ ANSI SGR(원시 로그). ★ 더블클릭/Enter·이미지로 복사 후 **새 자리 따라가기**. ★ 툴바 재배치(토글 그룹 + **감시 정지/재개** 2상 토글 벽돌/초록) · 사용자 지정 아이콘 3종(stop/play/settings). ★ 툴팁·행 hover 페이드 + **hover 의도 코얼레싱**(`HoverIntent` · 70ms · 스크롤 안정 · 세대 가드 · 재hover) → **DR-41 최소 처리 원칙** 승격. ✅ 사용자 실기(이미지 미리보기 · 1번 이동). PLEdit 리치 = 원천이 HTML/RTF를 안 올림(회귀 아님 · 21 §7 R3). ★ **메모리 상주 계층**(DR-42 · 30): 냉 본문 즉시 내림 + 30초 GC + 섬네일 PNG blob(384²) 이관·LRU 캐시 → **기동 RSS 82 → 18.7MB**. ✅ **오늘 실기 전부 통과(Windows)** — 섬네일·검색·신원 점검·설정 창 배치·메인창 기하·터미널/ANSI·메모리(21 §6~§9). ★ **전역 단축키 설정**(단축키 범주 · 팝업 Shift+Alt+C · 평문 붙여넣기 Shift+Alt+X · 보조 없음 · 캡처 오버레이 · Windows 즉시 재등록 · 21 §10 H1~H8 ⏳) · 설치본 실기 스크립트 · 편집 단축키 물리 키 판정. mac/Linux 실기 ☐.

15차(Windows): ★ 배포 파이프라인(brew·winget·choco · 검수 대기 자동 판정 · secrets/vars 준비 · Linux 배포판 비종속 zig/glibc 2.17). 드라이런 전부 녹색 ✅ · ⏳ 첫 태그 `v0.1.0`은 사용자 결정.

14차(Windows): 점 툴팁 · 팝업 = 메인창 규칙(공용 dedup) · 문서 최신화(14·21) · **위키 6페이지**. 한 PC 2인스턴스 시험 완료(사용자 확인) → 기본 인스턴스만 상주.

13차(Windows): 리치 한글 경계 패닉 수정 · 병합 열쇠 = 내용 · 점 배치/색 확정 ✓ · ★ 병합 = 기본 켬(툴바 토글 유지). 한 PC 두 인스턴스 시나리오 마감.

12차(Windows): 표시 3색 · 로컬 2줄 결함 수정(부분집합 승격) · ★ 중복 제외 툴바 토글(기본 켬) + 내용/메타 분리(1행 + 출처 합집합). ⏳ 실기.

11차(Windows): ★ 수신 항목 = 보낸 기기별 항목(합성 표현 무시 · 재수신 ×N) · 녹색 점 · 미리보기/우클릭 출처 · ★ 중복 제외 보기 스위치. ⏳ 실기.

10차(Windows): 실기 회신 — None 마감(잠금·즉시 적용·라벨) · 기기 행 버튼 축소+줄바꿈 · ★ 연결 표시 판정 통일(릴레이 ∨ LAN). ⏳ 실기.

9차(Windows): ★ 재시도 정책 통일(실패 횟수 지수 백오프 · 설정 옵션+설명) · 릴레이 **None** = LAN만 · ★ **기기별 승인**(행 버튼 · 6자리 대조) · 동기화 끔 = 전부 끔 + 잠금. ⏳ 실기.

8차(Windows): ★ **과다 트래픽 예방** — 백오프(기기별 5분·페어링 2분) · 동시 핸드셰이크 4 · 송신 합치기 · 재전송 억제 · 수신 예산 · 비콘 적응/수신 상한 · 실패 IP 냉각. 기기별 승인 버튼은 다음 단계(찬성 의견).

7차(Windows): ★ **LAN 직결**(서버 불요 — 비콘 발견 + TCP 직결 · 릴레이와 같은 세션·승인·전파 · 목록 `(LAN)`) · ★ **네트워크가 UI를 멈추지 않는다**(디코드·인코드·전송 = 워커). 실측: 한 PC 두 인스턴스 LAN 세션 ✓. ⏳ 두 PC 실기(릴레이 끊고).

6차(Windows): ★ **`--profile <이름>`** — 한 PC에서 두 인스턴스(별도 데이터·가드·제목·기기명)로 동기화 시험. **LAN 직결(서버 불요)은 미구현**(T-25/T-26) — 지금은 릴레이 경유만.

더블클릭 승격 **사용자 확정**(3차 수정 유효 — "안 되다 됨" = 에코 지연 체감). ★ **mac 자동 검사 신설**:
`cargo test -p nclip-plat mac_tests`(실 파스텔보드 왕복 3종 — 텍스트 한글 · 다중 표현 · PNG · 에코 부분집합
성질 단언) + `clip_roundtrip` mac 본편(실측 "전부 동일"). ★ 첫 실행이 **병렬 set/read SIGSEGV**를 잡음 —
상주 앱의 잠재 크래시(메인 set × 감시 read)였다 → `clip_serial()` **공용 잠금** 통일. push 판정 로그 1줄(3-OS).
**실측**: mac_tests 3/3 · clippy 0 · 20 스위트. ⏳ 관찰: "미리보기 준비 중/없음" 문자열 항목 등재 건(재현 대기).

---

## 2026-09-04 (3차 · macOS) — ★ mac 실기 회신 4건 — 쓰기 내재화 · settle · ⇄ 재전송 금지 · Carbon 단축키

5차(Windows): ★ **기호·이모지 폴백 체인**(OS별 — ✓·🎉 두부 제거 · Windows 이모지는 흑백 윤곽 · 컬러 이모지 = T-18f). mac 3차(쓰기 내재화·⇄ 재전송 금지 등) 수신 · Windows 검증 ✓.

2대 전파 실기 제보 4건 전부 근인 특정·수정: ① 더블클릭 승격 불능 = **mac 쓰기 스텁** → `NSPasteboard`
직접 게시(beep macclip + 다중 표현·뮤텍스) ② 한 복사 = 두 항목 → `watch_mac` **settle**(30ms×4 · watch_win 동일 문법)
③ 이미지 핑퐁 → ★ **수신 표식(`source_app = "⇄ 기기명"`) = 영속 플래그** — 맨 앞 항목이 ⇄면 재전송 금지
(스키마 변경 0 · 목록 우측 출처 표시 겸용 · 지문 10초 가드는 보조) ④ Ctrl+Shift+V → ★ **Carbon
`RegisterEventHotKey`**(권한 불요 · 의존 추가 0 — 선언 차용).

**실측**: clippy 0 · 테스트 20 스위트 · 재기동. ⏳ 2대 실기 재요청: 승격 · 1복사 1항목 · 핑퐁 소멸 · mac 팝업 단축키 · ⇄ 표시.

---

## 2026-09-04 (1차 · macOS) — ★ T-12e mac: 메뉴바 상주 + 연결 배지 + Dock 정책 — mac 셸 첫 가동

2차(Windows): ★ **클립보드 전파 1단** — 복사·클릭 승격(평문·PNG)이 **승인된** 연결 기기로 가고, 받는 쪽은 이력 맨 위 + 클립보드 게시(바로 Ctrl+V). 에코 지문 차단 · 파일/리치는 후속. 설정 "기기 승인" 버튼(기기당 1회). ⏳ 2대 실기.

mac 실기 "동기화가 안 된다" 진단: 러너 재기동을 소비하는 곳이 **트레이 셸뿐**인데 mac 트레이 미이식 → 구조 공백.
사용자 지시로 근본 해결: ① ★ **메뉴바 상주**(`tray.rs::mac` — beep 이식 + 최근/설정 메뉴 확장 · objc2 winit 동판)
② ★ **연결 시 아이콘 변경**(기존 녹색 점 합성 그대로 — mac 추가 코드 0) ③ ★ **`ui.dock_icon`**(끔 = Accessory —
Dock·⌘Tab 숨김·메뉴바 전용 · 기동 빌더 정책 + 즉시 반영 + 열기 `activate_front` · `dock.rs` 신설).

**실측**: clippy 3타깃 0 · 테스트 전부 통과 · **실기동 ✓** — 트레이 ok · 감시 ok · ★ 동기화 러너 자동 가동 →
릴레이 접속 ✓ · ★ **`kiros33@windows` 첫 만남 ✓**(devices.txt — 09-03 기기 목록의 mac↔Win 실전 첫 동작).
재실행 2차 ✓ — ★ 저장소 1개 복원(캡처→암호화 영속 왕복 · mac 첫 확인) · ★ kiros33@windows **재**연결(devices.txt 영속 판정).
⏳ 실기: 메뉴바 아이콘/메뉴 · 녹색 점 · Dock 토글 · Report 행 상호 표시. 후속: T-15 mac 단축키 · 정식 알림.

---

## 2026-09-03 (9~13차 · Windows) — 추천 3종 · ★ 지연 로드(기동 107ms·RSS 21MB) · ★ M2 동기화 기반 + 연결 수명 계약 + ★ 기기 목록

9차: 단일 인스턴스(T-12e4 ✅)·미리보기 리치화·붙여넣기 스택(Ditto). 10차: 속도 실측 → 병목 = 전장 적재.
11차: ★ **blob 지연 로드**(1.8s→107ms · 287→21MB) + ★ **M2 동기화 기반**(nclip-sync 신설 — beep 릴레이
스택 이식 사본·앱 격리 3종·설정 4키·셸 접속 러너·TOFU 핀·페어링 RID 등록). 서버 변경 0.
콘솔 창 제거(windows 서브시스템)·무인수=트레이·타이틀바 팝업 등 실기 수정 다수.
12차: ★ **연결 수명 계약** — Test 성공 = 자동 접속(재실행 복원) · Disconnect/정보 변경/Enable 끔 = **즉시 해제** ·
Test = 재접속(RUNNING 가드) · ★ **실행 시 자동 Test**(러너 상태 → 노트). 설정 암호 행 마감(버튼 2개 상자 위 ·
★ 생성 2단 확인(빨강·2초) · 편집 배선 Ctrl+C/X/V·우클릭(호스트 누락이었음) · 노트 위치 결함 2건 · 사용자 SVG 아이콘 3종).

13차: ★ **기기 표시 이름 + 종단 세션 + 기기 목록** — `sync.device_name` · 인사 프레임(Noise 안) · 인바운드/알려진 기기/
페어링 첫 만남 3경로 · `devices.txt` · 설정 `Report` 행("이 기기" + 만난 기기 이름·지문8·OS·상태) · 연결 중 Test 잠금.
승인(DeviceList)·전파는 다음 단.

**실측**: 20 테스트 스위트(+8) · clippy 3타깃. ⏳ 실기: ★ 2대 만남(목록에 서로 표시) · 수명 계약 · 지연 로드 회귀 · 스택/리치.

---

## 2026-09-03 (6~8차 · Windows) — 탭 두부 해소 · ★ T-18d 1단(리치 런 + 이미지로 복사)

- 탭 두부: `Font::control_advance` — 탭 = 공백 4칸 폭 · 기타 제어 = 폭 0(측정·그리기 공통 = 캐럿 일관).
- ★ **T-18d 1단**: `nclip-core::richtext` 신설(제한 HTML→줄×런 · 색/굵기/기울임 · pre 원시 개행 · 테스트 5) —
  메인·팝업 Ctrl+1 행이 원본 편집기 색 그대로 + ★ **탭 스톱 열맞춤**(4칸 격자).
  CopyQ 분석: 구문강조가 아니라 편집기가 올린 text/html을 Qt가 그릴 뿐 — 같은 재료를 자체 파서·래스터로(DR-8).
- ★ **"이미지로 복사"**(우클릭 · `render_img` 신설): 리치 런을 흰 바탕 비트맵 렌더 → PNG+CF_DIB 게시 —
  PPT/Word에 그림으로 붙는다(표시·기본 붙여넣기는 텍스트 유지).

**실측**: clippy 3타깃 · 테스트 전부 통과. ⏳ 실기: 리치 행(색·줄·탭 열) · 이미지로 복사 → PPT.
잔여(T-18d 본편): 미리보기 패널 리치화 · 배경색·표 · 다크 색 보정 · 팝업 단축키.

---

## 2026-09-03 (2~5차) — 패키지 SSOT · VTE 판정 · ★ 자동 시작 결함 · ★ 텍스트 타깃 순위 결함 → 병합

`feat/linux-clipboard-native` **main 병합(09-03)**. 사용자 실기로 잡은 결함 둘 해소:
- ★ **로그인 자동 시작 무동작** — beep 이식 가정(무인수 = 상주) ≠ clip(무인수 = 점검) → 등록 명령에 `tray` 인자 누락, **3-OS 공통**(`TRAY_ARG`).
  desktop 실행기 재현 ✓ · 로그인 실기 ⏳. 부수: 단일 인스턴스 가드 없음 → **T-12e4** 등재.
- ★ **Firefox 한글 `\uXXXX` · 터미널 `\E2\9E\9C`** — Mutter XWayland 브리지가 charset 없는 `text/plain`(GTK = ASCII 이스케이프)을
  선두에 두고, 우리는 TARGETS 순서의 첫 텍스트 타깃을 집었다 → **UTF-8 보장 순위**(`text_rank`: charset=utf-8 → UTF8_STRING → text/plain → TEXT → STRING) +
  실패 시 다음 순위. GTK3-X11 실증 ✓ · 브리지 순서는 사용자 재복사 검증 ⏳.
- 2차 [18 §9-1b](18-build-and-test.md)·[21 §1-0](21-manual-test.md) 기능별 시스템 패키지 SSOT(클립보드 = 무설치) · 3차 터미널 붙여넣기 = VTE Ctrl+V 관례(결함 아님 · **T-15c** 등재) ·
  `scripts/dev-restart.sh`. ✅ 사용자 확인: **최상위 고정 실동작**.
- ⏳ **사용자 실기 미완료 등재**: T-14i(내재화 실기 가이드 미수행) · T-15d(단축키 후 `v` 연타) · T-18g(검색 `push` 결과 없음 · 두부 글리프) · T-12e4(단일 인스턴스).

---

## 2026-09-03 (1차) — ★ T-14 본편: Linux 클립보드 내재화 — xclip 의존 소멸

`feat/linux-clipboard-native`(09-03 병합 · 롤백 태그 `rollback/pre-linux-clipboard-native`).
[29 §6](29-linux-clipboard-access.md) 설계 그대로 — `selection_x11.rs`(연결 3개: XFIXES 감시 · INCR 수신 · 서빙+INCR 송신) ·
감시 사다리 1순위 = `x11rb`(폴링·spawn 소멸) · ★ 쓰기 = **표현 전부 게시**(1단 1개 제약 해소 · 텍스트 별칭 광고) ·
에코 = 소유자 창 비교 · 도구 파이프 = 폴백 계단. 새 crate 0(x11rb `xfixes` feature만).

**실측**: 실서버 왕복(1.5MB INCR·상한 도중 집행) ✓ · ★ **xclip 전무한 PC에서 E2E ✓**(외부 게시 → 수집 →
트레이 최근·영속 seg) · `watch: ok (xwayland-x11rb)` · clippy 3타깃 · 테스트 전부 통과. ⏳ 사용자 실기 → 병합.

---

## 2026-09-02 (1·2차) — 검색 완전판 · ★ 동적 언어 · 실기 M 반영

팝업 검색 = 메인과 동일 스택(캐럿 깜밖임 · ×지우기 · 우클릭 편집 메뉴 · IME) · 최상위 고정(툴바 · 영속) ·
TextBox word-wrap(편집 시트 기본 켜짐 · Alt+Z + ★ 우상단 스위치) · 더블=단어/트리플=줄 ·
★ i18n 29키 + **동적 언어**(app.lang 부팅부터 미적용이던 결함 발견 → 즉시 반영 · 재시작 필요 = ui.font_family 하나) ·
★ 메인 ×(지우기) 후 빈 목록 잔류 수정.

**실측**: 테스트 전부 통과 · clippy 3타깃. ✅ 실기 N1·N2 통과(09-02). ★ K4 미리보기 패널 구현(3차) + 실기 P 회신 3건 수정(4차 — 휠 스냅백 · 평문 순위 `plain_of` · Object 이미지 폴백 · ⏳ 재실기 Q1~Q4). 5~15차: ★ 픽셀 스크롤·스크롤바 · ★ Ctrl+1 = CopyQ 화법(가변 행·논리 크기 64%·EMF GDI 렌더·bilinear) ·
섬네일 캐스케이드/승격 영속 · 타이틀 Clipboard Manager. ✅ **사용자 확정: "CTRL+1 보기와 스크롤 완성"**(09-02).
16~18차(팝업 완성판): 보기 모드 설정(`ui.popup_view` 기본 rich) · 크기 기억(`ui.popup_w/h`) · 타이틀바 ·
★ 핀 구획 동기화(메인과 동일 · 선택 = 최신 유지) · 휠 스냅 회귀 수정 · PPT 글상자 평문 붙여넣기 · Ctrl+2 식별 보조. ⏳ M6 i18n 잔여 건별 · K4 미리보기 패널 다음 라운드.
19차: ★ 최상위 고정 Linux — 창만 XWayland(X11) 강제(`with_x11` · 환경변수 불변) · ★ HIDDEN_KEYS 누락으로
창 상태 키 4종(최상위·미리보기·팝업 크기) 재시작 유실 발견·해소 · libxkbcommon-x11 선결 검사(미설치 = 정직 강등 + 안내).
⏳ 실기: `libxkbcommon-x11-0` 설치 후 최상위 실동작 · `wl-clipboard xclip` 설치로 감시 활성.
20차: ★ **Linux 클립보드 접근 조사·설계 완료 → [29 신설](29-linux-clipboard-access.md)** — 경쟁 9종 실증(xclip 파이프 0/9 ·
성숙 GUI 전원 직접 구현) · CopyQ 백엔드 정독(Qt 위임+방어층 · GNOME 셸 확장) · ★ EcoPaste **v1.0에서 Linux 철회** 발견(03 정정) ·
구현 설계 권장안(29 §6 — x11rb 2연결 · XFIXES · INCR 양방향 · 다중 표현). ⏳ **확정 대기 3건**(폴백 유지 · PRIMARY 범위 · 종료 시 소멸) → 답 나오면 P1 착수.

---

## 2026-09-01 (6차) — ★ 단기 개발 일괄 7건 (결정 4건 선확정)

보관 예산(기간 무제한+500MB · 휘발 토큰 제외) · 4모드 키(⇧/Ctrl/Alt+Enter + 종류별 힌트) ·
★ **한글 조합 중 검색**(beep hangul·typeahead 이식 + IME Preedit 실시간 필터) ·
S2 우클릭 메뉴·보기 3모드(Ctrl+1/2/3)·★ 평문화 편집(S4 1단) · CF_HTML 정제 1단(오프셋 재계산) ·
T-21 저장 게이트 = 구조상 충족 판정. 암호화 강화는 **보류**(사용자 확정).

**실측**: **398 테스트** · clippy 3타깃 클린. ⏳ 사용자 실기(아래 J 목록).

---

## 2026-09-01 (4·5차) — ★ 복원 5.7s→43ms · Material 아이콘 20px · 글리프 폴백 체인

- ★ **단형화 착지 발견** — AEAD 제네릭은 호출 크레이트에 컴파일된다. 원어만 올려서는 5MB/s 그대로 →
  **nclip-store를 dev opt 3** → 복원 26MB 5.74s → **43ms**. 트레이 즉시 뜩 + 첫 우클릭부터 최근(D1).
- 메인창: Material 20px 아이콘(시안 아티팩트서 사용자 선택) · hover 상태 레이어 · 툴팁(가림 수정·확대) ·
  창 위치·크기 기억(ui.win_*).
- ★ **글리프 폴백 체인**(nclip-gfx) — 시스템 기본이 항상 자동 폴백: JetBrains Mono 지정에도 한글 두부 0.
  `ui.font_family` 설정 신설(재시작 후 적용) · 트레이 우클릭 "설정" 메뉴.

**실측**: 374 테스트 · clippy 3타겟. ⏳ 사용자: I1~I5(트레이 설정 메뉴 · 폰트 지정/폴백).

---

## 2026-09-01 (2·3차) — ★ S2 메인창 1단 + 실기 후속 일곱

★ **메인창**([28](28-main-window.md) 설계 → 1단): 검색 · 세로 툴바(핀·삭제·복사·⚙) · 핀 구획 상단 ·
삭제/핀 영속 동기 · **트레이 좌클릭 = 메인창**. 후속: 트레이 최근 복원 갱신 · 목록 휠/버튼(MouseUp) ·
작업 영역 클램프 · 창 앞으로 · 목록 키 라우팅 · 빈 목록 i18n. 374 테스트 · 3타겟 클린.
⏳ 사용자 실기: 메인창 전반 + 잔여(목록 휠·버튼 · 트레이 최근 · B5·B6).

---

## 2026-09-01 (1차) — 실기 후속 셋: "기록 사라짐" = 시작 블록 · 팝업 클램프 · ★ 차단 목록 ListBox

| 보고 | 판정 · 조치 |
|---|---|
| 종료 시 기록 소실(옵션 off인데) | ★ **소실 아님** — 진단 덤프(store_dump 신설)로 전수 확인: REMOVE·wipe 0 · 14항목 생존. 실체 = debug 빌드 ChaCha20 미최적화로 복원이 수 초 블록 → dev 프로필 암호 크레이트 opt 3 |
| 우측 하단에서 팝업 잘림 | 커서가 든 모니터 안으로 전체 클램프(clamp_to_monitor) |
| 차단 페이지·제외 앱 편집성 | ★ **ListEditor 컨트롤 신설** — ListBox + ＋/－ + 행 인라인 편집 · 값 모델 `;` 불변 |

전날 잔여 통과: 휠 · 트레이 최근 ①② · 자동 시작 · hover/스플리터 · Word 설정 반영 확인.
**실측**: 374 테스트 · clippy 3타겟 클린. ⏳ 사용자 재실기(영속 1부 재검 + ListBox + 클램프).

---

## 2026-08-31 (4차) — ★ T-16 1단: 암호화 영속 — "저장소: 2개 복원"

DR-37 확정 직후 착수(`feat/store-persistence`). beep `sealed.rs` 이식 + clip 도메인 새 설계:
**append-only 이벤트 로그**(레코드마다 AEAD · 쟘린 꼬리 관용 · 열 때 압축) + **내용 주소 blob**
(키 있는 파생 id · 같은 평문 = 한 파일 · 참조 0 = 삭제) + **키 래핑 한 겹**(device.key · 불일치 = `.locked`
보관) + 이력 **id·★핀 기초**. 셸: 시작 복원 · push→add/touch/remove · `sec.clear_on_quit` wipe.

**스모크 실측**: 복사 2건 → 재시작 `저장소: 2개 복원` → 재복사 = 승격(증식 없음) → 재시작에도 2개.
디스크 평문 부재를 테스트로 박제. **368 테스트** · clippy 클린. ⏳ 사용자 실기(아래 목록).

---

## 2026-08-31 (3차) — ★ 핵심 결정 4묶음 확정 → DR-37~40 · T-16 착수 가능

T-1~T-4b 소화(전부 권장안): **DR-37**(저장 = 자체 직렬화·인덱스/blob·암호화 세그먼트) ·
**DR-38**(at-rest 기본 켜짐 · off=기기 키 유지 · ⚠️ DR-20 로컬 조항 대체) · **DR-39**(신원·페어링 D-24~29) ·
**DR-40**(Maccy 수식 키 · 검색 둘 다 · 보관 1000). T-1은 DR-28로 이미 닫혔 있었다(TODO 낡음 · 정리).
→ **다음 = T-16 영속 저장소**(beep `nbeep-store` 이식).

---

## 2026-08-31 (2차) — Windows 실기 라운드: 결함 둘 수정 + ★ "서식 유실"은 Word 설정

| 보고 | 조치 |
|---|---|
| 창·작업표시줄 아이콘이 일반 창 | `icon.rs` 공유 + 세 창에 `with_window_icon` — ✅ 통과 |
| ⇧Enter가 팝업만 재열림 | ★ 주입 Ctrl+Shift+V = **우리 자신의 단축키** + 물리 Shift 잔류 → Ctrl+V 통일 · 수식 키 중화 — ✅ 통과 |
| 팝업 붙여넣기에서 빨강 유실 | ★ **결함 아님** — 왕복 바이트 동일 실측 · Word COM 실험으로 판정: 이 PC Word "다른 프로그램에서 붙여넣기 = 서식 병합" 설정(굵게 유지·색 유실). Win+V도 동일 조건. 사용자 안내로 종결 |

통과 목록: 테마 추종 · 닫기=트레이 · 에코 승격 · `v` 유출 없음 · ⇧클릭 · 썸네일 · 트레이 재복사 승격·툴팁.
계약 재정의: "팝업 연 채 재복사"는 구조상 불가(포커스 잃으면 닫힘) → *재복사 후 재열기 = 커서 첫 줄*.

**실측**: 350 테스트 · clippy 클린. ⏳ 휠 스크롤 확인 하나 남음.

---

## 2026-08-31 (1차) — Windows 자리 최신화: ★ main이 red였다(Windows·mac test 빌드 실패)

Linux 자리 38커밋을 fast-forward → **Windows `cargo test`가 컴파일 실패**. `cargo check`(lib)는 3-OS 통과라
안 보였고, 깨지는 것은 **test cfg 빌드**뿐이다(`watch_linux` 순수부를 3-OS test에서 검증하는 구조 때문).

| # | 결함 | 조치 |
|:--:|---|---|
| ① | `wayland_probe::has_data_control()`이 linux 한정 — Windows·mac **test 빌드 E0425** | `not(linux)` 상수 거짓 짝 |
| ② | `launcher_content` dead_code(clippy `-D warnings`) — 박제 테스트 부재 | `.desktop` 계약 테스트(`tray` 인자·`StartupWMClass`·`Icon`) |

★ **CI는 이미 잡고 있었다** — run `33262111549`가 windows·macos failure인 채 방치([16 §3](16-doc-git-conventions.md) *"main은 항상 green"* 위반).
예방: 병합 전 **크로스 `clippy --all-targets` 3타깃**(링커 불요).

**실측(Windows)**: **350 테스트** · clippy 클린 · fmt 클린 · 크로스 `--all-targets` 3타깃 클린.

---

## 2026-08-30 (3차) — 실기 라운드 2: 주입 순서 · 닫기=트레이(확정) · 에코 승격 · ★ 테마 시스템 추종

| 보고 | 조치 |
|---|---|
| 첫 번만 붙음 | winit이 루프로 돌아가야 창 파괴를 flush → 주입을 **다음 바퀴**로(`PasteAfterClose`). ✅ 사용자 "텍스트·이미지 붙는다" |
| 닫기 = 종료 | ★ **사용자 확정: 창 닫아도 트레이 · Quit만 종료** → `ui.close_to_tray` 기본 켜짐으로 정정 |
| 팝업에 같은 항목 둘 | 1단 부분 게시(평문 1개)의 에코 → `History::expect_echo` = 원본 승격 |
| ★ 테마 시스템 추종 | beep `theme.rs` 이식 + `resolve_theme` — 설정 창·팝업·CSD · 포털 `SettingChanged` 실측 ✓ |

**실측**: 352 테스트 · clippy 클린. ⏳ 사용자: 팝업 중복 소멸 · 닫기→트레이 · 테마 전환 눈 확인.

---

## 2026-08-30 (2차) — 사용자 실기 셋: 포털 RemoteDesktop 주입 · ★ wl-paste 포커스 플랩 → XWayland · 톱니바퀴/두부

| 보고 | 원인 | 조치 |
|---|---|---|
| 붙여넣기 안 됨(로그는 ok) | Xwayland `-enable-ei-portal` — XTest가 앱까지 못 간다(1차 가정 **정정**) | ★ **xdg 포털 `RemoteDesktop`**(`remote_input_linux.rs`) — 첫 회 "원격 제어" 승인 → `restore_token` 영구 |
| ★ **포커스 뺏겼다 풀렸다 반복 · 타이핑 불가 · 톱니바퀴 창** | GNOME에 data-control 없음 → `wl-paste`가 **매 폴링 숨은 창으로 포커스** | `wayland_probe`(레지스트리 사실) → data-control 없으면 **XWayland `xclip`**(Mutter 양방향 동기화). `wl-paste` 스폰 0 실측 |
| 타이틀바 한글 두부 · Dock 톱니바퀴 | sctk-adwaita 자체 폰트 · 런처 `.desktop` 부재 | Linux ASCII 제목 · `install_launcher`(.desktop + 아이콘) |

**실측**: 349 테스트 · clippy 클린. ⏳ 사용자 재실기(붙여넣기 · 플랩 소멸 · 아이콘).

---

## 2026-08-30 (1차) — ★ Linux 트레이(SNI) + 전역 단축키(포털) + K-1 Linux(XTest) + 클립보드 쓰기

사용자 요청 *"1(트레이)·2(K-1) 순차 — beep 참고"*. 브랜치 `feat/linux-tray-paste`(코드 3 커밋).

| 항목 | 결과 |
|---|---|
| **트레이 T-12e Linux** | beep `sni` 이식 + **최근 항목·알림** 확장. D-Bus 실측: 워처 등록 `Id="nexa-clip"` · 메뉴 = 헤더/최근 2건/Open/Quit · `Event(101)` → **재적재 `wl-paste`=alpha one** · Quit 정상 종료 |
| **전역 단축키 T-15 Linux** | ★ **xdg 포털 `GlobalShortcuts`**(신설 `hotkey_linux.rs`) — `CreateSession` ✓ · `BindShortcuts`는 **사용자 확인 대화창** 대기(사람 몫) |
| **"열기" = 진짜 포커스** | `wlactivate` 이식 + 새 창 `with_activation_token` · app_id `nexa-clip` |
| **K-1 T-9b Linux** | x11rb `XTest` — X11: 포커스 기억/복원 · **Wayland: 팝업 닫힘 → 컴포지터가 포커스 반환 + XWayland XTest**. ★ **Xvfb 자동 왕복 ✓**(자기 창이 `Ctrl`→`V` 수신) |
| 실기가 잡은 빈 자리 | **Linux 클립보드 쓰기 미이식** → `wl-copy`/`xclip` 1단(표현 1개 · `pick_rep`) |

⏳ **사람 실기**([21 §2-5·§2-8](21-manual-test.md)): 포털 대화창 → 단축키 · 팝업 포커스 · Wayland 앱에 붙는가 · 좌클릭 열기 앞으로.

**실측**: **347 테스트** · clippy 클린(호스트 + win + mac) · 의존 +5(Linux 한정 · [10 §3](10-decision-record.md)).

---

## 2026-08-29 (4차) — Linux 남은 확인 사항 소화(X11 · Weston · 프로토콜 실측)

사용자 요청 *"리눅스에서 확인해야 할 사항 진행 — 기능 개발은 mac에서"*. 3차가 남긴 ⏳ 넷 중
**사람 없이 되는 것**을 전부 **sudo 없이** 했다(`xvfb`·`wayland-utils`·`weston` 로컬 프리픽스).

| 항목 | 결과 |
|---|---|
| **X11(`xclip`) 경로** | ✅ **XWayland 7/7 · 순수 Xvfb 7/7** + 표식 거부 — X11 세션 로그인 없이 검증하는 두 방법을 [21 §2-7](21-manual-test.md)에 |
| **다른 컴포지터** | ✅ **Weston 14.0.2** nested — 텍스트·HTML·잘라내기 정판정(헤드리스는 seat가 없어 wl-clipboard 거부) |
| ★ **프로토콜 실측** | **Mutter 50.1 · Weston 14.0.2 모두 `wlr`·`ext` data-control 없음**(`wayland-info`) — [18 §9-5](18-build-and-test.md) 표가 측정값 |
| 결함 | 빈 클립보드 `peek` 안내가 Linux에서 **거짓**(*"다른 앱이 잡고 있다"* = Windows 사정) → OS별 사실 안내 |

✅ **Nautilus 실측**(사용자 `Ctrl+C`/`Ctrl+X` — 둘 다 `Files` · 포털 전송 키 2종 발견 → 곁다리). ⏳ **남음(다른 PC)** — KWin/Sway(data-control 있는 컴포지터) · Klipper/GPaste 공존.

**실측**: 340 테스트 · clippy 클린 · Linux 실기 **Wayland 7/7 · XWayland 7/7 · Xvfb 7/7 · Weston 3/3**.

---

## 2026-08-29 (3차) — ★ Linux 실기 환경 구축 + 실기가 잡은 결함 여섯

이 자리가 Linux(Ubuntu 26.04 · GNOME/Wayland)라 1차에서 못 한 **Linux 실기**를 했다.
사용자 요청 셋(최신화·분석 / 전체 테스트 자동화·파일 포함 / 환경 구성·배포판별 문서).

- ★ **sudo 없이 환경 구축** — rustup + **`apt-get download` + `dpkg-deb -x`** 로컬 프리픽스.
  ⚠️ **`cc`가 없으면 크로스 `cargo check`도 죽는다**(빌드 스크립트가 호스트에서 링크된다) —
  [docs/18 §1](18-build-and-test.md)의 *"C 툴체인 불요"* 는 **틀렸다 · 정정함**.
- ★ **자동 실기 하네스** [`scripts/linux-watch-e2e.sh`](../scripts/linux-watch-e2e.sh) — 8유형을
  `wl-copy --type`으로 직접 주입. 사람 없이 재현된다([docs/21 §2-7](21-manual-test.md)).

| # | 결함 | 조치 |
|:--:|---|---|
| ① | `watch.rs`가 **git에서 바이너리**(raw NUL 2개 — diff·blame·병합 불가) | `\0` 이스케이프 |
| ② | ★ **빈 클립보드가 영구히 활동 주기**(500ms마다 프로세스 · DR-9 위반) | `next_idle_ticks` — 못 읽음·빈 것·같은 지문 = 전부 "변화 없음" |
| ③ | 64MB 상한이 **읽고 나서** 걸렸다 | `run_bytes` 스트리밍 — `cap+1`까지만 |
| ④ | ★ **Linux 파일 잘라내기 유실**(`x-special/gnome-copied-files` → `Object`) | 파일 표현 3종 + KDE 곁다리 · **경로 중복 제거** |
| ⑤ | `MissingTool`을 *"미구현"* 으로 안내 | `unsupported_hint` — 배포판별 설치 명령 |
| ⑥ | ★ **부분 스냅숏**(실기가 잡음) — `text/html`이 `text/plain`만 보일 때 잡혀 **같은 복사가 두 항목 + `Text` 오분류** | 백엔드 `settle` — **두 번 같게 읽힐 때까지**(120ms×4). `coalesces`는 **늘어나는 방향만** 합쳐 절반만 막혔다 |

✅ **실기 8/8** — 텍스트(한글)·HTML·RTF·PNG(256×256)·파일 1개(한글 이름)·다중 파일·
★ **잘라내기**·민감 표식. 수정 후 **케이스당 정확히 1건**.
📄 [docs/18 §9](18-build-and-test.md) 신설 — Linux 개발/실행/테스트 환경 **배포판별 차이 포함**.

**실측**: **340 테스트**(Linux) · clippy `-D warnings` 클린(호스트 + **4 크로스**) · rustfmt 클린.

---

## 2026-08-29 (2차) — mac 유형별 실기(사용자)가 결함 둘을 잡았다

사용자 훑기 9건 — 판정은 전부 정확(★ **PPT 도형 = `Object` 12표현** — GVML·SVG·PDF·TIFF ·
결함 ⑤ 수정이 mac에서도 유효). 결함 둘 수정:

| # | 결함 | 원인 · 조치 |
|:--:|---|---|
| 1 | ★ 한글 파일명이 자모로 낱낱이 | macOS 파일명 = **NFD**. 래스터라이저는 shaping이 없어 실결함 → [`compose_hangul_nfd`](../crates/nclip-core/src/capture.rs)(한글 한정 NFC · `file_names()` 표시만 · 경로는 원본 · NFC 멱등이라 3-OS 공통) |
| 2 | ★ 출처 앱이 전부 iTerm2 | `NSWorkspace.frontmostApplication`은 **런루프 없인 박제** — 제외 앱 게이트(FR-S-2) 오판 위험 → `CGWindowListCopyWindowInfo`(호출마다 창 서버 조회 · layer-0 첫 창 소유 앱 · 권한 불요) |

✅ 실기: Finder ⌘C → `출처: Finder` · `미리보기: 한글검증_v1.0.pdf`.
관찰(기록만): PPT `ole.source.0x…` 토큰이 복사마다 달라 **이력 승격 판정 저해 소지**(T-13 후속).

**실측**: **337 테스트** · clippy 클린(호스트+linux 크로스) · win-msvc check 클린.

---

## 2026-08-29 (1차) — ★ T-14e macOS 감시 + Linux 1단: 3-OS가 다 잡는다

사용자 요청("윈도우처럼 유형별 복사 테스트 · 파일 포함" + "리눅스도") — 감시 백엔드 둘 추가.
`watch`/`peek`/게이트/디바운스는 OS 중립이라 무수정으로 돈다.

- ★ **macOS**([`watch_mac`](../crates/nclip-plat/src/watch_mac.rs) · `mac-changecount-poll`) —
  `changeCount` 적응형 폴링(200ms→1s) · objc 직접 호출(DR-8) · 결함 ⑫(빈 스냅숏 미처리)
  선반영 · nspasteboard 표식 3종 fail-closed · ★ Finder **참조 URL → 경로 해석**.
  **유형별 실기 ✅**: 한글 텍스트 · RTF · PNG(치수 256×256) · **Finder ⌘C 파일**(표현 4개 ·
  파일명 미리보기) · 다중 파일.
- **Linux 1단**([`watch_linux`](../crates/nclip-plat/src/watch_linux.rs)) — `wl-paste`/`xclip`
  파이프(beep 선례 · 링크 0) + 내용 지문 폴링(500ms→2s) · `x-kde-passwordManagerHint` ·
  환경 사유(`NoDisplayServer`/**`MissingTool` 신설**) 정직 보고. ⚠️ 실기는 Linux 환경에서(⏳).
- ⚠️ 발견: AppleScript 인공 작성기는 changeCount 없이 내용을 늦게 채워 그 세대가 빈
  것으로 캐시될 수 있다(실제 앱 무관 · pb-level 폴백 배선) · `NEXA_CLIP_DIAG=1` mac 배선.

**실측**: **334 테스트** · clippy `-D warnings` 클린(호스트 + linux-gnu 크로스) ·
win-msvc check 클린. ⏳ 재점검: mac `watch` 실사용(Maccy와 병행) · Linux 실기.

---

## 2026-08-28 (10차) — Ctrl+C = 정상 종료 (오류 오인 해소)

사용자가 "자꾸 오류"로 보고한 것의 정체 = **Ctrl+C 종료를 cargo가 오류처럼 표시**
(`STATUS_CONTROL_C_EXIT` — 크래시 아님 · 재적재·붙여넣기는 정상 동작이었다).

- ★ [`nclip-plat::console`](../crates/nclip-plat/src/console.rs) — `SetConsoleCtrlHandler`로
  Ctrl+C·Ctrl+Break·콘솔 닫기·로그오프를 **셸의 정상 종료 경로**(트레이 "종료"와 동일)로
  돌린다 → 설정 flush를 거쳐 **exit 0**. cargo 오류 표시가 사라진다.
- 시작 안내에 종료 방법 명시.

---

## 2026-08-28 (9차) — 실기 피드백 4건: 팝업 다듬기 + 이미지 썸네일

아침 실기(사용자)가 트레이·설정·숨기기·단축키 팝업 **정상**을 확인하며 넷을 요청/발견:

| # | 피드백 | 조치 |
|:--:|---|---|
| 1 | ★ 단축키의 `v`가 검색창에 들어감 | 열림 직후 **150ms 문자 유예** + Ctrl 눌린 동안 문자 무시 |
| 2 | ★ 이미지 미리보기를 설정으로 | **`ui.image_preview`**(모양 · 기본 켜짐) + ★ **팝업에 실제 썸네일**(DIB=순수 변환 · PNG=격리 워커 · 비율 유지 24px) — 끄면 종전처럼 `[이미지] W×H` |
| 3 | ★ 중복 복사 시 커서만 위로 | 복사(승격 포함)가 들어오면 팝업 **선택을 맨 위로**(방금 것이 항상 첫 줄 + 선택) |
| 4 | ★ 마우스 클릭 선택 안 됨 | 팝업에 마우스 배선 — **클릭 = 선택+붙여넣기**(⇧클릭 = 평문 · Maccy 관례) · **휠 스크롤**(3행) |

**실측**: 332 테스트 · clippy `-D warnings` 클린. 설정 26항목. ⏳ 재점검: 팝업(클릭·썸네일·`v` 소멸).

---

## 2026-08-28 (8차) — T-19: 이미지 격리 디코더 (`nclip-imgdec` 이식)

beep `nbeep-imgdec`(권한 강등 격리 워커)를 크레이트째 이식 + 본체 어댑터.

- ★ **본체는 이미지 파서를 링크하지 않는다**(beep R-5) — `png`·`jpeg-decoder`는 워커에만
  (원장 기록). 워커는 입력을 다 읽은 뒤 **파싱 전에 자신을 잠근다**(Windows 완화 정책 ·
  seccomp · Seatbelt) — 파서가 뚫려도 열 수 있는 것이 없다.
- 어댑터([`nclip-plat::imgdec`](../crates/nclip-plat/src/imgdec.rs)) — 시간 상한은 부모가
  kill로 강제(3s/10s) · `NIMG` 응답을 **본체가 재검증**(오염된 자식의 크기 주장 차단).
- 셸에서도 설정 즉시 반영(게이트·상한·메뉴 개수 — 재시작 불요) 함께.
- ✅ E2E: raw 8×4 → `--encode-raw` PNG → 디코드 → **픽셀 비트 동일** ·
  ★ **lockdown 실기 확인**: `windows-mitigation(dynamic-code·image-load·win32k-lockout)`.
- 소비처(썸네일 표시)는 저장소·목록 UI(T-16·T-18 본편)에서 잇는다.

**실측**: **332 테스트** · clippy `-D warnings` 클린.

---

## 2026-08-28 (7차) — ★ S1 퀵 팝업 1단: 단축키 → 팝업 → 골라서 붙는다

**제품의 존재 이유(K-1 왕복)가 실데이터와 처음 이어졌다** — `Ctrl+Shift+V`(전역 단축키 ·
[docs/14 §3-2] 기본값) → **대상 포커스 기억** → 커서 위치 팝업(DR-24) → ↑↓/타이핑 검색 →
`Enter` **원본** / `⇧Enter` **평문**(DR-35) → 재적재 + **포커스 복원 + `Ctrl+V` 주입**.

- 전역 단축키 = 트레이 스레드 `RegisterHotKey`(WM_HOTKEY → 프록시). **충돌은 정직하게**
  알린다(등록 실패 시 안내 · 실기에서는 등록 성공 — CopyQ 비충돌).
- 팝업 = 장식 없는 최상위 창 · demo의 S1 간략 보기 화법을 실데이터로 · 포커스 잃으면 닫기
  (Maccy 관례). ⚠️ **생성 직후 `Focused(false)` 레이스** 발견 — 받아 본 적 있을 때만 닫는다.
- `paste.auto`(기본 켜짐) 꺼짐 = 재적재까지만. 평문 없는 항목의 ⇧Enter는 정직하게 거절(DR-31).
- ✅ 자동 검증: 단축키 등록 · WM_HOTKEY → 팝업 열림(창 실존 확인) → 토글 닫힘.
  ⚠️ 검색·Enter 주입은 **잠금 화면이라 주입 불가** — 사용자 실기로([21](21-manual-test.md)).

**실측**: 326 테스트 · clippy `-D warnings` 클린.

---

## 2026-08-28 (6차) — ★ 제품 루프 1차 완성: 이력 → 트레이 메뉴 → 재적재

**"복사하면 쌓이고, 트레이에서 골라 다시 클립보드로"** — 저장소(T-16) 없이 세션 한정으로
핵심 루프가 처음 이어졌다(T-13 1단 + T-18e 1단).

- ★ **`nclip-core::history`** — 같은 내용 재복사 = **승격**(횟수 +1 · 도배 방지) ·
  연속 장면은 **교체**(D-80 `coalesces` 재사용) · 상한 = `store.max_items`.
  동일성은 정렬된 (표현, 바이트) 전체 — FNV 지문으로 거르고 바이트로 확정.
- ★ **트레이 우클릭 = 최근 N개**(`ui.tray_recent_n` · 최신 위) — 클릭하면
  **표현 전부를 클립보드로 재적재**(P-2 원본 붙여넣기 · 표준/등록 포맷 왕복).
- **`nclip-plat::clipboard`** — 쓰기 어댑터. ⚠️ **실 HWND ClipGuard**(beep 08-21 힙 오염
  실측 이식: `OpenClipboard(NULL)`은 배타가 깨진다) + 프로세스 내 직렬화.
- 게이트 공용화 — `watch` 진단과 셸이 **같은 `Gate`**(민감·제외 앱·브라우저 암호):
  막힌 것은 이력에도 안 들어간다. 에코(재적재의 되돌아옴)는 승격이 곧 처리.
- ✅ 실기: 클립보드 왕복 테스트(게시→읽기 일치 · `--ignored`) · 셸 상주. 메뉴 클릭은 눈 확인(⏳).

**실측**: **326 테스트**(+이력 6 · 왕복 1) · clippy `-D warnings` 클린.

---

## 2026-08-28 (5차) — 자동 시작 + 닫을 때 트레이로 (사용자 요청 · beep 이식)

- ★ **자동 시작**(`app.autostart` · 기본 켜짐) — beep `autostart.rs` **3-OS째 이식**(이름 4곳
  치환): Windows = HKCU `Run` · mac = LaunchAgent plist · Linux = XDG `.desktop`(전부 무권한).
  설정 토글 → **즉시 OS 등록/해제** · `tray` 시작마다 **경로 재동기화**(포터블 이동 대비) ·
  ★ **앱 밖에서 지운 등록은 존중**(재등록 안 하고 설정을 끔으로 — `boot_sync` 순수 판정).
- ★ **닫을 때 트레이로**(`ui.close_to_tray` · **기본 꺼짐** = X는 종료, beep 사용자 확정 동일) —
  `tray`가 **상주 셸**로 승격: winit 한 루프에서 트레이 좌클릭/"열기" → **설정 창**,
  닫기/Esc → 설정에 따라 종료 또는 **트레이로 숨기**(재열기 가능). 시작은 트레이만(창 없음).
  감시 카운트도 폴링에서 **프록시 이벤트**로(200ms 폴링 제거).
- 설정 25항목. 단독 `settings` 명령은 종전대로(닫기 = 종료).
- ✅ E2E: 켜짐 → HKCU `Run` 등록(경로 실측) · 끔 → 해제. 창 열고 닫기는 눈 확인(⏳).

**실측**: **321 테스트**(boot_sync·plist·desktop 계약 포함) · clippy `-D warnings` 클린.

---

## 2026-08-28 (4차) — T-12e 트레이 상주 (Windows) · `nexa-clip tray`

**24시간 상주 제품의 첫 상주 모양.** beep `tray.rs`(1,006줄)에서 **공통 타입 + Windows
모듈**을 이식했다(mac은 objc2 의존 결정 필요 · Linux(zbus)와 함께 실기 환경에서 후속).

- `nexa-clip tray` — 청록 아이콘(코드로 그림 · 애셋 없음) + 우클릭 메뉴(이름/열기/종료) +
  풍선 알림 경로. ★ **감시 통합**: 잡힌 항목 수가 **툴팁에 실시간 반영**(`update()` 실증).
- ★ 이식이 **crate 규약 충돌을 드러냈다** — 같은 Win32 함수를 다른 시그니처로 재선언하면
  `clashing_extern_declarations`(우리 설정 = 오류). `watch_win`의 *"같은 선언이어야 한다"*
  경고가 실제로 터져 **겹치는 선언을 [`win32`](../crates/nclip-plat/src/win32.rs) 한 곳으로
  통합**했다(paste·watch_win·tray가 같은 선언을 쓴다).
- 트레이 창은 **메시지 전용이 아니라 보이지 않는 일반 창** — TaskbarCreated 브로드캐스트
  (explorer 재시작 시 아이콘 재등록)를 받아야 해서다(beep 분석 그대로).
- ✅ 자동 확인: 상주 + 감시 시작. ⏳ 아이콘·메뉴·툴팁 카운트는 눈 확인([21](21-manual-test.md)).

**실측**: 316 테스트 · clippy `-D warnings` 클린.

---

## 2026-08-28 (3차) — T-14c 1단: 이미지 치수·축소 (`nclip-core::img`)

이미지 항목의 *"미리보기 준비 중"* 이 **`[이미지] 1920×1080`** 이 됐다.

- ★ 새 모듈 [`nclip-core::img`](../crates/nclip-core/src/img.rs) — 전부 순수 함수:
  `png_dimensions`(서명+IHDR만) · `dib_dimensions` · `bmp_dimensions` ·
  [`dib_to_rgba`](beep `nbeep-plat/clipboard.rs` 이식 · 테스트째) · `downscale_rgba`(**박스 평균** —
  최근접은 가는 선을 건너뛰어 썸네일이 빈 화면처럼 보인다).
- ★ **경계 원칙** — 압축 스트림 디코드(PNG/JPEG)는 여기 없다. beep 선례대로
  **격리 워커**(`nclip-imgdec` · T-19)로 간다: *"본체는 이미지 파서를 절대 링크하지 않는다"*.
  여기는 고정 오프셋 머리글 + 비압축 DIB + 우리가 만든 RGBA만.
- 상한 = 변 8192 · 16.7M픽셀(beep imgdec와 동일 — 할당 폭탄 방어).
- ✅ E2E: 모의 PNG(1920×1080) → `미리보기: [이미지] 1920×1080`.

**실측**: 테스트 +9(316) · clippy `-D warnings` 클린. 남은 것: 격리 디코드·썸네일 저장(T-19·T-16).

---

## 2026-08-28 (2차) — 차단 목록을 설정에서 직접 편집 (사용자 요청)

- ★ **`sec.conceal_urls`** — 차단할 출처 URL 접두를 `;` 구분으로 **추가/삭제/수정**.
  기본값 = 코어 기본 목록(테스트가 동기화 강제) · **비우면 기본으로 복귀**.
- ★ **`sec.exclude_apps`** — 제외 앱 이름 목록(FR-S-2 표시층 첫 구현). **토글과 무관하게**
  적힌 앱의 복사는 기록 안 함 · 대소문자 무시 **완전 일치**(부분 일치는 사고) · 기본 비어 있음.
- `watch`/`peek`가 두 목록을 읽어 적용. 설정 24항목.
- ✅ E2E: 제외 앱(msedge 소유 클립보드 → 마스킹) · 커스텀 URL(넣으면 차단 · **뺀 기본 항목은 통과**).

**실측**: **314 테스트** · clippy `-D warnings` 클린. ⏳ 설정 창 편집 실기(창 조작).

---

## 2026-08-28 (1차) — DR-36 실기: Chrome ✅ · Edge는 경로가 달랐다

사용자 실기(옵션 켬): **Chrome 암호 복사 3건 전부 마스킹 ✅** · **Edge는 그대로 보임 ❌**.

원인 — 이 Edge 버전의 암호 관리자는 `edge://wallet/`이 아니라
★ **`edge://settings/autofill/passwords/details?domain=…`** 경로였다(스크린샷 주소창으로 확정).
목록에 추가하고 실기 URL 그대로 테스트 박제 + 모의 E2E 마스킹 확인.
⚠️ DR-36이 예고한 대로 **URL 목록은 늙는다** — 실기에서 만나는 대로 채우는 운영(D-75식)이 맞았다.

**실측**: 311 테스트 · clippy 클린.
✅ **재점검 통과**(사용자): Edge도 정상 차단 — **T-21b 완료(Chrome + Edge)** · DR-36 실기 종결.

---

## 2026-08-27 (11차) — T-14g 캡처 디바운스 (D-80 닫힘)

탐색기 복사 1회가 2~4개 항목으로 쌓이던 것을 **하나로**.

- ★ [`coalesces`](../crates/nclip-core/src/capture.rs)(core 순수 함수) — 같은 앱 +
  ① 표현·**바이트까지 동일**(재게시) 또는 ② **이전 ⊂ 나중**(플러시 중간 → 완본)일 때만
  나중 것으로 교체. ⚠️ **같은 표현의 다른 내용은 안 합친다** — 합치면 복사가 사라진다.
- `watch` 수신 루프가 **500ms 창** 디바운스 — 조용해지면 찍고, 안 합쳐지는 새 복사는
  순서대로 먼저 찍는다. 유휴엔 그냥 잔다(CPU 0).
- ✅ **실기 E9**: 탐색기 복사 × 2 각각 **정확히 1항목**(이전: 쌍 + 부분 스냅숏).

**실측**: 테스트 +9(coalesces 포함) · clippy `-D warnings` 클린.

---

## 2026-08-27 (10차) — DR-36: 브라우저 암호 차단 옵션 (기본 꺼짐)

사용자 확정: Edge 암호 복사가 남는 것에 대해 **차단을 옵션으로, 기본은 꺼짐**.

- ★ **`sec.conceal_browser_pw`** 신설(보안·개인정보 · Toggle · **기본 꺼짐**) — 설정 22항목.
- 판정 = [`is_password_manager_url`](../crates/nclip-core/src/capture.rs) — `Chromium internal
  source URL` 표현의 **내용**이 `edge://wallet/` 등 내장 암호 관리자 페이지인가.
  ⚠️ 웹사이트는 흉내 못 낸다(`edge://` 스킴은 내부 페이지 전용) · 목록은 늙을 수 있다(D-75식 운영).
- `watch`/`peek`가 켜짐이면 `(브라우저 암호 관리자 복사 — 기록하지 않습니다)` 마스킹.
- ✅ **모의 E2E**: 꺼짐 → 그대로 보임 · 켜짐 → 마스킹. ~~D-79~~ → **DR-36** 확정.

**실측**: **303 테스트** · clippy `-D warnings` 클린.

---

## 2026-08-27 (9차) — ★ 진짜 원인 확정: 빈 스냅숏의 `LAST_SEQ` 오염

*"diag를 켜면 되고 끄면 안 된다"*(사용자) — 통제 실험으로 상관관계 재현(끄면 1/3·1/4,
켜면 3/3) 후 **링버퍼 추적**(복사 순간엔 메모리 push만)으로 범인 확보:
`deliver seq=4774 **reps=0**`.

★ 탐색기는 비우기/채우기가 **별개 트랜잭션** — 그 틈을 읽으면 표현 0개인데 일련번호는
최종값이고, **채우기는 번호를 안 올린다**(지연 렌더링) → `LAST_SEQ` 오염 → dup 차단·
하트비트 모두 "처리됨" 오판 → 영영 유실. diag는 출력 지연만큼 읽기를 늦춰 우연히 통과.

**조치** — 내용 없는 스냅숏(`has_content` 거짓)은 실패로 돌려 `LAST_SEQ`를 안 건드림 →
재시도(200ms)가 채워진 뒤를 읽는다. ✅ **E8 검증: diag 끄고 탐색기 `^C` 4/4 포착**.

**실측**: 301 테스트 · clippy `-D warnings` 클린.
✅ **사용자 최종 확인**(08-27): *"이제 정확하게 잡히고 있어"* — **T-14b''' Windows 통과**.
Windows 감시(T-14b 계열)는 실기 기준 **안정** — 다음: macOS 감시(T-14e) · 썸네일(T-14c) · 트레이(T-12e) · 디바운스(T-14g).

---

## 2026-08-27 (8차) — ✅ 하트비트 실기 통과 (유실 구제 2건이 로그에)

사용자 실기 8건(`NEXA_CLIP_DIAG=1`) — **복사·잘라내기 전부 포착** ·
★ `하트비트 — 놓친 변화 감지` **2건**([4]·[8]) = 유실이 실재하고 안전망이 일한다.
**T-14b''' Windows ✅**. 이전 "복사 안 됨"은 하트비트 이전 바이너리로 추정.

로그가 보여 준 후속 2건 → **D-80**: ① 탐색기 **연속 재게시**로 항목 쌍(내용 중복 승격
T-13이 합침) ② **플러시 중간 스냅숏**([5] 3개 → [6] 16개) — 캡처 디바운스/합치기.

---

## 2026-08-27 (7차) — ★ 이벤트가 안 오는 일이 있다 · 하트비트 안전망

⑨ 수정 후에도 탐색기 복사가 **간헐적으로** 안 잡혔다(첫 회만 성공). 사용자가 PC를 넘겨줘
**직접 재현** — 실제 탐색기 `Ctrl+C`에서 클립보드는 바뀌었는데(`peek` 확인)
**`WM_CLIPBOARDUPDATE` 자체가 안 왔다**. 같은 절차가 다음엔 잡히기도 했다(간헐).

★ **조치** — **일련번호 하트비트**: 2초마다 `GetClipboardSequenceNumber`(클립보드를
열지 않는 호출 1회)만 비교, 다르면 그때 읽는다. 유휴 비용 무해(DR-9) · 이벤트 경로와
중복 없음. + **`NEXA_CLIP_DIAG=1`** 진단 스위치(수신/전달/중복/실패/하트비트).

✅ **검증** — 실제 탐색기 `^C` × 3 + 텍스트 왕복 6회 **전부 잡힘**. 잠금 1.5s 시나리오로
⑨ 재시도 경로도 실증. **재점검 요청**: `watch` 재시작 후 복사/잘라내기 반복(2초 안에 잡히면 정상).

**실측**: **301 테스트** · clippy `-D warnings` 클린.

---

## 2026-08-27 (6차) — ★ Edge 암호 관리자는 표식을 안 붙인다

사용자 실기: `edge://wallet/passwords` 암호 복사가 **표식 없이 평문 `Text`로** 잡혔다.
우리 결함이 아니라 Edge 동작(표식이 있으면 막는 것은 5차 모의 검증 완료) —
같은 복사가 **Win+V 기록·클라우드 클립보드에도 남는다**.

★ **함의** — FR-S-1(표식 존중)만으로는 부족 → **D-79** 신설([27 §9](27-capture-cases.md)):
① 제외 앱(FR-S-2) ② `Chromium internal source URL` 내용으로 출처(`edge://wallet` 등) 판정.
전용 관리자 표식 실기는 보유 시에만(보류).

---

## 2026-08-27 (5차) — 3차 훑기(Word·탐색기)가 결함 셋을 또 · 데모 두부

사용자가 감시 2차 목록과 창 점검 4건을 실기로 넘겨줬다.

**Word ✅**(`RichText` 2건 · `Embed Source` 유지 — 4차 방향 실기 확인) · Outlook 보류(미사용).

| # | 증상 | 조치 |
|:--:|---|---|
| ⑧ | ★ 탐색기 **잘라내기**가 `Object` — `CF_HDROP`이 열거되지 않는다(지연 렌더링) | `Shell IDList Array`(PIDL 본체)를 **파일 포맷**으로 |
| ⑨ | ★ 탐색기 **복사가 아예 안 잡힘** — 비동기 플러시가 클립보드를 쥐어 275ms 초과 → **실패를 조용히 버렸다**(업데이트는 병합돼 다시 안 옴) | ★ **타이머 재시도**(200ms × 15회 ≈ 3초) |
| ⑩ | `watch`가 **민감 표식을 무시** — `concealed`를 채우고 안 읽었다 | 내용 없이 `(민감 표식 …)` **마스킹 한 줄** |

⑧·⑩은 **모의 클립보드로 자가 검증** 완료. [19] Word·[20] 잘라내기를 회귀 박제.

**창 점검(사용자 실기)**: T-9b' 포커스 복원 재검증 ✅ · T-12c3 설정 쓰기 ✅ · T-12d5 숫자 표시 ✅ ·
T-12b2 데모 ⚠️ **두부(□)** — 의도가 아니라 **이모지가 맑은 고딕에 없어서**(폴백 없음).
KS X 1001 도형 문자로 교체(`▤▦◆¶`). ★ 제품 아이콘은 글리프가 아니라 직접 그린다(T-18b).

⏳ **재점검 요청**: 탐색기 복사/잘라내기(⑨ 타이밍) · Edge 비밀번호 복사(표식 실기) · 데모 두부 소멸([21 §1-2](21-manual-test.md)).

**실측**: **301 테스트** · clippy `-D warnings` 클린.

---

## 2026-08-27 (4차) — 실기 18건이 결함 셋을 더 잡았다 · `ClipKind::Object`

사용자가 실제 업무 자료로 `watch`를 훑었다(PPT·Excel·Edge·VS Code·Greenshot·CopyQ).

| # | 증상 | 조치 |
|:--:|---|---|
| ⑤ | ★ **PPT 도형이 `Image`** 로 분류 | ★ **`ClipKind::Object` 신설** — 그림도 글도 아닌 앱 개체 |
| ⑥ | `JFIF`·`GIF`·SVG가 **벤더로 세어짐** | 그림 포맷 목록에 추가 |
| ⑦ | ★ **표현 0개 항목**이 생김(Excel 지연 렌더링 · rdpclip 표식뿐) | `has_content` — **내용 없으면 항목이 아니다** |

★ **경계가 실제로 갈린다** — PPT 도형 `Object` · PPT 표 `RichText` · PPT 글상자 `RichText` ·
Greenshot `Image`. 같은 앱에서 온 셋을 뭉뚱그리면 **셋 다 틀린다**.

✅ **예측 적중** — 3차에서 미리 고친 Chromium 표식 건이 실기 [16](Edge 평문)으로 확인됐다.

- ★ **실기 18건을 회귀 테스트로 박제**([`tests/real_clipboard_captures.rs`](../crates/nclip-core/tests/real_clipboard_captures.rs)) — 포맷 이름 **그대로**.
- ⚠️ 반대 방향도 박았다 — Excel `Embed Source`·`Native`는 **곁다리가 아니다**(버리면 개체 붙여넣기가 깨진다).
- **`peek`** 신설 — 지금 클립보드만 한 번. `watch`와 함께 써도 된다.

**실측**: **300 테스트** · clippy `-D warnings` 클린.

---

## 2026-08-27 (3차) — ★ 제품이 처음으로 "동작"한다 (T-14b)

```
$ nexa-clip watch
클립보드 감시: ok (win32-listener)
[3] 종류: Text · 표현 6개 · 미리보기: 한글 평문 확인
```

- ★ **Windows 클립보드 감시** — 메시지 전용 창 + 전용 스레드(`GetMessageW`가 블록 → 유휴 CPU 0).
  ⚠️ 클립보드는 한 번에 한 프로세스만 연다 → **재시도** · 핸들 포맷은 `GlobalLock` 금지.
- ★ **`nexa-clip watch`** — 복사할 때마다 무엇이 잡히는지 찍는다. **저장 경로와 같은 함수**를 쓴다.
- ★ **첫 실행에서 버그 넷** — 전부 *조용히 틀리는* 종류였다:
  ① `CF_UNICODETEXT`가 **UTF-16LE**(한글이 통째로 사라졌다) ·
  ② `DataObject` 하나가 텍스트를 리치로 · ③ **`CF_OEMTEXT` 누락** ·
  ④ *"벤더면 무조건 리치"* 가 **그림까지** 리치로.
- 설계 정정: `ClipSnapshot`이 **`RawRep`**(감시는 `blob_id`를 만들 수 없다) ·
  `capture`가 `RepInfo` 제네릭 · `Captured.keep`(인덱스) · `PreviewMissing::ThumbMissing`.

| 실기(Windows) | 결과 |
|---|:--:|
| 평문 · 색 · 파일 · 이미지 분류 | ✅ 자동 확인 |
| ⏳ **Word·Excel·Chrome·PPT 훑기** | 점검 요청([21 §1-2](21-manual-test.md)) |

**실측**: **286 테스트** · clippy `-D warnings` 클린.

---

## 2026-08-27 (2차) — macOS Retina 배율 정정 · K-1 mac 통과

- ⚠️ 설정 창에서 **레이아웃은 2배인데 글자만 1배**였다(사용자 스크린샷).
  `RasterCtx`에 배율을 안 넘겼다 — beep은 `.with_scale(entry.scale)`를 부르고 있었다.
- ★ **테스트가 아니라 구조로** 막았다 — `RasterCtx::new(surface, font, **scale**)` 필수 인자.
  Windows(배율 1.0)에서는 우연히 맞아 보여 **한쪽 OS에서만 조용히 틀리는** 버그였다.
- ✅ **macOS K-1 통과**(사용자 실기) — 손쉬운 사용에 iTerm 추가 후 Sublime 붙여넣기.
  ⚠️ 권한 주체가 터미널이라 **배포본(.app) 통과를 뜻하지 않는다**(→ T-9d).

---

## 2026-08-27 (1차) — macOS 빌드 복구 · 설정 읽기 mac 확인

- ⚠️ **`nclip-plat`이 mac에서 한 번도 컴파일된 적이 없었다** — K-1 스파이크의 `appkit` 헬퍼 5개가
  `forbid(unsafe_op_in_unsafe_fn)` 아래서 `unsafe {}` 없이 FFI를 불렀다(E0133 × 13). 본문을 감싸 복구.
  ★ OS 분기 코드는 **그 OS에서 빌드되기 전까지 "됨"이 아니다.**
- **T-12c 설정 읽기 macOS ✅** — 기본값 `Compact·system·1000·8` / 저장본 `Rich·dark·2500·15` 반영.
  `nexa-clip settings` 창 뜸(Apple SD Gothic Neo · 21개). 창 조작이 필요한 항목은 ⏳.

**실측**: **235 테스트** · clippy `-D warnings` 클린 — **mac에서**.

---

## 2026-08-26 (14차) — ★ 캡처 파이프라인 (T-14a)

[27](27-capture-cases.md)의 규칙이 코드가 됐다 — `nclip-core::capture`.
★ **OS 호출·디코딩·파일 접근이 없는 순수 함수**라 실제 클립보드 없이 전부 테스트된다.

| 하는 일 | |
|---|---|
| `classify` | 표현 이름들 → 종류. ★ **순서가 전부**(파일 → 벤더 → HTML/RTF → 비트맵 → 텍스트) |
| `primary_index` · `thumbnail_source` | 사다리 꼭대기 · 미리보기 원본(PNG > DIBV5 > DIB) |
| `select_reps` | 용량 상한 — **필수는 안 버린다** · 버린 양을 알린다 |
| `capture` | 위를 묶어 `Captured`(종류 · 표현 · `Preview` · 버린 바이트) |

- ★ **벤더 포맷을 목록으로 알아보지 않는다** — *"아는 표준이 아니면 벤더"*.
  앱 이름 표는 영원히 늙는다. **모르는 포맷을 넣은 앱이 그걸 읽을 줄 아는 앱**이다.
- ⚠️ 그 규칙의 함정은 **곁다리**였다 — `CF_LOCALE` 하나로 맨 텍스트가 리치가 된다.
  `is_metadata_format`으로 걸러내고 테스트로 박았다.
- `ClipItem.preview`가 `String` → **`Preview`**(Text/Rich/Thumb/Files/**None(사유)**).
  ★ JPEG는 `미리보기 없음`이 아니라 **`JPEG`** 라고 적는다 — 못 그리는 것과 깨진 것을 구분한다.
- `primary`를 필드가 아니라 **파생값**으로 — `select_reps`가 표현을 버리면 인덱스가 밀린다.
- 문서의 네 케이스가 그대로 테스트 이름이 됐다(`case1_ppt_shapes` …).

**실측**: **266 테스트** · clippy `-D warnings` 클린.

---

## 2026-08-26 (13차) — 개수 설정을 숫자로

> *"Maximum items가 최대 보관 클립보드 수라면 숫자로 직접 지정하도록 숫자로 표현해줘. 200, 1000 등등"*

- ★ **`SettingKind::Number`** 신설 — 라벨을 번역하지 않는다. **후보 문자열이 곧 화면 값**이다.
- `store.max_items` = `200·500·1000·5000·10000` + 직접 입력(**10~100000**) · 기본 **1000**
- `ui.tray_recent_n` = `5·8·10·15·20` + 직접 입력(**3~20**) · 기본 **8**
  (같은 화면에서 하나만 숫자면 읽는 사람이 두 번 생각한다 — 함께 바꿨다)
- ⚠️ 범위를 벗어나면 **경고 + 직전 값으로 원복**(기존 검증 배선 그대로).
- 글꼴 크기는 **안 바꿨다** — 거기선 *작게/보통/크게* 가 사용자가 원하는 표현이다.

- ⚠️ **점검 화면이 거짓말을 하고 있었다** — `default view`가 `ViewMode::default()`를 찍어
  사용자가 뭘 바꾸든 영원히 `Compact`였다. **저장본을 읽도록** 고쳤다(영속을 터미널에서 검증 가능).

**실기 확인**(빌드 후 실제 실행)

```
settings        : ...\target\debug\data\settings.cfg (저장본 사용)
default view    : Rich (rich)
theme           : dark
max items       : 2500        ← 후보에 없는 직접 입력값이 살아 있다
tray recent     : 15
```

| 항목 | Windows | macOS |
|---|:--:|:--:|
| 설정 **읽기**(저장본 반영) | ✅ **자동 확인** | ✅ **자동 확인**(15차) |
| 설정 **쓰기**(창에서 값 변경) | ⏳ **점검 요청**(창 조작 필요) | ⏳ 점검 요청 |
| 개수 설정 숫자 표시 | ⏳ 점검 요청 | ⏳ 점검 요청 |

**실측**: **235 테스트** · clippy `-D warnings` 클린.

---

## 2026-08-26 (12차) — 설정이 저장된다 · hover가 서서히 밝아진다 · 붙여넣기 모드 4개

```
cargo run -p nexa-clip -- settings
설정 파일: …\data\settings.cfg      ← ★ 값을 바꾸고 닫았다 열면 그대로 있다
```

- ★ **설정 영속**(T-12c2) — `nexa-conf`를 **이름 그대로** 가져왔다([DR-32](10-decision-record.md)).
  변경은 플래그만 · 쓰기는 미룬다(조용해진 뒤 1s · 늦어도 10s) · **종료 직전 flush** · **모르는 키 보존**.
- ★ **hover 페이드**(사용자 요청 · [DR-34](10-decision-record.md)) — 1000ms 인 / 220ms 아웃.
  확인해 보니 **설정 화면에 hover가 아예 없었다**. `Fade`·`HoverFade`·`hover_alpha` 공용 부품으로 만들고
  트리 행·버튼·콤보에 적용. 스플리터도 같은 부품으로.
- ★ **[27 케이스별 캡처·표시](27-capture-cases.md)** — PPT 도형·색 텍스트·이미지·파일.
  ⚠️ **PPT 도형에도 `CF_DIB`가 있다** → 종류 판정 순서가 전부. ★ **미리보기는 Office가 준 비트맵을 쓴다**.
- ★ **붙여넣기 모드 4개**([DR-35](10-decision-record.md) · 사용자 확정) — 원본 / 평문 / **객체로** / **경로만**.
  설정이 아니라 **단축키**다. ★ 넷 다 *"고르는 게 아니라 빼는"* 같은 기계.
  `PasteAs::applicable(kind)`가 힌트 줄·메뉴·키의 **단일 원천**.
- ★ **[26 §4-4](26-file-content-sharing.md)** — 원격 파일 상한은 **제안할 때** 검사(전송 중이 아니라).
  **실패할 약속을 하지 않는다**.

**실측**: **226 테스트** · clippy `-D warnings` 클린.

---

## 2026-08-26 (11차) — 디자인 토큰 · 스플리터 글로우 · 빌드/테스트 문서

- ★ **`nclip-ctl::tokens`** — 간격 4그리드 · 타입 스케일 · **상태 레이어**(색을 새로 만들지 않고 알파로 덮는다) · 엘리베이션 2겹 · 모션. **팝업 120ms 상한을 컴파일 타임 assert로** 못 박았다.
- ★ **스플리터 글로우** — 1000ms 페이드인 / 220ms 페이드아웃. 2차 요청으로 **세로 균일**하게 정정(색만 보간, 핸들 제거) → [25 §3-7](25-design-system.md) M-1~M-3.
- ★ **[18 빌드·테스트](18-build-and-test.md)** 신설 — 매번 돌리는 네 줄 · **테스트가 왜 있는가** · 교차 검사 · CI · 흔한 실패.
- ⚠️ **K-1 결과 정정** — 사용자 붙여넣기 성공은 **주입까지만** 증명한다. `[3] 포커스 탈취: 실패` = **복원 경로 미실행**. 임시 최상위 창 탈취를 추가하고 [21](21-manual-test.md)을 T-9b/T-9b'로 분리.

| 항목 | Windows | macOS |
|---|:--:|:--:|
| K-1 **키 주입** | ✅ 실사용 통과 | ⏳ 점검 요청 |
| K-1 **포커스 복원** | ⚠️ **미검증**(재확인 필요) | ⏳ 점검 요청 |
| 설정 창(+스플리터 글로우) | ⏳ 점검 요청 | ⏳ 점검 요청 |
| 렌더 데모(+알파) | ⏳ 점검 요청 | ⏳ 점검 요청 |

**실측**: **195 테스트** · clippy `-D warnings` 클린.

---

## 2026-08-26 (10차) — ★ 설정 창이 실제로 뜬다 (+스플리터)

```
cargo run -p nexa-clip -- settings
폰트: 맑은 고딕 · 설정 항목 21개
```

**이식한 프레임워크 2,000줄이 실제로 돈다.** 창·입력 배선만 했고 화면 코드는 이식본 그대로다.
★ 스플리터는 **드래그 로직이 이미 있었고** hover 하이라이트 + OS 커서 번역만 없었다.

| 항목 | Windows | macOS |
|---|:--:|:--:|
| **설정 창(+스플리터)** | ⏳ 점검 요청 | ⏳ 점검 요청 |
| 렌더 데모(+알파) | ⏳ 점검 요청 | ⏳ 점검 요청 |
| K-1 포커스/주입 | ✅ | ⏳ 점검 요청 |

**실측**: 186 테스트 · clippy `-D warnings` 클린.

---

## 2026-08-26 (9차) — 실패 통보 정책 · 진단 로그

- **DR-31** — 실패는 **모달이 아니라 상태 전이 + 로그**. ★ 상태를 **미리** 갱신해 *붙여넣기를 시도하기 전에* 목록이 먼저 바뀐다.
- ★ **"불가"가 "아무것도 안 줌"이 되지 않게** 했다 — 파일로 못 주면 **경로 텍스트**를 준다(적응형 폴백 재사용).
- `nclip-core::diag` 구현 — ★ **`cause`+`action` 쌍** · 버려진 줄 수 카운트 · **항목 내용 미기록**(비밀번호가 지나가는 통로다).

**실측**: **186 테스트** · clippy `-D warnings` 클린.

---

## 2026-08-26 (8차) — 공유 정책 정밀화 · 파일 내용 공유 설계

- **DR-29** — 범위와 승인을 분리. ★ **신뢰는 도달 허가일 뿐 수신 동의가 아니다** → 신뢰해도 기본 수동 승인, 자동 승인은 **사람 단위**. **재전파는 수신측 결정**(보내는 쪽이 정하면 A가 B의 기기 구성을 좌우한다).
- **DR-30** 📐 — 파일 내용 공유 **설계만**. 붙여넣는 순간 원본에서 **지연 수신**. ★ `nexa-dir2` X-42가 **받는 쪽**을 이미 구현해 **함정 4개가 이미 알려져 있다**(`lindex`·packed 구조체·워커화·이름 위장).
- ⚠️ 급소 = **원본 오프라인이면 붙여넣기가 조용히 실패**한다 → 목록 배지 + 사전 캐시 + 우리 토스트.

---

## 2026-08-26 (7차) — 설정 이식 · 알파 · 디자인 시스템

**한 줄**: ★ **재사용 예측이 그대로 맞았다** — 설정 화면 프레임워크 2,000줄을 **화면 코드 무수정**으로 이식하고 `registry()`만 갈아끼웠다.

| 실측 | 값 |
|---|---|
| 이식된 프레임워크 | **2,000줄**(beep `settings.rs`) |
| 우리 레지스트리 | **21항목**(구현된 기능만 — DR-26) |
| 테스트 | **181** · clippy `-D warnings` 클린 |

**사용자 확정 5건**: DR-24(커서 팝업+평문 붙여넣기 **필수**) · DR-25(알파 L1) · **DR-26**(점증 개발·저빈도 배제) · **DR-27**(Material+macOS) · **DR-28**(내 기기는 승인 없이 즉시 반영 → **D-20 닫힘**)

**★ CopyQ 연구로 내 판단 3건이 뒤집혔다**([24 §4-1](24-reference-settings-study.md)) — 창 투명(포커스별 분리) · 트레이 이미지 미리보기 · 활성화 후 동작 4분해.

**beep 반영 완료**(승인) — `docs/44` + `rid_for` 주석. ★ **서버 재배포 불필요**(서버는 RID를 계산하지 않는다).

---

## 2026-08-26 (6차) — 앱 격리 · beep 전달 원장

- **DR-23** — 릴레이 탐색은 **같은 앱끼리만**. RID 도메인 분리(`nclip-rid-v1`) + Noise prologue(`nexa-clip/1`). ★ **판정 로직이 아니라 구조**라 잊거나 우회할 수 없고 **서버 변경 0**.
- 🔴 **[22 beep 전달 원장](22-upstream-beep-liaison.md)** 신설 — 서버·와이어 변경은 beep의 결정 영역이다. **모든 변경에서 3줄 체크리스트**(CLAUDE.md·메모리 등록).

🔴 **사용자 확인 대기** — beep에 전달할 3건: **I-1**(도메인 분리 규약 · 가장 시급) · I-4(glare 타이브레이크) · I-5(relay 결합 방식). beep 저장소 수정은 승인이 필요합니다.

---

## 2026-08-26 (5차) — 창·렌더 데모 · 클립보드 보내기

**한 줄**: ★ **화면이 실제로 그려진다.** 설계 문서의 S1 레이아웃이 픽셀로 나왔다.

```
cargo run -p nexa-clip -- demo    # 1/2/3 보기 · T 테마 · Esc 종료
폰트: 맑은 고딕
```

| 항목 | Windows | macOS |
|---|:--:|:--:|
| K-1 포커스 복원 + 키 주입 | ✅ | ⏳ 점검 요청 |
| **창·렌더 데모** | ⏳ **점검 요청**(실행 확인 · 눈 확인 필요) | ⏳ 점검 요청 |

- 경로: winit → softbuffer → `nclip_gfx::Surface` → `RasterCtx`. 색이 `0x00RRGGBB`로 그대로 맞는다.
- ★ **일반 보기만 행 높이 가변** — 가변 높이 가상화가 필요한 이유가 눈으로 보인다.
- 외부 의존 3개 추가(`memmap2`·`winit`·`softbuffer`) — DR-8 예외이므로 **각각 근거를 원장에** 적었다.
- **DR-22** 클립보드 보내기 확정 — 제안 → 승인 → 등록 · **단일 요청 = 단일 승인** · 수신자 신뢰 목록이 관문.

**실측**: 173 테스트 · clippy `-D warnings` 클린.

---

## 2026-08-26 (4차) — K-1 스파이크 · OS별 점검 관리

**한 줄**: 제품의 존재 이유가 걸린 **포커스 왕복을 창보다 먼저** 검증했다.

| 항목 | Windows | macOS |
|---|:--:|:--:|
| **K-1** 포커스 복원 + 키 주입 | ✅ `paste inject : ok` | ⏳ **점검 요청**(코드는 있음) |

- `nexa-clip spike-paste` — 창 없이 왕복 전체를 검증하는 스파이크. 절차는 [21 실기 점검표](21-manual-test.md).
- ★ **`PasteCapability` 3갈래** — `Full` / **`NeedsPermission`**(권한만 켜면 됨) / `ClipboardOnly`. *"안 됨"* 과 *"켜면 됨"* 을 구분한다.
- ⚠️ **macOS가 미검증 1순위** — objc 런타임을 직접 호출한 코드가 실기에서 처음 돈다.

**사용자 확정 3건**: **DR-19**(동기화 = 핵심 기능 · FR-Y P2→P1) · **DR-20**(보안 투자 = 네트워크 ≫ 로컬 · **D-9 닫힘**) · **DR-21**(i18n 영한중일 4개).

**실측**: 167 테스트 · clippy `-D warnings` 클린 · fmt 클린.

---

## 2026-08-26 (3차) — `nclip-*` 명칭 통일(포크) · 라이브러리화 지침

**한 줄**: 가져온 코드를 **우리 이름으로 흡수**했다(DR-17). 기능은 그대로, **162 테스트 그대로 통과**.

- ⛔ **DR-15 폐기** — vendor 원본명 유지는 *"U-1을 지키려고 이름 일관성을 내준"* 뒤집힌 판단이었다.
- ✅ **DR-17** — `nclip-gfx`·`nclip-ctl`로 포크 흡수. `crates/vendor/` 층위 · `VENDOR.lock` · `check-vendor.py` · CI U-1 게이트 · gitattributes 규칙 **함께 폐지**.
- ✅ **DR-18** — ★ **다음 유사 프로젝트는 공통을 먼저 라이브러리로 분리한 뒤 시작한다**(사용자 지침).

⚠️ **대가**: upstream 분기 — beep 개선을 자동으로 못 받는다. 근본 해법이 DR-18이다.

---

## 2026-08-26 (2차) — ★ 코드 착수 · 아이콘

**한 줄**: 설계 단계를 끝내고 **코드가 돌기 시작했다**. 슬라이스 1~2단계 완료.

| 실측 | 값 |
|---|---|
| 워크스페이스 | **8 크레이트**(vendor 2 + 우리 6) |
| 테스트 | ★ **162 통과**(vendor 136 + 우리 26) |
| clippy `-D warnings` | 클린 |
| `cargo fmt --check` | 클린 |
| 외부 의존 | `ab_glyph` 계열 4개(vendor가 이미 쓰던 것 · 퍼미시브) |

**핵심 결정 2건이 착수하며 확정됐다**

- **DR-15** — ★ **vendor는 원본 크레이트 이름을 유지한다**(`nbeep-gfx`·`nbeep-ctl`). 이름을 바꾸면 vendor 내부 `use`를 고쳐야 해 **U-1이 성립하지 않는다**. 워크스페이스가 경로만 잡아 주면 **한 글자도 안 고치고** 컴파일된다.
- **DR-16** — i18n을 `nclip-core`에 beep와 **동형으로** 배치(`Lang`/`Msg`/`tr`/`current_lang`) → 이식 코드는 `use` 경로만 바뀐다.

**U-1을 문서에서 검증으로 옮겼다** — `crates/vendor/VENDOR.lock`(sha256 32개 + 출처 리비전) + `tools/check-vendor.py` + CI 게이트. 규칙을 문서에만 두면 언젠가 깨진다.

**아이콘** — 계열 골격(풀블리드 라운드 스퀘어·그라디언트·흰 전경·accent 모티프)은 유지하고 **클립보드 + 히스토리 스택**으로 특징을 냈다. 색은 **청록**(beep 파랑 / dir2 초록과 구분).

**다음** — ★ **T-9b(K-1 스파이크: 포커스 복원 + 키 주입)** 와 **T-12d(설정 화면 이식)**. 전자는 제품의 존재 이유가 걸려 있고, 후자는 3단계에서 "설정이 열리는 앱"이 된다.

---

## 2026-08-26 (1차) — 레이아웃 재확정 · 참조 제품 해부 · **구현 설계서**

**한 줄**: 사용자 제공 실물(Maccy·CopyQ)로 설계를 검증·정정하고, **코드 직전에 읽을 한 장**([20 구현 설계서](20-implementation-spec.md))을 만들었다.

- ✅ [20 구현 설계서](20-implementation-spec.md) — ★ **각 기능의 구현 방법**(OS별 API·알고리즘·재사용 표기) · 크레이트 배치 · **수직 슬라이스 11단계** · 기능별 검증
- ✅ [17 참조 제품 UI 해부](17-reference-ui-teardown.md) — Maccy 팝업 · CopyQ 메인창/트레이
- ✅ [14 설정 레지스트리](14-settings-registry.md) — Maccy 설정 전수 → 우리 `registry()` 명세(카테고리 11)
- ✅ **DR-13**(화면 캡처 범위 밖) · **DR-14**(세로 밀도 우선 레이아웃) 확정
- ✅ 확정/대기 결정 번호 계열 분리 — **DR-n**(확정) / **DP-n**(권장 대기)

**정정 3건**

| 무엇 | 초판 | 정정 |
|---|---|---|
| ★ **번호 단축키** | `1`~`9` 맨숫자 | **`Ctrl/⌘+1`~`9`** — 검색 필드가 포커스라 맨숫자는 **동작하지 않는다** |
| ★ **Maccy 파일 캡처** | *"없음"* | ★ **있다**(Storage 탭 `Save: Files`) — 실제 우위는 **원본 포맷 보존** |
| **메인창 툴바** | 상단 가로 | ★ **좌측 세로**(DR-14) — 크롬 4줄 → 1~2줄, 항목 2~3개 더 |

**현재 결정 현황**: 확정 **DR 14건** · 권장 대기 **DP 4건** · 열린 결정 **46건**

---

## 2026-08-25 (3차) — beep UI 재사용 계획 확정

**한 줄**: 사용자 방침(*"beep의 골격과 설정화면을 되도록 그대로 써서 빠르게"*)을 **실코드로 검증**했다 — ★ **재사용 가능 ≈ 21,600 LOC**.

| 실측 근거 | 내용 |
|---|---|
| `nbeep-ctl/Cargo.toml` | ★ **의존이 `nbeep-gfx` 하나뿐** — *"앱 도메인 의존 금지가 이 크레이트의 존재 이유"* 라고 주석에 명시. **11,214 LOC 무수정 이식 가능** |
| `settings.rs` 헤더 | ★ **`Entry` 레지스트리 단일 원천** — 렌더·검색이 같은 원천을 읽는다. **`registry()`만 교체하면 3,510 LOC가 그대로 산다** |
| `controls/pulldown.rs:56` · `toolbar.rs:129` · `tree.rs:502` | ★ **`MenuBar`·`Toolbar`·`TreeGrid`가 이미 있다** → [DR-12](10-decision-record.md) 메인창이 기존 컨트롤로 조립된다 |
| `nbeep-plat/clipboard.rs`(550) · `tray.rs`(1,076) | 클립보드 어댑터·3-OS 트레이 이식 대상 |

**바뀐 판단**: `nexa-dir2` `grid`/`columns` 이식이 **불필요**해졌다(beep `TreeGrid`가 덮는다) → D-36.

**새 규율(U-1)**: ★ **복사한 파일은 고치지 않는다.** 확장은 우리 크레이트에서만 — *"복사해 놓고 조금씩 고치기"* 가 가장 나쁜 결말이라 **파일 단위로 경계를 강제**한다.

**착수 순서가 바뀌었다** — UI를 먼저 세워 눈에 보이게 하고 `plat`을 나중에: 복사 → i18n → ★ **설정 화면**(3단계에서 이미 "설정이 열리는 앱") → 트레이 → 도메인 → **클립보드 감시**(최대 난관) → 메인창 → 퀵 팝업 → **전역 단축키·키 주입**.

---

## 2026-08-25 (2차) — 비전·로드맵 + Rich Text·화면 구성 확정

**한 줄**: **무엇을 만드는가**(FR)에 더해 **왜 좋아야 하는가**(편의성 8)와 **어디까지 언제**(기능별 목표 매트릭스)가 붙었다. 사용자 확정 3건으로 DR이 12개가 됐다.

- ✅ [00 비전](00-vision.md) — ★ **핵심 편의성 8**(전부 측정 가능) · 2026 흐름 11건과 우리 입장 · 성공 판정("Maccy·CopyQ를 지우는가")
- ✅ [02 로드맵](02-roadmap.md) — ★ **기능별 진행 목표 매트릭스**(10영역 × M1~M4) · 단계별 수용 기준 · 의존 순서 · 리스크 K-1~6
- ✅ [12 클립보드 포맷](12-clipboard-formats.md) — **Word/PPT Rich Text + 평문 붙여넣기**. FR-C-5·C-6 **P0 승격**, FR-P-9~12 신설
- ✅ [04](04-feature-scope-and-screens.md) 화면 재설계 — 트레이 최근 8개 · 메인창(메뉴바+툴바+검색바+목록) · **보기 3모드**
- ✅ **DR-11**(Rich Text) · **DR-12**(화면 구성) 확정 추가 → DR 12건 · 열린 결정 **34건**

**이번에 바뀐 판단 2건**

| 항목 | 이전 | 지금 |
|---|---|---|
| **OCR(D-7)** | 범위 밖 | 🔴 **채택 쪽으로 기움** — PowerToys가 **로컬 OCR**로 한다 = 외부 전송 없음 = 로컬 전용 원칙과 충돌 안 함 |
| **Rich Text 범위** | HTML/RTF 보존(P1) | ★ **원본 포맷 이름째 보존(P0)** — 안 하면 PPT 도형이 그림으로 떨어진다 |

**새로 생긴 리스크**: K-3(Office 원본 포맷이 크고 버전마다 다름) · V-4(리치텍스트 렌더러가 공격면이 될 수 있음 → 제한 렌더러 FR-U-16)

---

## 2026-08-25 (1차) — 설계·조사 완료 · **코드 미착수**

**한 줄**: 경쟁 조사부터 신원·페어링 설계까지 **지식 문서 7건**을 세웠고, 이제 **병목은 코드가 아니라 결정**이다.

### 지금 걸려 있는 것

★ **열린 결정 29건 중 11건이 "권장안 제출 · 사용자 확정만 남음"** 상태다([10 §2](10-decision-record.md#2-열린-결정-d--색인)).
그중 **넷이 나머지를 좌우한다**:

| # | 결정 | 권장 | 왜 먼저인가 |
|:--:|---|---|---|
| **D-20** | 자동 덮어쓰기 기본값 | ①기록만 기본 + ②·③ 설정 | 사용자 요구는 ②에 가까운데 **상대 PC 작업 파괴 위험**이 실재. W-1(원본 보존)+W-3(되돌리기)를 붙이면 ②도 안전 |
| **D-9** | 디스크 at-rest 암호화 | **기본 켜짐** | 평문이면 **현재 쓰는 CopyQ보다 후퇴**하고 차별점 ②가 사라진다 |
| **D-1** | 저장 구조 | **자체 파일 직렬화** | 크레이트 구조·검색 방식이 여기서 갈린다 |
| **D-24** | 랑데부 파생 재료 | **핸들 + 패스프레이즈** | 신원·페어링 UX 전체가 여기에 달림 |

### 완료 (08-25)

- ✅ 라이선스 구성 — `nexa-beep`와 동일(PolyForm NC 1.0.0 + 한글본 + `.gitattributes`). 프로젝트명·URL 4곳만 치환
- ✅ [03 경쟁 조사](03-competitive-landscape.md) — OS별 24종 + 크로스플랫폼 6종. **사실 2건 정정**(CopyQ 암호화 존재 · Maccy 2.x 이미지 지원)
- ✅ [04 기능·화면](04-feature-scope-and-screens.md) — FR 8분류 · 화면 S1~S8 · 컨트롤 매핑 · 크레이트 초안
- ✅ [05 다중 기기](05-multi-device-sharing.md) · [07 랑데부](07-device-rendezvous.md) · [08 자동 전파](08-clipboard-propagation.md) · [09 신원·페어링](09-identity-and-pairing.md)
- ✅ [06 저장 설계](06-storage-design.md) — D-1 답(파일 직렬화 + 3규칙)
- ✅ 문서 골격 — CLAUDE.md · README · STATUS/DEVLOG/journal/MILESTONES/TODO/BRANCHES · [10 DR](10-decision-record.md) · [16 규약](16-doc-git-conventions.md)

### 이번에 확인된 사실 (재조사 금지 — 실코드 근거)

| 사실 | 근거 |
|---|---|
| ★ `nexa-beepd`의 RID 맵이 **`HashMap<Rid, ConnId>` = 1 RID 1 연결** → **공유 URID 안이 깨진다** | `crates/nexa-beepd/src/lib.rs:127,459` |
| ★ 릴레이는 **"버퍼가 아니라 파이프"** — 양쪽 동시 접속일 때만 흐른다 → **오프라인 큐 없음** | `crates/nexa-beepd/src/lib.rs:12` |
| `nbeep-relay` 1,769 LOC · `nexa-beepd` 951 LOC — **릴레이 MVP 구현 완료** | 실측 `wc -l` |
| beep roster(`Announce`/`PeerUp`)는 **PeerId 공개키 원본을 노출** → 다중 기기용으로 쓰면 안 됨 | `crates/nbeep-relay/src/lib.rs` |
| beep에서 **컨텐츠 서버(모드 ②)·다중 기기(ADR-0007) 모두 미구현** | `docs/32`(Proposed) · `docs/20`(v2) |

### 다음

1. 위 4건 결정 확정 → [10 §1](10-decision-record.md#1-확정-결정-dr) DR 표로 이동
2. ADR 승격(D-1 · D-24 · D-20)
3. 요구사항 문서 + 스택 ADR(예산 수치)
4. 코드 착수 — 워크스페이스 + `nclip-core` + `nclip-plat` 수직 슬라이스
