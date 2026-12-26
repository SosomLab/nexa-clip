# DEVLOG — 날짜별 요약

> 시간 역순. 항목당 1~2줄. **상세는 [journal](journal/)**, 여기는 요약 + 링크.

## 2026-12-27 (1차 · mac) — v0.2.17 실기 1차(맥에서 RDP 두 대): 사용자 "큰 문제없이 맥/윈도우에서 복사/붙여넣기 진행했어" · 맥 설치본 0.2.17 · 새 크래시 없음 · 맥 로그 꺼짐·Windows 판·동작별 결과 미확인 → P2-33 · P2-34 안 닫음 · T-111 🔶 유지 · [journal](journal/2026-12-27.md)

## 2026-12-26 (2차 · mac) — 맥에서 T-111 이어받음: 감시가 답 없는 주인 앱을 잠금 밖에서 기다림 `79df2d8` · 파스텔보드 읽기 직렬화 `d5877c3` · 붙들린 동안의 복사는 별도 프로세스가 읽음 `2f172cc`~`0340a5b` · 3-OS 공통 = 섬네일을 화면 스레드 밖에서 · 큰 그림 저장 멈춤 줄임 `64a848c`(24MB TIFF 434 → 203ms · 맥)(개발) · 검증에서 결함을 찾아 여러 번 고침 → 488/0/3 · check-3os ✓ · mac-clip 11/0 · sync 11/0 · popup 8/0 · settings 9/0 · 25분 소크 글 유실 0/569 → main 병합 `ef4fe36`(사용자 지시) · ci `51876248127` ✓ 3 OS(macOS 488/0/3) → ★ **v0.2.17 배포됨**(태그 `v0.2.17` = `c551dd0` · release `51877063520` 12/12 ✓(macos-x64 패키지 잡만 러너 미배정 뒤 2번째 시도) · 자산 15 · brew `03f7d60` ✓ · pkg.sosomlab.com APT·RPM ✓ · choco·winget skip · 12-25 3~7차와 12-26 1차 포함) · 실제 RDP 효과 · Windows/Linux 실행은 미확인(P2-34) · [journal 12-26](journal/2026-12-26.md) 2차

## 2026-12-26 (1차 · windows · LAPTOP-V3NOGHF6) — 사용자 신고 "맥에서 두 Windows에 RDP · 스크린샷을 클립보드에 넣자 30초 멈춤" → 원격 데스크톱 클립보드의 그림을 덜 읽고 되돌려 보내지 않음 `af89532`·`831a7aa`·`20989e1`·`c78ba53`(개발) · 검증에서 결함을 찾아 세 번 고침(그림 유실 · 맥 오판 · Excel 비트맵) → 476/0/3 · check-3os ✓ · e2e 3종 ✓ · 격리 측정 ✓ → main 병합 `1fa1b31` · ci `51814037677` ✓ 3 OS(macOS 478/0/5 · 1차) · 미배포(v0.2.17 후보) · 실제 RDP 효과 미확인(P2-33) · 새 T-112 · [journal 12-26](journal/2026-12-26.md)

## 2026-12-25 (7차 · windows · LAPTOP-V3NOGHF6) — 남은 UI 스레드 클립보드 쓰기를 워커로 `4f56a70`(T-107 · 순차 붙여넣기만 남음) · 응답 없는 창에는 주입 안 함 · 압축 동기화(T-105) · 격리 문구(T-108) `3e605dd`(개발) → 471/0/3 · check-3os ✓ · e2e 3종 ✓ · 바뀐 붙여넣기 경로는 자동 시험 밖(실기 P2-32 ⑩~⑬) · 코드 판독 의견 2건(파일 알림 · 사전 캐시 게시) → `58a539f` 수정 · 재검증 같은 결과 · main 병합 `03fc9ac` · ci `51802489501` ✓ 3 OS(macOS 473/0/5 · 러너 미배정 1회 뒤 2번째 시도) · 미배포(v0.2.17 후보) · 🔶 멈춤·대기 현상은 진행 중 → 맥/리눅스 인계 [36](36-clipboard-freeze-handover.md)(T-111) · [journal](journal/2026-12-25.md)

## 2026-12-25 (6차 · windows · LAPTOP-V3NOGHF6) — 붙여넣기 키 직후 160ms 여유(T-109) · 입력란 쓰기 재시도(T-107 일부) `8af58d3` · 쓰기 순번 공유 `6984fc1`(개발) · choco 설명에 탐지 이유 `f21ef8a`(협업 · T-110) → 471/0/3 · check-3os ✓ · e2e 3종 ✓ → main 병합 `2f3e011` · ci `51792176775` ✓ 3 OS(macOS 473/0/5 · 1차) · 미배포(v0.2.17 후보) · choco 재제출·답글·pin = 하지 않음(사용자) · [journal](journal/2026-12-25.md)

## 2026-12-25 (5차 · windows · LAPTOP-V3NOGHF6) — 잔여 점검 · 기록 정리(협업 · 코드 변경 0): 저장소·CI·릴리스 이상 없음(RPM 색인 0.2.16 확인) · 🔴 choco 설치본·포터블 0.2.15가 검수 대기가 아니라 **우리 조치 대기**였음(12-21 검수자 요청 = 설명에 백신 탐지 이유 한 문장 추가 후 재제출 → T-110) · 이 PC 설치본 0.2.16 교체됨(20:53) · [journal](journal/2026-12-25.md)

## 2026-12-25 (4차 · windows · LAPTOP-V3NOGHF6) — 원격 세션 멈춤 2단계 후속 `a6edc7b`(개발): 고른 항목의 게시는 버리지 않고 순서대로(T-106) · 입력란 읽기 시한 700ms → 470/0/3 · check-3os ✓ · e2e 3종 ✓ · 격리 스테이션(글이 1.5초 늦으면 1502ms → 709ms) → main 병합 `ee8ac8e` · ci `51784170009` ✓ 3 OS(macOS 472/0/5 · 러너 미배정 1회 뒤 2번째 시도) · 미배포 · 실기 P2-32 · 새 T-109 · [journal](journal/2026-12-25.md)

## 2026-12-25 (3차 · windows · LAPTOP-V3NOGHF6) — 원격 세션 멈춤 **2단계**(개발): 입력란 붙여넣기는 평문만 읽기 `597faf5` · 고른 항목 게시를 UI 스레드 밖으로 `01ebe23` · 게이트 수정 `6fb9a1d` → 검증 470/0/3 · check-3os ✓ · e2e 3종 ✓ · 격리 스테이션 실측(그림이 1.5초 늦게 오는 앱: 1504ms → 0.2ms) → main 병합 `02fae1c` · ci `51783146480` ✓ 3 OS(macOS 472/0/5 · 1차) · 미배포 · 실기 P2-32 · 새 T-106~T-108 · [journal](journal/2026-12-25.md)

## 2026-12-25 (2차 · windows · LAPTOP-V3NOGHF6) — 사용자 재신고 "고정해 둔 글이 사라지고 1번이 다른 내용" → 색인 중간 레코드 하나가 깨지면 그 뒤 기록이 전부 사라지던 것 수정 `58e59e0`(개발 · 병합 `28079ec` · 시험 3 = 수정 전 실패 확인) · 470/0/3 · check-3os ✓ → ★ **v0.2.16 배포됨**(태그 `bbfdc71` · release `51754444156` · 자산 15 · brew `14703da` ✓ · linux-repo ✓ · choco·winget skip) · choco 하향 설치 경위 확인(T-104) · 이 PC 설치본은 20:53에 0.2.16으로 교체 · [journal](journal/2026-12-25.md)

## 2026-12-25 (1차 · windows · LAPTOP-V3NOGHF6) — 사용자 신고 "원격 데스크톱에서 복사·붙여넣기가 멈추거나 대기" → 감시 읽기 시간·횟수 줄이기 0·1단계 `aaa087a`(개발) · fmt `a5803e0`(협업) · Windows 검증 ✓(467/0/3 · 3-OS clippy · popup 8/0 · sync 11/0 · 격리 스테이션 실측 = 복사당 읽기 1회) · 원격 세션 효과 = 미확인(P2-30) · 병합 `a29f732` · v0.2.16 배포 · [journal](journal/2026-12-25.md)

## 2026-12-22 (1차 · mac) — 사용자 신고 "고정해 둔 글이 풀리고 엉뚱한 내용으로 바뀜" → 설치본 색인 로그 2,745 이벤트 전수(id 재사용 0 · 고정 삭제 0 · 고정 해제 0 · 같은 id 덮어쓰기 2건) → 원인 = 이력의 맨 앞 항목 다음 장면 교체에 **시간 창이 없었다**(같은 앱 · 표현 이름만 늘면 내용이 달라도 교체 · id·고정 승계) → 수정 `1345a4e`(`is_next_scene` · 고정 보호 · 2초 창 · 빈 장면 거름 · 시험 4) · 465/0/2 · check-3os ✓ → ★ **v0.2.15 배포됨**(태그 `9139bd3` · release `50832174053` 12/12 ✓ · 12-13 대기분 T-100·T-96·T-101 1차 포함 · brew `1773f69` · linux-repo ✓ · choco 설치본·포터블 0.2.15 제출 · winget skip) · "고정 해제"는 미재현(T-102) · 실기 P2-29 · [journal](journal/2026-12-22.md)

## 2026-12-13 (9차 · windows · LAPTOP-V3NOGHF6) — 마감: 세 저장소 origin 일치 · CI ✓ · 설치본 0.2.14만 상주(승격·VS Code Job 상속 → 시작 메뉴 재실행 권장) · 오늘 브랜치 3개 반영 · CLAUDE.md 현 단계 `32fc7c7`(개발) · 문서 표기 정리(미push 잔재 · 차수 · 설치본 버전) · 남은 것 = P2-28 눈 판정 · T-98 다른 PC · [journal](journal/2026-12-13.md) 9차

## 2026-12-13 (8차 · windows · LAPTOP-V3NOGHF6) — Windows E2E 원인 판정: 승격 셸의 SendKeys는 전역 단축키(WM_HOTKEY)·winit 팝업 Enter를 못 보냄(확인) → `keybd_event` 화음(`a1e9879` · 협업) · S3·S4 ✓ ×2 · 팝업 포커스 정상(fbf957f 회귀 아님) · S5 포그라운드 잠금 = 우리 창 전면일 때만 Alt 탭 재시도(`9d39bfc`) · 실행 5회(6/8 → 7/8 → S1~S5a ✓ ×2 → **8/8 ✓**) · [journal](journal/2026-12-13.md) 8차

## 2026-12-13 (7차 · windows · LAPTOP-V3NOGHF6) — 큰 폭주 ④(1MB×12 · LAN) 11/0 ×2 · 셸 대기 칸 생략 0 → T-100 = 안전망으로 종결(단위 시험 6) · T-96 3/3 종결 제안 · CI `49002345027` ✓ · win-e2e 미실행(설치본이 단축키 보유) · 이 PC WSL·VM 없음(T-98 = 다른 PC) · main 병합 `6ebbdd1` · push `85d95aa..86751fd` · [journal](journal/2026-12-13.md) 7차

## 2026-12-13 (6차 · windows · LAPTOP-V3NOGHF6) — 릴레이 경로 실측 ✅ — LAN 끄기 스위치 `NEXA_CLIP_TEST_NO_LAN` + sync-cmd-e2e 릴레이 모드(`7ba4a31` · `dba1129` · 개발) · 협업 흐름 7단계 ✓(462/0/3 · check-3os · LAN 10/0 · relay 10/0 ×2 · 8MB ≈7.1초) · T-96 1/3·2/3 실측 동작 확인 · 3/3·T-100 미관찰 · 설치본 0.2.13 → 0.2.14 · win-e2e S3 안전 중단 · main 병합 `007b56b` · push `22ac5d6..85d95aa` · [journal](journal/2026-12-13.md) 6차

## 2026-12-13 (5차 · windows · LAPTOP-V3NOGHF6) — 동기화 비접촉 실측 ✅ — 시험 격리 스위치 `NEXA_CLIP_TEST_ISOLATE` + `clip.pushn` + `scripts/sync-cmd-e2e.sh`(`6822a28` · 개발) · 협업 흐름 8단계 전부 ✓(462/0/3 · check-3os · sync-cmd-e2e 10/0 ×2 · popup 8/0 · settings 9/0) · T-96 1/3 피어별 최신 한 칸 LAN 동작 확인(30건 → 3 보냄·27 건너뜀·최신 도착) · T-100 덮어쓰기 미관찰 · 릴레이 미실측 · main 병합 `feb8fcf` · [journal](journal/2026-12-13.md) 5차

## 2026-12-13 (3차 · windows) — T-100 전파 워커 동시 1개(`05afff8` · `outq.rs`) · T-96 피어별 최신 한 칸(`0512387`) + 릴레이 액터 송신 역압·채널별 수신 상한(`de5a031`) · T-101 1차(`b5a057b`) · 브랜치 `fix/sync-bounds-12-13` · Windows 462/0/3 · 2.54 MB · E2E ✓ · [22 I-14](22-upstream-beep-liaison.md) · [journal](journal/2026-12-13.md)

## 2026-12-13 (1~2차 · windows) — 세션 재편 · 6 저장소 최신화(clip 126 ff) · 외부 상태(choco 포터블 0.2.12 Pending · winget 0.2.11 대기) · Windows 시험 전 단계 ✓(451/0/3 · 2.53 MB) · 작업판 신설 · [journal](journal/2026-12-13.md)

## 2026-12-12 (7차 · mac) — 팝업 앞 빈 창 깜빡임(Windows 신고) 수정 `fbf957f` = 팝업을 숨긴 채 만들고 첫 그리기 뒤에 보임(병합 `543a874` · 원인 추정 · Windows 해소 여부 미검증 = 사용자 실기) · ★ **v0.2.14 배포**(태그 `9406cff` · release `48986946654` 12/12 ✓ 1차 · 자산 15) · brew `97e8d46` ✓ · pkg.sosomlab.com APT+RPM 0.2.14 ✓ · choco 설치본·포터블·winget skip · 실기 P2-28 · [journal](journal/2026-12-12.md) 7차

## 2026-12-12 (6차 · mac) — ★ 창 캡처 진짜 원인 = **창 투명도**(alphaValue < 1 → `kCGWindowAlpha` < 1 → 캡처 도구가 건너뜀 · 4차의 창 층 판단은 오판) → `68e8a03` mac 창 알파 1.0 + 창 틀 뷰 알파(병합 `babb5ea`) · ★ **v0.2.13 배포**(태그 `464de84` · release `48983423433` 12/12 ✓ 1차 · 자산 15) · brew `4ec30ff` ✓ · pkg.sosomlab.com APT+RPM 0.2.13 ✓ · choco 설치본·포터블·winget skip(앞 버전 검수 중) · 실기 = 화면 투명 효과·그림자 · [journal](journal/2026-12-12.md) 6차

## 2026-12-12 (5차 · mac) — ★ **v0.2.12 배포**(태그 `2c136f6` · release `48980539374` 12/12 ✓ 1차 · 자산 15 · ci `48980320023` ✓) · 내용 = mac 최상위 고정 창 캡처 `2290b16` + 팝업 보기 전환 키 `92b6df7` · brew `5d4b80e` ✓ · pkg.sosomlab.com APT+RPM 0.2.12 ✓ · choco 포터블 0.2.11 승인 → 0.2.12 제출 · 설치본 0.2.11 미승인(Scan "Flagged as a Note") → 0.2.12 skip · winget 0.2.11 PR 병합 대기 → skip · [journal](journal/2026-12-12.md) 5차

## 2026-12-12 (4차 · mac) — mac 최상위 고정 창이 창 캡처 도구(Shottr)에 안 잡히던 것 수정 `2290b16`(포커스 동안 일반 층 · 실측 layer 0 ↔ 3) · 팝업 보기 전환 키 `92b6df7`(`key.view_*` · `ui.popup_view` 저장 · popup-cmd-e2e 8/8) → main 로컬 병합 `8e5f288`(미push · 사용자 지시 대기) · test -p nexa-clip 84/0/1 · check-3os ✓ · v0.2.12 후보 · 실기 P2-26·27 · [journal](journal/2026-12-12.md) 4차

## 2026-12-12 (3차 · mac) — v0.2.11 게시 검수 재조회: winget #503763·#503764 `Validation-Completed`(설치 검증 통과 · 남은 것 = 모더레이터 병합) · choco 설치본·포터블 0.2.11 자동 검증·패키지 시험 통과(스캔 대기 · 미승인) · brew·pkg.sosomlab.com 변동 없음 · 시험 잔여물 정리 · T-101 원인 확정(`nclip-plat` clipboard 시험)·사용자 고지 · 코드 변경 0 · [journal](journal/2026-12-12.md) 3차

## 2026-12-12 (2차 · mac) — ★ **v0.2.11 배포**(태그 `e2477f7` · release `48827916693` 1차 macos-arm64 러너 미배정 → 재실행 12/12 ✓ · 자산 15) · brew `6d4a1ba` ✓ · pkg.sosomlab.com APT+RPM 0.2.11 ✓ · choco 설치본·포터블 0.2.11 Submitted(Pending) · winget 새 PR #503763·#503764 OPEN(Manifest Validation ✓ · 1.28.0 첫 제출) · 내용 = 11-16 대기분 5 + T-93 + T-94 · [journal](journal/2026-12-12.md) 2차

## 2026-12-12 (mac) — ★ mac 설치본 0.2.10 메모리 228GB 폭주 원인 확정 = "Windows App"(원격 데스크톱) 클립보드가 같은 그림(TIFF 32.9MB)을 계속 재게시 → 감시 전달 > 메인 처리 → winit 이벤트 큐 적체(12-11 00:52~01:54 · ≈64MB/초 · T-93과 별개) → 수정 `2911f11`(캡처 대기 줄 8개/64MB 상한 `capq.rs` + 맨 앞과 같은 내용 재캡처 건너뜀) · `7a6df9a`(빈 클립보드 재시도 후퇴) · `be5ada3`(data_dir 검사 캐시) · `95af507` → 병합 `188742b` → ★ **v0.2.11 태그**(`e2477f7` · ci `48824726116` ✓ · release 진행 중) · 게시 사전 조사 = choco 설치본 0.2.10 승인(T-78 해소) · winget 0.1.6 PR 2건 Stale 닫힘 · 협업 실측 = 조건 A 수정 전 7MB → 2.8GB/119초 → 수정 후 평탄 · 회귀 ✓ · SIGTERM 0.7초 · 사고 = 수정 전 부하 시험 중 트레이 정지 → 사용자 강제 종료 · T-94 ✅ 코드 · T-99~101 · [journal](journal/2026-12-12.md)

## 2026-12-11 (2차 · linux) — mac 장기 실행 수십 GB 신고 → ★ 3-OS 공통 검색 색인 누수(상한 축출 때 `search_idx`·thumbs·xfer 미정리) 수정 `3d47b17` + imgdec·Linux 클립보드 자식 회수 `1711b48` → 병합 `b383250` · ci `48803395789` ✅ · 소크(Xvfb 격리 · max_items=50) 기준선 +325MB/1000복사 → 수정본 ≈0 · (a)(b)(c) 평탄 · mac 후보 = softbuffer #333(미릴리스 수정) · winit 핸들러 풀 없음(미확정) · T-93 ✅ · T-94~98 · [journal](journal/2026-12-11.md) 2차

## 2026-12-11 (linux · VM) — 저장소 최신화(`3de050a` → `e2b021f` · 168커밋 · VM 옛 미커밋 3파일 = origin 반영분 → stash) · 상태 점검(CI ✓ · 설치본 0.2.10 · nexa-ui 39커밋 앞섬 = clip 빌드 미확인) · 코드 변경 0 · [journal](journal/2026-12-11.md)

