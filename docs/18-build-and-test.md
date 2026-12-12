# 18 · 빌드 · 테스트 — 절차 SSOT

> ★ **이 문서가 빌드·테스트 절차의 유일한 원천이다.** 절차를 바꾼 **그 커밋에서 함께 고친다**([16 §2-4](16-doc-git-conventions.md)) — 사후 정리 금지.
>
> 사람이 눈으로 봐야 하는 실기 점검은 여기가 아니라 [21 실기 점검표](21-manual-test.md)에 있다.
> **여기는 기계가 하는 것**, 거기는 **사람이 하는 것**이다.

---

## 1. 준비

| 항목 | 값 | 비고 |
|---|---|---|
| 툴체인 | **stable**(`rust-toolchain.toml`이 고정) | 별도 설치 불필요 — `cargo`가 자동으로 맞춘다 |
| 최소 버전 | `rust-version = "1.82"` | 워크스페이스 공통 |
| 구성 요소 | `rustfmt` · `clippy` | 툴체인 파일에 포함 |
| 외부 도구 | ★ **C 링커(`cc`)가 필요하다** | 정정 08-29 — 아래 참조 |

> ★ **형제 저장소 필수(10-10 · nexa-ui 전환 P1-c′ · 원본 = nexa-beep [18 §1](../../nexa-beep/docs/18-build-and-test.md) 10-09)** — UI 기반(그래픽·컨트롤·글꼴·설정 영속·파일 대화상자)은 계열 공용
> **nexa-ui**를, 라이선스는 **nexa-license**를 **path 의존**(`../nexa-ui/crates/*` · `../nexa-license/crates/nexa-license`)으로 쓴다
> (`nclip-gfx`·`nclip-ctl` 사본은 이 전환으로 걷어낸다 — nexa-ui는 원래 clip에서 뽑아낸 라이브러리다).
> clone은 세 저장소를 **나란히** 둔다(nexa-beep·nexa-sql·nexa-dir3와 같은 규약) · 하나라도 없으면 첫 `cargo build`가
> `failed to read …/nexa-ui/crates/…/Cargo.toml`로 멈춘다.
> CI는 `SosomLab/nexa-ui`·`SosomLab/nexa-license`를 형제 경로로 체크아웃하고 `working-directory: nexa-clip`에서 cargo를 돈다(공개 저장소 · 토큰 불요).
> 공개 API를 바꾸는 nexa-ui·nexa-license 변경은 **그 저장소를 먼저 push**한다(push 순서 nexa-ui → nexa-license → nexa-clip — 거꾸로 밀면 clip CI가 옛 형제를 받아 깨진다).
>
> ```bash
> git clone git@github.com:SosomLab/nexa-ui.git
> git clone git@github.com:SosomLab/nexa-license.git
> git clone git@github.com:SosomLab/nexa-clip.git
> cd nexa-clip
> cargo build          # 첫 빌드에서 툴체인·의존을 받는다(형제 두 저장소는 path라 받지 않는다 — 위 clone이 전제)
> ```
>
> - 형제 저장소는 **clip과 같은 시점의 커밋**이어야 한다 — clip을 pull할 때 형제도 `git -C ../nexa-ui pull --ff-only` · `git -C ../nexa-license pull --ff-only`.
>   계열 공용 저장소는 다른 프로젝트 세션도 push하므로, 커밋 직전 fetch([33 §6](33-collab-session-operation.md))는 **세 저장소 모두** 본다.
> - 형제 저장소에서 고친 것이 clip에 영향을 주면 nexa-ui `CONSUMER-CHANGES.md`의 clip 열에 기록한다(nexa-ui 쪽 규약).
> - 크로스 검사(`scripts/check-3os.sh`)·Release 빌드도 같은 구조를 전제로 한다 — 형제가 없으면 3타깃 모두 같은 오류로 멈춘다.