## 2026-11-18 (win · LAPTOP-V3NOGHF6) — 세션 편성(개발 [b34786] × 협업 [e307c9] · 다른 짝 49d828·53b488 공존) · 상태 점검(세 저장소 origin 일치 · CI ✓ · 설치본 0.2.10 상주 · HKCU Run 설치본 복귀 = 보류 해소) · choco 포터블 0.2.10 **승인(11-15)** · 설치본 0.2.10 검수 중(Scan "Note") · "로그인 때 까만 콘솔 창" 조사 = **nexa-clip 원인 아님**(Run 설치본 직접 · PE GUI · imgdec CREATE_NO_WINDOW · NSIS Run 미등록) · 진범 미확인 · 코드 변경 0 · [journal](journal/2026-11-18.md)

## 2026-11-16 (6차 · win) — ★ 팝업 비접촉 자동 시험 `9ca919a`(셸 기동 명령 popup.*·clip.*·shell.* · `scripts/popup-cmd-e2e.sh` 6/0 · T-84 확장 · 개발) + autostart 호출처 정리 `d0440ea` → 협업 게이트(test 191/0/3 · check-3os ✓ · popup 6/0 · settings 9/0 · 생략 1줄·거짓 등록 0줄) → 병합 `ba14a35` push · Debug 69080 · 다음 릴리스 대기분 5(2274ace · 2d458d7 · 0674f79 · 2228df1 · ba14a35) · [journal](journal/2026-11-16.md) 13차

## 2026-11-16 (5차 · win) — 개선 후보 8건 판정 · `2228df1`(협업 · SEM) = 개발 산출물 exe는 autostart 등록 동기화 생략(`is_cargo_target_path` · 시험 1 · Debug가 설치본 HKCU Run 덮어쓴 사고 재발 방지) + watch_win diag 시각 접두 · test 125/0/3 · check-3os ✓ · Debug 75408 · 문서 = 18 §7 처방 2행 · TODO T-92(전 줄 시각 접두 설계) · 보류(실기 적체 P2-18~25) · [journal](journal/2026-11-16.md) 12차

## 2026-11-16 (4차 · win) — 설정 검색 잔여 소수정 `57bb0af`(언어 변경·재적용 때 검색어 유지 · 토큰 \→/ · 개발) → 협업 게이트(test 143/0/2 · check-3os ✓ · 비접촉 언어 변경 뒤 query 유지 ✓) → 병합 `0674f79` push · Debug 66188 · 다음 릴리스 대기분 3(2274ace · 2d458d7 · 0674f79) · 개선 후보 8건 → [journal](journal/2026-11-16.md) 11차

## 2026-11-16 (3차 · win) — P2-11 콘솔 진단 줄 시각 접두 `2d458d7`(협업 · SEM · diag.rs now_hms + tray_cmd.rs 5곳 · 발화원 A/B/C 판정용 · check-3os ✓ · Debug 66108) · 조사 결론 = diag.log는 fd 통째 교체라 단일 지점 없음(전 줄 접두 = 개발 몫) · settings-cmd-e2e cygpath `2274ace` · [journal](journal/2026-11-16.md) 10차

## 2026-11-16 (2차 · win) — ★ **v0.2.10 릴리스 ✓**(태그 `c5472b5` · ci `43741918735` ✓ · release `43742210988` 12/12 ✓ · 자산 15 · brew `b4ea6bd` · pkg.sosomlab.com 0.2.10 · ★ **choco 설치본 `nexa-clip` 0.2.10 + 포터블 0.2.10 제출 → Pending**(0.1.5 반려로 guard 설치본 go · 첫 설치본 재제출) · winget skip · validate 경고 "schema header URL pattern" 새 종류) — 내용 = 팝업 선택 결함 `79a38be` · 설정 검색 퍼지 `3bdde7b`·`c58dd42` · 공백 `7c023d7`·`5dfc355` · 검색 입력 nexa-sql 기준 `aedc83f` · fmt `0b6615a` · V3 446/0/4(rustc 1.100 · nexa-ui 71b72b6) · check-3os ✓ · Release 2,633,728 B · settings-cmd-e2e 9/0(cygpath 수정 `2274ace`) · [journal](journal/2026-11-16.md) 8·9차

## 2026-11-16 (win · LAPTOP-V3NOGHF6) — 세션 재편(개발 [d75a5e] × 협업 [ed2f72] · §1-1 세마포어 첫 적용) · 최신화 `19c9cad` → `5bbf0ac`(v0.2.9 반영 · 미배포 소스 0) · ★ 팝업 선택 결함 수정 `79a38be`(nav_moved 유지 · test 77/0/2) · ★ 설정 검색 퍼지 `3bdde7b`→`c58dd42`(nexa-sql f7495f16 이식 · ALL_MSG 562 · test 301/0/3) · 공백 입력 `7c023d7`(test 302/0/3 · 비접촉 `ui fl`→ui.flash_ms ✓) · Debug 기본 프로필 70888(target/debug/data · ⚠️ autostart 덮어씀) · 설치본 종료 권한 거부(보류) · choco 설치본 0.1.5 **반려 확정** · 포터블 0.2.9 **승인** · 팝업 1행 복귀 발화원 = rdpclip 재공지/원격 수신 추정(로그 없음) · 실기 P2-23·P2-24 · [journal](journal/2026-11-16.md)

## 2026-11-14 (4차 · linux · 마감) — 개발 종료(사용자 지시) · 3차 해시 보충(병합 `e56ed65` · push `0258708..e56ed65` · ci `43551525200` ✅) · choco T-78 = 대기 중(04:11Z · 23:59 KST 반려 예정) · 다음 = T-30 설계안 → [journal](journal/2026-11-14.md) 4차

## 2026-11-14 (3차 · linux) — ★ **v0.2.9 릴리스 ✓**(태그 → `0258708` · release `43550778396` 12/12 · 자산 15 · brew `903ead2` · pkg.sosomlab.com 0.2.9 APT+RPM · choco 포터블 0.2.9 제출 · 설치본·winget guard skip) — T-89 `7f512a6` · T-90 `ff254d7` · T-91 `13b0289` · V2 446/0/9 · V1 9/0 · ci `43550542636` ✅ → [journal](journal/2026-11-14.md) 3차
- Release note (EN, 0.2.9): The search hint in the main window and the popup now follows a language change right away.
- Release note (EN, 0.2.9): Sync: when the server asks clients to wait before reconnecting (shutdown, redeploy or rejection), Nexa Clip now honors that delay instead of retrying sooner.
- Release note (EN, 0.2.9): Linux (Wayland): the window transparency settings now explain that they don't apply to native Wayland windows, and how to get them via "Always on top" and a restart.

## 2026-11-14 (2차 · linux) — TODO 정리(✅ T-20 · T-28 · T-12e · T-9b · T-70 코드·배포 · 🔶 재확인 7건) · 개발 잔여 요약 TODO §0(T-89~91 → v0.2.9 → T-30) · 진행사항 최신화(브랜치 `docs/progress-11-14`) → [journal](journal/2026-11-14.md)

## 2026-11-14 (1차 · linux) — 세션 재편(개발 nexa-clip-4f) · 최신화(clip 123 · nexa-ui 31 · license 0) · V2 rustc 1.100 = test 444/0/9 · 새 clippy 린트 `duplicated_attributes` 1건(`history.rs:97`) → `801f525` · check-3os ✓ · 미push · 🔴 choco T-78 11-14 23:59 KST 자동 반려 예상(결정 대기) → [journal](journal/2026-11-14.md)

## 2026-11-08 (17차 · linux) — v0.2.8 Linux 점검 → 결함 4건 수정(main `c1a22f5` · 미push · v0.2.9 후보) — 빈 단축키 포털 미전송 · HUD 위치 · 접속 실패 로그 중복 · 언어 변경 뒤 빈칸 · V2 444/0/9 · 🔴 빈 단축키 재현이 GNOME 승인을 지움(33 §12) → [journal](journal/2026-11-08.md) 17차
- Release note (EN, next): Linux: removing all global shortcuts no longer clears the desktop's saved shortcut approval.
- Release note (EN, next): Fix: the fast-scroll speed indicator now honors its position setting (it always appeared at the bottom left).
- Release note (EN, next): Log view: a failing sync connection is recorded once per cause instead of on every retry, in your display language.
- Release note (EN, next): Settings: the sync status note and server row no longer go blank after changing the language; the search hint follows the language.

## 2026-11-08 (mac · 마감 2) — ★ **v0.2.8 릴리스 ✓**(태그 `23be18f` · release `42466391244` 12/12 ✓ · 자산 15 · brew `4d01913` · winget 경고 통과 · winget·choco guard skip) — mac 단축키 · T-47 잔여 · T-88 · 거짓 경보 수정 · T-22b · V3 437/0/2 · linux-repo GitHub 다운로드 504 → 패치 2(`675e2c1` · `92dd82a`) → `42467176929` ✓ · pkg.sosomlab.com 0.2.8 · ⚠️ browser 다운로드 504 진행 중 · [journal](journal/2026-11-08.md) 16차

## 2026-11-08 (mac · 마감) — push `c398ebb..f126f10` · ci `42465792715` ✓ · 다음 세션 = 실기 P2-18~20 → 0.2.8 · 개발 다음 = T-30 설계안 · [journal](journal/2026-11-08.md) 15차

## 2026-11-08 (mac · 10) — ★ **T-22b S9 로그 화면 ✅ 코드**(설정 ▸ 고급 ▸ 로그 보기… · `adv.log_view` · DiagLog 싱크 · 계측 7곳 · i18n 32 · `1850adf` → 병합 `afa30d6` + Action 기동 명령 `8804827` · push 대기) · V1 view=log ✓ · 실패 로그 ✓ · V2 61 + 73/1 · Homebrew rust 재제거(+llvm@22 · 툴체인 영향 0 확인) · [journal](journal/2026-11-08.md) 13·14차
- Release note (EN, next): Log view (Settings › Advanced): what failed, why and what to do — sync connection, autostart, clipboard publish, history store, paste keystroke, file sharing.

## 2026-11-08 (mac · 9) — push `b23314a..c398ebb`(10커밋) · ci `42464591092` ✓ 3-OS · 다음 = T-22b S9 로그 창(설정 창 안 뷰 · 사용자 확정) · [journal](journal/2026-11-08.md) 12차

## 2026-11-08 (mac · 8) — 전역 단축키 전부 제거 시 "등록 일부 실패" 거짓 경보 수정(`a122c95` → 병합 `ee6ab28` · push 대기 · 빈 목록 = 성공 · 라벨 미지정/없음 구분) · V1 = "전역 단축키: 없음" 경고 0 · T-88 실패 로그 ✓ · [journal](journal/2026-11-08.md) 11차
- Release note (EN, next): Fix: no false "hotkey registration failed" warning when all global shortcuts are removed.

## 2026-11-08 (mac · 7) — ★ **T-88 와이어 v2 후속 UI ✅ 코드**(실패 사유 종류별 i18n · 설정 › 동기화 서버 행 `sync.server` · `f84ee71` → 병합 `8b44259` · push 대기) · V1 ① ✓ · ② 중단 = 빈 전역 단축키인데 ⇧⌘C 등록 시도(개발 분석) · [journal](journal/2026-11-08.md) 10차
- Release note (EN, next): Sync: connection failures are explained in your language (protocol generation mismatch → update the app · rejected · pinned-key mismatch …) and Settings › Sync shows the connected server (type · version · wire generation · capabilities).

## 2026-11-08 (mac · 6) — ★ **T-47 잔여 키맵 ✅**(팝업 Delete · `Ctrl+M`/`⌘M` 메인창 · `Ctrl+Shift+Delete`/`⌘⇧Delete` 전체 비우기 2단계 · `Ctrl+Shift+P`/`⌘⇧P` 미리보기 · `e28e898` → 병합 `2ac70b9` · push 대기) · 실기 P2-18 ☐ · 위키 단축키 페이지 초안(릴리스 뒤 공개) · [journal](journal/2026-11-08.md) 9차
- Release note (EN, next): Keymap: Delete in the popup, main-window shortcut (Ctrl+M / ⌘M), clear-all (Ctrl+Shift+Delete / ⌘⇧Delete, press twice), preview toggle (Ctrl+Shift+P / ⌘⇧P) — all configurable.

## 2026-11-08 (mac · 5) — push `42ad62f..b23314a` · ci `42459600188` ✓ · ✅ pkg.sosomlab.com 0.2.7(beep latest → v0.9.0 · linux-repo `17383bf` 앱 태그 선별 · 재실행 `42459677476` ✓ · APT·RPM 0.2.7) · T-47 재개 · [journal](journal/2026-11-08.md) 8차

## 2026-11-08 (mac · 4) — ★ **v0.2.7 릴리스 ✓**(태그 `42ad62f` · release `42458959776` 12/12 ✓ · 자산 15 · brew `0f56ef2` · winget validate 경고 통과 · winget·choco 제출 guard skip) — 와이어 v2 · T-42 · T-84 · V3 433/0/2 · 🔴 linux-repo `42459212122` ✗(beep latest = `beepd-v1.0.0` → APT 0.2.6 그대로) · mac 단축키 기본값 `⇧⌘C`/`⇧⌘X` 병합 `d06ce2a`(다음 릴리스) · [journal](journal/2026-11-08.md) 7차
- Release note (EN, next): macOS default global shortcuts are now ⇧⌘C (popup) and ⇧⌘X (paste as plain text); Windows/Linux keep Shift+Alt. Existing settings are kept.

## 2026-11-08 (mac · 3) — 🔴 **beepd 와이어 v2 전환 대응**(운영 서버 07:05Z `beepd-v1.0.0` → 설치본 0.2.6 원격 동기화 끊김) · v2 이식 `e84a31a` → 병합 `32ac5ca` · 실서버 v2 접속 ✓ · V2 62 + 71/1 · check-3os ✓ · 원장 22 I-12 · T-47 보류 · 다음 = v0.2.7 · [journal](journal/2026-11-08.md) 6차
- Release note (EN): Sync: relay wire v2 (beepd 1.0.0) — required to connect to beepd.sosomlab.com after the server upgrade; older versions can no longer reach the relay. A relay of a different protocol generation is now reported ("update required") instead of failing silently. LAN direct sync is unchanged.
- Release note (EN): Settings window startup commands (`NEXA_CLIP_STARTUP_CMD`) — drive the settings window (go to, filter, search, scroll, set, export/import, dump) without simulating OS input; for automated testing.
- Release note (EN): Fix — "Show changed only" in Settings no longer lists informational rows (such as About) as changed.

## 2026-11-08 (mac · 2) — ★ **T-84 ✅** 설정 창 기동 명령(`NEXA_CLIP_STARTUP_CMD` 13종 · 입력 주입 0 · `efe3c84` → 병합 `0e24415` · push 대기) · [변경] 보고 행 오집계 수정 · `scripts/settings-cmd-e2e.sh` 9/9 · V2 59 + 71/1 · check-3os ✓ · T-42 push `90b5df0..4fd29c1` ci `42454616744` ✓ · [journal](journal/2026-11-08.md) 3·4차

## 2026-11-08 (mac) — 저장소 최신화(clip +44 → `90b5df0` · ui +12 → `93f2324`) · ★ **T-42 ✅** 진단 로그 파일 싱크(`adv.log` → `diag.log` · dup2/SetStdHandle · 2 MB 회전 · 외부 crate 0 · `cb9f8da` → 병합 `3c0df12` · push 대기) · V1 mac ✓ · V2 47/0 + 71/0/1 · check-3os ✓ · choco 설치본 0.1.5 자동 반려 ≈ 11-14 · Homebrew rust 재설치 함정 · [journal](journal/2026-11-08.md)
- Release note (EN): Diagnostic log (Advanced): when enabled, the app's log is written to `diag.log` in the data folder (rotated at 2 MB, kept locally only).

## 2026-11-06 (4차 · win) — 진행사항 최신화 · 해시 보충(push `7147976..3948975` · ci `42222440874` ✓ 3-OS · BRANCHES push 해시 2건) · choco 포터블 0.2.6 = Pending automated review · 코드 변경 없음 · 남은 것 = 사용자 결정·실기 · [journal](journal/2026-11-06.md) 5차

## 2026-11-06 (3차 · win) — ★ **v0.2.6 릴리스 ✓**(태그 `7147976` · release `42221069264` 11/12 ✓ — winget 잡만 ✗ = validate 경고 · 게시 영향 0 · 자산 15 · brew `c7741a1` · pkg.sosomlab.com 0.2.6 · choco 포터블 0.2.6 제출 · 설치본·winget guard skip) — GAP-042 우회 · T-81 ④ 텍스트류 GC · T-87 창 투명도(기본 5/10 사후 확인) 첫 배포 · V3 426/0/4 · [journal](journal/2026-11-06.md) 4차

## 2026-11-06 (2차 · win) — 진행사항 최신화 · push 게이트(`rustup update stable` unchanged 1.99.1 · check-3os ✓ 11 s(fmt · 호스트 · darwin · linux-gnu clippy · 경고·오류 0)) · push `5c024d4..76c7265`(투명도 `7b8c382`·`51090c1` + 기록) · CI `42220080316` ✓ 3-OS · [journal](journal/2026-11-06.md) 3차

## 2026-11-06 (win) — 창 투명도 이식(T-87 · nexa-dir3 T-102·T-199·GAP-039 · `ui.transparency` 5 % · `ui.transparency_blur` 10 % · `ui.dialog_keeps_active` · `ui.blur_grace_ms` · 3-OS · 외부 crate 0) · V2 test 426/0/4 · check-3os ✓ · 기본값 사용자 확인 대기 · [journal](journal/2026-11-06.md)
- Release note (EN): Window transparency settings (Appearance): opacity while focused / unfocused, keep the main window active while its own dialogs have focus, and a short delay before dimming — Windows, macOS and X11.

## 2026-11-05 (win) — 진행사항 최신화 · 11-04 두 건(GAP-042 우회 · T-81 ④ 텍스트류 GC) push · push 게이트 = `rustup update stable` unchanged 1.99.1(check-3os 생략 · 소스 변경 0) · 착수 후보 T-42 → T-84 · [journal](journal/2026-11-05.md)

## 2026-11-04 (2차 · win) — T-81 ④ 텍스트류 GC(D-33 1차 · 1 MB 이상 평문·HTML·RTF도 유휴 GC가 내림 · `TEXT_COLD_MIN`) · V2 test 423/0/4 · check-3os ✓ · [journal](journal/2026-11-04.md) 3차
- Release note (EN): Memory: large text/HTML/RTF representations (≥1 MB) are now unloaded by the idle GC like images — Office clipboard payloads no longer stay resident (T-81 ④).

## 2026-11-04 (win) — GAP-042 우회 이식(winit 0.30.13 `TaskbarCreated` 교착 · 창 4곳 서브클래스 · nexa-dir3 이식 · 외부 crate 0 · [DR-48](10-decision-record.md)) · V2 test 420/0/4 · choco 포터블 0.2.5 승인 · [journal](journal/2026-11-04.md)
- Release note (EN): Fix: window could hang permanently after RDP reconnect / Explorer restart (winit 0.30.13 TaskbarCreated deadlock, worked around in-app).

## 2026-11-03 (3차 · win) — 세션 마감 정리: 후속 커밋 `6d0f26c`(winget 1.28.0 schema header 6파일 + 릴리스 기록 · CI ✓) · `da96be7`(해시 보충 · CI `41628620456` ✓) · "추가로 진행할 내용?" = 자동 이어갈 일 없음 → 결정 3(T-78 ≈11-14 · T-85 PR · 설치본 0.2.5 교체) · 실기(P2-11~14 · T-82·T-83 · T-80) · 착수 후보 2(T-81 ④ · T-84) · §12 2행(P1 취소 교차 · perl UTF-8 깨짐) · 기록 커밋 `3e8c33d` · `de622fa` CI ✓ · 15차 재확인 = 변동 없음 · [journal](journal/2026-11-03.md) 14·15차

## 2026-11-03 (2차 · win) — ★ **v0.2.5 릴리스 ✓**(태그 `8edfead` · release `41626658783` 11/12 ✓ · 자산 15 · brew `bac709b` · pkg.sosomlab.com 0.2.5 · ★ choco 포터블 0.2.5 제출 → Pending automated review · 설치본·winget guard skip) — 코드 변경 없음(11-03 1~11차 첫 배포 · `Cargo.toml` 0.2.5) · V3 이 PC 첫 전수 417/0/4 · Release 2.43 MB · `--version` "nexa-clip 0.2.5" · 🔴 winget 잡 ✗ = 1.28.0 매니페스트 `winget validate` "Schema header not found" 경고(검증 단계는 guard 무관 · 게시 영향 0 · 템플릿 schema header 주석 처방) · [journal](journal/2026-11-03.md) 12·13차

## 2026-11-03 (win) — 설정 화면 개선(변경된 설정만 · 키보드·사이드바 스크롤 · 알림·움직임 14키 · 고속 스크롤 ×N HUD · JSON 가져오기/내보내기/편집) · VT 오탐 보조(버전·매니페스트 리소스 · NSIS zlib) · winget 1.28.0 · LICENSE 영어 · 협업 규칙 이식 · 이 PC 툴체인 설치(rustc 1.99.1 · VS BT 14.44) · main 병합 `592fb8b` + 하단 줄 라벨·간격·순서 nexa-dir와 동일(`74a8139` · `577457a` · main 직접) · V2 417/0/4 · check-3os ✓ · **push `bd03ab4` · CI `41599081199` ✓** · 🔴 choco 설치본 ≈11-14 자동 반려 · **12차 = 두 번째 Windows PC(LAPTOP-V3NOGHF6 · D: clone) 최신화 `b1fa71b` · check ✓ · CI `41599546329` ✓** · [journal](journal/2026-11-03.md)

## 2026-10-17 (5차 · win) — 사용자 문의 정리: 트레이 메뉴 항목 수 = 설정 › 모양(`ui.tray_recent_n` · 기본 8 · 3~20 · v0.2.4부터 다음 트레이 클릭에 즉시 반영) · "직전 검수 대기면 새 버전 보류" = 기존 `guard` 잡(winget 열린 PR · choco 패키지별)으로 이미 적용 확인(v0.2.4 포터블 skip이 실례) · 7차·9차 해시 보충 · 코드 변경 없음 · [journal](journal/2026-10-17.md) 10차

## 2026-10-18 (mac) — 툴체인 함정 해소(Homebrew rust 제거 · rustup 1.99.1만) · nexa-ui 214·215차 pull 뒤 check-3os ✓ · test 413/0/2 · choco 포터블 0.2.3 자동 검수 통과(승인 대기) · [journal](journal/2026-10-18.md)

## 2026-10-17 (4차 · mac) — 진행사항 최신화(BRANCHES 후속 병합 해시 `b51ff99` 보충 · 스토어 재확인 = choco 포터블 0.2.3 검수 대기 · winget PR OPEN) · [journal](journal/2026-10-17.md) 9차

## 2026-10-17 (3차 · mac) — ★ **v0.2.4 릴리스 ✓**(태그 `dc3c83c` · release `39038702701` 1차 ✅ · 자산 15 · brew `b5b1008` · pkg.sosomlab.com 0.2.4 · choco·winget guard skip — 포터블 0.2.3 검수 대기) — T-83 `ui.tray_recent_n` 즉시 반영(셸 설정 동기) · 설정 키 복사 순간 메시지(nexa-ctl `Flash` · 키 글자를 덮지 않는 자리) — test 413/0/2 · check-3os ✓ · `--version` "nexa-clip 0.2.4" · [journal](journal/2026-10-17.md)

## 2026-10-17 (2차 · win) — ★ **v0.2.3 릴리스 ✓**(태그 `9995ff2` · release `39035319191` 1차 ✅ · 자산 15 · brew `8a839c7` · pkg.sosomlab.com 0.2.3 · choco 포터블 0.2.3 제출 · 설치본·winget skip) — T-75 Windows 세션 종료 저장 마감 · T-82 팝업 핀 토글·한글 잔존·거터 점·트레이 순번 배지 · T-81 메모리 피크 1차(`cap.max_item_mb` 32) — `--version` "nexa-clip 0.2.3" · V3 = 7ff64c5 기록(411/0/4) · [journal](journal/2026-10-17.md)

## 2026-10-17 (1차 · win) — 개발·협업 세션 재편 · T-75 세션 종료 마감 · T-82 사용자 지시 4건(팝업 핀 · 한글 잔존 · 거터 점 · 트레이 순번 배지) · T-81 메모리 피크 1차(상한 `cap.max_item_mb` 32 · Windows 2단 읽기 · settle 1벌 · push 이동) · choco 포터블 0.2.2 승인 · 설치본 Peak 336 MB 관찰 · 미배포(다음 태그 후보) — V3 `cargo test --workspace` **411 통과 / 실패 0 / 무시 4** · [journal](journal/2026-10-17.md)

## 2026-10-15 (2차 · win) — ★ **v0.2.2 릴리스 ✓**(태그 `7e39178` · release `38603822443` 1차 ✅ · 자산 15 · brew `734a585` · pkg.sosomlab.com 0.2.2 · choco 포터블 0.2.2 제출 · 설치본·winget skip) — T-80 기기 목록 교환 + 갱신 버튼 · T-71 · T-79(동기화 에코) · V3 = test 407 · check-3os ✓ · Release 2.34 MB · E2E ⏸ 보류(사용자 문서 창 열림) · 예상 = choco 포터블 go · 설치본·winget skip → [journal](journal/2026-10-15.md)

## 2026-10-15 (1차 · win) — 동기화 3대 이상 릴레이 경유 기기 발견 안 됨(dyty가 이 PC 목록에 없음) — 원인 = 페어링 랑데부가 온라인 기기 없을 때만 · RID 최신 등록자 연결 → 2대 한계 · 수정 착수 = `Peers` 힌트 · 기기 목록 갱신 버튼 · 랑데부 상시(T-80) → [journal](journal/2026-10-15.md)

## 2026-10-12 (1차 · win) — 🔴 choco 설치본 `nexa-clip` 0.1.5 = T-76 예외 요청 뒤 모더레이터 재스캔 → **VirusTotal 10건 초과 · "Waiting for Maintainer"**(예외 거부 셈 · 우리 차례) · ★ 포터블 0.2.1 **승인**(10-11 · Windos · 약 1일) · winget 0.1.6 PR 2건 대기 그대로 · 판정 = T-77 코드 서명 P1(권장) 또는 0.2.x 재제출 · 0.1.5 unlist 권고 · 문서만(V3 없음) → [journal](journal/2026-10-12.md)

## 2026-10-10 (13차 · linux) — Linux에서 v0.2.1(nexa-ui path 의존) 첫 Debug 빌드 ✓ · ★ T-71 수정(원격 글 `text/plain;charset=utf-8` ↔ 되읽기 `text/plain` 이름 정규화 `canon_format` · test 221 ✓) · dev-restart.sh 설치본 보존·로그 보관(실검증 ✓) · ★ T-79 수신 항목 재전파 차단(이력 내용 가드 `payload_key` · test 222 ✓) · 같은 PC 전파 시험 `linux-sync-e2e.sh`(하네스 ✓ · mac 유출 관찰) · V3 412 ✓ · 커밋 = 브랜치 `fix/sync-echo-10-10` → main 병합 · push · 미배포(v0.2.2 후보) · ☐ 설치본 승인·mac 유출 결정 대기 · 실기 → [journal](journal/2026-10-10.md)

## 2026-10-10 (12차 · win) — ★ **v0.2.1 릴리스**(Windows 팝업 붙여넣기 settle · CLI·릴리스 노트 영어화 · NSIS 재시도) — 태그 `596e968` · V3 test 403 · release `38035574119` 1차 ✅ · 자산 15 · 릴리스 노트 영어 · brew 0.2.1 · pkg.sosomlab.com 0.2.1(APT·RPM) · winget·choco guard skip · ★ choco `nexa-clip-portable` 0.1.5 **승인**(moderator Windos) · 설치본 0.1.5는 검수 중 → [journal](journal/2026-10-10.md)

## 2026-10-10 (3차 마감 · win) — choco T-76 ✅(두 패키지 댓글 → Responded) · 🔴 E2E가 사용자 미저장 메모장 문서를 건드린 사고 → 전용 대상 창(`7a62590`) · 포그라운드 확인 키 전송(`a6056d1`) · 재실행 8/8(notepad 0→0) · v0.2.1 = 릴리스 권고(결정 대기 T-74) → [journal 10차](journal/2026-10-10.md) · [11차](journal/2026-10-10.md)

## 2026-10-10 (마감 종합 · win) — ★ 15커밋 · **v0.2.0 릴리스** · 전반 점검(기동 105 ms · 유휴 13.5 MB · CPU 0.008 % · E2E 8/8) · ★ Windows 팝업 붙여넣기 결함 수정(`ed494f3` · v0.2.1 후보 T-74) · 영어 규칙 확대 + CLI·릴리스 노트 영어화(`bd11001`) · 스토어 = winget 정상 대기 · choco 설치본 예외 요청 댓글(사용자 · T-76 · 10차 페이지 재점검 = Ready for Review·VT 6~10건 · 초안 클립보드 적재) · CI 전부 ✅ → [journal](journal/2026-10-10.md)

## 2026-10-10 (9차 · win) — ★ 영어 규칙 범위 확대(패키지에 실리는 프로그램 내부 정보까지 · 사용자) · CLI·릴리스 노트 영어화(`bd11001`) · choco·winget 대응 조사(winget 대기 중앙값 29일 · choco 예외 = 페이지 리뷰 응답 댓글 · CPMR0041 = Guideline) → [journal](journal/2026-10-10.md)

## 2026-10-10 (8차 · win) — ★ v0.2.0 전반 점검(포터블 · 기능 · 속도 · 메모리) + 개발 세션 E2E 8/8 · ★ 결함 = Windows 팝업 Enter 붙여넣기가 글 있는 대상에서 사라짐(포그라운드 전환 대기 없음) → 수정 `ed494f3` · ⚠️ `taskkill` 종료 안 됨(판정 대기 · T-75) → [journal](journal/2026-10-10.md)

## 2026-10-10 (7차 · win) — ★ **v0.2.0 릴리스** — release `37964721378` 1차 ✗(windows-arm64 NSIS 설치 = Chocolatey 피드 504) → 실패 잡 재실행 ✅ · 자산 15 · brew 0.2.0 · pkg.sosomlab.com 0.2.0 · winget·choco guard skip(IsApproved 판정 첫 실전 정상) · ☐ NSIS 재시도 → [journal](journal/2026-10-10.md)

## 2026-10-10 (종합 · win) — ★ **nexa-ui 전환 · 설정 카드 · 라이선스 · 파일 대화상자 · Debug 제목**(`feat/nexa-ui` 5커밋 → main) — DR-47 · 형제 nexa-ui 192차 · nexa-license push 완료 · test 401 · check-3os ✓ · Release 2.32MB · choco 0.1.5 설치본 = VirusTotal 6~10건(예외 필요) · ☐ 실기 21 §15 · T-72 · T-73 → [journal](journal/2026-10-10.md)

## 2026-10-10 (3차 · win) — ★ **P3′ 파일 대화상자(nexa-dlg) · P4′ 라이선스**(`nclip-license` · Feature 0 · `--license` 5종 · 정보 › 라이선스 카드 · 창 안 보기 전환) · 외부 crate ed25519 계열 4(검증 전용) · V2 = test 401 · check-3os ✓ · Release 2,432,000 B(2.32MB) · CLI 스모크 ✓ → [journal](journal/2026-10-10.md)

## 2026-10-10 (2차 · win) — ★ **P2′ 설정 카드 개편**(beep P2와 같은 체계) — 그룹 트리 · 고급 9키 · 종속 잠금 9쌍 · 카드(키 복사 · 초기화) · 자모 검색 + 이력 · `app.lang = system` · [14 §7](14-settings-registry.md) 확정 · V2 = test 378 · check-3os ✓ · Release 2,128,384 B(2.03MB) · 유휴 WS 18.9MB → [journal](journal/2026-10-10.md)

## 2026-10-10 (1차 · win) — ★ **P1-c′ nexa-ui 의존 전환**(사용자 지시 · beep 10-09와 같은 절차) — 사본 nclip-gfx·nclip-ctl·nexa-conf 삭제 → ../nexa-ui path 의존 · nexa_font · memmap2 제거 · 설정 MouseUp 전 컨트롤 전달 · CI 형제 체크아웃 · [DR-47](10-decision-record.md) · V2 = test 367 · check-3os ✓ · Release 2,112,000 B(2.01MB) · 유휴 WS 19.3MB → [journal](journal/2026-10-10.md)

## 2026-10-05 (26차 · linux) — ★ **v0.1.9 릴리스** — release `37264209908` ✅ · 자산 15(.rpm 첫 포함) · brew 0.1.9 · ★ pkg.sosomlab.com **dnf 저장소 첫 발행**(linux-repo `37264409796` · repomd 서명 Good · .rpm 302) · winget·choco guard skip → [journal](journal/2026-10-05.md)

## 2026-10-05 (25차 · linux) — ★ .rpm 산출물 추가(spec · release.yml rpmbuild 스텝) · v0.1.9 준비(v0.1.8에 얹으면 .deb 해시가 바뀌어 새 태그) · 로컬 빌드 금지(사용자) → V3 생략 · linux-repo `[rpm]` 수신 준비(RPM 첫 실동작 예정) → [journal](journal/2026-10-05.md)

## 2026-10-05 (24차 · linux) — ★ **v0.1.8 릴리스** — release `37263475999` ✅ · 자산 14 · brew 0.1.8 · ★ pkg.sosomlab.com 자동 갱신 첫 실동작(linux-repo `37263714314` · repo.json 0.1.8) · winget·choco guard skip · 관찰 = 없는 경로 200 HTML → [journal](journal/2026-10-05.md)

## 2026-10-05 (23차 · linux) — ★ v0.1.8 릴리스 준비 — T-70 · T-69 · pkg 발행 신호(첫 실동작) · 게시 상태(winget·choco 검수자 차례 → skip 예측 · brew·pkg 0.1.7) · 배포 전 V3 → [journal](journal/2026-10-05.md)

## 2026-10-05 (22차 · linux) — ★ T-69 로그 항목 미리보기 제거(종류만 · `NEXA_CLIP_DIAG`에서만 미리보기 · `fix/log-no-preview`) · 실기 ✓ · VMware 캐시의 서명 키 사본 21벌 삭제(휴지통 원본·과거 로그는 사용자 결정) → [journal](journal/2026-10-05.md)

## 2026-10-05 (21차 · linux) — ★ T-70 수정(VMware 다리 파일 타깃 되풀이 요청 차단 · `read_full` VmLazy · settle 표현 이름 비교 · 폴링 지문) · Debug 7490 진단 모드 · "이름+해시 동일성" 검토 = 단독 부족 → [journal](journal/2026-10-05.md)

## 2026-10-05 (20차 · linux) — T-68 트레이 아이콘 = 리부팅 뒤 보임(재로그인만 문제 · 원인 미확정) · ★ T-70 VMware 호스트→게스트 파일 복사 되풀이(같은 파일 약 20번 전송 · 감시 settle 재읽기마다 파일 타깃 요청 추정 · 수정 방향 사용자 확인 대기 · 캐시에 키 zip 사본) → [journal](journal/2026-10-05.md)

## 2026-10-05 (19차 · linux) — 발행 신호 `client_payload` = `app · tag · repo · run_url`(linux-repo `389fa3c` 요청·진행 기록 Summary에 맞춤 · `ci/linux-repo-dispatch-payload`) · check-3os 생략(Rust 무변경) · linux-repo SETUP §7 = linux-repo 세션 몫 → [journal](journal/2026-10-05.md)

## 2026-10-05 (18차 · linux) — 진행사항 최신화 — 7단계 `5da60d5` · 트레이 아이콘 미표시 조사(apt 원인 아님 · 원인 미확정 · T-68) · 로그에 항목 미리보기 → 비밀 문자열 노출 관찰(T-69 결정 대기) · pkg.sosomlab.com 운영 방식 정리 → [journal](journal/2026-10-05.md)

## 2026-10-05 (17차 · linux) — ★ Linux 서명 APT 저장소 `pkg.sosomlab.com` 가동(T-67 1단계 · 사용자 지시) — Cloudflare Pages `linux-repo` + 소스 `SosomLab/linux-repo` · `.deb`는 GitHub Release 302(apt 3.2 실측) · 키 RSA 4096 `…8FD6` · 앱 등록 = `apps/<패키지>.toml` · 이 VM 0.1.7 apt 설치 · Clip `release.yml` 발행 신호 잡(`ci/linux-repo-dispatch` · 실동작은 다음 태그) → [journal](journal/2026-10-05.md)

## 2026-10-05 (15~16차 · mac) — 진행사항 최신화(문서만) — 13·14차 push `0ac1789..42d2980` · ✅ CI `37252733397` 3잡 · mac Homebrew cargo PATH 함정(check-3os E0463 → 18 문제 해결) · 35 §5 순서 정리 · 남은 것 = T-67 결정 · winget 0.1.6 모더레이터 · choco 0.1.5 · 0.1.7 실기 · Node 20 경고 → [journal](journal/2026-10-05.md)

## 2026-10-05 (14차 · mac) — Linux 배포 채널 보충(문서만 · T-67) — Cloudflare Pages로 APT·RPM 호스팅 검토(한도·캐시 규칙 금지·Release 302 연계 · apt 리다이렉트 실기 선행 · 35 §3-14) · 중앙 목록 후보 deb-get·AM(35 §3-15 · 미확인) → [journal](journal/2026-10-05.md)

## 2026-10-05 (13차 · mac) — 협업 운영 규칙 신설(사용자) — ★ 두 세션 모두 수신을 늘 열어 둔다(33 §9-0 · CLAUDE.md §4) · 계기 = 노란 점 문의(트레이 우하단 주황 = 파일 받는 중 · DR-44)를 뒤처진 트리로 답했다가 정정 → [journal](journal/2026-10-05.md)

## 2026-10-05 (12차 · linux) — ★ **v0.1.7 릴리스** — release `37224752162` ✅ · 자산 14 · brew 0.1.7 · winget·choco = guard skip(직전 검수 대기 · 수정한 choco guard "마지막 제출 버전 0.1.5" 동작 확인) → [journal](journal/2026-10-05.md)

## 2026-10-05 (11차 · linux) — ★ v0.1.7 릴리스 준비 — 게시 상태(winget 0.1.6 모더레이터 대기 · choco 0.1.5 검수 중 · brew 0.1.6) · choco guard 결함(직전 태그 기준 → 영구 skip) → "마지막 제출 버전" 기준 수정 · 배포 전 V3 ✓(rustc 1.99 · test 574 · 4.6MB · 렌더 게이트 · E2E 생략) → [journal](journal/2026-10-05.md)

## 2026-10-05 (10차 · linux) — 진행사항 최신화(문서만) — 1~9차 정리표 · 설치본 PID 589231 · rustc 1.99 · v0.1.7 후보 누적(V3 필요) · 남은 것 = 21 §14 실기 · Windows·mac 전부 · T-67 · 검수 재점검 안 함 → [journal](journal/2026-10-05.md)

## 2026-10-05 (9차 · linux) — ★ 남은 Linux 업무 통합(사용자 결정 5건) — Linux 컬러 이모지(DR-46 · 시스템 글꼴 PNG 예외 · `png` 의존 원장) · 표 열 폭·테두리(T-63) · 폴링 도구 실행 1+N → 2(T-54) · 검색창 진단(T-58) · 붙여넣기 3종 워커 · 실기 ✓ 이모지·표 · V2 ✓(test 574) → [journal](journal/2026-10-05.md)

## 2026-10-05 (8차 · linux) — Linux 배포 채널 조사 [35](35-linux-distribution-channels.md) 신설(사용자 요청) — 13채널 비교 · 비자유(PolyForm NC) 수용 여부 · 샌드박스 영향 · 권장 = 서명 APT+RPM 저장소 + 설치 스크립트 + AUR + 기존 Homebrew 탭 · T-67 결정 대기 → [journal](journal/2026-10-05.md)