> ⚠️ **정정(08-29)** — 예전 이 표는 *"외부 도구 없음 · C 툴체인이 필요 없다"* 였다. **틀렸다.**
> `rustc`는 링크를 **`cc`에 위임**하므로 C 컴파일러가 없으면 `error: linker \`cc\` not found` 로 죽는다.
> 우리 코드가 C를 안 쓴다는 것과 **툴체인이 필요 없다는 것은 다르다**.
>
> - Windows·macOS는 사실상 항상 있다(MSVC 빌드 도구 · Xcode CLT).
> - **Linux는 없을 수 있다** — 이 함정을 실제로 밟았다(신규 Ubuntu 26.04 데스크톱).
> - ★ **크로스 검사도 마찬가지다** — `--target x86_64-pc-windows-msvc` 로 `cargo check` 만 해도
>   `libc`·`proc-macro2`·`crossbeam-utils`의 **빌드 스크립트가 호스트에서 링크**되므로 `cc`가 필요하다.
>   링커 없이 되는 건 `cargo fmt` 뿐이다.
>
> ★ **Linux 개발·실행·테스트 환경 전체는 [§9](#9-linux-환경--배포판별-차이-포함)** 에 있다.

> ⚠️ **Linux 데스크톱 빌드**는 창(winit)이 X11/Wayland 개발 헤더를 요구할 수 있다.
> 코어만 검사할 때는 [§4-2](#4-2-크레이트만-골라-검사)로 창 없는 크레이트만 돌린다.

---

## 2. ★ 매번 돌리는 네 줄

**커밋 전에 이 순서로 돌린다.** CI가 검사하는 것과 **정확히 같다**([§6](#6-ci--main은-항상-green)).

```bash
cargo fmt --all --check                              # ① 서식
cargo clippy --workspace --all-targets -- -D warnings # ② 린트(경고 = 실패)
#   ★ push 전엔 scripts/check-3os.sh — ②를 호스트 + 나머지 두 OS 타깃(--target)으로(T-40 · 09-05 · 타깃당 수십 초)
cargo test --workspace                               # ③ 테스트
cargo run -p nexa-clip                               # ④ 환경 점검(눈으로 1초)
```

| # | 무엇을 잡나 | 실패하면 |
|:--:|---|---|
| **①** | 서식 흔들림 | `cargo fmt --all`(`--check` 없이) 로 고친다 |
| **②** | ★ **경고를 오류로** 취급 — 미사용·불필요한 분기·의심스러운 패턴 | 고친다. **`allow`로 덮지 않는다**(정당한 예외는 이유를 주석에) |
| **③** | 로직 회귀 | [§3](#3-테스트가-지키는-것)에서 무엇이 깨졌는지 본다 |
| **④** | ★ **이 PC에서 무엇이 되고 무엇이 안 되는지** | 출력이 곧 진단이다([§5](#5-실행--무엇을-확인할-수-있나)) |

> ★ **②를 `-D warnings`로 두는 이유** — 경고를 허용하면 **경고가 쌓이고, 쌓이면 아무도 안 본다**.
> 지금은 0이고, 0을 유지하는 비용이 가장 싸다.

---

## 3. 테스트가 지키는 것

`cargo test --workspace` — 현재 **195개**.

### 3-1. 어디에 무엇이 있나

| 크레이트 | 지키는 것 |
|---|---|
| **`nclip-core`** | i18n 카탈로그 **빈 칸 없음**(4언어) · 열 번호와 `ALL` 순서 일치 · 항목 **중복 키**(순서 무관) · 평문 폴백 존재 · 진단 로그 링 버퍼·**원인/조치 쌍** |
| ~~`nclip-ctl`~~ → nexa-ui `nexa-ctl`(10-10 DR-47 · 이 시험은 nexa-ui 저장소로) | ★ **디자인 토큰** — 간격이 4의 배수 · 상태 오버레이 **단조 증가** · 그림자 **두 겹** · 팝업 모션 **120ms 상한** · 보기 모드 밀도 순서 |
| **`nclip-plat`** | 감시 게이트 **판정 순서**(민감 표식 > 일시정지 > 다음 1건) · 붙여넣기 능력 진단 |
| **`nclip-ui`** | 설정 **값 키 중복 금지** · 모든 항목이 기본값을 냄 · ★ **팝업 기본값 = 커서**(DR-24) |
| ~~`nclip-gfx`~~ → nexa-ui `nexa-gfx`(10-10 DR-47 · 이 시험은 nexa-ui 저장소로) | 알파 블렌드 값 · 표면 밖 클리핑에서 **패닉 없음** |

### 3-2. ★ 이 테스트들이 왜 있는가

**"조용히 깨지는 것"만 골라 고정했다.** 컴파일러가 못 잡고 화면에서도 안 보이는 것들:

| 테스트 | 없으면 생기는 일 |
|---|---|
| i18n 빈 칸 검사 | **화면이 비거나 영어로 샌다** — 한 언어만 빠뜨려도 모른다 |
| 설정 **값 키 중복** | **한 설정이 다른 설정을 덮어쓴다** — 화면은 멀쩡해 보인다 |
| 감시 게이트 **순서** | 일시정지 중이면 민감 표식을 건너뛸 수 있다(fail-open) |
| 상태 오버레이 **단조성** | 눌린 게 덜 눌려 보인다 |
| 팝업 모션 **상한** | *"부드럽게"* 가 *"느리게"* 가 된다([00 §2 ①](00-vision.md)) |
| `dedup_key` **순서 무관** | 같은 내용이 표현 순서만 달라도 **새 항목으로 쌓인다** |

### 3-3. 한 개만 돌리기

```bash
cargo test -p nclip-core                    # 크레이트 하나
cargo test -p nclip-core catalog            # 이름에 catalog가 든 것만
cargo test -p nclip-ui -- --nocapture       # println! 보기
```

---

## 4. 교차 검사

### 4-1. 다른 OS 코드가 깨지지 않았는지

★ **한 OS에서 green이어도 반대편은 미검증이다.** `cfg`로 갈린 코드가 조용히 썩는다.

```bash
rustup target add x86_64-pc-windows-msvc aarch64-apple-darwin x86_64-unknown-linux-gnu

cargo check --workspace --all-targets --target x86_64-pc-windows-msvc
cargo check --workspace --all-targets --target aarch64-apple-darwin
cargo check --workspace --all-targets --target x86_64-unknown-linux-gnu
```

> ⚠️ **`check`는 링크를 하지 않는다** — 타입은 보지만 **OS 라이브러리 링크 오류는 못 잡는다**.
> 실제 링크는 [§6](#6-ci--main은-항상-green) CI의 3-OS 러너가 본다.

### 4-2. 크레이트만 골라 검사

창(winit)을 뺀 순수 계층만 볼 때:

```bash
cargo test -p nclip-core -p nclip-store   # nclip-gfx·nclip-ctl은 10-10 nexa-ui로 이전(DR-47) — 그쪽 저장소에서 cargo test
```

### 4-3. 릴리스 프로필

```bash
cargo build --release
```

`[profile.release]` = `opt-level="z"` · `lto="fat"` · `codegen-units=1` · `panic="abort"` · `strip`.
★ **크기 우선**이다 — 24시간 상주 앱이라 [DR-9 예산 게이트](10-decision-record.md)가 걸린다(수치는 ADR-0001에서 확정 예정).

---

## 5. 실행 — 무엇을 확인할 수 있나

```bash
cargo run -p nexa-clip                  # 환경 점검
cargo run -p nexa-clip -- demo          # 렌더 데모(1/2/3 보기 · P 반투명 · T 테마)
cargo run -p nexa-clip -- settings      # 설정 창(검색 · 스플리터)
cargo run -p nexa-clip -- spike-paste   # K-1 스파이크(포커스 복원 + 키 주입)
cargo run -p nexa-clip -- --help
```

### 5-1. 환경 점검 읽는 법

```
Nexa Clip v0.1.0
target          : windows
clipboard watch : unavailable (NotImplemented)   ← 아직 감시 미구현(T-14)
paste inject    : ok (win32-sendinput)           ← K-1 경로 사용 가능
default view    : Compact (compact)
sync            : End-to-end encrypted in transit
status          : Local only
```

★ **"안 됨"과 "켜면 됨"을 구분해 찍는다** — macOS에서 `needs permission`이 뜨면
기능이 없는 게 아니라 **손쉬운 사용 권한만 켜면 된다**([`PasteCapability`](../crates/nclip-core/src/paste.rs)).

★ **업그레이드 뒤 "토글 ON인데 needs permission"**(09-07 사용자 실기) = TCC 옛 항목이 새 바이너리와 불일치(애드혹 서명 = `cdhash` 요구사항). 앱이 시작 때(`paste::warm_up`) · Cask가 설치 때(postflight) `tccutil reset Accessibility io.github.sosomlab.nexa-clip`을 자동으로 돌리고 대화상자를 띄운다 → **[켜기]만**(− 삭제 불필요). 근본 = 안정 서명 신원([TODO T-48](TODO.md)) · 배경 = [packaging/README](../packaging/README.md).

### 5-2. ⚠️ 스파이크 결과를 오독하지 않기

`spike-paste`에서 **`[3] 포커스 탈취: 실패`** 가 뜨면:

- 대상 앱이 **계속 포그라운드로 남아 있다** → `SetForegroundWindow`가 사실상 할 일이 없다
- 따라서 **주입은 검증되지만 복원 경로(`AttachThreadInput`)는 검증되지 않는다**
- 프로그램이 그 사실을 출력에 명시한다. **"붙여넣기 됐으니 통과"로 넘기지 말 것**

(Windows Terminal 등에서 `GetConsoleWindow`가 0이면 임시 최상위 창으로 탈취를 재시도한다.)

---

## 6. CI — "main은 항상 green"

`.github/workflows/ci.yml` — push(main)·PR에서 돈다.

| 축 | 값 |
|---|---|
| OS | **windows-latest · macos-latest · ubuntu-latest** |
| 단계 | `cargo fmt --all --check` → `clippy -D warnings` → `cargo test --workspace` |
| 캐시 | `Swatinem/rust-cache` |

★ **로컬 [§2](#2--매번-돌리는-네-줄)와 CI가 같은 명령을 쓴다** — 다르면 *"내 PC에선 됐는데"* 가 생긴다.

---

## 7. 흔한 실패와 처방

| 증상 | 원인 | 처방 |
|---|---|---|
| `cargo fmt --all --check` 실패 | 서식 흔들림 | `cargo fmt --all` |
| clippy `unreachable_pub` | 비공개 모듈 안에서 `pub` | `pub(super)` / `pub(crate)` |
| clippy `dead_code` | 이식했지만 아직 안 쓰는 상수·함수 | ★ **지우거나 주석으로 남긴다.** `allow`로 덮지 않는다 |
| clippy `this assertion has a constant value` | 상수 비교 `assert!` | `const { assert!(..) }` 또는 `const _: () = assert!(..)` |
| `failed to remove file nexa-clip.exe` | ★ **실행 중인 바이너리를 덮어쓰려 함** | 그 창을 닫고 다시 빌드 |
| Linux에서 창 관련 링크 오류 | X11/Wayland 개발 패키지 부재 | [§4-2](#4-2-크레이트만-골라-검사)로 코어만 검사 |
| ★ CI만 clippy 빨강(로컬 통과) · 새 린트 이름 | **로컬 stable이 CI보다 낡음** — CI는 `rust-toolchain.toml` `channel = "stable"`(버전 고정 없음)이라 최신 stable로 돈다(10-05: 로컬 1.98 ↔ CI 1.99 `suspicious_runtime_symbol_definitions`) | V2 전에 `rustup update stable` · `rustc -V`를 회신에 적는다 · 재현만 하려면 `rustup toolchain install <버전>` 후 `cargo +<버전> clippy …`(⚠️ 설치가 기본 도구 체인을 바꿀 수 있다 → `rustup default stable`로 확인) |
| ★ mac `check-3os`가 다른 타깃에서 `E0463 can't find crate for std`(타깃은 `rustup target add` 해 둠) | **Homebrew `cargo`/`rustc`(`/usr/local/bin` · `/opt/homebrew/bin`)가 PATH에서 rustup보다 앞** — Homebrew 도구 체인은 rustup 타깃 std를 못 본다(10-05 mac 개발 세션) | `which cargo`가 `~/.cargo/bin/cargo`인지 확인 · 셸 설정에서 `~/.cargo/bin`을 앞에 두거나 그 자리에서 `PATH="$HOME/.cargo/bin:$PATH" scripts/check-3os.sh` · Homebrew `rust`는 지우는 것을 권장(`brew uninstall rust`) |
| ★ Windows에서 `cargo: command not found` · `cargo`/`rustc` 명령 자체가 없음(11-03 이 PC) | **Rust 툴체인 미설치**(설치본은 CI 빌드본이라 앱은 돌아도 개발 환경은 없을 수 있다) | 사용자 승인 뒤 winget으로 `Rustlang.Rustup` + VS 2022 Build Tools(VCTools 워크로드 · Windows SDK 포함 — `rc.exe`가 있어야 버전 리소스가 들어감) → 새 셸이 아니면 PATH 앞에 `~/.cargo/bin`(PowerShell `$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"` · bash `export PATH="$HOME/.cargo/bin:$PATH"`) · ⚠️ 백그라운드·`tail` 출력은 **종료 코드와 `command not found` 줄을 먼저** 본다([33 §12](33-collab-session-operation.md) 11-03) |
| 한글이 네모로 | 시스템 UI 폰트 후보 미스 | 실행 시 콘솔의 `폰트:` 줄 확인 → [`nclip-plat/src/font.rs`](../crates/nclip-plat/src/font.rs) 후보 |
| Windows 로그인 때 까만 콘솔 창이 잠깐 떴다 사라짐(11-18 사용자 보고) | **nexa-clip은 아님**(본체 GUI 서브시스템 · Run 값 = 설치본 exe 직접 · `nclip-imgdec`(CUI)은 `CREATE_NO_WINDOW` 스폰 · NSIS는 Run 등록 안 함) — 다른 자동 시작 항목이 콘솔 자식을 플래그 없이 띄우는 경우가 흔함 | PE 서브시스템 확인(PowerShell로 PE 헤더 Subsystem 2=GUI/3=CUI) · 로그인 직후 `Get-CimInstance Win32_Process` CreationDate 정렬로 conhost.exe 부모 추적 · 이벤트 4688(프로세스 만들기 감사)·ProcMon 부트 로깅 → [journal 11-18](journal/2026-11-18.md) |
| `scripts/win-e2e.ps1` S3 팝업이 안 뜸(전역 단축키 등록 ✓ · tray 로그 "팝업: 열기" 0줄) · S4 Enter가 팝업에 안 닿음 · S5 "대상 창이 포그라운드가 아님" 중단(12-13) | **승격(관리자) 셸**에서 WinForms `SendKeys`는 `WM_HOTKEY`를 못 울리고 winit 창에 Enter가 안 닿음(확인) · S5 = 포그라운드 잠금(추정) | `a1e9879`부터 S3·S4는 `keybd_event` 화음(`Send-Chord`) · 시작부 "승격(관리자) 셸: True/False" 확인 · S5 포그라운드 잠금은 `9d39bfc`부터 전면이 우리 창일 때만 Alt 탭 1회 재시도(12-13 8/8 ✓) · 설치본이 떠 있으면 단축키를 설치본이 쥐므로 먼저 종료(사용자) |
| ★ Debug를 띄운 뒤 로그인 자동 시작이 **설치본 대신 Debug exe**를 가리킴(HKCU Run `NexaClip` = `…\target\debug
exa-clip.exe` · 11-16 이 PC) | 자동 시작은 부팅마다 `current_exe()`로 재동기화(autostart.rs) — 기본 프로필 Debug가 설치본 등록을 덮어씀 | **11-16부터 cargo 산출물(`target/debug|release`)에서 뜬 exe는 등록 동기화를 건너뜀**(`autostart::dev_build_exe` · 로그 "개발 산출물 경로라 등록 동기화 생략") · 이미 덮어쓴 값은 설치본을 한 번 다시 실행하면 자기 경로로 복귀(또는 레지스트리에서 직접) · `dev-install-win.ps1`로 설치 폴더에 넣은 Debug는 종전대로 등록됨 |
| Windows Git Bash에서 `scripts/settings-cmd-e2e.sh`가 0/9 · 콘솔에 "덤프 쓰기 실패(지정된 경로를 찾을 수 없습니다 · os error 3)" | `mktemp -d "${TMPDIR:-/tmp}/…"`의 `/tmp` POSIX 경로를 Win32 앱이 못 연다 | **`2274ace`부터 스크립트가 MINGW/MSYS/CYGWIN이면 `cygpath -m`으로 `C:/…` 임시 폴더를 만든다**(11-16) — 옛 판이면 `TMPDIR=$(cygpath -m "$TEMP")`로 실행 |

---

## 8. 새 코드를 더할 때의 규율

| # | 규칙 | 왜 |
|:--:|---|---|
| **B-1** | ★ **"조용히 깨지는 것"에 테스트를 붙인다** — 화면에서 안 보이고 컴파일러도 못 잡는 것([§3-2](#3-2--이-테스트들이-왜-있는가)) | 나머지는 실기가 잡는다 |
| **B-2** | **외부 crate 추가는 [10 §3 원장](10-decision-record.md)에 근거와 함께** | DR-8 — 왜 자체 구현이 비현실적인지를 적는다 |
| **B-3** | **OS 분기 코드는 반대편도 `cargo check`** ([§4-1](#4-1-다른-os-코드가-깨지지-않았는지)) | 한쪽만 green인 채로 썩는다 |
| **B-4** | ★ **서버·와이어에 영향이 있으면 [22 전달 원장](22-upstream-beep-liaison.md)** | beep과 공유하는 영역이다 |
| **B-5** | 사람이 봐야 하는 것은 [21 실기 점검표](21-manual-test.md)에 항목으로 남긴다 | ⏳(점검 요청)과 ✅을 구분한다 |

---

## 9. Linux 환경 — 배포판별 차이 포함

> ★ **왜 이 절이 따로 있나** — Windows·macOS는 개발기가 곧 실행기라 환경이 저절로 갖춰진다.
> Linux는 **배포판 · 데스크톱 · 표시 서버 · 설치된 도구**가 전부 갈려서, 같은 바이너리가
> 다른 결과를 낸다. 08-29에 신규 Ubuntu 26.04에서 이 절을 실측으로 만들었다.

### 9-1. 세 가지 환경을 구분한다

| 환경 | 무엇이 필요한가 | 없으면 |
|---|---|---|
| **개발(빌드)** | `rustup` 툴체인 + ★ **C 링커(`cc`)** | `cargo build`/`test`/`clippy` 전부 실패([§1](#1-준비)) |
| **실행** | 표시 서버(Wayland/X11)뿐 — ★ **클립보드는 내재화**(09-03 · x11rb 직결 · 도구 불요). 기능별 선택 패키지는 [§9-1b](#9-1b-기능별-시스템-패키지--무엇이-없으면-무엇이-안-되나) | 헤드리스면 감시가 `NoDisplayServer`로 **정직하게 거부**한다 |
| **테스트(자동)** | 위 둘 + `coreutils` | 순수부 테스트는 링커만 있으면 돈다 |

⚠️ **실행 환경이 개발 환경의 부분집합이 아니다** — 빌드는 되는데 감시가 안 되는 조합이
정상적으로 존재한다(헤드리스 CI가 정확히 그렇다). 그래서 감시 능력은 **런타임 판정**이다.

### 9-1b. ★ 기능별 시스템 패키지 — 무엇이 없으면 무엇이 안 되나

> 09-03 내재화(T-14 본편 · [29 §6](29-linux-clipboard-access.md)) 이후의 진실. **핵심 기능은 전부 무설치**이고,
> 없으면 각 기능이 **정직 강등**한다(기동 실패 없음 · 시작 로그가 사유를 찍는다).

| 기능 | 필요 패키지 | 없으면 |
|---|---|---|
| ★ **클립보드 수집·재적재** (본편) | **없음** — x11rb가 X11/XWayland에 직결 | X 연결 불가 환경에서만 아래 폴백으로 |
| └ 폴백(도구 파이프) | `wl-clipboard`(data-control 컴포지터 — KWin·Sway) · `xclip`(x11rb 연결 실패 시) | `MissingTool` 정직 거부 — 트레이만 동작 |
| 키 주입(K-1 붙여넣기) | `xdg-desktop-portal` + RemoteDesktop 백엔드(GNOME·KDE 기본 탑재) | 클립보드 적재까지만(Ctrl+V는 직접) |
| 전역 단축키(⇧Ctrl+V) | `xdg-desktop-portal` GlobalShortcuts(GNOME 48+·KDE 기본) | 단축키 없음 — 트레이 좌클릭으로 |
| 트레이(SNI) | GNOME: **AppIndicator 확장** · KDE·XFCE: 기본 | 트레이 부재 — 기동 시 힌트 출력 |
| 테마 시스템 추종 | `xdg-desktop-portal` Settings | `ui.theme=system` 불가 — 수동 테마 |
| ★ **최상위 고정 · 창 위치 기억** | **`libxkbcommon-x11-0`** — X11 창 백엔드(winit)가 dlopen. Wayland엔 "항상 위" 프로토콜이 없어 창만 XWayland로 띄우는 구조(09-02) | 정직 강등 — Wayland 창 · 토글 무시 + 설치 안내 로그 |

### 9-2. 설치 — 배포판별 명령

빌드 도구와 클립보드 도구는 이름이 배포판마다 다르다.

| 배포판 계열 | C 툴체인(빌드) | 최상위 고정(선택) | 클립보드 도구(**폴백 전용** — 09-03부터 선택) |
|---|---|---|---|
| **Debian · Ubuntu · Mint · Pop!\_OS** | `sudo apt install build-essential` | `sudo apt install libxkbcommon-x11-0` | `sudo apt install wl-clipboard xclip` |
| **Fedora · RHEL · Rocky · Alma** | `sudo dnf install gcc` (또는 `sudo dnf group install development-tools`) | `sudo dnf install libxkbcommon-x11` | `sudo dnf install wl-clipboard xclip` |
| **Arch · Manjaro · EndeavourOS** | `sudo pacman -S base-devel` | `sudo pacman -S libxkbcommon-x11` | `sudo pacman -S wl-clipboard xclip` |
| **openSUSE** | `sudo zypper install gcc` (또는 패턴 `devel_basis`) | `sudo zypper install libxkbcommon-x11-0` | `sudo zypper install wl-clipboard xclip` |
| **Alpine** | `doas apk add build-base` | `doas apk add libxkbcommon` | `doas apk add wl-clipboard xclip` |
| **NixOS** | `pkgs.gcc` | `pkgs.libxkbcommon` | `pkgs.wl-clipboard` · `pkgs.xclip` |

Rust 툴체인은 **어느 배포판에서도 `rustup`을 쓴다** — 배포판 패키지 `rustc`는 쓰지 않는다.

- `rust-toolchain.toml`이 stable + `rustfmt`/`clippy` + **4개 크로스 타깃**을 고정하는데,
  배포판 `rustc`는 rustup이 아니라 이걸 못 따른다.
- 버전도 자주 뒤진다 — 우리 최소는 `rust-version = "1.82"`다. LTS 계열(Debian stable ·
  Ubuntu 22.04 · RHEL)은 이보다 낮은 `rustc`를 담고 있는 일이 흔하다.
  *(실측 08-29 — Ubuntu 26.04는 1.93으로 충분했지만, 그건 그 배포판이 새것이라서다.)*

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### 9-3. ★ sudo를 쓸 수 없을 때 — 루트 없는 로컬 프리픽스

공용 개발기·권한 제한 계정에서 시스템을 건드리지 않고 갖추는 방법이다(08-29 실사용).
`apt-get download`는 **root가 필요 없다**.

```bash
PREFIX=$HOME/.local/nclip-devenv
mkdir -p "$PREFIX/debs" "$PREFIX/root" && cd "$PREFIX/debs"

# 의존 폐포에서 '아직 없는 것'만 추린다
apt-cache depends --recurse --no-recommends --no-suggests --no-conflicts \
  --no-breaks --no-replaces --no-enhances gcc wl-clipboard xclip \
  | grep '^[a-z]' | sort -u > all.txt
: > need.txt
while read -r p; do dpkg -s "$p" >/dev/null 2>&1 || echo "$p" >> need.txt; done < all.txt

apt-get download $(tr '\n' ' ' < need.txt)
for d in *.deb; do dpkg-deb -x "$d" "$PREFIX/root"; done

# rustc 는 `cc` 라는 이름을 찾는다
ln -sf x86_64-linux-gnu-gcc-15 "$PREFIX/root/usr/bin/cc"
```

⚠️ **함정 — `cc1`을 못 찾는다.** gcc 드라이버는 보조 실행 파일(`cc1`)을 **자기 위치 기준**으로
찾는다. `cpp-N`이 시스템에 이미 깔려 있으면 gcc 본체만 로컬로 풀리므로 경로가 어긋난다.
시스템 것을 로컬 프리픽스에 이어 준다:

```bash
ln -sf /usr/libexec/gcc/x86_64-linux-gnu/15/cc1 \
       "$PREFIX/root/usr/libexec/gcc/x86_64-linux-gnu/15/cc1"
```

되돌리기는 `rm -rf ~/.local/nclip-devenv` 하나다 — **시스템은 건드리지 않았다**.

> ⚠️ **에디터를 root로 실행하지 말 것.** VSCode 등을 `sudo`로 띄우면 그 안에서 도는 모든
> 명령이 root가 되어 `target/` · `~/.cargo` · 저장소 파일이 root 소유로 바뀐다. 이후 평소
> 계정으로 `git`·`cargo`를 쓸 때 권한 오류가 줄줄이 나고 `chown`으로 되돌려야 한다.

### 9-4. 표시 서버 — Wayland vs X11

`XDG_SESSION_TYPE`이 `wayland`인지 `x11`인지가 백엔드를 가른다([`watch_linux`](../crates/nclip-plat/src/watch_linux.rs)).

```bash
echo "$XDG_SESSION_TYPE / $XDG_CURRENT_DESKTOP"
```

- **Wayland 세션에도 `DISPLAY`가 같이 있다**(XWayland). 그래서 백엔드 선택은 `WAYLAND_DISPLAY`를
  **먼저** 본다 — `DISPLAY`가 있다고 X11로 가면 XWayland 앱의 클립보드만 보게 된다.
- 요즘 배포판 기본값은 대체로 Wayland다(Ubuntu 22.04+ GNOME · Fedora GNOME · Debian 12 GNOME).
  X11 세션은 로그인 화면에서 따로 골라야 하는 일이 많고, Fedora처럼 **X11 세션을 아예 빼는**
  방향으로 가는 배포판도 있다.

### 9-5. ★ 컴포지터 차이 — 여기가 Linux 클립보드의 핵심

Wayland는 보안 모델상 **아무 앱이나 클립보드를 훔쳐볼 수 없다**. 클립보드 매니저는
별도 프로토콜이 있어야 하는데, **컴포지터마다 지원이 다르다**.

| 컴포지터 | `wlr-data-control` | 우리에게 미치는 영향 |
|---|:--:|---|
| **wlroots 계열**(Sway · Hyprland · river · Wayfire) | ✅ | 본편(T-14 본체) 이벤트 구독 가능 |
| **KWin**(KDE Plasma) | ✅ | 동일 |
| ★ **Mutter**(GNOME) | ❌ | ★ **이것 때문에 1단이 도구 파이프다** — ✅ **실측 08-29**: Mutter **50.1**(Ubuntu 26.04) `wayland-info` = `wl_data_device_manager v3`뿐 · `zwlr`·`ext` data-control **둘 다 없음** |
| **Weston** | ❌ | ✅ **실측 08-29**: **14.0.2** nested — data-control 없음. `wl-paste`는 seat만 있으면 동작(헤드리스 백엔드는 seat가 없어 **wl-clipboard가 거부**) |

> ★ **GNOME이 이 설계를 결정했다.** 데스크톱 점유율 1위가 `data-control`을 제공하지 않으므로,
> 프로토콜 구독만 구현하면 **가장 많은 사용자에게서 동작하지 않는다**. 그래서 1단은
> `wl-paste` 파이프 + 폴링이다 — `wl-clipboard`는 프로토콜이 없으면 **숨은 표면(surface)** 을
> 만들어 일반 클립보드 경로로 읽기 때문에 GNOME에서도 동작한다.
>
> ✅ **실측 08-29** — Ubuntu 26.04 · GNOME/Wayland에서 `wayland-wl-paste` 백엔드로 8유형 전부 포착.

⚠️ **확인 필요** — 표준 후속 프로토콜 `ext-data-control-v1`이 최근 채택되고 있다.
어느 컴포지터가 어느 버전부터 싣는지는 **실기로 확인한 뒤** 이 표를 갱신한다(D-75 운영 방식).
확인 명령은 `wayland-info | grep data_control`(패키지 `wayland-utils` — 루트 없이도 §9-3 방식으로 놓인다).
KWin·wlroots 계열은 이 PC에 없어 **아직 문서 기반**이다.

✅ **X11 경로 실측 08-29** — `x11-xclip` 백엔드를 **XWayland**(`WAYLAND_DISPLAY`만 지우면 Mutter가
X 클립보드를 양방향으로 잇는다)와 **순수 `Xvfb`** 에서 7/7 통과([21 §2-7](21-manual-test.md)).
X11 세션 로그인 없이도 두 방법으로 X11 경로를 검증할 수 있다.

### 9-6. ★ 파일 관리자 — 잘라내기/복사 표현이 갈린다

Linux에는 "복사한 파일"의 **표준 표현이 하나가 아니다**. 잘라내기/복사 구분은
`text/uri-list`가 아니라 **별도 표현**에 실린다.

| 파일 관리자 | 데스크톱 | 표현 | 잘라내기 표시 |
|---|---|---|---|
| **Nautilus** | GNOME | ✅ **실측 08-29**(GNOME 50 · 사용자 `Ctrl+C`/`Ctrl+X`): `text/uri-list` + `text/plain;charset=utf-8` + `x-special/gnome-copied-files` + ★ **`application/vnd.portal.files`·`application/vnd.portal.filetransfer`**(xdg-desktop-portal 전송 키 — 곁다리 처리) | 본문 첫 줄 `cut` / `copy` (실측: 92B→91B) |
| **Dolphin** | KDE | `text/uri-list` + `application/x-kde-cutselection` | 표식 값 `1` |
| Thunar · Nemo · Caja · PCManFM | XFCE · Cinnamon · MATE · LXDE | gnome 이름을 함께 쓰는 것으로 알려져 있다 | 동일 |

- ✅ **처리함**(08-29) — `x-special/gnome-copied-files` · `x-special/KDE-copied-files` ·
  `x-special/nautilus-clipboard`를 [`is_files_format`](../crates/nclip-core/src/capture.rs)에,
  `application/x-kde-cutselection`을 곁다리(`is_metadata_format`)에 넣었다.
  첫 줄 `cut`/`copy`는 `parse_uri_list`가 `file://` 줄만 받으므로 저절로 걸러진다.
- ⚠️ **경로 중복** — GNOME은 `text/uri-list`와 `x-special/gnome-copied-files`를 **함께** 내놓는다.
  `file_paths()`가 중복을 제거하지 않으면 **파일 하나가 목록에 둘로 보인다**.
- ⏳ **실기 확인 대상** — 위 표에서 **Nautilus는 실측**, 그 외는 **문서·관례 기반**이다. Dolphin·Thunar가
  실제로 무엇을 내놓는지는 그 데스크톱에서 `wl-paste --list-types`로 확인하고 표를 갱신한다.

### 9-7. 민감 표식 — Linux에는 사실상 KDE 관례뿐

- `x-kde-passwordManagerHint` 값이 `secret`이면 기록하지 않는다(KDE/Klipper 관례).
  KeePassXC 등이 이걸 붙인다. **값을 못 읽으면 금지로 본다**(fail-closed · FR-S-1).
- ⚠️ **브라우저 암호 관리자는 이 표식을 붙이지 않는다** — Windows·macOS와 같은 한계다.
  옵트인 `sec.conceal_browser_pw`(D-79)가 그 자리를 메운다.
- macOS `org.nspasteboard.*` 계열에 해당하는 **범용 Linux 관례는 없다**.

### 9-8. 클립보드 매니저 충돌

Linux에서 클립보드 내용은 **원본 앱이 소유**한다 — 앱이 닫히면 내용이 사라진다.
그래서 대부분의 데스크톱이 자체 클립보드 매니저를 함께 돌린다(KDE Klipper · GNOME GPaste 확장 등).

⚠️ 다른 매니저가 떠 있으면 **셀렉션 주인이 자주 바뀐다** — 읽기가 순간 실패할 수 있다.
폴링 루프는 이걸 실패로 보지 않고 **다음 틱에 다시 읽는다**(그리고 유휴로 물러난다 — [§9-9](#9-9-상주-예산)).

### 9-9. 상주 예산

Windows(`GetClipboardSequenceNumber`)·macOS(`changeCount`)와 달리 **Linux에는 싼 변경 신호가 없다**.
1단은 틱마다 내용을 읽어 **지문(FNV)** 으로 비교하므로, 틱 하나가 곧 프로세스 생성이다.

- 주기: 활동 **500ms** → 유휴 **2s**(macOS 200ms→1s보다 느슨한 이유가 이것이다).
- ★ **못 읽음 · 빈 스냅숏 · 같은 지문은 전부 "변화 없음"** 이라 유휴로 물러난다.
  ⚠️ 08-29 결함 — 빈 클립보드에서 카운터를 0으로 되돌리던 탓에 **영구히 활동 주기로 돌았다**
  (`wl-paste --list-types`는 빈 클립보드에서 비정상 종료한다 → 매 틱 실패 → 매 틱 리셋).
  로그인 직후처럼 오래 가는 정상 상태였다(DR-9 위반).
- 읽기 상한 64 MB는 **읽으면서** 건다 — 다 읽고 버리면 그 순간 메모리는 이미 먹었다.

### 9-9-1. ★ 부분 스냅숏 — 폴링만의 함정

일련번호가 없는 폴링은 **앱이 표현을 다 올리기 전에** 읽을 수 있다.

⚠️ 08-29 실기 — `text/html` 복사가 `text/plain` 하나만 보이는 순간에 잡혀
**같은 복사가 두 항목**이 됐다. 먼저 것은 표현이 모자라 `Text`로 **오분류**됐다.
반대 방향도 나왔다 — 앞 복사의 표현이 잠깐 남아
`{text/plain, gnome-copied-files}` → `{gnome-copied-files}` 로 **줄어드는** 전이.

- 수신 루프의 디바운스(D-80 · 500ms)가 원래 이걸 합치는 자리인데, **Linux 폴링 주기가
  500ms라 완본이 창 밖에 떨어진다** → 백엔드가 먼저 다잡는다(`settle`).
- 규칙은 하나 — **두 번 같게 읽힐 때까지** 기다리고(120ms × 최대 4회) 늦게 읽힌 것이 정본이다.
  `coalesces`(부분 ⊆ 완본)를 쓰지 않는 이유는 **줄어드는 전이를 못 걸러서**다.
- ★ **480ms 안의 두 번째 복사를 잃지 않는다** — 폴링 주기가 이미 500ms라 그보다 짧게
  스쳐 간 복사는 애초에 보이지 않는다. 자리 잡기는 폴링이 줄 수 있는 것을 깎지 않는다.

### 9-10. 이 환경에서 확인하는 법

```bash
cargo run -p nexa-clip -- peek     # 지금 클립보드 한 번 — 백엔드 이름이 찍힌다
cargo run -p nexa-clip -- watch    # 계속 감시. NEXA_CLIP_DIAG=1 로 진단 켬
# ★ (10-05 · T-69) 트레이 앱 로그의 항목 표기는 기본 = 종류만(`<글>` · `<서식 글>` · `<이미지>` · `<개체>` · `<파일>` · `<색>`) —
#   내용 미리보기("…")는 NEXA_CLIP_DIAG가 켜졌을 때만 남는다(복사한 비밀 문자열이 시스템 로그에 들어가지 않게).
```

`watch`가 거부하면 **사유마다 조치가 함께 찍힌다**(`MissingTool`이면 배포판별 설치 명령).
조용히 빈 목록을 돌려주는 일은 없다([docs/02](02-roadmap.md) R-4).

유형별 자동 실기는 [21 실기 점검표](21-manual-test.md)의 Linux 절차를 따른다.

### 9-11. ★ 트레이 · 전역 단축키 · 키 주입 — 데스크톱 셸 의존(08-30 실측)

| 기능 | 통로 | 이 PC(Ubuntu 26.04 · GNOME 50 · Wayland) | 없을 때 앱이 하는 말 |
|---|---|---|---|
| **트레이** | SNI(`org.kde.StatusNotifierWatcher`) | ✅ `ubuntu-appindicators@ubuntu.com` 확장이 워처(`busctl --user list \| grep StatusNotifier`) | `트레이를 띄울 수 없습니다 — 세션 버스에 StatusNotifierWatcher가 없음 …` — GNOME은 AppIndicator 확장, KDE/Sway(waybar)는 내장 |
| **전역 단축키** | xdg 포털 `org.freedesktop.portal.GlobalShortcuts` v1 | ✅ (`busctl --user introspect org.freedesktop.portal.Desktop /org/freedesktop/portal/desktop org.freedesktop.portal.GlobalShortcuts`) · 첫 등록 = **사용자 확인 대화창** | `등록 실패 — xdg 포털 GlobalShortcuts가 없거나(GNOME 48+ · KDE 6+) 거부됨` → 트레이 좌클릭 |
| **키 주입** | Wayland = ★ **xdg 포털 `RemoteDesktop`**(첫 회 "원격 제어" 승인 · `restore_token` 영구) · X11 = `XTest`(x11rb) | ✅ `nexa-clip` → `paste inject : ok (wayland-portal-remotedesktop)`. ⚠️ Xwayland `-enable-ei-portal`에선 **XTest가 앱까지 못 간다**(08-30 실기 정정) | 포털도 `DISPLAY`도 없음 = `WaylandNoInjection` — 클립보드 적재까지만(FR-P-1) |
| **클립보드 읽기/쓰기** | ★ **data-control 있는 컴포지터만 `wl-paste`/`wl-copy`** · 없으면(GNOME) **XWayland `xclip`**(Mutter 양방향 동기화) — 판정은 `wayland_probe`(레지스트리 사실) | ✅ `clipboard watch : ok (xwayland-xclip)`. ⚠️ **08-30 실기**: data-control 없는 곳에서 wl-clipboard는 **매 호출 숨은 창으로 포커스를 뺏는다** — 폴링이면 타이핑 불가 | `클립보드 쓰기 도구가 없습니다 — xclip` |
| **창 앞으로(Wayland)** | 셸 발급 `xdg_activation` 토큰(SNI `ProvideXdgActivationToken`) | appindicator 확장이 준다 | 토큰 없음 = "앱이 준비되었습니다" 알림(Dock 강조) → 클릭 복귀 |

자동 확인: K-1 X11 경로는 `Xvfb :99 -screen 0 640x480x24 & DISPLAY=:99 cargo test -p nclip-plat -- --ignored x11_xtest`
(WAYLAND_DISPLAY는 비운다). 트레이는 D-Bus로 사람 없이 재현 가능 — `busctl --user call <이름> /MenuBar
com.canonical.dbusmenu GetLayout iias -- 0 -1 0` · `Event isvu -- <id> clicked s "" 0`(id 3 열기 · 4 종료 · 100+ 최근).
⚠️ `pkill -f "nexa-clip tray"`는 그 문자열을 인자로 가진 셸 자신도 죽인다 — `pgrep -x nexa-clip`으로 확인.

### 9-12. ★ 팝업 단축키 잔향(`c` 스톰) 자동 재현 — `scripts/linux-keyprobe`(09-27)

**증상**: 전역 단축키(예 `Shift+Alt+C`)로 팝업을 띄우면 **손을 다 뗐는데도** 검색창에 `cccc…`(한글 자판 `ㅊ`)가 끝없이 들어간다.
mac·Windows 없음. **근인(09-27 실측 · mutter 50.1 · XWayland 24.1.10)**: ① 팝업(XWayland 창)이 포커스를 받는 순간 X 서버 키 상태에
`Shift·Alt·c`가 **눌림으로 등록**된다(raw 이벤트 없이 — 컴포지터의 enter 상태 전달) ② 사용자가 **수식키를 쥔 채 `c`를 먼저 떼면
mutter가 그 해제를 삼킨다**(단축키가 소비한 키의 해제) → X 서버에 `c` 해제가 영영 안 와 **고착** → 서버 오토리피트 무한. 수식키를 먼저
떼면 해제가 정상 도착해 증상 없음. 포털 RemoteDesktop으로 **해제만** 주입해도 안 풀린다(누름/뗌은 풀림 · 팝업이 닫혀 포커스가 떠나면
XWayland가 전부 해제). 앱 쪽 처방 = [`nclip-plat::keystate_x11`](../crates/nclip-plat/src/keystate_x11.rs)(X `QueryKeymap` 프로브 · 포커스 뒤 800ms 창) +
[`keys::FocusResidue`](../crates/nexa-clip/src/keys.rs)(그 키는 **해제까지 입력이 아니다**). ⚠️ winit의 FocusIn 합성 Pressed 집합은 이 환경에서 **비어 있다**
(서버 등록이 FocusIn 뒤) — 그래서 앱이 직접 서버를 되묻는다.

하네스는 사람 없이 이 순서를 그대로 재현한다 — 포털로 단축키를 누르고·유지하고·**순서를 바꿔 떼며** XI2 raw 키 이벤트와 `QueryKeymap`
(서버가 눌렸다고 믿는 키)을 시각과 함께 찍고 팝업 스크린샷을 남긴 뒤 원상 복구(고착 풀기 · Esc)한다.

```sh
cd scripts/linux-keyprobe && cargo build          # 워크스페이스 밖 독립 패키지(제품 빌드·CI 무관)
# ★ 앱 이름의 스코프 안에서 — 에디터 터미널 그대로 띄우면 포털이 VS Code로 오인해 승인 대화창에서 멈춘다(9-11 · 09-05와 같은 함정)
systemd-run --user --scope --quiet --unit "app-gnome-nexa\x2dclip-$RANDOM.scope" \
  env NCLIP_RD_TOKEN=$HOME/.config/nexa-clip/portal-remotedesktop.token KEYPROBE_SHOT=/tmp/keyprobe.png \
  target/debug/linux-keyprobe 300 c-first 60        # 고착 재현(수정 전 = cccc… · 수정 후 = 검색창 비어 있음)
#                              300 mods-first 60    # 수식키 먼저 = 정상(대조)
#                              80 c-first 20        # 포커스 전 전부 해제 = 정상(대조)
# KEYPROBE_UNSTICK=release  → 해제만 주입으로는 안 풀리는 것 실증 · KEYPROBE_ESC_FIRST=1 → 팝업 닫으면 풀리는지
# KEYPROBE_TYPE=30,46,46    → 고착 중 타이핑(a·c·c): 검색은 되고 첫 c 한 글자만 빠진다(알려진 한계)
```

전제: 설치본이 떠 있고 단축키 등록 ✓ · `xdotool` · ImageMagick `import`. 로그의 `X RawKeyRelease kc=54`(c) 유무와 `서버 눌린 키 [54]`가
판정선이다. 앱 로그가 아니라 **X 서버 사실**을 찍으므로 winit·앱 수정과 무관하게 컴포지터 동작을 대조할 수 있다.
⚠️ **앱 재시작 직후 첫 팝업은 ~1s 뒤에 떠** 손을 다 뗀 뒤 포커스가 오므로 고착이 안 생긴다(무효 회차) — 한 번 열었다 닫은 뒤 돌린다.
XKB 오토리피트는 raw 이벤트가 **없고** `xev -id`로도 창의 KeyPress가 안 보였다 — **앱이 무엇을 받았는가**는 앱 계측으로만 본다:
`NEXA_CLIP_KEYDIAG=1`로 띄우면 팝업의 `KeyboardInput`(state·물리/논리 키·text·repeat·synthetic·admitted)·`Ime`·프로브 결과를 stdout에 찍는다
(설치본 조건으로 보려면 release 바이너리를 앱 이름 스코프에서 직접: `systemd-run --user --scope --unit "app-nexa\x2dclip-$$.scope" env NEXA_CLIP_KEYDIAG=1 target/release/nexa-clip`).

**하네스 교훈(10-04 15차 · Debug 인스턴스로 팝업 E2E)**:
- `NCLIP_RD_TOKEN`은 **쓸 수 있는 파일 경로**로 준다 — 쓸 수 없는 경로면 포털 "원격 데스크톱" 승인 창이 매 실행 뜬다. 쓸 수 있는 경로 + 첫 승인 때 "이 선택 기억" 한 번이면 이후 무인(Debug = VS Code 스코프에서도).
- `xdotool type` 전에 ibus를 `xkb:us::eng`로 바꾸고 끝나면 `hangul`로 되돌린다 — 안 바꾸면 한글 자모로 들어간다.
- 팝업이 뜬 뒤의 키(검색어 · Enter)는 xdotool로도 들어간다(팝업 = XWayland 창).

**⚠️ 설치본과 Debug를 오가면 키 주입 승인이 다시 뜬다(10-05)**: 포털 RemoteDesktop 복원 토큰(`~/.config/nexa-clip/portal-remotedesktop.token`)은 **앱 ID에 묶인다** —
설치본(`dev-install-linux.sh` = systemd-run `app-nexa\x2dclip` 스코프)이 토큰을 새로 받아 덮어쓰면, VS Code 스코프로 뜬 Debug(`dev-restart.sh`)는 그 토큰으로 복원하지 못하고
**승인 창을 띄운 채 기다린다**(로그에 "키 주입 권한" 줄이 ok도 실패도 안 찍힘 · `busctl --user tree org.freedesktop.portal.Desktop`에 `…/request/…/nclip_rd_start0`이 남음).
화면의 승인 창에 답하면 "키 주입 권한: ok". 반대 방향(Debug → 설치본)도 같다.

**GNOME 포털 단축키는 (앱, 단축키 id)별로 조합을 기억한다(10-05 · T-38)**: 승인한 조합은 `dconf dump /org/gnome/settings-daemon/global-shortcuts/`의
`[<앱 ID>] shortcuts=[('a1', {'shortcuts': <['<Shift><Alt>c']>, …}), …]`에 남는다(앱 ID = 스코프 이름 — 설치본 `nexa-clip` · VS Code에서 띄운 Debug `com.microsoft.VSCode`).
**같은 id로 다시 `BindShortcuts`하면 `preferred_trigger`가 달라도 기억한 옛 조합을 쓰고 승인 창도 안 뜬다** → 앱은 기본이 아닌 조합이면 id에 조합을 넣는다(`a1_shift_alt_v` · 기본 조합은 종전 `a{n}`이라 업그레이드 뒤 재승인 없음).
단축키가 안 바뀐다는 신고는 먼저 이 덤프에서 그 앱 ID의 조합을 본다. 실측: V로 바꿨다 C로 되돌린 뒤 목록은 `a1`·`a3`만(옛 `a1_shift_alt_v` 항목이 남지 않음 = 바인드마다 목록이 바뀌는 것으로 보임).

**앱이 고착을 스스로 푸는지 보기(10-04 22차 · T-66)**: 앱이 이제 포커스 뒤 5초 안에 고착을 보면 포털로 그 키의 누름+뗌을 주입해 푼다
(로그 "팝업: 단축키 글자 키 고착 — 풀기 주입(키 N개)"). 하네스가 대신 풀면 앱 동작을 가리므로 `KEYPROBE_UNSTICK=none`으로 돌려
**하네스는 풀지 않고** `서버 눌린 키`가 `[]`로 돌아오는지만 본다. ⚠️ **입력기 상태에 따라 새는 길이 다르다** — 영문 상태면 고착 글자의 오토리피트가
`KeyboardInput`으로 와 잔향 게이트에 걸리지만, **한글 상태면 IME Preedit/Commit("ㅊ")으로 와서 키 게이트를 지나간다**(09-27 실기는 영문이라 못 봤다).
팝업이 어느 상태로 시작하는지는 ibus-hangul `initial-input-mode`가 정한다 — 이 VM은 `latin`(팝업이 영문으로 시작) · `gsettings`로 `hangul`로 바꿔도
**실행 중 엔진에는 반영되지 않았다**(10-04 실측 · 엔진 재시작 필요 추정 · 바꿨으면 `latin`으로 되돌릴 것).

**한글 상태로 시작하는 팝업을 반복 재현하기(10-04 22차 · 사용자가 한글로 바꿔 둔 상태에서 4회 ✓)**:
- ⚠️ ibus-hangul은 **Esc를 "한글 끄기"**(`off-keys` = `Escape`)로 쓴다 → 하네스 끝의 Esc가 한글 상태를 꺼서 다음 회차가 영문으로 시작한다.
- 한글 상태는 **창을 넘어 이어진다** — 팝업은 직전 상태로 시작한다.
- 새 옵션: `KEYPROBE_CLOSE=toggle`(Esc 대신 단축키로 팝업 닫기) · `KEYPROBE_PRE=<evdev 목록>`(단축키 전에 키 주입).
- 절차: 준비 1회(`mods-first` · `KEYPROBE_TYPE=122` · `KEYPROBE_CLOSE=toggle` — 팝업 안에서 한/영 키로 한글 켜기) → 그 뒤 `c-first`를 `KEYPROBE_CLOSE=toggle`로 반복.
- ⚠️ 팝업 **밖** 창에서 `xdotool key Hangul` · `KEYPROBE_PRE=122`로는 팝업의 한글 상태가 바뀌지 않았다(원인 미확인).
- 팝업이 늦게 떠 하네스가 단축키를 오래 쥐면 열기/닫기 토글이 반복된다(T-57) — 그 회차는 무효(10-05 수정 뒤로는 반복이 걸러진다).

**단축키 길게 쥐기 = 토글 반복(T-57) 실측·판정(10-05)**: `dbus-monitor --session "interface='org.freedesktop.portal.GlobalShortcuts'"`로 보면
단축키를 쥐는 동안 mutter가 `Activated`를 **첫 신호 뒤 500ms(= `org.gnome.desktop.peripherals.keyboard delay`)에 둘째, 이후 약 30ms 간격으로 계속** 보내고
**`Deactivated`는 0건**이다(1.8초 유지에 70여 건). 판정 = 하네스로 단축키를 2초 이상 유지(`mods-first`)한 뒤 앱 로그에서 "팝업: 열기"가 **1회만**이고
"열기/닫기(토글)"이 연속으로 찍히지 않는지 · 뗀 뒤 다시 누르면 "팝업: 닫기(토글)"이 찍히는지(토글 유지)를 본다. 앱은 포털 시각으로 [키 반복 지연 + 120ms] 안의
둘째 신호부터 반복으로 보고 200ms 안에 이어지는 동안 버린다(`hotkey_linux.rs` `RepeatFilter`).

---

## 10. 배포 — `release.yml` · brew · winget · Chocolatey (09-04)

> 포장 상세(채널·타깃·매니페스트·스위치·검수 대기 판정)는 [`packaging/README.md`](../packaging/README.md)가 SSOT.
> 이식 원본 = `nexa-beep`(08-11 정책) + ★ **검수 대기 자동 판정**(09-04 사용자 요청).

```bash
# 1) main이 green인지 확인한다 — red 상태로 태그를 밀지 않는다.
gh run list --branch main --workflow ci --limit 1
# 2) 버전을 올린다(워크스페이스 단일 버전) — 태그와 다르면 meta 잡이 멈춘다.
$EDITOR Cargo.toml       # [workspace.package] version
# 3) 태그를 밀면 끝 — 5타깃 빌드 · 릴리스 공개 · brew 탭 · winget/choco 제출이 이어진다.
git tag v0.1.0 && git push origin v0.1.0
```

- ★ **Linux 저장소 `pkg.sosomlab.com`(10-05)**: `release.yml`의 `linux-repo` 잡이 릴리스 공개(`publish`) 뒤 `SosomLab/linux-repo`에 `repository_dispatch`(`app-released` · `client_payload` = `app · tag · repo · run_url` — linux-repo publish 실행 이름·요청 기록에 쓰임)를 보내 서명 APT 색인을 다시 만든다 · 시크릿 `LINUX_REPO_DISPATCH_TOKEN`(fine-grained · linux-repo Contents RW) · 없거나 실패해도 linux-repo의 하루 1회(12:17 KST) 정기 실행이 반영 · 사전 배포 태그는 보내지 않음 · 저장소 운영 = linux-repo `docs/`([35 §0-1](35-linux-distribution-channels.md)).
- winget·choco는 저장소 변수 `WINGET_PUBLISH`·`CHOCO_PUSH`와 시크릿(`WINGET_TOKEN`·`CHOCO_API_KEY`·`TAP_TOKEN` · 09-04 사용자 추가)이 있어야 나간다.
  ★ **v0.1.0~0.1.2(09-04·05)는 둘 다 `false`** — brew만(사용자 지시). ★ **v0.1.3(09-08)부터 `WINGET_PUBLISH=true`**(첫 제출 · 새 패키지는 수동 검수 — beep 0.2.14 PR이 09-01부터 OPEN인 것과 같은 큐) · `CHOCO_PUSH=false` 유지(beep 08-21 push가 18일째 피드에 없음 — 그 결과를 본 뒤 결정 · [TODO T-50](TODO.md)). ★ **09-27 `CHOCO_PUSH=true`** — beep 0.2.2가 validator·verifier Passed(모더레이터 대기뿐) · v0.1.5 첫 제출은 force 수동 실행(그동안 `WINGET_PUBLISH=false` — force가 winget guard도 무시하므로). ★ **v0.1.6(10-04 · 릴리스됨 · release `37189464160`)** — 결과: brew ✓ · winget 새 PR #446464 · #446465(en-US) · ✗ choco 잡 실패 = guard 결함(피드 API가 승인 전 패키지도 돌려줘 "공개됨" 오판 → push → 403 · 제출 안 됨) → ✅ **guard 수정**(10-04 · `IsApproved=true` 판정 · 음성 = clip 0.1.5 skip · 양성 = beep 0.2.2 go) · run은 빨강으로 둠(재실행해도 같은 403). 계획: winget = 열린 0.1.4 PR 2건(ko-KR)을 태그 직전에 닫고 `en-US`로 자동 제출 · choco = 0.1.5가 재제출 뒤 검수 중이라 guard 자동 skip(force 안 씀 — 검수 중 새 버전은 큐를 엉키게 한다) · brew 자동.
  ⚠️ choco guard는 **choco에 마지막으로 낸 버전이 승인됐는가**로 판정한다(10-05 개정 — 태그를 최신부터 훑어 Id+Version 항목이 **처음 나오는 버전**의 `IsApproved=true` · 조회 실패 = skip · 이력 없음 = 첫 제출 go). 종전(10-04)은 **직전 git 태그 버전**을 봐서, 0.1.6처럼 choco에 아예 못 낸 버전이 끼면 0.1.5가 승인돼도 **이후 릴리스가 영영 skip**되는 결함이 있었다(10-05 협업 세션 판정 · 대조 = 음성 clip 0.1.5 미승인 → go=false · 양성 beep 0.2.17 승인 → go=true · 이력 없음 가짜 Id → go=true). 그보다 앞서(10-04 이전) `<entry>` 유무만 봐 검수 중 패키지를 "공개됨"으로 오판했다.
  ★ **10-10 개정 — 패키지별 판정**(`c7fb80d`): `nexa-clip`(설치본)과 `nexa-clip-portable`을 **따로** 본다 — 승인된 패키지만 guard 출력 `pkgs`에 넣어 push(예: v0.2.1 = 포터블 0.1.5 승인 → 포터블만 0.2.1 제출 · 설치본은 0.1.5 검수 중이라 skip) · `force=true`는 두 패키지 다. 종전(묶음 판정)은 하나라도 미승인이면 둘 다 skip했다.
- ★ **직전 제출이 검수 대기 중이면 그 채널은 자동으로 건너뛴다**(guard 잡 — winget 열린 PR · choco 직전 버전 미승인). 릴리스·brew·다른 채널은 그대로.
  사람이 확인한 뒤 강제하려면 `publish-windows-packages` 수동 실행 `force=true`.
- 🔴 **스토어 검수 점검·메타데이터 규칙(10-04 · choco 0.1.5가 검수자 수정 요청으로 6일 멈춤 · [journal 10-04](journal/2026-10-04.md))**
  - **A. 상태 점검 = 페이지 상태 문구 + 댓글 전문.** choco는 피드 API(미승인 패키지는 안 보임)·Passed 배지로 끝내지 않고 `https://community.chocolatey.org/packages/<pkg>/<ver>`의 **상태 문구와 댓글 전문**을 읽는다. ★ **"Waiting for Maintainer" = 우리 차례**(검수자가 수정을 요청했다). winget도 라벨만 보지 않고 PR 댓글을 읽는다.
  - **B. 🔴 **winget · Chocolatey에 제출하는 내용은 전부 영어로 쓴다**(사용자 10-04) — 설명·요약뿐 아니라 스크립트 주석·출력 문구(`Write-Host`)·YAML 주석까지 · 대상 = `packaging/winget/**` · `packaging/choco/**`(제출되는 틀) · **한국어 병기도 하지 않는다** · 저장소의 다른 주석·문서는 한국어 그대로(제출 파일만 예외) · Homebrew 탭은 우리 저장소라 대상 아님 · 강제 = `packaging/render-manifests.sh` 게이트(ASCII 밖 글자가 있으면 `exit 1` · ps1 머리 BOM만 예외). 비상업 제한은 영어 문장(`License: … noncommercial use …`) · `<copyright>` 필수 — 게이트가 함께 강제(어기면 릴리스·제출 둘 다 멈춤). 게이트를 고치면 음성(막을 입력)과 양성(통과할 입력)을 둘 다 돌려 본다.**
    - ★ **범위 확대(사용자 10-10 — "패키지 게시 작업은 기본 문서·설명·버전 등 프로그램 내부 정보도 영어로")** · **한눈에 보기(사용자 11-03 — 헷갈리지 않게 범위만 명시 · 규칙 추가 없음)** — 아래 넷은 **전부 영어 · 한국어 병기 없음**:
      1. **제출 틀** — `packaging/winget/**` · `packaging/choco/**`의 설명·요약·스크립트 주석·`Write-Host`·YAML 주석(위 B · 게이트 강제).
      2. **프로그램 고정 정보** — `--version` · `--help`(usage) · `status` · `spike-paste` · `--license` CLI 출력.
      3. **설명·약관** — 패키지 설명(manifest `Description`/`ShortDescription` · nuspec `<summary>`/`<description>` · Homebrew 탭 `desc`) · 라이선스 안내 문장(`License: … noncommercial use …`) · EULA · **NSIS 라이선스 페이지**(`packaging/windows/installer.nsi` `MUI_PAGE_LICENSE`가 보여 주는 문서).
      4. **게시 문서·댓글** — 패키지 README · 릴리스 노트(`release.yml` `notes.md` 템플릿 · apt/dnf 설치 줄 포함) · **스토어 댓글**(choco 리뷰 상자 · winget PR 댓글 · 검수자 회신).
      - **영어가 아닌 것(한국어 유지)**: UI 화면(i18n · 시스템 언어 추종) · 콘솔 진단 로그 · 저장소 문서(`docs/**`) · 코드 주석. Homebrew 탭은 render 게이트 대상이 아닐 뿐 3번(설명)은 영어다. 원문 = CLAUDE.md §4.
  - **C. 새 채널·새 패키지 메타데이터는 beep 것을 먼저 대조**(통과한 본보기 · 재발명 금지).
  - **D. 반려 뒤 재제출 = 같은 버전.** `publish-windows-packages`는 기본 브랜치의 `packaging/`을 쓴다(자산만 태그에서) → 수정을 main에 push한 **뒤** `tag=vX.Y.Z force=true` · 그 실행 동안 `WINGET_PUBLISH=false`(force가 winget guard도 무시) → 끝나면 `true` 복구.
- 태그 없이 산출물만 보려면 Actions → release → *Run workflow*(초안).
- Linux 산출물은 **zig 링커로 glibc 2.17 기준** 링크(배포판 비종속 · 09-04) — 심볼 게이트가 2.17 초과·시스템 라이브러리 링크를 막는다([packaging/README §Linux](../packaging/README.md#linux--배포판-비종속09-04)).

### 10-1. 명령 모음 — 로컬 릴리스 빌드 · 드라이런 · 태그 (09-04 사용자 요청)

```bash
# ── 로컬 릴리스 프로필 빌드(디버그 대신 최적화 바이너리로 실기 — 두 실행 파일 모두)
cargo build --release -p nexa-clip -p nclip-imgdec
ls -la target/release/nexa-clip* target/release/nclip-imgdec*      # 크기 게이트 ≤ 10MB
./target/release/nexa-clip --version                               # 워크스페이스 버전 확인
./target/release/nexa-clip tray                                    # 릴리스 바이너리로 상주(데이터는 exe 옆 data/)
#   Windows(PowerShell): Start-Process .\target\release\nexa-clip.exe -ArgumentList tray

# ── 라이선스 CLI(10-10 · DR-47 ⑦ · nclip-license) — 데이터 폴더 기준(포터블 = exe 옆 data/license → 기기 공용은 읽기만)
./target/release/nexa-clip --license status                       # 상태(Free/Trial/Pro/Org · ID · 파일 · 기기 코드)
./target/release/nexa-clip --license path                         # 라이선스 파일을 찾는 폴더들
./target/release/nexa-clip --license request "이름" "메일@주소"     # 요청 코드 한 줄(NEXAREQ1.…) — 발급 담당에게 보낸다
./target/release/nexa-clip --license install <파일.license>        # 검증 통과만 설치(실패 = 종료 1)
./target/release/nexa-clip --license remove                       # 설치한 라이선스 제거

# ── Windows E2E(10-10) — --profile e2e 격리 · 실제 클립보드는 끝에 원복 · 키 주입 허용 경로 · 다른 인스턴스(Debug)는 먼저 종료(전역 단축키는 한 프로세스만)
pwsh scripts/win-e2e.ps1                                           # 기동·캡처·팝업·붙여넣기(글 있는 메모장)·설정 [닫기]·둘째 인스턴스 → target\e2e\result-*.json
#   ★ 대상 = 스크립트 전용 창(scripts/win-e2e-target.ps1 · 기본 -Target own) — 사용자 메모장·문서를 건드리지 않는다(10-10 사고 뒤 7a62590)
#   -Target notepad = 실제 메모장 재현이 꼭 필요할 때만 · notepad.exe가 하나라도 떠 있으면 시작하지 않음(exit 2) · 실행 중엔 PC를 쓰지 않는다(SendKeys)

# ── 디버그 빌드 재시작(개발 반복) — Linux는 scripts/dev-restart.sh · Windows는 아래 두 줄
taskkill //F //IM nexa-clip.exe; cargo build -p nexa-clip && ./target/debug/nexa-clip.exe tray

# ── Linux 설치본 실기(09-05 · win·mac 스크립트의 Linux 판) — .deb 설치본(/usr/bin)을 갈아 끼운다
scripts/dev-install-linux.sh --deb       # 1회: 로컬 소스로 .deb 생성 + sudo dpkg -i (배포본을 받아 설치해도 된다)
scripts/dev-install-linux.sh [--debug]   # 빌드 → 종료 → /usr/bin 교체 → 설치 런처(.desktop)로 재시작

# ── mac 설치본 실기(09-04 · dev-install-win.ps1의 mac 판) — brew cask 설치본(/Applications/Nexa Clip.app)을 갈아 끼운다
scripts/mac-dev-cert.sh                  # 1회: 자체 서명 신원(TCC는 서명으로 앱 식별 — 애드혹은 교체마다 손쉬운 사용 권한 리셋)
scripts/dev-install-mac.sh [--debug]     # 빌드 → 종료 → 번들 교체 → 재서명 → 재시작(신원 있으면 그것으로)
scripts/mac-ppt-e2e.sh                   # PowerPoint 자동 실기 12항(서식 텍스트 · 글상자 2개 — 복사→재게시→붙여넣기 검증)
scripts/mac-paste-e2e.sh                 # 붙여넣기 자동 실기 3항(설정 단축키로 팝업 Enter·⇧Enter·전역 평문 → TextEdit)
scripts/settings-cmd-e2e.sh              # ★ 설정 창 기동 명령 자동 시험 9판정(11-08 · T-84 · 3-OS bash · --profile cmd-e2e 격리 · 입력 주입 0 · Windows Git Bash = 임시 폴더 cygpath -m · 11-16) — 명령 표 = crates/nexa-clip/src/settings_win.rs 머리말
scripts/popup-cmd-e2e.sh                 # ★ 팝업 선택 로직 자동 시험 6판정(11-16 · T-84 확장 · 셸 기동 명령 popup.*·clip.*·shell.* · --profile popup-e2e 격리 · 실제 클립보드·OS 입력 0 · 팝업 창은 1~2초 뜸) — 명령 표 = crates/nexa-clip/src/tray_cmd.rs startup_cmd 문서 주석
scripts/sync-cmd-e2e.sh                  # ★ 동기화 비접촉 실측 10판정(12-13 · 격리 프로필 sync-e2e-a/b LAN 직결 · env NEXA_CLIP_TEST_ISOLATE = 실제 클립보드·수신 게시 0 · 단건·폭주 30건·3MB · ≈40초 · 트레이 아이콘 2개만) — 릴레이 경로는 대상 아님
SYNC_E2E_RELAY=beepd.sosomlab.com scripts/sync-cmd-e2e.sh   # ★ 같은 시험을 릴레이 경유로(12-13 · 두 인스턴스 NEXA_CLIP_TEST_NO_LAN=1 · 큰 항목 8MB · ≈100초 · 공식 서버로 시험 트래픽 ≈8MB가 지나감 — 사용자 승인 후)
#   ↳ LAN 모드 판정 ④ 큰 폭주(12-13 · 1MB×12 연속 → 마지막 도착 · 셸 대기 칸 생략 수 참고 · 건수 = env SYNC_E2E_NBIG · 릴레이 모드는 생략) — 11판정 ≈60초
scripts/mac-grant-accessibility.sh       # 주입이 안 붙을 때: TCC 항목 리셋→재시작→토글 ON→검증(토글은 최초 서명에 고착 · 껐다 켜도 무효)

# ── 배포 파이프라인 드라이런(태그 없이 · 초안 릴리스만) — 5타깃 빌드·게이트·매니페스트까지 그대로 돈다
gh workflow run release --ref main -R SosomLab/nexa-clip
gh run list -R SosomLab/nexa-clip --workflow release -L 1          # run id
gh run watch <run-id> -R SosomLab/nexa-clip --exit-status --interval 30
gh run view <run-id> -R SosomLab/nexa-clip --log-failed | tail -80   # 실패 잡 로그
gh release list -R SosomLab/nexa-clip                              # 초안(v0.0.0-dev.<sha>) 확인 · 검증 뒤 지운다
gh release delete v0.0.0-dev.<sha> -R SosomLab/nexa-clip --cleanup-tag -y

# ── 정식 태그(brew만 · winget/choco 제외 — 09-04 v0.1.0 방식)
gh variable set WINGET_PUBLISH --body false -R SosomLab/nexa-clip
gh variable set CHOCO_PUSH --body false -R SosomLab/nexa-clip
git tag -a v0.1.0 -m "Nexa Clip 0.1.0" && git push origin v0.1.0
gh run list -R SosomLab/nexa-clip --workflow homebrew -L 1         # 릴리스 뒤 brew 탭 갱신 잡
```

- ★ **설치본 자리에서 실기**(Linux · 09-05 사용자 요청 — win·mac 스크립트의 Linux 판). 배포된 `.deb`를 한 번 설치해
  **실제 설치 위치(`/usr/bin`)를 기준으로** 실기하고, 이후 소스를 고치면 **릴리스 빌드 → 그 자리에 복사 → 재시작**만 한다(재설치 없음):

  ```bash
  # ① 최초 1회 — 배포본 설치(릴리스 자산이 곧 사용자가 받는 것)
  curl -sLO https://github.com/SosomLab/nexa-clip/releases/download/v0.1.3/nexa-clip-0.1.3-linux-x64.deb
  sudo dpkg -i nexa-clip-0.1.3-linux-x64.deb
  #    (로컬 소스로 만들어 설치하려면)  scripts/dev-install-linux.sh --deb

  # ② 이후 반복 — 고치고 이 한 줄(빌드 → 종료 → /usr/bin 교체 → 설치 런처로 재시작)
  scripts/dev-install-linux.sh              # 릴리스 프로필(기본)
  scripts/dev-install-linux.sh --debug      # 디버그 프로필(진단)
  scripts/dev-install-linux.sh --assets     # .desktop·아이콘까지 갱신
  ```

  - 설치 위치는 `command -v nexa-clip`으로 **찾는다**(비표준 위치는 `NEXA_INSTALL_DIR=`로 지정). `/usr` 아래면 복사에 sudo가 붙는다.
  - 데이터는 `/usr`가 **업그레이드 교체 자리**라 exe 옆이 아니라 `~/.config/nexa-clip`을 쓴다 — 개발 인스턴스(`target/debug/data`)와 **이력·설정·신원이 다르다**(mac·win과 같은 성질).
  - ★ 재시작은 **설치된 `.desktop`을 경로로 지정해** 띄운다(`gio launch /usr/share/applications/nexa-clip.desktop`). 바이너리를 직접 실행하거나 `systemd-run`으로 띄우면 포털이 앱을 식별하지 못해 **전역 단축키 등록이 실패**한다(09-05 실측). `gtk-launch nexa-clip`은 ID로 찾아 앱이 제 손으로 쓴 사용자 런처(`~/.local/share/applications`)가 `/usr/share` 것을 가릴 수 있어 쓰지 않는다.
  - 설치본은 콘솔이 없다 — 스크립트가 stdout을 `target/installed-nexa-clip.log`로 모은다(`tail -f`).
- ★ **설치본 자리에서 실기**(Windows · 09-04 사용자 요청) — setup으로 설치한 폴더(`%LOCALAPPDATA%\Programs\NexaClip`)에
  빌드한 실행 파일 2개를 덮어쓰고 기존 프로세스(개발 인스턴스 포함 — 단일 인스턴스 가드)를 끝낸 뒤 설치본을 다시 띄운다:

  ```powershell
  pwsh scripts/dev-install-win.ps1           # 릴리스 프로필(기본 · 배포본과 같은 최적화)
  pwsh scripts/dev-install-win.ps1 -Debug    # 디버그 프로필(진단)
  ```

  설치본은 exe 옆 `data\`를 쓰므로 개발 인스턴스(`target\debug\data`)와 이력·설정이 **다르다**. 설치본은 콘솔이 없어
  `--version`을 파이프로 받으면 stdout 패닉(os error 232)이 난다 — 스크립트는 버전을 `Cargo.toml`에서 읽는다.
- 릴리스 워크플로는 **태그 = `Cargo.toml` 버전**이어야 meta 잡을 통과한다. 드라이런은 `0.0.0-dev.<sha>`로 이름 붙는다.
- 로컬 릴리스 빌드는 CI와 프로필이 같지만 Linux의 zig 링커(glibc 2.17)·심볼 게이트는 CI에서만 돈다.

### 10-2. 릴레이 서버 `nexa-beepd` — **clip에 포함되지 않는다 · 별도 실행 · `nexa-beep`에서 배포** (09-05 사용자 요청)

> 사용자용 안내는 위키 [릴레이 서버](https://github.com/SosomLab/nexa-clip/wiki/릴레이-서버) 페이지가 SSOT. 여기는 개발·운영 관점의 요점만.

| 항목 | 내용 |
|---|---|
| 무엇 | 원격 동기화의 중계 서버. **봉투만 중계**(Noise E2E · DR-4) — 내용·기기 명부를 갖지 않는다 |
| 어디서 배포 | **`nexa-beep` 저장소** `crates/nexa-beepd`(워크스페이스 멤버 · beep DR-9 개정) → 클라 `v*`와 **분리된 `beepd-v*` 태그** · `release-server.yml` → <https://github.com/SosomLab/nexa-beep/releases> (최신 `beepd-v0.2.5` · 08-22) · `brew install kiros33/tap/nexa-beepd` |
| clip과의 관계 | clip은 서버 코드를 갖지 않고 `nclip-sync/*`에 **`nbeep-relay` 와이어 사본**을 둔다([22 원장 I-5](22-upstream-beep-liaison.md) · 사본 채택 09-03). 와이어를 바꾸면 **양쪽 동기 필수** — 도메인 문자열·prologue·타이브레이크는 [22](22-upstream-beep-liaison.md)·[32 전달문](32-beep-handover.md) |
| 실행 | `nexa-beepd --port 47300 --key <경로>/beepd.key --verbose` — TCP+UDP 같은 번호 · 첫 실행이 키 생성 + **서버 신원(핀) 64hex 출력**(클라가 TOFU로 고정 · `server.pin`) · 상주 RSS ≈ 1MB · 저장 없음(재시작 안전) |
| 공식 서버 | `beepd.sosomlab.com:47300` · 핀 `5c5ee932…`(전문은 beep [41 §8-1](../../nexa-beep/docs/41-beepd-ops-guide.md)) — clip 설정 기본값. 무료 티어 VM 1대 · 가용성 미보장 |
| 운영 절차 | 3-OS 상주(systemd · launchd · 작업 스케줄러) · 이중 방화벽(클라우드 SG + OS) · 키 백업(잃으면 전 사용자 핀 불일치) · 저메모리 VM 체크리스트 = **beep [41 beepd 운영 가이드](../../nexa-beep/docs/41-beepd-ops-guide.md)** 가 SSOT(clip에서 복제하지 않는다) |
| 서버 없이 | 릴레이 **None** = LAN 직결만(T-26) — 같은 네트워크 안에서는 서버 불요 |
| 두 PC 실기 | [21 §6](21-manual-test.md) S1(릴레이) · S2(None) — 릴레이 실기 전에 **서버가 떠 있는지**(`Test` 노트의 주소·핀 8자)부터 본다 |