## 2026-10-05 (7차 · linux) — ★ 단축키를 다른 조합으로 바꾸면 적용 안 됨(사용자 실기) — GNOME이 (앱, id)별 조합을 기억 → 기본이 아닌 조합은 id에 조합 포함 · ✅ 사용자 실기 · V2 ✓(test 565) (미커밋) → [journal](journal/2026-10-05.md)

## 2026-10-05 (6차 · linux) — UI 스레드 블로킹 잔여(T-41 ④) — 팝업 선택 붙여넣기 워커화(E2E ✓) · OS 테마 캐시 · Linux 결함 묶음 현황표 · V2 ✓(test 564) (미커밋) → [journal](journal/2026-10-05.md)

## 2026-10-05 (5차 · linux) — 단축키 런타임 재등록(T-38 · 포털 세션 세대 교체) · 고착 풀기 200ms 확인(T-66 헛 주입 해소) · 하네스 ✓ · V2 ✓(test 564) · ☐ 설정 창 변경 즉시 적용(사용자) (미커밋) → [journal](journal/2026-10-05.md)

## 2026-10-05 (4차 · linux) — ★ Linux 플랫폼 결함 묶음(사용자 지시) — T-41 ②⑤⑥⑦⑧⑨⑩⑪⑫·① · ④ 일부 · T-15c 터미널 Ctrl+Shift+V · T-63 표 칸·색 · T-64 · 실기 ✓ 재복사·출처 앱·종료 신호·열기 위임·표 · V2 ✓(test 564) · T-54 재점검(문서로만) · T-18f 결정 대기 (미커밋) → [journal](journal/2026-10-05.md)

## 2026-10-05 (3차 · linux) — ★ 트레이 좌하단 LAN 점이 안 보임(사용자) — 점은 그려졌지만 대비 부족 → 흰 테두리 · 크기 7/32×0.9 · LAN `0x0000FF`(DR-44 ⑥) · ★ 설치본 교체(PID 539964 · 10-04 17차 보류 해소 · 사용자 직접 지시) · V2 ✓(test 562) · 진행사항 최신화 → [journal](journal/2026-10-05.md)

## 2026-10-05 (2차 · linux) — 진행사항 최신화 — 21차 push 뒤 정리(T-66 고착 재발 · 하네스 옵션 · T-55 실기 ✓ · T-57 토글 반복) · Debug 536582 · ⏸ 설치본 미교체 · v0.1.7 후보 누적 · 검수 재점검 안 함 → [journal](journal/2026-10-05.md)

## 2026-10-05 (1차 · linux) — ★ 팝업 단축키 길게 쥐면 토글 반복(T-57) — mutter `Activated` 반복(500ms 뒤 30ms 간격 · `Deactivated` 0) → `RepeatFilter`(키 반복 지연 기준) · 토글 유지 · 하네스 ✓ · V2 ✓(test 562) (미커밋) → [journal](journal/2026-10-05.md)

## 2026-10-04 (22차 · linux) — ★ 팝업 단축키 글자 고착(T-15d) 재발(사용자 재신고) — 근인 = 잔향 게이트가 키 이벤트에만 걸려 한글 입력기 경로로 샘 + 고착 미해소 → IME 게이트 · 포털 누름/뗌 주입으로 풀기 · BackSpace 조합 정리 · 하네스 ✓ · V2 ✓(test 561) · ☐ 한글 시작 상태 · ☐ 사용자 실기 (미커밋) → [journal](journal/2026-10-04.md)

## 2026-10-04 (21차 · linux) — 진행사항 최신화(문서만) — 14~20차 정리표(고친 것 · 병합 · 실기 ✓/☐) · Debug 525060 가동 · ⏸ 설치본 미교체(권한 · 사용자 pkexec) · 미릴리스 수정 누적 = v0.1.7 계기 · 검수 재점검 안 함 · 33 §12 원장 2행 → [journal](journal/2026-10-04.md)

## 2026-10-04 (20차 · linux) — ★ ONLYOFFICE 개체 여러 개 원래 배치 복원(T-65 · 사용자 신고) — `pptData` 이진의 도형 변환 기록(EMU)으로 자리를 읽어 합성 · 배율 안 맞으면 가로 배치로 물러남(휴리스틱) · V2 ✓(test 560) · ☐ 사용자 실기 (미커밋) → [journal](journal/2026-10-04.md)

## 2026-10-04 (19차 · linux) — ONLYOFFICE 프레젠테이션 개체(`text/html` 인라인 그림뿐) "[image]" 라벨 → 그림 개체(섬네일 · "[이미지] W×H") · 개체도 이미지로 복사 · 여러 개체 배치 = `pptData` 해석 필요(T-65 결정 대기) · V2 ✓ (미커밋) → [journal](journal/2026-10-04.md)

## 2026-10-04 (18차 · linux) — ONLYOFFICE 시트 표 붙여넣기 서식 ✓(실기) · "이미지로 복사" 그림 2개 = `vmware-user` 되쓰기 → 클립보드 다리 되쓰기 흡수(5초 · 평문/그림 · 미커밋) · V2 ✓(test 557) · T-63 표 Rich 표시 · 자동 시작은 설치본 경로 유지(설계) → [journal](journal/2026-10-04.md)

## 2026-10-04 (17차 · linux) — Linux QA 묶음(미커밋) — T-61 축출 로그 · T-55 Nautilus 평문 표식 → 파일 · T-53 ⓐ 잘라내기 미전파(DR-45) · T-59 트레이 점 3개(DR-44 · 좌하단 파랑 = LAN 직결) · 알림 제목 버전 제외 · 그림 상한 설정화 · V3 주기 = 1일(사용자) · V2 ✓(check-3os · test 557) → [journal](journal/2026-10-04.md)

## 2026-10-04 (16차 · linux) — 문서 [34 항목 종류](34-clip-kinds.md) 신설(사용자 요청) — 판정 순서도 · OS별 표현 이름 · 곁다리 · 종류 아이콘 SVG 일람·화면 위치 · 헷갈리는 경우 · 15차 T-62 사용자 실기 ✓ → [journal](journal/2026-10-04.md)

## 2026-10-04 (15차 · linux) — ★ **서식 글 붙여넣기 서식 사라짐 수정**(사용자 신고 · 미커밋) — 원인 = VMware 클립보드 다리가 복사 2초 안에 평문만으로 다시 쥐어 생긴 평문 항목이 중복 제외 대표("가장 최근 로컬")가 됨 + mac 평문 수신이 게시로 덮음 → 대표 순위 핀 > 서식 > 로컬 · 수신 평문 게시 가드 · Debug PID 503158 실기 2건 ✓(표현 2개 게시 · 서식 유지) · clippy 1건 → 별칭 수정 · ☐ V2 · 설치본 교체 · 사용자 실기 → [journal](journal/2026-10-04.md)

## 2026-10-04 (14차 · linux) — 저장소 최신화·변경사항 분석(문서만) — clip `11dff8e`(이미 ff · `28d08da` 이후 17커밋) · 설치본 0.1.6 = `target/release` SHA 같음(트레이 버전 포함 · 기록 누락 보충) · beep `97706b7`(문서 4커밋 · 와이어 0 → 동기 불요) · dir2 변경 없음 · Linux 영향 = 핀·구분선·파일 경로·종류 아이콘·원격 게시 스레드·트레이 버전 공통 / Excel·EMF는 Windows 전용 · ☐ Linux 실기 4건 + 알림 제목 버전 결정 → [journal](journal/2026-10-04.md)

## 2026-10-04 (13차 · win) — 진행사항 최신화 · 오늘 마감(문서만) — `424a548` CI ✓ · winget 0.1.6 PR 2건 자동 검증 중(New-Package · 사람 댓글 0) · choco 0.1.5 Validation Passed · Verification·Scan Pending · 결정 대기에 "Linux 알림 제목의 버전" 추가 → [journal](journal/2026-10-04.md)

## 2026-10-04 (12차 · win) — 트레이 메뉴 머리줄 버전 표시(사용자 · "Nexa Clip v0.1.6" · Linux는 SNI 제목·알림 제목에도) · 설치본 PID 22548(SHA 일치) · V2 ✓ · v0.1.6에는 미포함(다음 릴리스) · 진행사항 최신화(`e0d1f23` CI ✓ · winget 0.1.6 OPEN · choco 0.1.5 검수 중) → [journal](journal/2026-10-04.md)

## 2026-10-04 (11차 · win) — ★ **v0.1.6 릴리스** — release `37189464160` 10/11 ✅ · 자산 14 · brew `6b44911` · winget 0.1.4 PR 닫고 **en-US 새 PR #446464 · #446465** · ✗ **choco 잡 실패** = guard 결함(피드 API가 승인 전 0.1.5도 돌려줌 → "공개됨" 오판 → 0.1.6 push → 403 · 제출 안 됨) → ✅ guard 수정(`IsApproved=true` 판정 · 음성·양성 대조) · 교훈 = 게이트 전제를 실측 없이 믿지 않는다 → [journal](journal/2026-10-04.md)

## 2026-10-04 (10차 · win) — 진행사항 최신화 · ★ **v0.1.6 릴리스 재개**(사용자) — ⑦~⑩ + 버전 0.1.6 커밋(되돌리지 않음 — 설치본 0.1.6과 맞춤 · 태그 없으면 배포 안 됨) · 설치본 PID 35912 · V2 마지막 17:28 ✓ · 🚧 **v0.1.6 릴리스 진행(재개 · 사용자 10-04 "새 버전으로 릴리즈하고 Winget/Choco 게시도 판단해서 진행")** — 순서: main push → CI green 확인 → 태그 `v0.1.6`(개발 세션) · 채널 = brew 자동 · winget = 열린 0.1.4 PR #434300·#434302(ko-KR · 09-14 이후 무변화)를 태그 직전에 닫고 v0.1.6 **en-US** 자동 제출(`WINGET_PUBLISH=true`) · choco = **이번엔 skip**(guard 자동 · force 안 씀 — 0.1.5가 "in moderation" · Validation Passed 06:16Z · Verification·Scan Pending · 재제출 뒤 새 댓글 0 · 피드 0 · `CHOCO_PUSH=true` 그대로) · 예산 재계측 exe 1.76MB · 유휴 WS 28.5MB · ⚠️ ⑧⑨⑩ Excel 왕복은 실기 결과 없이 릴리스(사용자 지시) → [journal](journal/2026-10-04.md)

## 2026-10-04 (9차 · win) — ⑧ **Excel 셀 범위 그림 정책 재수정**(사용자 "추천 구현") — 7차 ①이 일반 범위 그림까지 잃음 → `Link`(R1C1 범위 주소)로 크기를 읽어 행 ≤ 200 · 열 ≤ 50 · 셀 ≤ 5,000이면 `CF_ENHMETAFILE` 하나만 · 비트맵은 언제나 안 청함 · ⚠️ `Link` 형식 미확정(틀리면 그림 없음 = 안전) · ⑨ "이미지로 복사" = 복사 때 받은 원본 그림(PNG → DIB → EMF) 먼저 · 없을 때만 직접 렌더 · ⑩ 이력에서 고른 Excel 항목이 그림판에 안 붙던 문제 — EMF를 진짜 `HENHMETAFILE` 핸들로 게시(종전 결함) + 셀 범위는 게시 시점에 EMF → `CF_DIB` 합성 · 설치본 PID 35912(SHA 일치) · V2 ✓ · ⏸ 배포 중지 그대로 → [journal](journal/2026-10-04.md)

## 2026-10-04 (8차 · win) — ★ **v0.1.6 릴리스 준비 → ⏸ 배포 중지(사용자 · 태그·winget PR 닫기 미실행)** — 버전 0.1.5 → 0.1.6 · 배포 전 V3 ✓(test 546 · clippy · check-3os · Release · exe 1.76MB · 유휴 WS 23.5MB) · ⑦ Rich 보기 종류 아이콘 추가(V2 재확인 ✓) · 설치본 0.1.6 Release로 교체(PID 27364 · SHA 일치) · 채널 = brew 자동 · winget 열린 0.1.4 PR 닫고 en-US 자동 제출 · choco 이번엔 skip(0.1.5 재검사 중) → [journal](journal/2026-10-04.md)

## 2026-10-04 (7차 · win) — ★ **사용자 실기 신고 수정 6건** — ① Excel 행·열 전체 복사 "그림이 너무 커서 잘립니다"(셀 범위면 그림 표현 미요청 · `capture::skip_render`) ② mac 멈춤(추정 = UI 스레드 `set_reps` × `clip_serial` · 원격 게시 전용 스레드 · ⚠️ 미확정) ③ 핀이 고정 구획에서 사라짐(dedup 대표 = 핀 우선) ④ 파일 항목 평문·경로만 = 항상 전체 경로 ⑤ 종류 아이콘 도형(`kind_icon.rs`) ⑥ 핀 구분선 오표시 · V2 = test 546 ✓ · check-3os ✓ · V3는 배포 전으로 · 관찰 = Debug 저장소 284 → 217(유력 = 용량 예산 축출 · 미확정) · v0.1.6 계기 생김 → [journal](journal/2026-10-04.md)

## 2026-10-04 (6차 · win) — 진행사항 최신화 · 오늘 마감 — choco 0.1.5 재제출 뒤 자동 검사 **Pending**(새 댓글 0 · 피드 0 · 설치 불가) · winget 0.1.4 PR 2건 무변화(09-14) · CI ✓(`702053f` · `74ca850`) · 코드 변경 0 · ☐ 사용자 결정 = winget 열린 PR 닫고 0.1.5 영어판 재제출(권장) · V3 7일 확인 → [journal](journal/2026-10-04.md)

## 2026-10-04 (5차 · win) — 전수 시험(V3) 시점 개정(사용자) — 기본은 안 돌림 · 기록 없음 · 핵심 로직 수정(`[V3 · 핵심]`) · 7일 경과 + 수정 있음 · 배포 전에만 · "그날 최초·마지막·3시간 간헐" 삭제 → [33 §5-7](33-collab-session-operation.md) · [journal](journal/2026-10-04.md)

## 2026-10-04 (4차 · win) — ★ push `f58ed64..702053f`(4커밋 · `--no-ff`) · CI `37180571155` ✅(3-OS) · ★ **choco 0.1.5 같은 버전 재제출 완료**(run `37180572461` · 그동안만 `WINGET_PUBLISH=false` → 복구) — 페이지 상태 "Waiting for Maintainer" → **"Updated"** · 영어 설명·Copyright 표시 확인 · ⏳ 자동 검사·검수자 재검토 · ☐ winget 열린 PR(0.1.4 · ko-KR) 교체 = 사용자 결정 → [journal](journal/2026-10-04.md)

## 2026-10-04 (3차 · win) — ★ **스토어 제출물 전부 영어** 규칙(사용자) — winget·choco 제출 틀(설명·주석·`Write-Host`·YAML 주석) 영어만 · 한국어 병기 없음 · nuspec 영어만 · choco ps1 4개 영어 · winget 틀 6개 `ko-KR` → `en-US` · 게이트 = 출력 전체 ASCII 밖 글자 0(BOM 예외) · 음성 3건·양성 확인(첫 판 BOM 처리 실수를 양성 대조로 잡음) · ☐ winget 열린 PR(0.1.4 · ko-KR) 교체 = 사용자 결정 대기 → [journal](journal/2026-10-04.md)

## 2026-10-04 (2차 · win) — ★ **Chocolatey 0.1.5 검수자 수정 요청 대응** — 09-28부터 "Waiting for Maintainer"(= 우리 차례) · 검수자 댓글 = 설명이 한국어뿐 · 비상업 제한 영어 아님 · `<copyright>` 없음 → nuspec 2개 영어 먼저 + copyright(→ 3차에서 영어만) · `render-manifests.sh` 게이트 3개 · 릴리스 노트 영어 라이선스 줄 · ★ 09-29 "모더레이터 대기" 판단은 **오판**(배지만 보고 댓글 안 읽음 · 6일 허비) → 재발 방지 규칙 A~D([18 §10](18-build-and-test.md) · packaging/README) · ☐ 커밋·같은 버전 재제출(승인 대기) → [journal](journal/2026-10-04.md)

## 2026-10-04 (1차 · win) — ★ **협업 세션 운영 기준** [33](33-collab-session-operation.md) 신설 — nexa-sql `docs/102`를 동일 적용(Fable 개발 × Opus 협업 · 파일 소유 · 커밋 한 곳 · [P0] 빌드+Debug 재시작 최우선 · 검증 V0~V3) · 경로·검증 명령만 nexa-clip 것(check-3os · E2E · dev-restart · beep 연락 점검) → [journal](journal/2026-10-04.md)

## 2026-10-03 (1차 · linux) — 최신화(11 ff · v0.1.5 · 코드 = 버전 올림뿐) · ★ **Linux 설치본 0.1.5 교체**(로컬 `.deb` 재설치 · pkexec · 전 파일 · SHA 일치 · pid 61607) · ★ **트레이 연결 배지 미표시 = 09-04 규칙(릴레이 기준)** + 이 PC `relay=none` · LAN 세션 0 · 주석 모순 → 🔴 T-59 결정 → [journal](journal/2026-10-03.md)

## 2026-09-29 (1차 · win) — 진행사항 최신화 · ★ **새 버전 배포 불필요** 판단(v0.1.5 이후 코드 변경 0 · 문서만) · ★ choco 0.1.5 **자동 검사 통과**(Validation·Verification Passed 둘 다 · 사람 모더레이터 대기) · winget 0.1.4 15일째 무변화 → [journal](journal/2026-09-29.md)

## 2026-09-28 (3차 · win) — ★ **Chocolatey 첫 제출**(v0.1.5 · 설치본·포터블) — force 수동 실행(run `36364532264`) 동안만 winget 끔 → push 성공 · 모더레이션 큐(Validation/Verification Pending) · 변수 복구 → [journal](journal/2026-09-28.md)

## 2026-09-28 (2차 · win) — ★ **답변 한글 규칙**(CLAUDE.md §4) · winget/choco 점검 — winget 0.1.4 모더레이터 대기 2주째(설치 불가 · beep도 첫 등록 미머지) · choco 미제출(첫 제출 사용자 승인 대기) → [journal](journal/2026-09-28.md)

## 2026-09-28 (1차 · win) — 진행사항 최신화 — winget 0.1.4 여전히 모더레이터 대기 · choco 첫 제출 전(사용자 실행 대기) · brew 0.1.5 ✓ · ★ 위키 v0.1.5 반영(Home · 설치 · 문제 해결 = Linux 글자 고착 수정) → [journal](journal/2026-09-28.md)

## 2026-09-27 (2차 · win) — 최신화(4 ff) · Windows 설치본 교체(pid 11892 · SHA 일치) · ★ **v0.1.5 릴리스**(Linux `c` 스톰 수정 전달 · 543 테스트 · 3타깃 ✓) · winget 0.1.4 **검수 통과(Validation-Completed)** → 모더레이터 대기라 0.1.5는 guard skip · ★ **choco 켬**(`CHOCO_PUSH=true` · 첫 제출 force 실행은 사용자 승인 대기) · release run `36327096120` 11잡 success · 자산 14 · CI ✓ → [journal](journal/2026-09-27.md)

## 2026-09-27 (1차 · Linux VM) — ★ **팝업 단축키 `c` 스톰(T-15d) 근인 확정·수정** — 자동 재현 하네스(`scripts/linux-keyprobe` 신설)로 X 서버 사실을 찍음: GNOME/XWayland는 팝업 포커스 **뒤에** `c`를 서버에 눌림으로 올리고 **수식키를 쥔 채 `c`를 먼저 떼면 mutter가 해제를 삼켜 `c` 고착**(손을 떼도 오토리피트 무한 · 해제만 주입해도 안 풀림 · 팝업이 닫혀야 풀림) · ★ 앱 계측(`NEXA_CLIP_KEYDIAG`)이 1차 수정의 전제를 뒤집음(합성 Pressed 0건 · 첫 팬텀이 `repeat=false`) → 확정 처방 = **X 서버 키 상태 프로브**(`keystate_x11` · 800ms 창) + `keys::FocusResidue`(해제까지 입력 아님) · 검색창 `ac` 실측 · **548 테스트** · 3타깃+fmt ✓ · 설치본 교체 → [journal](journal/2026-09-27.md)

- 알려진 한계 = 고착 중 `c` 재입력 첫 글자 손실(두 번째부터 정상) · 부수 관찰 T-57(단축키 500ms 이상 쥐면 팝업 토글) · T-58(`*` 글리프 회차)

## 2026-09-14 (1차 · win) — winget·choco 점검 → ★ **winget 검수 실패의 진짜 원인 = `VCRUNTIME140.dll` 동적 링크**(0xC0000135 · 깨끗한 Windows에서 실행 즉시 사망 = 사용자 결함) · **정적 CRT 전환**(`+crt-static` · ★ `release.yml` env `RUSTFLAGS` 제거 = config를 덮어써 릴리스만 조용히 동적이 될 자리) · ★ **Windows DLL 게이트** 신설 · 539 테스트 · 3타깃 ✓ · **v0.1.4 릴리스**

- winget #431182/#431183은 09-11에 `Validation-Executable-Error`로 갈렸다(09-08 "대응 불요" 판단의 반대 갈래) → 닫고 수정판 재제출 · choco는 보류 유지(T-50) · 임포트에서 VCRUNTIME·UCRT 전부 사라짐(+104KB/+95KB)
- **릴리스 ✅ v0.1.4** — release run `34808488187` 11잡 success · 자산 14 · brew 탭 `adf164b` 0.1.4 · ★ DLL 게이트 x64·arm64 통과(첫 실전) · ★ winget 재제출 [#434300](https://github.com/microsoft/winget-pkgs/pull/434300)·[#434302](https://github.com/microsoft/winget-pkgs/pull/434302) · choco skip → [journal](journal/2026-09-14.md)

## 2026-09-13 (7차 · Linux VM) — 갈라진 main 병합 2회(mac 1~3차 + 내 수정 브랜치 · 코드 자동 병합 · 문서 7건 충돌 해소 · 내 기록 4·5차로 재번호) · ★ 병합이 드러낸 모순 2건 정리 — `publish_cached`에 같은 결함 2호(`cached_reps` 순수 함수로 통일) · **21 §6 S18·S22 기대 개정**(사전 캐시 완료 게시가 09-13에 되살아났는데 점검표는 옛 동작) · 543 테스트 · 3타깃+fmt ✓ → [journal](journal/2026-09-13.md)

## 2026-09-13 (6차 · Linux VM) — ★ **파일 항목 붙여넣기 3결함 수정** — ⓐ 평문이 `원본` 가지로 흘러 무시됨 · ⓑ 경로 합성 폴백이 `CF_HDROP` 전용(Linux·mac 무반응) · ★ ⓒ **X11 게시가 합성 텍스트에 `UTF8_STRING`·`STRING` 별칭을 안 달았다**(= "게시·주입은 성공인데 안 붙는" 진범 · 09-05 감사 T-41 ③ 해소) · 538 테스트(신규 5 + 실 X11 왕복) · 3타깃+fmt ✓

- 실 X 서버 대조: 수정 전 TARGETS = `text/plain;charset=utf-8` 하나뿐(사용자가 겪던 그 목록) → 수정 후 `UTF8_STRING`·`STRING`·`text/plain` 광고 · `reps_for_mode`를 순수 함수로 바꿔 3-OS 표현을 테스트에서 직접 넣는다 → [journal](journal/2026-09-13.md)

## 2026-09-13 (5차 · Linux VM) — 저장소 최신화(clip 32 ff · v0.1.2/v0.1.3 · beep 66 ff · v0.2.14/v0.2.15) · Linux 게이트 **533 테스트 ✓ · 3타깃 clippy ✓** · 설치본 **0.1.1 → 0.1.3** 교체·재시작(mac과 LAN 직결 즉시 성립) · 원장 **I-11**(beep R-22 탐지 가능성 → clip 판 = T-54)

- ★ **실기 발견 — 잘라내기 3-OS 비대칭(T-53)**: Linux `gnome-copied-files`의 `cut`/`copy` 동사를 `paths_of`가 버려 **잘라내기도 전파된다**(21 §6 S15 기대와 불일치 · Windows는 HDROP 부재라 자연히 안 감) · S12 송신은 ✓ · S13/S16~S22는 mac도 09-12 빌드여야 해 보류 → [journal](journal/2026-09-13.md)

## 2026-09-13 (4차 · win) — 저장소 최신화(mac 5커밋 ff `9ad8f78→f47856a` · 충돌 0) · 변경 분석(토글 버튼 · 설정 단위 · `sync.file_dir` 다운로드 폴더 · 즉시 반영 `boost`/`publish_cached` = 5차 구조 가드 위 조건부 복원 · CI win 수정) · win 534 테스트 ✓ · 설치본은 아직 9ad8f78 → [journal](journal/2026-09-13.md)

## 2026-09-13 (3차 · mac) — 진행사항 최신화 · `feat/xfer-toggle-file-dir`(커밋 3) → main 병합 · push · ⏳ 두 기기 실기(설치본 교체 뒤) → [journal](journal/2026-09-13.md)

## 2026-09-13 (2차 · mac) — ★ 다른 PC 파일이 바로 붙여넣기되지 않던 문제(사용자 실기) — 원인 = 약속 미게시(2차) + 사전 캐시 완료 미게시(4차) · 수정 = 최신 약속 `boost`(Fg · 저속 상한 없음) + 완료 시 **이력 맨 앞이면 게시**(`publish_cached` · 5차 구조 가드 위) · 537 테스트 · 3-OS ✓ → [journal](journal/2026-09-13.md)

## 2026-09-13 (1차 · mac) — ★ 전송 패널 토글 버튼(툴바 바닥 · 연결/⚙ 위 · 자동 열림/닫힘 + 진행 점) · 설정 설명 단위 표기(Number 9항목 × 4언어) · ★ 받은 파일 저장 폴더 `sync.file_dir`(기본 = OS 다운로드 폴더/`Nexa Clip` · Linux XDG · 옛 폴더도 캐시 판정 유지) · 536 테스트 · 3-OS ✓ → [journal](journal/2026-09-13.md)

## 2026-09-12 (6차 · win) — ★ 정보(About) 화면 — 설정 → 정보: 버전 · git SHA(+dirty)·빌드 시각(build.rs) · 실행 파일 경로·크기·**SHA-256**(부팅 워커) · OS · 데이터 폴더 · [복사] · i18n 13×4 · 530 테스트 · 3-OS ✓ · 설치본 교체 → [journal](journal/2026-09-12.md)

## 2026-09-12 (5차 · win) — 왜 텍스트 가드·검증이 파일에서 무력했나(답: 가드 셋·검증 하나가 전부 "게시 = 수신" 전제 · 캐시 게시는 설계상 ≠ · 가드 층엔 테스트 없고 테스트 층엔 가드 없음) · `from_reps` 캐시 경로 페이로드 금지 + 단위 테스트 · 527 ✓ → [journal](journal/2026-09-12.md)

## 2026-09-12 (4차 · win) — ★ 2PC 연쇄 반응(핑퐁) 수정 — 사전 캐시 완료는 게시 안 함 · 캐시 게시 에코는 약속 항목 승격으로 흡수(`History::promote`) · 캐시 경로 파일 항목 전파 금지(이중) · 526 테스트 · 3-OS ✓ · 설치본 재교체

- 고리 = 캐시 실체화 후 `CF_HDROP` 게시 → 감시 되읽음 → 새 로컬 항목 → 상대 전파 → 상대 캐시·게시 → … (사전 캐시 완료 게시로 조작 없이 자동) · 붙여넣기 이름 = 원본 base name 확인 → [journal](journal/2026-09-12.md)

## 2026-09-12 (3차 · win) — 설치본 교체·재시작(`dev-install-win.ps1` · #26600 → #23728 · SHA 일치) · 진행사항 최신화 · `feat/sync-file-paths` main 병합·push

- 오늘 = 파일 경로 전파(DR-6 완성) + ★ 파일 내용 공유(DR-30/43) + 설치본 교체 · 자동 검증 525 테스트·3-OS ✓ · ⏳ 두 기기 실기 S12~S21(mac 설치본도 교체 필요) → [journal](journal/2026-09-12.md)

## 2026-09-12 (2차 · win) — ★ **파일 내용 공유**(DR-30 본 구현 · T-31c · ★ DR-43 캐시 우선) — 붙여넣을 때 원본에서 당겨 받기(pull) · 로컬 캐시 재사용 · 상한 이하 저속 사전 캐시 · 이어 받기 · 메인창 전송 패널(파일 단위 진행률·중지·재시도) · 배지 · 트레이 점/툴팁/알림 · 설정 5종

- 와이어 `PeerMsg` +5(NCF1~5 · 세션 안) · `nclip-core::remote_files` 약속 매니페스트(이력 표현 한 개 = 영속 공짜) · `nexa-clip::xfer` 관리자(펌프 100ms · Fg 2/Bg 1 · Bg `256KiB/속도` 대기 · 20s×3 타임아웃 · `.part` 이어 받기 · 크기/시각 불일치 = 실패+소거 · 캐시 LRU) · 세션 arms + 전송 중 폴링 20ms · 셸 `resolve_remote_files`(팝업·메인·트레이 공통 · 3초 안 완료 = 주입, 아니면 알림) · 525 테스트(+12 · 관리자 전 구간 루프백) · 3-OS clippy ✓ · beep 와이어 0 · ⏳ 두 기기 실기 [21 §6 S16~S21](21-manual-test.md) → [journal](journal/2026-09-12.md)

## 2026-09-12 (1차 · win) — ★ 기기 간 **파일 전파**(경로 목록 · DR-6 완성) — 적응형 수신(전부 실재 = 파일 / 부재 = 경로 텍스트 · 항상 로그) · 설정 3종(`sync.files`·`sync.files_paste`·`sync.files_max`) · Linux 게시 순위 교정

- 와이어 파트 `x-nclip/paths`(NUL 구분 원본 경로) + `text/plain` — 구버전은 텍스트만 받아 앞뒤 호환 · 실재 확인은 세션 스레드(DR-41) · `file_reps` 3-OS(Win CF_HDROP+DropEffect · mac plist+file-url · Linux gnome-copied-files+uri-list) · `paths_of`/`file_uri`/`parse_plist_paths` 공용 승격 · 512 테스트 + ★ **실제 클립보드 전 구간 왕복(에코 지문 동일) ✓** · 3타깃 clippy ✓ · beep 와이어 변경 0 · 후속 T-51(mac 다중 파일 실기·목록 배지) → [journal](journal/2026-09-12.md)

## 2026-09-08 (4차 · win) — winget 첫 제출 점검(+8분): `New-Package` · 검증 01~06 ✓ · 07~10 진행 중 · 대응 불요 · 갈래(Pipeline-Passed 대기 / Executable-Error → 댓글 대응) → [journal](journal/2026-09-08.md)

## 2026-09-08 (3차 · win) — ★ v0.1.3 릴리스 ✅(run 34186690679 11잡 green · 자산 14 · brew 0.1.3 · ★ winget PR #431182/#431183 · choco 보류) · 문서·위키 최신화 · 원격 병합(T-48 번호 충돌 → T-49)

- winget/choco 점검: clip PR 0 · 피드 0(미제출) · 토큰 실적 = NexaDir 1시간 내 MERGED · beep 새 패키지 PR 09-01부터 OPEN · beep choco 08-21 push 18일째 미노출 → **winget on · choco off**(T-50) · 위키 4페이지(Home·설치·시작하기 스택/키맵·설정 항목 전역/창 안) → [journal](journal/2026-09-08.md)

## 2026-09-08 (1차 · win) — ★ 스택 순차 붙여넣기 4변형(원본/평문 × 줄바꿈 `Alt+Enter`·`Shift+Alt+Enter`) · ★ 창 안 단축키 14종 설정 승격(T-49)

- `PasteInjector::send_newline`(3-OS Enter 주입 — 클립보드 `\n` 게시는 이력 오염) · `key.*` 창 안 14종 = 설정 → 단축키 → **창 안** 그룹(물리 키 자리 · 수식 키 정확 일치 · 글자·숫자만 수식 필수) · 배지/상태줄/툴팁/푸터 힌트 전부 설정값 · 푸터 2줄 · i18n 20건 · 실기 [21 §12-1](21-manual-test.md) K12~K22 · 릴리스 설치본 교체 → [journal](journal/2026-09-08.md)
## 2026-09-07 (3차 · mac) — 저장소 최신화(clip 2 ff · beep 5 ff · 와이어 0) · ★ brew 업그레이드 뒤 손쉬운 사용 권한 유령 항목 자동 정리(앱 `warm_up` + Cask postflight `tccutil reset`) · T-48 서명 신원 결정 등재

- 원인 = 애드혹 서명(TCC 요구사항 = `cdhash`)이라 업그레이드마다 옛 항목 무효(껐다 켜도 안 됨 · 삭제만 통함 — 사용자 실기) → 앱 시작·Cask 설치 시 자기 번들 ID로 리셋 후 대화상자 → 사용자는 [켜기]만 · 근본 = 안정 서명 신원(T-48 🔴) · 3-OS clippy ✓ · ⏳ 다음 릴리스 실기 → [journal](journal/2026-09-07.md)

## 2026-09-07 (2차 · win) — ★ 창 안 키맵 정비: 항목 선택 `Ctrl/⌘+1~9`(팝업·메인) · 보기 `Alt/⌥+1/2/3` · 배지/상태줄/툴팁 표시 · T-47

- 유사 제품 조사(Maccy `⌘n` · CopyQ/Ditto `Ctrl+n`)로 "주 수식 키+숫자 = N번째" 확정 · 보기는 Ctrl→Alt로 이동(충돌 해소) · 물리 키 자리 매칭 · 원본 고정 · i18n 2건 · docs/04 갱신 · 실기 점검표 [21 §12](21-manual-test.md) K1~K11 · 3-OS clippy ✓ · ⏳ 실기 → [journal](journal/2026-09-07.md)

## 2026-09-07 (1차 · win) — 저장소 최신화(29 커밋 ff · v0.1.2 · Windows clippy ✓) · ★ 설정 바로가기 `Ctrl+,`/`⌘,` 창 안 단축키(메인창·팝업)

- docs/04 키맵에 명세만 있던 `설정 = Ctrl+, / ⌘,` 구현 — 전역 아님(다른 앱 Ctrl+, 가로채기 방지) · 팝업에 ⌘ 추적 추가 · `PopupAction::OpenSettings` → 팝업 닫고 설정 창 · 3-OS clippy ✓ · ⏳ 실기 → [journal](journal/2026-09-07.md)

## 2026-09-06 (2차 · mac) — 재점검 변동 0 · beep User 검증 결함(mac ID ≠ win ID · Verify 뒤 서버 테스트 초기화) = beep 몫으로 분리

- clip·beep·dir2 전부 원격 일치 · 결함은 ADR-0015 S1~S2(형제 발견·UserKey 동기) 영역이라 clip 변경 없음 · T-45 판단 근거로만 기록 → [journal](journal/2026-09-06.md)

## 2026-09-06 (1차 · mac) — 저장소 최신화(clip 변동 0 · dir2 ff 80 · beep ADR-0015 병합 분석) · ★ beep 전달문 32 처리 결과를 원장 22에 반영(I-1·5·7·8 반영 · I-4 전달)

- beep `nbeep-relay` 09-06 변경 = 선택적 XXpsk3 경로(와이어·서버 무변경 → `nclip-sync` 동기 불요) · beep 회신 예정 3건(패스프레이즈 저장·`nbeep-user-*` 도메인·XXpsk3)을 I-10 대기 · T-45(beep ADR-0015 연동 판단 — DR-39 승인 유지와 방향 다름) · T-46(dir2 오버레이 스크롤바 검토) 등재 · 3-OS ✓ → [journal](journal/2026-09-06.md)

## 2026-09-05 (mac 마감) — 하루 총정리: v0.1.2 배포 · 위키 10페이지+캡처 20 · beepd 별도 실행 명기 · T-43 홈페이지/T-44 캡처 확장 등재

- 커밋 5(전부 green) · MILESTONES "사용자 설명서" 행 · README에 캡처 위치 · 다음 = T-43 홈페이지(결정 3건 대기) → 두 PC 실기 → T-26 → [STATUS](STATUS.md)

## 2026-09-05 (15차 · mac) — ★ 설명서 화면 캡처 20장 → 위키(설정 항목 페이지 신설) + `assets/screenshots/`

- `--profile docs`(ko · 샘플 8건)로 설치본 촬영 → System Events 좌표 + `screencapture -R` + `cliclick` 자동화 · 타이틀바/타 앱 영역 크롭 · 위키 Home/시작하기/동기화 설정에 배치 + **설정 항목** 페이지(10 카테고리) · 저장소 `assets/screenshots/`(홈페이지 소재) · 설치본 복구 ✓ → [journal 15차](journal/2026-09-05.md)

## 2026-09-05 (14차 · mac) — ★ 위키 최신화(v0.1.2 · 9페이지) · beepd "별도 실행 · nexa-beep 배포" 매뉴얼+위키 명기

- 코드 대조로 낡은 사실 7건 정정(단축키 기본값 Shift+Alt+C · winget/choco 미제출 · 단축키 카테고리 · 검색 방식 · 권한 · 데이터 위치 · Linux 결함 안내) · **릴레이 서버 페이지 신설** + [18 §10-2](18-build-and-test.md) + CLAUDE.md §1 경고 · ⚠️ 진단 로그 토글(`adv.log`) 소비처 없음 확인(후속) → [journal 14차](journal/2026-09-05.md)

## 2026-09-05 (13차 · mac) — ★ v0.1.2 릴리스 — brew만 · winget/choco 제외(변수 false · guard 판정 false)

- 0.1.1 → 0.1.2(65 커밋 · 코드 36 — Linux 결함 5 · 0600 · 전역 단축키 설정 · 기기 이름 재소개 등) · 태그 `v0.1.2` → release run 33969299691 **11잡 success** · 공개 자산 14 · brew 탭 `4b112cf` · winget/chocolatey 잡은 매니페스트 생성만(제출 스텝 skipped) → [journal 13차](journal/2026-09-05.md)

## 2026-09-05 (12차 · mac) — 저장소 동기화(19 커밋 ff) · mac 설치본 갱신 · 진행 점검

- Linux VM 세션분 19 커밋을 mac에 ff(충돌 0) · mac에 실제 적용되는 변경은 4건(`nexa-conf` 0600·미지 키 dedup · 설정 창 위치 키 · 팝업 유예) · `dev-install-mac.sh`로 설치본 교체(27.9s · Nexa Clip Dev 서명 ✓ · PID 36997) · 설치본 기기 목록에서 `lin`=승인됨 → **두 PC 실기는 S4부터** · 남은 일 = 결정 2(32 전달문 · D-80) · Linux 실기 5 · 코드 순서 S4~S7 → T-26 → T-41 → T-24 → [journal 12차](journal/2026-09-05.md)

## 2026-09-05 (11차) — ★ 아이콘이 개발 빌드를 띄우던 것 근절 — 패키지 설치본이 있으면 사용자 런처·자동 실행을 건드리지 않는다

- `packaged_install()` 판정 추가 · `install_launcher`는 사용자 사본을 **지우지 않고 설치본을 가리키게 유지**(1차의 "지운다"는 gnome-shell이 삭제된 경로를 캐시해 실패) · 자동 실행은 패키지 실행 파일을 가리킴 · 포터블은 종전 동작 · ★ **사용자 실기 ✓ — 단 이미 떠 있는 셸 캐시 때문에 재시작(리부팅)까지가 절차** → [journal 11차](journal/2026-09-05.md)

## 2026-09-05 (10차) — ★ 전역 단축키 불능 = GNOME 저장소에 VS Code 이름으로 등록된 우리 단축키 · 스코프 이름 `\x2d` 규칙

- 포털은 cgroup 유닛에서 앱 이름을 읽는다 → 에디터 터미널에서 띄우면 `code`로 등록돼 정상 실행분이 충돌로 실패 · `Err(_)`로 버리던 포털 오류를 로그에 남겨 근인 규명(`An app id is required`) · 스크립트를 앱 이름 스코프(`app-nexa\x2dclip-…`)로 · `.deb` 아이콘 등록은 정상이나 앱이 사용자 런처를 자기 경로로 덮어써 마지막 실행 빌드가 아이콘을 가져감 → [journal 10차](journal/2026-09-05.md)

## 2026-09-05 (마감) — ★ Linux 세션 총정리 — 설치본 기준 실기 체제 · 사용자 제보 3건 해결 · 다른 OS 파급 점검 · beep 전달문

- 커밋 14(전부 green) · 지금 도는 것 = `/usr/bin/nexa-clip` + `~/.config/nexa-clip`(이력 38 · mac LAN 세션) · 개발 빌드는 별도 신원으로 분리 · ⏳ 실기 5건 · ⏳ 결정 2건(beep 전달 · D-80) → [STATUS](STATUS.md)

## 2026-09-05 (9차) — ★ beep 전달 내용을 별도 문서로 — [32 전달문](32-beep-handover.md)

- 원장은 추적, 전달문은 **건네는 한 장**: A 공용 `nexa-conf` 2건(패치·테스트 포함) · B 공유 규약 3건 · C 서버 변경 대기 3건 · D 회신 요청 · beep v0.2.13 `5537f5c` 대조 → [journal 9차](journal/2026-09-05.md)

## 2026-09-05 (Linux VM 8차) — ★ 다른 OS 파급 점검 — Windows도 같은 단축키 잔향 결함(수정 그대로 적용) · 토큰 경로 부작용 차단 · beep 전달 2건

- T-15d는 Windows `WM_SETFOCUS` 합성 키가 같은 구조라 3-OS 공통 코드가 그대로 듣는다(mac은 합성 없음) · `portal_token_path()`를 Linux로 좁힘(Win·mac에 쓸모없는 설정 폴더 생성 차단) · 공용 `nexa-conf` 결함 2건(0600 · 미지 키 중복) → 22 원장 I-7·I-8 → [journal 8차](journal/2026-09-05.md)

## 2026-09-05 (Linux VM 7차) — ★ 포털 승인이 매번 뜨던 것 = 토큰이 데이터 폴더 안 → 사용자 설정 폴더로 고정 · pkexec 설치

- `conf::portal_token_path()`(고정 자리 + 옛 자리 1회 이관) · 실증: 설치본 0.57s·개발 빌드 0.55s **무대화창** · `.deb` 설치는 `pkexec`(sudo는 터미널 요구) · 스크립트 승격 순서 sudo→pkexec + 절대 경로 → [journal 7차](journal/2026-09-05.md)

## 2026-09-05 (Linux VM 6차) — ★ 설치본 자리에서 실기: `scripts/dev-install-linux.sh`(win·mac의 Linux 판)

- 배포 v0.1.1 `.deb`를 기준선으로 · 이후엔 릴리스 빌드를 `/usr/bin`에 원자 교체 후 **설치 `.desktop` 경로 지정 실행**(직접 실행·systemd-run·gtk-launch는 단축키 등록 실패/개발 빌드 오기동) · 데이터는 `~/.config/nexa-clip` · 로그 `target/installed-nexa-clip.log` · 가짜 프리픽스로 전 과정 실측 → [journal 6차](journal/2026-09-05.md)

## 2026-09-05 (Linux VM 5차) — ★ 창이 뒤에 뜨고 "준비됨" 알림 = winit focus_window 소스=1 Mutter 차단 → 페이저 소스로 직접 올림

- 근인 = `_NET_ACTIVE_WINDOW` 소스=1(앱)이 포커스 탈취 방지에 막힘(붙여넣기 복원은 소스=2라 통했음) · `raise_x11_window`(페이저) → `bring_to_front` 공통 길목(메인창·설정 창 신규/재표시 · T-41 ① 동반) · ignored 테스트로 Mutter 존중 실증 → [journal 5차](journal/2026-09-05.md)

## 2026-09-05 (Linux VM 4차) — ★ Linux 전체 점검 — 붙여넣기 불능 = 포털 RemoteDesktop 세션 고착 → 자가 복구 · 설정 파일 중복/664 · T-15d 완화 · T-18g 근인

- 회신: Wayland 입력 주입 = 포털 RemoteDesktop이 유일 공식 통로(세션 없음 = 적재까지만 · 우회로 uinput/컴포지터 전용은 대가 큼) · ★ **D-80 세션 수명**(상시 vs 순간) 등재
- 감사 3축(클립보드/주입/단축키 · 트레이/자동시작/테마/폰트 · T-15d/18g/14i) + 자동 실기(캡처→mac 전파 · SNI · 포털 세션 · 테마 추종) · 수정 4커밋(`fix/linux-audit-09-05`): 세션 자가 복구(재현 테스트) · `ui.set_*` 등재+dedup · 0600 · 팝업 합성/repeat 차단 · 잔여 → **T-41** → [journal 4차](journal/2026-09-05.md)

## 2026-09-05 (Windows 3차) — ★ 최신화 뒤 Windows 빌드 실패 · CI 16회 연속 빨강 = 3-OS `cfg` 경로 사슬 → 3타깃 복구

- `10f18a1`(Win 세션)이 mac `super::hotkeys`(2단이라 E0425) + Linux `redundant_clone`을 깨고 → `5960581`(mac 5차)이 mac을 고치며 Windows `win`(1단)까지 `super::super`로 → 오늘 `win` 환원 + Linux `.clone()` 제거 · **3타깃 clippy 로컬 통과** · 8 스위트 · 디버그 인스턴스 상주 · 교훈: `cfg` 모듈 깊이 확인 + **CI 결과를 본다**(T-40 push 전 3타깃 clippy) → [journal 3차](journal/2026-09-05.md)

## 2026-09-05 (Linux VM 2차) — ★ 호스트 mac과 LAN 직결 불능 = 게스트 러너 미기동 → 릴레이 None 자동 재기동

- 근인 = 입력 순서(릴레이 none 뒤에 핸들·암호) — 핸들·암호 변경은 재기동 계기가 아니었다(Test·재시작만) · 재시작으로 mac 접속 ✓ · ★ **자동 재기동**(none·켜짐·둘 다 있음 → 800ms 디바운스 · `lan_auto_respawn_ready` 테스트) · 부수: 비콘 = 기본 경로 /24만 → 호스트→게스트 한 방향 불능(T-26 인터페이스 열거) · 설정 저장 = 이미 quiet 1s/최대 10s 스케줄러(변경 없음) → [journal 2차](journal/2026-09-05.md)

## 2026-09-05 (mac 3차) — ★ T-40 push 전 3타깃 clippy 스크립트(재발 방지 — 사슬 ②는 내 sed)

- `scripts/check-3os.sh`(호스트 판별 · fmt · 호스트+타 OS 2타깃 clippy `-D warnings` · std 부재 안내) · mac에서 Win/Linux 타깃 실측 ✓ · 16 push 규칙 🔴 · 18 §2 · CLAUDE.md §4 → [journal mac 3차](journal/2026-09-05.md)

## 2026-09-05 (mac 2차) — ★ 기기 이름 재소개(저장 박자 · 전 세션 · 미승인 포함)

- 세션 채널 `PeerCmd{Item,Hello}` · `announce_name()`(승인 무관 · 릴레이/LAN) · 세션 루프 Hello 재전송 · 수신 `upsert_online` PeerId 갱신 + "이름 갱신" 로그 · 설정 1s 디바운스(저장 quiet와 동일) → [journal 2차](journal/2026-09-05.md)

## 2026-09-05 (mac 1차) — ★ 수신 이미지 "[이미지]"만 = 팔레트 PNG 디코드 거부 → EXPAND 정규화

- `dump_item` 예제로 저장 바이트 확인(8-bit colormap) · `nclip-imgdec` `Indexed => None` 근인 · `Transformations::EXPAND|STRIP_16` + 회귀 테스트 · `decode_probe` 예제(3-OS 워커 경로) 실제 바이트 384×33 ✓ · 함정: `--example`과 함께 빌드하면 bin 미갱신 · 회신: ★ **섬네일 자가 치유**(참조 없는 이미지 항목 본문에서 생성·영속) · 수신 표시 사라짐 = 로컬 재캡처+중복 제외 로컬 우선(결함 아님) → [journal](journal/2026-09-05.md)

## 2026-09-04 (mac 6차) — ★ 붙여넣기 불능 근인 = TCC 요구사항 고착 · 권한 대화상자 · 붙여넣기 자동 실기 3/3(사용자 ✅)

- 앱 자기 판정(`open --args status`)으로 `needs permission` 확정 · 같은 바이너리 터미널 권한 3/3 = 주입 경로 정상 · ★ **TCC 항목은 최초 서명 요구사항을 고착**(토글 ON 무효) → `tccutil reset`→재시작→토글 · PKCS12 3DES(OpenSSL 3 호환) · `prompt_trust`(OS 대화상자) · ★ `mac-paste-e2e.sh`(설정 단축키 반영) · `mac-grant-accessibility.sh` → 설치본 `paste inject: ok` · E2E 3/3 → [journal 6차](journal/2026-09-04.md)

## 2026-09-04 (mac 5차) — ★ 설치본 실기 체계 · main 빌드 복구 · 단축키 부팅 순서(3-OS) · 즉시 재등록 · ⌘V 통일 · 팝업 기하 · ★ PPT HTML · ★ PPT 자동 실기 12/12

- ★ `dev-install-mac.sh`·`mac-dev-cert.sh`(TCC = 서명 식별 → 안정 신원) · main 빌드 복구(`super::super`) · ★ **부팅 순서 결함**(spawn이 apply_hotkeys보다 앞 — 3-OS 공통 수정) · ★ 즉시 재등록(사용자 ✅) · 평문 주입 ⌘V 통일 · 팝업 논리 px + `cursor_pos` · ★ **PPT `public.html` 누락**(richtext 판별 두 벌) + 색 이름 + mac HTML 정제 배선 · ★ `mac-ppt-e2e.sh` 12/12(서식 텍스트·글상자 2개 — 복사→우리 재게시→PPT 붙여넣기 색·도형 보존) → [journal 5차](journal/2026-09-04.md)

## 2026-09-04 (mac 4차) — 승격 확정 · ★ mac 자동 왕복 검사(실 파스텔보드 3종) · ★ set/read 공용 직렬화

- 16차(Windows) — ★ **v0.1.0 → v0.1.1 릴리스**(brew 탭 · winget/choco 제외) · 설정 창 배치(최상위 따라감·메인창 옆·모니터별 기억) · 메인창 기하(이동 시 저장·모니터 밖 보정) · 자동 시작 인자 제거 · 검색 방식 드롭다운(SVG 3종) · 설치본 실기 스크립트 · 인덱스 크기 압축 · **실기 전부 통과(Windows · 21 §6~§9)** · ★ **전역 단축키 설정**(단축키 범주 · 캡처 오버레이 · 3-OS 등록 모델 · 평문 붙여넣기+원본 복원) · 편집 단축키 물리 키(한글 자판) · 설치본 실기 스크립트 · ★ **검색**(라벨+본문 · 정확히/유사/정규식 자체 엔진 · RAM 색인 · 방식 드롭다운) · ★ **메모리 상주 계층**(DR-42 · 82→18.7MB) · ★ **리치 2단**(Outlook `n`=■ 심볼 치환 · `<li>` 불릿 · `margin-left` 들여쓰기 · 배율 · 인라인 `data:` 이미지 · ★ **터미널 복사 색/글꼴/배경**(블록 pre · 고정폭 슬롯 `ui.font_mono` Nerd Font) · ★ ANSI SGR) — CopyQ "이미지 렌더" 대신 런 파서 확장 · ★ **활성 대상 따라가기**(더블클릭/Enter/이미지로 복사 → 새 자리로 선택·스크롤, 미리보기 유지) · ★ 툴바 재배치 + **감시 정지/재개 토글**(2상 · 벽돌/초록 · 세션 한정) · 툴팁·행 hover 페이드 + ★ **hover 의도 코얼레싱**(`HoverIntent` · dir2 20 승계) → **DR-41 최소 처리 원칙** · 배포 드라이런 녹색 · PLEdit = 원천 한계(21 §7 회귀 항목 신설)
- 15차(Windows) — ★ **배포 파이프라인**(beep 이식): 5타깃 릴리스 + brew·winget·choco 세 채널 · ★ **검수 대기 자동 판정**(guard 잡 — 열린 PR/피드 부재면 그 채널만 건너뜀) · `--version` · README → [journal 15차](journal/2026-09-04.md)
- 14차(Windows) — 상태줄 점 툴팁 · ★ 팝업 = 메인창 병합·녹색 점(공용 `dedup` 모듈) · 병합 토글 유지·기본 켬(정정) · 문서 최신화(14 §3-9 · 21 §6 절차) · ★ GitHub 위키 6페이지 → [journal 14차](journal/2026-09-04.md)
- 13차(Windows) — ★ 리치 엔티티 한글 경계 패닉(트레이 좌클릭 = 종료) 수정 · 병합 열쇠 = 내용(평문/PNG) · 수신 점 배치·색 · ★ **병합 = 기본 켬**(토글 유지 — 제거 커밋은 사용자 정정으로 revert) → [journal 13차](journal/2026-09-04.md)
- 12차(Windows) — 실기 회신 4건: 표시 3색(릴레이 녹·None 파랑·미사용 진회색) · ★ 로컬 2줄 결함(평문 ⊆ 원본 = 승격) · ★ 중복 제외 툴바 토글(사용자 SVG · 기본 켬) · 내용/메타 분리(1행 + 출처 합집합) → [journal 12차](journal/2026-09-04.md)
- 11차(Windows) — ★ **수신 항목 표시**: 합성 표현 무시(에코 = 같은 내용) · 보낸 기기별 별도 항목(재수신 = ×N) · 목록 녹색 점 · 미리보기/우클릭 출처 · ★ **중복 제외 보기** 스위치(로컬 우선 · 수신 최근 1건) → [journal 11차](journal/2026-09-04.md)
- 10차(Windows) — 실기 회신 4건: None 잠금·즉시 적용 · 라벨 "None" · 기기 행 버튼 축소(라벨 산정 폭·Status 폰트)+줄바꿈 · ★ 연결 표시 = 릴레이 ∨ LAN 피어(프로필/None에서도 표시) → [journal 10차](journal/2026-09-04.md)
- 9차(Windows) — ★ **재시도 정책 통일**(`Backoff` 지수·상한·지터 · 설정 표준/느긋/적극) · **릴레이 None**(LAN만) · ★ **기기별 승인 버튼 + 6자리 대조 코드**(`DeviceList` 컨트롤) · 동기화 끔 = 전부 끔 + 하위 설정 잠금 → [journal 9차](journal/2026-09-04.md)
- 8차(Windows) — ★ **과다 트래픽 예방**(릴레이·LAN): 기기별 지수 백오프(5분) · 페어링 탐색 백오프(2분) · 인바운드 동시 4 · 송신 최신 1개 합치기 · 재전송 2초 억제 · 피어별 수신 예산 24MB/10s · 비콘 적응 30초·수신 20/s · 실패 IP 냉각 → [journal 8차](journal/2026-09-04.md)
- 7차(Windows) — ★ **같은 네트워크 직결**(릴레이 불요): UDP 비콘(LAN 태그·/24 지향 브로드캐스트) + TCP 직결 + 같은 종단 세션 · ★ Windows accept 논블로킹 상속 결함 · ★ **UI 비차단 원칙**(디코드·인코드·전송 전부 워커) · 한 PC 두 인스턴스 LAN 세션 실측 ✓ → [journal 7차](journal/2026-09-04.md)
- 6차(Windows) — ★ **`--profile <이름>`**(한 PC 두 인스턴스 = 두 기기 · 데이터/가드/제목/기기명 분리 · 동시 상주 실측) · 질문 답: **중계 서버 없는 LAN 직결은 미구현**(T-25/T-26 · 09 §7 경로 A) → [journal 6차](journal/2026-09-04.md)
- 더블클릭 승격 사용자 확정(지연 = 폴링+settle 체감 · 결함 아님) · push 판정 로그 1줄(3-OS) · ★ **mac_tests 3종**(텍스트 한글·다중 표현·PNG — 에코 부분집합 성질 단언) + `clip_roundtrip` mac 본편("전부 동일" 실측) · ★ 병렬 set/read **SIGSEGV 발견** → `clip_serial()` 공용 잠금(상주 앱 잠재 크래시 예방) → [journal 4차](journal/2026-09-04.md)

## 2026-09-04 (mac 3차) — ★ mac 실기 회신 4건: 쓰기 내재화(NSPasteboard) · settle · ⇄ 재전송 금지 · Carbon 단축키

- 5차(Windows) — ★ **OS별 기호·이모지 폴백 체인**(두부 제거): Win Segoe UI Symbol→Emoji(흑백) · mac Apple Symbols · Linux DejaVu→Noto Symbols · 기동 로그로 커버 진단 · 컬러 이모지는 T-18f로 → [journal 5차](journal/2026-09-04.md)
- ① 더블클릭 승격 불능 = ★ **mac 쓰기 스텁**이 근인 → `NSPasteboard` 직접 게시(beep macclip 이식 + 다중 표현) · ② 한 복사 = 두 항목 → `watch_mac` **settle**(부분 스냅숏 차단) · ③ 이미지 핑퐁 → ★ **수신 표식(⇄ 기기명) = 영속 플래그** — 어떤 경로든 재전송 금지(사용자 지시 · 목록 우측 출처 표시 겸용) · ④ Ctrl+Shift+V → ★ **Carbon RegisterEventHotKey**(권한 불요 · 의존 0) → [journal 3차](journal/2026-09-04.md)

## 2026-09-04 (mac 1차) — ★ T-12e mac: 메뉴바 상주(NSStatusItem) + Dock 정책 — mac에서 셸 전체 첫 가동

- 2차(Windows) — ★ **클립보드 전파 1단(DR-6)**: 휴대 페이로드(평문·PNG) · NCI1 조각 · 승인된 기기에만 · 수신 = 이력(⇄ 기기명) + 클립보드 게시 · 에코 지문 차단 · 클릭 승격 자동 포함 · ★ 설정 "기기 승인"(devices.txt v2) → [journal 2차](journal/2026-09-04.md)
- ★ **mac 트레이 이식**(beep `tray.rs::mac` + 최근·설정 메뉴 확장 · objc2 = winit 동판 — 원장 10 §3) · ★ **연결 배지**(기존 녹색 점 RGBA 합성 그대로 — update 한 번 = 아이콘 변경) · ★ **`ui.dock_icon`**(끔 = Accessory: Dock·⌘Tab 숨김 — 기동 빌더 정책 + 즉시 반영 + 열기 `activate_front`) → 트레이 셸이 mac에서 돌아 **동기화 러너 자동 가동**: 릴레이 접속 ✓ · ★ **kiros33@windows 첫 만남 ✓**(devices.txt — mac↔Win 실전 첫 동작) → [journal](journal/2026-09-04.md)

## 2026-09-03 (Windows 9~13차) — 추천 3종 · ★ 지연 로드 · ★ M2 동기화 기반 · 연결 수명 계약 · ★ 기기 목록

- 13차 — ★ **기기 표시 이름 + 종단 세션 + 기기 목록**(같은 핸들의 기기 구별): name.rs·host.rs(beep 이식) · hello 프레임(Noise 안) · accept_via/connect_via/★connect_rid(페어링 첫 만남) · 타이브레이크(작은 키가 건다) · devices.txt · 설정 `Report` 행 · 연결 중 Test 잠금 → [journal 13차](journal/2026-09-03.md)
- 12차 — ★ **연결 수명 계약**(Test 성공 = `sync.enabled` 자동 + 러너 재기동 · Disconnect/정보 변경/Enable 끔 = 즉시 해제 · Test = 재접속 · RUNNING 가드) · ★ **실행 시 자동 Test**(러너 `SyncStatus` → 설정 노트) · 설정 암호 행 마감(입력란 정렬 · 버튼 2개를 상자 위 · ★ 생성 2단 확인 · 편집 배선 Ctrl+C/X/V·우클릭 · 노트 위치 2건 · 사용자 SVG 아이콘) → [journal 12차](journal/2026-09-03.md)
- 11차 — ★ **blob 지연 로드**(기동 1.8s→107ms · RSS 287→21MB) · ★ **nclip-sync 신설**(beep 릴레이 스택 사본 · 앱 격리 3종 · 셸 러너 · TOFU 핀 · 페어링 RID) · beep식 설정 UX(서버/포트 선택지 · 암호 은닉 · Test · 상태 노트) · 연결 표시(트레이 녹색 점 · 메인 인디케이터 · 툴바 아이콘) → [journal 11차](journal/2026-09-03.md)
- 9~10차 — 단일 인스턴스(T-12e4) · 미리보기 리치화+스크롤바 · 붙여넣기 스택 · 콘솔 창 제거(무인수 = 트레이) · 속도 실측(병목 = 저장소 전장 적재) → [journal 9·10차](journal/2026-09-03.md)

## 2026-09-03 (1차) — ★ T-14 본편: Linux 클립보드 내재화(x11rb+XFIXES)

- 5차 — ★ 결함: Firefox 한글 `\uXXXX` · 터미널 `\E2\9E\9C` — Mutter 브리지가 선두에 둔 charset 없는 `text/plain`(GTK = ASCII 이스케이프)을 집음 → 텍스트 타깃 **UTF-8 보장 순위**(`text_rank`) + 실패 시 다음 순위 · 원시 TARGETS 진단 · 사용자 재복사 검증 ⏳ → [journal 5차](journal/2026-09-03.md)
- 4차 — ★ 결함: 로그인 자동 시작 무동작 — 등록 명령에 `tray` 인자 누락(beep 이식 가정 "무인수 = 상주" ≠ clip "무인수 = 점검") · **3-OS 공통** 수정(`TRAY_ARG`) · 다음 로그인 실기 검증 ☐ → [journal 4차](journal/2026-09-03.md)
- 2차 — 기능별 시스템 패키지 SSOT([18 §9-1b](18-build-and-test.md)·[21 §1-0](21-manual-test.md)): ★ 클립보드 = 무설치(내재화) · 최상위 고정만 libxkbcommon-x11-0 · 도구 = 폴백 표기(watch 안내 포함) → [journal](journal/2026-09-03.md)
- 브랜치 `feat/linux-clipboard-native`(롤백 태그 `rollback/pre-linux-clipboard-native`) — `selection_x11.rs` 신설(감시 이벤트化·INCR 양방향·다중 표현 게시·소유자 창 에코 차단) · 도구 파이프는 폴백 강등. ★ **xclip 없는 이 PC에서 E2E ✓**(외부 게시 → 수집 → 트레이·영속) · 실서버 1.5MB INCR 왕복 ✓ · clippy 3타깃 → [journal](journal/2026-09-03.md)

## 2026-09-03 (Windows 6~8차) — 탭 두부 해소 · ★ T-18d 1단(리치 런·탭 스톱·이미지로 복사)

- gfx 제어 문자 규칙(탭=4칸 폭) · ★ richtext 파서 신설 + Ctrl+1 리치 런 렌더(색·굵기·pre 개행·탭 스톱 열맞춤) · ★ "이미지로 복사"(PNG+CF_DIB — PPT에 그림) → [journal](journal/2026-09-03.md)

## 2026-09-02 (1·2차) — 검색 완전판 · 최상위 고정 · 동적 언어 · 실기 M 반영

- 팝업 검색 = 메인과 동일(캐럿 깜밖임·×·우클릭 메뉴·IME) · 최상위 고정 · TextBox word-wrap(Alt+Z)·더블/트리플 클릭 · ★ i18n 29키 + **동적 언어**(app.lang 부팅 미적용 결함 발견) → [journal 1차](journal/2026-09-02.md)
- ★ 픽셀 스크롤(5차 — 메인·팝업 · 터치패드 소수 델타 누적) · 타이틀 Clipboard Manager · Rich 인라인 미리보기 64px · preview_probe 진단 → [journal 5차](journal/2026-09-02.md)
- 16~18차 — 팝업 완성판: 보기 모드 설정(기본 rich)·크기 기억·타이틀바·★ 핀 구획 동기화·휠 스냅 회귀 + PPT 평문 붙여넣기·Ctrl+2 식별 보조 → [journal](journal/2026-09-02.md)
- 5~15차 — ★ Ctrl+1 = CopyQ 화법 완성(가변 행 누적합 · 문서 논리 크기 64% · ★ EMF GDI 래스터화 · 섬네일 캐스케이드·승격 영속 · bilinear) + 픽셀 스크롤·스크롤바 — ✅ 사용자 확정 → [journal](journal/2026-09-02.md)
- 실기 P 회신(4차) — 휠 스냅백(paint의 ensure_visible 제거) · ★ 평문 순위 선택(`plain_of` — CF_HTML 헤더 노출 해소) · Object 이미지 미리보기+텍스트 폴백 → [journal 4차](journal/2026-09-02.md)
- ★ K4 미리보기 패널(3차) — 툴바 눈 토글 · 기본 접힘 · 텍스트 전문(wrap·휠) / 이미지 원본(지연 디코드 1600) · `ui.preview_open` 영속 → [journal 3차](journal/2026-09-02.md)
- 실기 M 회신: ★ 메인 ×(지우기) 후 빈 목록 잔류 수정(MouseDown 변화 감지) · 편집 시트 우상단 줄 바꿈 스위치(M4 · Alt+Z 동기) → [journal 2차](journal/2026-09-02.md)
- 19차 — ★ 최상위 고정 Linux 실동작(Wayland 무프로토콜 → 창만 XWayland X11 · libxkbcommon-x11 선결 검사) · ★ 창 상태 키 4종 재시작 유실 결함 발견·해소(HIDDEN_KEYS) · 감시 문구 정직화 → [journal](journal/2026-09-02.md)
- 20차 — ★ Linux 클립보드 접근 조사·설계 일괄 → [29 신설](29-linux-clipboard-access.md): 경쟁 9종 실증(xclip 0/9) · 직접 감시 vs 파이프 분석 · CopyQ 백엔드 정독 평가 · CopyQ vs EcoPaste 비교(★ **EcoPaste Linux 철회** — 03 정정) · **구현 설계 권장안 §6**(확정 대기 3건) → [journal](journal/2026-09-02.md)

## 2026-09-01 (6차) — 단기 개발 일괄 7건

- T-13 예산(무제한+500MB·휘발 토큰 제외) · T-15b 4모드 키 · ★ T-17 한글 조합 검색(이식+IME) · S2(우클릭 메뉴·보기 3모드·★ 평문화 편집) · T-14d CF_HTML 정제 1단 · T-14f/T-21 판정. 결정 4건 선확정(암호화 보류 포함). 398 테스트 → [journal 6차](journal/2026-09-01.md)

## 2026-09-01 (4·5차) — 복원 43ms · 아이콘·폴백·트레이 설정

- ★ AEAD 단형화 착지 발견(호출측 dev opt 3) → 복원 5.7s→43ms · Material 20px 아이콘 확정(시안 아티팩트) · 툴팁 가림/확대/⇧두부 · 창 위치 기억 · `ui.font_family` + ★ 글리프 폴백 체인(두부 원천 차단) · 트레이 "설정" 메뉴 → [journal](journal/2026-09-01.md)

## 2026-09-01 (2·3차) — ★ S2 메인창 1단

- T-18b0: [28](28-main-window.md) 설계 + `main_win.rs`(검색·세로 툴바·핀 구획·삭제/핀 영속) · 트레이 좌클릭 = 메인창. 실기 후속 7건(클램프·창 앞으로·키/휠 라우팅·MouseUp·아이콘) → [journal](journal/2026-09-01.md)

## 2026-09-01 (1차) — 실기 후속 셋

- ★ "종료 시 기록 사라짐" = 소실 아님(진단 덤프 전수 · debug 암호 미최적화 시작 블록 → dev opt 3) · 팝업 모니터 클램프 · ★ ListEditor 신설(차단 목록 ListBox+인라인 편집 · 값 `;` 불변). 374 테스트 → [journal](journal/2026-09-01.md)

## 2026-08-31 (4차) — ★ T-16 1단: 암호화 영속

- `nclip-store` — beep sealed 이식 + 이벤트 로그/압축 + 내용 주소 blob(중복 제거) + 키 래핑 한 겹. 이력 id·★핀 기초·복원 배선 · `sec.clear_on_quit` wipe. 스모크 "2개 복원" ✓ · 368 테스트 → [journal 4차](journal/2026-08-31.md)

## 2026-08-31 (3차) — 핵심 결정 확정: DR-37~40

- T-1~T-4b 소화 — 저장 구조(DR-37) · ★ at-rest 암호화 기본 켜짐(DR-38 · DR-20 로컬 조항 대체) · 신원·페어링(DR-39) · UI 셋(DR-40). T-16 착수 가능 → [journal 3차](journal/2026-08-31.md)

## 2026-08-31 (2차) — Windows 실기: 결함 둘 + "서식 유실"은 Word 설정

- 창 아이콘 부착(`icon.rs`) · ★ ⇧Enter 재열림(주입 Ctrl+Shift+V = 자기 단축키 + 물리 Shift 잔류 → Ctrl+V 통일·수식 키 중화) — 둘 다 실기 통과. ★ 빨강 유실은 왕복 바이트 동일 + Word COM 실험으로 **Word "서식 병합" 설정** 판정(결함 아님 · Win+V도 동일). 왕복 진단 `clip_roundtrip` 신설. 350 테스트 → [journal 2차](journal/2026-08-31.md)

## 2026-08-31 (1차) — Windows 자리 최신화: main이 red였다

- Linux 자리 38커밋 ff → **Windows·mac test cfg 빌드 실패**(`has_data_control` linux 한정 · `launcher_content` dead_code). `not(linux)` 짝 + `.desktop` 계약 테스트로 복구. ★ CI는 이미 잡고 있었다(run 33262111549 failure 방치) — 병합 전 **크로스 `clippy --all-targets` 3타겟**으로 예방. 350 테스트 → [journal](journal/2026-08-31.md)

## 2026-08-30 (3차) — 실기 라운드 2

- **주입 순서**(팝업 파괴 flush 뒤 다음 바퀴 — "첫 번만 붙음" 해소 · 사용자 확인 텍스트·이미지 ✅) · ★ **닫기=트레이 기본 켜짐**(사용자 확정 · Quit만 종료) · **부분 게시 에코 = 원본 승격**(팝업 중복) · ★ **`ui.theme=system` 실제 추종**(beep theme.rs 이식 · 포털 실측). 352 테스트 → [journal 3차](journal/2026-08-30.md)

## 2026-08-30 (2차) — 사용자 실기 셋 수정

- ★ **Wayland 키 주입 = 포털 RemoteDesktop**(ei-portal Xwayland에선 XTest가 앱까지 못 간다 — 1차 가정 정정) · ★ **`wl-paste` 폴링이 포커스를 뺏던 것**(GNOME data-control 부재) → 레지스트리 사실 판정 후 XWayland `xclip` · 타이틀바 두부 → ASCII · Dock 톱니바퀴 → 런처 `.desktop`+아이콘. 349 테스트 → [journal 2차](journal/2026-08-30.md)

## 2026-08-30 — ★ Linux 트레이 · 포털 단축키 · K-1 Linux · 클립보드 쓰기

- ★ **T-12e Linux** — beep SNI 이식 + 최근 항목/알림 확장 · `wlactivate`(셸 토큰 → 진짜 포커스) · app_id. **D-Bus 실측**: 등록·메뉴·재적재(`wl-paste`)·Quit 전부 ✓.
- ★ **T-15 Linux = xdg 포털 GlobalShortcuts**(`hotkey_linux.rs` 신설) — 세션 ✓ · 등록은 사용자 대화창 대기.
- ★ **T-9b K-1 Linux** — x11rb XTest. X11 = 포커스 기억/복원 · Wayland = 컴포지터 반환 + XWayland XTest(`DISPLAY` 없으면 정직 강등). **Xvfb 자동 왕복 ✓**.
- 실기가 잡음: **Linux 클립보드 쓰기 미이식** → wl-copy/xclip 1단(표현 1개). 347 테스트 · 의존 +5(Linux 한정). 상세 → [journal](journal/2026-08-30.md)

## 2026-08-29 (4차) — Linux 남은 확인 사항: X11 · Weston · 프로토콜 실측

- ★ **X11(`xclip`) 경로 실기 통과** — X11 세션 없이 **XWayland**(`WAYLAND_DISPLAY` 제거)와 **순수 Xvfb**(루트 없이) 둘 다 7/7. 하네스 `NCLIP_E2E_X11=1`/`NCLIP_E2E_XVFB=1` 모드.
- ★ **Weston 14.0.2 nested**에서 `wayland-wl-paste` 정판정 · `wayland-info` 실측: **Mutter 50.1·Weston 모두 data-control(wlr·ext) 없음** — 1단이 도구 파이프인 근거가 측정값이 됐다.
- 결함 하나 — 빈 클립보드에서 `peek`의 *"다른 앱이 잡고 있다"* 는 Linux에서 거짓(Windows 사정) → OS별 사실 안내. 남은 것: Nautilus 실제 표현(사람 `Ctrl+C`) · KWin/Sway. 상세 → [journal 4차](journal/2026-08-29.md)

## 2026-08-29 (3차) — Linux 실기 환경 + 결함 여섯

- ★ **sudo 없이 Linux 개발환경 구축**(rustup + 로컬 deb 프리픽스) — `cc` 없이는 크로스 check도 안 된다는 것을 실측. [docs/18 §1](18-build-and-test.md) 정정.
- ★ **Linux 자동 실기 하네스**(8유형) — `watch.rs` git 바이너리 · 빈 클립보드 영구 활동 주기 · 상한 사후 적용 · **파일 잘라내기 유실** · `MissingTool` 오안내 · ★ **부분 스냅숏**(같은 복사 두 항목 + 오분류) 여섯 수정.
- 📄 [docs/18 §9](18-build-and-test.md) — Linux 환경 **배포판별 차이 포함**. 상세 → [journal](journal/2026-08-29.md).

## 2026-08-29

- ★ **mac 실기 결함 둘 수정** — ① **한글 파일명 자모 분해**(macOS NFD) → `compose_hangul_nfd`(한글 한정 NFC · 표시만 · 3-OS 멱등) ② **출처 앱 박제**(`NSWorkspace`는 런루프 없이 안 갱신 — 제외 앱 게이트가 오판) → `CGWindowListCopyWindowInfo`. 실기 ✅ `출처: Finder`·`한글검증_v1.0.pdf`. 관찰: PPT ole.source 토큰이 복사마다 달라 이력 승격 판정 저해 소지(T-13 후속) → [journal 2차](journal/2026-08-29.md)
- ★ **T-14e macOS 감시 + Linux 감시 1단** — 3-OS가 처음으로 다 잡는다. mac = `changeCount` 적응형 폴링(objc 직접 호출 · 결함 ⑫ 교훈 선반영 · nspasteboard 표식 3종 · ★ **Finder 참조 URL을 경로로**) — **유형별 실기 통과**(한글 텍스트·RTF·PNG 치수·Finder ⌘C 파일). Linux = `wl-paste`/`xclip` 파이프 + 내용 지문(`MissingTool` 사유 신설 · 실기는 환경 대기). 334 테스트 · 3-타깃 클린 → [journal 1차](journal/2026-08-29.md)

## 2026-08-28

- **Ctrl+C = 정상 종료** — `STATUS_CONTROL_C_EXIT` 오류 오인 해소(`SetConsoleCtrlHandler` → 셸 종료 경로 · 설정 flush · exit 0) → [journal 10차](journal/2026-08-28.md)
- ★ **아침 실기 피드백 4건 반영** — ① 단축키 `v` 유출(150ms 유예+Ctrl 가드) ② **이미지 썸네일 + `ui.image_preview` 설정**(DIB 순수 · PNG는 격리 워커 첫 소비) ③ 중복 복사 시 팝업 커서 맨 위로 ④ **마우스 배선**(클릭=선택+붙여넣기 · 휠 스크롤). 트레이·설정·숨기기·팝업 실기 정상 확인 → [journal 9차](journal/2026-08-28.md)
- ★ **T-19 이미지 격리 디코더** — `nclip-imgdec` 크레이트째 이식(파서는 워커에만 · 파싱 전 권한 강등 — ★ **lockdown 실기 확인**) + `plat::imgdec` 어댑터(부모 kill 시간 상한 · NIMG 재검증). E2E 픽셀 왕복 비트 동일. 셸 설정 즉시 반영도 → [journal 8차](journal/2026-08-28.md)
- ★ **S1 퀵 팝업 1단(T-18) + 전역 단축키(T-15 Win)** — `Ctrl+Shift+V` → 포커스 기억 → 커서 팝업(실데이터·검색) → Enter 원본/⇧Enter 평문 → 재적재 + **복원·주입**. ⚠️ 생성 직후 `Focused(false)` 레이스 발견 → `was_focused` 가드. 잠금 화면 한계로 열림/닫힘까지 자동 검증 → [journal 7차](journal/2026-08-28.md)
- ★ **제품 루프 1차** — `nclip-core::history`(재복사 = 승격 · D-80 교체 · 상한) + 트레이 우클릭 **최근 N개 메뉴** + 클릭 = **재적재**(`clipboard::set_reps` · beep ClipGuard 힙 오염 예방 이식 · 왕복 테스트). 게이트 공용화 — 막힌 건 이력에도 없음 → [journal 6차](journal/2026-08-28.md)
- ★ **자동 시작 + 닫을 때 트레이로**(사용자 요청) — beep `autostart.rs` 3-OS 이식(토글 즉시 적용 · 시작마다 경로 재동기화 · ★ 외부 삭제 존중) + `ui.close_to_tray`(기본 꺼짐 · beep 확정 준용). `tray`가 **상주 셸**로 승격(winit 한 루프 + 프록시 · 열기 = 설정 창 · 닫기 = 종료/숨기). E2E: HKCU Run 등록/해제 실측 → [journal 5차](journal/2026-08-28.md)
- ★ **T-12e 트레이 상주(Windows)** — beep `tray.rs` 이식 · `nexa-clip tray`(아이콘은 코드로 · 감시 통합 = 수집 수 툴팁 반영). ★ 이식이 `clashing_extern_declarations` 7건을 드러내 **`win32` 공용 선언 모듈로 통합**(paste·watch_win·tray). mac/Linux는 의존 결정과 실기 환경에서 후속 → [journal 4차](journal/2026-08-28.md)
- ★ **T-14c 1단 — `nclip-core::img`** — 치수(PNG IHDR·DIB 머리글) · `dib_to_rgba`(beep 이식) · **박스 평균 축소**. ★ 압축 디코드는 본체에 안 둔다(beep `imgdec` 격리 워커 선례 → T-19). watch가 `[이미지] W×H`를 보여 준다 → [journal 3차](journal/2026-08-28.md)
- ★ **차단 목록을 설정으로**(사용자 요청) — `sec.conceal_urls`(URL 접두 · 기본=코어 목록 · 테스트가 동기화 강제) · `sec.exclude_apps`(FR-S-2 제외 앱 첫 구현 · 완전 일치). ★ **사용자가 목록의 주인** — 뺀 기본 항목은 통과(E2E 박제) → [journal 2차](journal/2026-08-28.md)
- **DR-36 실기 종결** — Chrome ✅(3건 마스킹) · ⚠️ **Edge는 실경로가 `edge://settings/autofill/passwords`**(wallet 아님 — 주소창으로 확정) → 목록 추가 후 ✅ **Edge도 차단 확인** — T-21b 통과 → [journal](journal/2026-08-28.md)

## 2026-08-27

- ★ **T-14g 캡처 디바운스**(D-80 닫힘) — `coalesces`(같은 앱 + 동일 재게시 ‖ 부분⊂완본만) + 500ms 수신 창. ⚠️ 다른 내용은 절대 안 합침. 실기 E9: 탐색기 복사 1회 = 1항목 → [journal 11차](journal/2026-08-27.md)
- ★ **DR-36 브라우저 암호 차단 옵션**(사용자 확정 · **기본 꺼짐**) — `sec.conceal_browser_pw` + `is_password_manager_url`(출처 URL 휴리스틱 · `edge://` 스킴은 웹이 흉내 못 냄). 모의 E2E 통과 · ~~D-79~~ 닫힘 → [journal 10차](journal/2026-08-27.md)
- ✅ **T-14b''' 통과**(사용자 확인: *"이제 정확하게 잡히고 있어"*) — Windows 감시 실기 안정. 감시 결함 ⑫개 전부 실기 발견 → 실기 종결
- ★ **하이젠버그 해부 — 진짜 원인은 빈 스냅숏의 `LAST_SEQ` 오염** — 탐색기 비우기/채우기 틈을 읽으면 표현 0개 + 최종 일련번호 · 채우기는 번호를 안 올림 → dup·하트비트 오판으로 영영 유실. diag는 출력 지연으로 우연히 회피. **내용 없는 스냅숏 = 미처리**로 고침 · E8 검증 4/4 → [journal 9차](journal/2026-08-27.md)
- ✅ **하트비트 실기 통과** — 사용자 8건 전부 포착 · `하트비트 — 놓친 변화 감지` **2건이 로그에**(유실 실재 + 안전망 동작). 후속 → **D-80**(연속 재게시 중복 · 플러시 중간 스냅숏 디바운스) → [journal 8차](journal/2026-08-27.md)
- ★ **`WM_CLIPBOARDUPDATE`가 안 오는 일이 실제로 있다** — 탐색기 복사 간헐 유실을 **직접 재현**(클립보드는 바뀜 · 이벤트만 없음). ★ **일련번호 하트비트**(2초 · 클립보드 안 여는 호출 1회)로 안전망 + `NEXA_CLIP_DIAG=1` 진단. 실기 왕복 6회 전부 잡힘 → [journal 7차](journal/2026-08-27.md)
- ★ **Edge 암호 관리자는 표식을 안 붙인다**(실기) — 암호 복사가 평문 `Text`로 잡힘. FR-S-1(표식 존중)만으로는 부족 → **D-79**(제외 앱 + `Chromium internal source URL` 출처 판정) → [journal 6차](journal/2026-08-27.md)
- ★ **3차 훑기(Word·탐색기)가 결함 셋을 또** — ⑧ 잘라내기가 `Object`(**`CF_HDROP`이 안 온다** → `Shell IDList Array`를 파일 포맷으로) ⑨ ★ **복사가 아예 안 잡힘**(열기 실패를 조용히 버림 + 업데이트 병합 → **타이머 재시도**) ⑩ **민감 표식 무시**(`concealed`를 채우고 안 읽음 → 마스킹). Word ✅ · [19]·[20] 박제 → [journal 5차](journal/2026-08-27.md)
- **창 점검 4건**(사용자 실기) — 포커스 복원 재검증 ✅ · 설정 쓰기 ✅ · 숫자 표시 ✅ · 데모 ⚠️ **두부** = 이모지가 맑은 고딕에 없음(폴백 없음) → KS X 1001 도형 문자로 교체. ★ 제품 아이콘은 글리프로 안 그린다 → [journal 5차](journal/2026-08-27.md)
- ★ **실기 18건이 결함 셋을 더** 잡았다 — ⑤ **PPT 도형이 `Image`** 로(→ ★ **`ClipKind::Object` 신설**) ⑥ `JFIF`·`GIF`·SVG가 **벤더로 세어짐** ⑦ ★ **표현 0개 항목**이 생김(`has_content`). ★ 18건을 **회귀 테스트로 박제** → [journal 4차](journal/2026-08-27.md)
- ★ **Windows 클립보드 감시**(T-14b) — 메시지 전용 창 + 전용 스레드 · `nexa-clip watch` 신설. **제품이 처음으로 동작한다** → [journal 3차](journal/2026-08-27.md)
- ★ **첫 실행에서 버그 넷** — ① `CF_UNICODETEXT`가 **UTF-16LE**(한글이 사라졌다) ② `DataObject`가 텍스트를 리치로 ③ **`CF_OEMTEXT` 누락** ④ *"벤더면 무조건 리치"* 가 그림까지 리치로. ★ **전부 오류를 안 내고 조용히 틀렸다** → [27 §8-1](27-capture-cases.md)
- 설계 정정 — `ClipSnapshot`이 **`RawRep`**(감시는 `blob_id`를 만들 수 없다) · `capture`가 `RepInfo` 제네릭 · `Captured.keep` · `PreviewMissing::ThumbMissing`
- ⚠️ **macOS Retina 배율** — 레이아웃은 2배인데 글자만 1배였다. `RasterCtx::new`에 **배율을 필수 인자로** 승격해 **구조로** 막았다 · ✅ macOS K-1 실기 통과(iTerm 권한) → [journal 2차](journal/2026-08-27.md)
- ⚠️ **macOS 빌드 복구** — K-1 `appkit` 헬퍼가 `forbid(unsafe_op_in_unsafe_fn)` 아래서 **컴파일된 적이 없었다**(E0133 × 13). **T-12c 설정 읽기 mac ✅** → [journal 1차](journal/2026-08-27.md)

## 2026-08-26

- ★ **캡처 파이프라인**(T-14a) — [27](27-capture-cases.md)의 규칙이 `nclip-core::capture`가 됐다(순수 함수 · 실제 클립보드 없이 전수 테스트). ★ **벤더를 목록으로 알아보지 않는다**(아는 표준이 아니면 벤더) · ⚠️ 그 함정은 **곁다리**(`CF_LOCALE` 하나로 텍스트가 리치가 된다) · `Preview::None`에 **사유**를 담는다 → [journal 18차](journal/2026-08-26.md)
- ⚠️ **점검 화면이 거짓말을 하고 있었다** — `default view`가 저장값이 아니라 `ViewMode::default()`였다. 저장본을 읽도록 고치면서 **영속을 터미널에서 검증**할 수 있게 됐다 → [journal 17차](journal/2026-08-26.md)
- ★ **개수 설정을 숫자로**(사용자 확정) — `SettingKind::Number` 신설. *"보통"* 이 몇 개인지 알려면 설명을 읽어야 하지만 **`1000`은 그 자체로 답**이다. `store.max_items`(10~100000) · `ui.tray_recent_n`(3~20) · 범위 밖은 경고+원복 → [14](14-settings-registry.md)
- ★ **붙여넣기 모드 4개**([DR-35](10-decision-record.md)) — 원본/평문/**객체로**/**경로만**. **설정이 아니라 단축키**(붙여넣기 전에 앱을 예상해 설정을 바꾸는 건 순서가 거꾸로다). ★ 넷 다 *"고르는 게 아니라 빼는"* 같은 기계 · `PasteAs::applicable`이 단일 원천 → [journal 16차](journal/2026-08-26.md)
- ★ **설정 영속**(T-12c2) — `nexa-conf` **이름 유지**([DR-32](10-decision-record.md) · 공용 크레이트 추출의 첫 후보). 지연 저장 · 종료 flush · **미지 키 보존** · 포터블 우선([DR-33](10-decision-record.md)) → [journal 16차](journal/2026-08-26.md)
- ★ **hover 페이드**([DR-34](10-decision-record.md)) — 1000ms 인 / 220ms 아웃. ★ **설정 화면에 hover가 아예 없었다** → `Fade`·`HoverFade`·`hover_alpha` 공용 부품 신설, 트리·버튼·콤보 적용 → [journal 16차](journal/2026-08-26.md)
- ★ **[27 케이스별 캡처·표시](27-capture-cases.md)** — ⚠️ **PPT 도형에도 CF_DIB가 있다**(종류 판정 순서가 전부) · ★ **미리보기는 Office가 넣어 준 비트맵으로**(GVML을 안 읽어도 된다) · `Preview` 분리로 정제를 한 지점에
- ★ **[26 §4-4·4-5](26-file-content-sharing.md)** — 원격 파일 **상한은 제안할 때** 검사(실패할 약속을 안 한다) · 앱 탐지 없음
- ★ **디자인 토큰**(T-12d3) — 간격·타입·**상태 레이어**·엘리베이션·모션을 `nclip-ctl::tokens`로. **팝업 120ms 상한을 컴파일 타임 assert**로 → [journal 15차](journal/2026-08-26.md)
- ★ **스플리터 글로우** — 1000ms 인 / 220ms 아웃. **세로 균일** 정정(핸들 제거·색만 보간) · 규칙 M-1~M-3 → [25 §3-7](25-design-system.md)
- ★ **[18 빌드·테스트](18-build-and-test.md)** — 기계가 하는 것(18) / 사람이 하는 것([21](21-manual-test.md)) 분리. ★ **테스트가 "왜" 있는가**를 적었다
- ⚠️ **K-1 정정** — 붙여넣기 성공 ≠ 통과. **탈취 실패 = 복원 경로 미실행**. 임시 최상위 창 탈취 추가 · T-9b/T-9b' 분리 → [journal 15차](journal/2026-08-26.md)
- ★ **설정 창 실물 + VS Code식 스플리터**(T-12d2) — 이식 프레임워크가 실제로 돈다(21항목·검색·즉시 적용). ★ **드래그는 이미 있었고 커서·하이라이트만 없었다** → [journal 14차](journal/2026-08-26.md)
- **DR-31** 실패 통보 = **상태 전이 + 로그**(모달 없음) · `nclip-core::diag` 구현 — ★ **원인과 조치를 쌍으로** · 버려진 줄 수 카운트 · **항목 내용은 안 남긴다** → [journal 13차](journal/2026-08-26.md)
- **DR-29** 팬아웃/승인 분리 — 내 기기=**전체 동시**·남=**특정 Peer** · ★ **신뢰해도 기본 수동 승인**(사람별 자동 승인 토글) · **재전파는 수신측 결정** → [journal 12차](journal/2026-08-26.md)
- **DR-30** 📐 **파일 내용 공유 설계** — 붙여넣는 순간 원본 `PeerId`에서 **지연 수신**(OS 가상 파일 규약) · 같은 `UserId` 한정. ★ **dir2 X-42가 받는 쪽 선례**라 함정까지 알려져 있다 → [26](26-file-content-sharing.md)
- ★ **설정 화면 이식 완료**(T-12d) — 프레임워크 **2,000줄 그대로**, `registry()`만 우리 21항목으로 교체. 화면 코드 무수정. 예측(13 §2-3)이 그대로 맞았다 → [journal 11차](journal/2026-08-26.md)
- ★ **알파 렌더링**([23](23-alpha-rendering.md)) — `fill_rect_alpha` + 데모 반투명 패널(`P`). L1(앱 안) 구현 / L2(창 투명) 분리
- ★ **[24 참조 설정 연구](24-reference-settings-study.md)** — CopyQ 10장 전수. **내 판단 3건이 뒤집혔다**(창 투명·트레이 이미지·활성화 후 동작)
- ★ **[25 디자인 시스템](25-design-system.md)** — Material 골격 + macOS 마감. beep 격차 진단 = **빠진 5개 층**(상태 레이어·엘리베이션·간격·타입·모션)
- **beep 반영**(승인) — `docs/44` 신설 + `rid_for` 주석. ★ **서버 재배포 불필요**를 실코드로 확인
- **DR-24~28** 확정 · **D-20 닫힘**(내 기기 = 승인 없이 즉시 · 남 = 승인) → [journal 11차](journal/2026-08-26.md)
- **DR-23 앱 격리** — 릴레이 탐색은 같은 앱끼리만. **RID 도메인 분리 + Noise prologue**로 ★ 검사가 아니라 **구조**로 강제(서버 변경 0). 브리지는 나중에 옵트인 → [journal 10차](journal/2026-08-26.md)
- 🔴 **[22 beep 전달 원장](22-upstream-beep-liaison.md)** — 서버·와이어 변경 연락 창구. **모든 변경에서 점검하는 체크리스트**를 CLAUDE.md·메모리에 등록. 현재 미전달 3건 → [journal 10차](journal/2026-08-26.md)
- ★ **창·렌더 데모**(T-12b2) — winit/softbuffer + CPU 래스터라이저로 **S1 팝업 레이아웃 실제 렌더**. 보기 3모드·테마 전환. 폰트 mmap 이식(맑은 고딕 확인). 외부 의존 3개(`memmap2`·`winit`·`softbuffer`) 원장 기록 → [journal 9차](journal/2026-08-26.md)
- **DR-22** 클립보드 **보내기** — 제안 → 승인 → 등록. **단일 요청 = 단일 승인** · 수신자 신뢰 목록이 관문 · 미등록은 안내 후 중지 → [journal 9차](journal/2026-08-26.md)
- ★ **K-1 스파이크**(T-9b) — 포커스 복원 + 키 주입. Windows ✅(`AttachThreadInput` 우회 · `INPUT` 40B 컴파일 assert) · macOS 🚧 구현/미검증(objc 런타임 직접 호출) · Wayland ✕. `PasteCapability`를 Full/**NeedsPermission**/ClipboardOnly 셋으로 → [journal 8차](journal/2026-08-26.md)
- ★ **[21 실기 점검표](21-manual-test.md)** — OS별 검증 현황·절차·증상 기록. **⏳(점검 요청)** 을 ✅과 구분 → [journal 8차](journal/2026-08-26.md)
- **DR-19**(동기화=핵심 기능) · **DR-20**(보안 = 네트워크 ≫ 로컬 · D-9 닫힘) · **DR-21**(i18n 4언어) 확정 → [journal 8차](journal/2026-08-26.md)
- ★ **`nclip-*` 명칭 통일(포크)** — vendor 층위·U-1 규율 폐지. 기능 변경 0, **162 테스트 그대로**. DR-15 폐기 → **DR-17**(포크 흡수) · **DR-18**(다음 프로젝트는 라이브러리 선행) → [journal 7차](journal/2026-08-26.md)
- ★ **코드 착수** — 워크스페이스 8 크레이트 · vendor 무수정 복사(`nbeep-gfx`·`nbeep-ctl`) · `nclip-core`(i18n·항목/표현 모델·포트) · `nclip-plat::watch` 게이트 · `ViewMode` · CI(3-OS + **vendor 무결성**). **162 테스트 통과** · clippy `-D warnings` 클린 → [journal 6차](journal/2026-08-26.md)
- ★ **아이콘** — 계열 골격(라운드 스퀘어·그라디언트·흰 전경) 유지 + **클립보드 + 히스토리 스택** 모티프 · 청록 `#22C3D6→#0B7FA6`. SVG 정본 + 1024/256/64 PNG + ICO → [journal 6차](journal/2026-08-26.md)
- **DR-15**(vendor 원본명 유지) · **DR-16**(i18n core 동형) 확정 · D-8/35/37 닫힘 → [journal 6차](journal/2026-08-26.md)
- **[20 구현 설계서](20-implementation-spec.md)** — 화면 레이아웃 개괄 · 기능 목록 · ★ **각 기능의 구현 방법**(감시 3-OS · 다중 표현 · 전역 단축키 · 포커스 복원/키 주입 · 저장 · 검색 · 가변높이 가상화 · 제한 리치 렌더러 · 트레이 · 민감 차단) · 설정 구성 · 크레이트 배치 · **수직 슬라이스 11단계** → [journal](journal/2026-08-26.md)
- **[17 참조 UI 해부](17-reference-ui-teardown.md) · [14 설정 레지스트리](14-settings-registry.md)** — Maccy/CopyQ 실물 기반. ★ **번호 단축키 설계 오류**·**Maccy 파일 캡처 사실 오류** 정정 → [journal](journal/2026-08-26.md)
- **DR-13**(화면 캡처 범위 밖) · **DR-14**(세로 밀도 우선 — 좌측 세로 툴바) 확정 → [journal](journal/2026-08-26.md)

## 2026-08-25

- **[13 beep UI 재사용 계획](13-ui-reuse-from-beep.md)** — 실코드 검증: `nbeep-ctl`은 도메인 의존 0(11,214 LOC 무수정 이식) · 설정 화면은 `registry()`만 교체(3,510) · `MenuBar`/`Toolbar`/`TreeGrid` 기존재. **재사용 ≈21,600 LOC** · 규율 U-1(복사본 불변) → [journal 9차](journal/2026-08-25.md)
- **[00 비전](00-vision.md) · [02 로드맵](02-roadmap.md)** — 핵심 편의성 8(측정 가능 기준) · 2026 흐름 11건 · **기능별 진행 목표 매트릭스**(10영역 × M1~M4) + 수용 기준 · 리스크 K-1~6 → [journal 8차](journal/2026-08-25.md)
- **[12 클립보드 포맷](12-clipboard-formats.md)** — Word/PPT Rich Text는 HTML/RTF만으론 왕복이 깨진다(PPT 도형→그림). **원본 포맷 이름째 보존**으로 FR-C-5·C-6 P0 승격 · 붙여넣기 4모드 → [journal 8차](journal/2026-08-25.md)
- **화면 구성 확정(DR-12)** — 트레이 우클릭 **최근 8개** · 메인창 = 메뉴바+툴바+검색바(정규식)+목록 · **보기 3모드**(일반/간략/한 줄) → [journal 8차](journal/2026-08-25.md)
- **문서 골격 수립** — CLAUDE.md · docs/README · STATUS/DEVLOG/journal/MILESTONES/TODO/BRANCHES · [10 DR](10-decision-record.md) · [16 규약](16-doc-git-conventions.md)(beep 차용). 확정 DR-1~10, 열린 결정 29건 색인화 → [journal 7차](journal/2026-08-25.md)
- **[09 신원·페어링](09-identity-and-pairing.md)** — 사용자 제안(핸들 직접 등록 + PeerId 수동 승인) 평가. 열거 구멍(R-a) 발견 → **핸들+패스프레이즈 PBKDF2 랑데부**로 제약 삼각형 해소 → [journal 6차](journal/2026-08-25.md)
- **[08 자동 전파](08-clipboard-propagation.md)** — 함정 3개(파일 목록 깨짐·자동 덮어쓰기·에코 루프) + **모바일 수신 최하순위 등재**(iOS/Android 자동 캡처 불가 확인) → [journal 5차](journal/2026-08-25.md)
- **[07 기기 랑데부](07-device-rendezvous.md)** — 3단 검증(랑데부/Noise/DeviceList). ★ 실코드에서 **beepd RID 맵이 1:1**임을 확인해 공유 URID 안 기각 → [journal 4차](journal/2026-08-25.md)
- **[06 저장 설계](06-storage-design.md)** — D-1 답: **파일 직렬화 + 3규칙**. 인덱스 270B/항목 → 1만 항목 2.7MB로 메모리 상주 가능 → FTS 불필요 → [journal 3차](journal/2026-08-25.md)
- **[05 다중 기기](05-multi-device-sharing.md)** — 릴레이 재사용 가능(**서버 코드 변경 0**), 단 릴레이만으로는 불가(UserId 선결). 동기화 두 축 확정 → [journal 2차](journal/2026-08-25.md)
- **[03 경쟁 조사](03-competitive-landscape.md) · [04 기능·화면](04-feature-scope-and-screens.md)** — OS별 24종 + 크로스플랫폼 6종. ★ **사실 2건 정정**(CopyQ 암호화 존재 · Maccy 2.x 이미지 지원). 라이선스 beep 동일 구성 → [journal 1차](journal/2026-08-25.md)
