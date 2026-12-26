#!/usr/bin/env bash
# sync-cmd-e2e.sh — 동기화 경로 비접촉 자동 실측(12-13 · T-96·T-100 후속 · 셸 기동 명령 `clip.push`·`clip.pushn`).
#   같은 PC에 격리 프로필 두 개(sync-e2e-a = 보내는 쪽 · sync-e2e-b = 받는 쪽)를 LAN 직결(sync.relay=none)로
#   붙이고, A에 기동 명령으로 항목을 넣어 B가 받는지를 **콘솔 로그 대조**로 판정한다.
#   ★ 실제 클립보드 · 사용자 창 · 설치본 접촉 0 — 두 인스턴스 모두 env `NEXA_CLIP_TEST_ISOLATE=1`
#     (감시 스냅숏 버림 · 수신 게시 생략)로 뜨고, 팝업도 열지 않는다. 보이는 것 = 트레이 아이콘 둘(≈40초).
#   핸들·페어링 암호는 실행마다 새 난수라 LAN의 다른 기기(설치본 포함)와 만나지 않는다.
#   ★ 릴레이 모드(env `SYNC_E2E_RELAY=<서버>` · 예 beepd.sosomlab.com): 두 인스턴스에 `NEXA_CLIP_TEST_NO_LAN=1`을
#     더해 LAN 직결을 끄고 **릴레이 서버 경유**로만 붙인다(T-96 2/3·3/3 송신 역압·수신 상한 경로) —
#     시험 데이터(난수 핸들 · 봉인된 조각 ≈ 큰 항목 크기)가 그 서버를 지나간다. 큰 항목 기본 8MB · 대기 길게(≈80초).
# 시나리오: ① 단건 ② 폭주 30건(최신 한 건 보장 · T-100/T-96) ③ 큰 항목 3MB(조각 조립)
#   ④ 큰 폭주(LAN 모드만 · 1MB 12건 연속) — 전파 워커가 한 건을 처리하는 동안 다음 것이 밀려, 셸 대기 칸
#     (T-100 `LatestSlot`)의 덮어쓰기("전파 대기 n건 생략")가 실제로 일어나는지 본다. 판정 = 마지막 것 도착 · 생략 수는 참고.
# 쓰는 법: scripts/sync-cmd-e2e.sh [실행 파일(기본 target/debug/nexa-clip)]
#   먼저 `cargo build -p nexa-clip`. 시작 전에 두 프로필 폴더를 비운다(격리 프로필만).
#   진행 = 단계마다 한 줄(`[n/5] …`) · 원 로그 = 끝에 찍는 폴더의 a.log · b.log(실패 때만 열면 된다).
# 종료 코드 = 실패 수(0 = 전부 통과).

set -uo pipefail
cd "$(dirname "$0")/.."

BIN="${1:-target/debug/nexa-clip}"
[ -x "$BIN" ] || [ -x "$BIN.exe" ] || { echo "실행 파일 없음: $BIN — 먼저 cargo build -p nexa-clip" >&2; exit 99; }
[ -x "$BIN" ] || BIN="$BIN.exe"

BASE="$(cd "$(dirname "$BIN")" && pwd)/data/profiles"   # Debug = 실행 파일 옆 data/(포터블)
PA=sync-e2e-a; PB=sync-e2e-b
XA="$BASE/$PA"; XB="$BASE/$PB"
TMP_BASE="${TMPDIR:-/tmp}"
case "$(uname -s)" in MINGW*|MSYS*|CYGWIN*) TMP_BASE="$(cygpath -m "${TMPDIR:-${TEMP:-/tmp}}")";; esac
D="$(mktemp -d "$TMP_BASE/nclip-sync-e2e.XXXXXX")"
T0=$(date +%s)
RELAY="${SYNC_E2E_RELAY:-}"
if [ -n "$RELAY" ]; then MODE=relay; VIA=relay; NO_LAN=1; RELAY_CFG="$RELAY"; BIG="${SYNC_E2E_BIG:-8000000}"
else MODE=lan; VIA=LAN; NO_LAN=; RELAY_CFG=none; BIG="${SYNC_E2E_BIG:-3000000}"; fi

PASS=0; FAIL=0; WARN=0
ok(){ PASS=$((PASS+1)); echo "  ✓ $1"; }
bad(){ FAIL=$((FAIL+1)); echo "  ✗ $1"; }
warn(){ WARN=$((WARN+1)); echo "  ⚠ $1"; }
step(){ echo "[$1/5] $2 (+$(( $(date +%s) - T0 ))s)"; }
cnt(){ grep -c -- "$2" "$D/$1" 2>/dev/null || true; }             # cnt <로그> <고정 문자열 패턴>
line(){ grep -n -m1 -- "$2" "$D/$1" 2>/dev/null | cut -d: -f1; }   # 첫 일치 줄 번호(없으면 빈 값)
sum_re(){ grep -o -- "$2" "$D/$1" 2>/dev/null | grep -o '[0-9]\+' | awk '{s+=$1} END{print s+0}'; }

# 인스턴스 하나를 띄우고 끝날 때까지 기다린다 — run <프로필> <로그> <상한 초> <명령…> · 배경 PID는 RUN_PID.
launch(){ # launch <프로필> <로그> <명령 쉼표 묶음>
  NEXA_CLIP_TEST_ISOLATE=1 NEXA_CLIP_TEST_NO_LAN="$NO_LAN" NEXA_CLIP_TEST_BEACON_PORT="${SYNC_E2E_BEACON_PORT:-47391}" NEXA_CLIP_DIAG=1 NEXA_CLIP_STARTUP_CMD="$3" \
    "$BIN" --profile "$1" tray >"$D/$2" 2>&1 &
  RUN_PID=$!
}
waitpid(){ # waitpid <PID> <상한 초> <이름> — 넘으면 TIMEOUT으로 적고 그 PID만 끝낸다
  local i; for i in $(seq "$2"); do kill -0 "$1" 2>/dev/null || break; sleep 1; done
  if kill -0 "$1" 2>/dev/null; then kill "$1"; bad "TIMEOUT — $3 이 $2초 안에 끝나지 않음(shell.quit 미도달)"; fi
  wait "$1"; return $?
}

# ── 1/5 준비: 프로필 비우기 · 설정 미리 쓰기 ─────────────────────────────────
step 1 "준비 — 격리 프로필 2개 · settings.cfg · 모드 $MODE(sync.relay=$RELAY_CFG)"
case "$XA" in */data/profiles/sync-e2e-a) rm -rf "$XA";; esac
case "$XB" in */data/profiles/sync-e2e-b) rm -rf "$XB";; esac
mkdir -p "$XA" "$XB"
HANDLE="e2e-$RANDOM$RANDOM"; PASSPH="pw-$RANDOM$RANDOM$RANDOM"
for p in a b; do
  printf '_schema=1\nsync.enabled=on\nsync.relay=%s\nsync.handle=%s\nsync.passphrase=%s\nsync.device_name=e2e-%s\n' \
    "$RELAY_CFG" "$HANDLE" "$PASSPH" "$p" >"$BASE/sync-e2e-$p/settings.cfg"
done

# ── 2/5 신원 생성: 한 번 띄웠다 끝내 identity.key를 만들고 서로 승인(devices.txt) ──
step 2 "신원 생성 · 상호 승인"
launch "$PA" a0.log "shell.quit"; waitpid "$RUN_PID" 30 "A 신원 생성"
launch "$PB" b0.log "shell.quit"; waitpid "$RUN_PID" 30 "B 신원 생성"
hexkey(){ od -An -tx1 -j36 -N32 "$1" 2>/dev/null | tr -d ' \n'; }   # 공개키 = 파일 바이트 36..68
HA="$(hexkey "$XA/identity.key")"; HB="$(hexkey "$XB/identity.key")"
if [ "${#HA}" -eq 64 ] && [ "${#HB}" -eq 64 ] && [ "$HA" != "$HB" ]; then
  ok "신원 2개 생성(A ${HA:0:8}… · B ${HB:0:8}…) · 격리 줄 $(cnt a0.log '시험 격리: 켜짐')/$(cnt b0.log '시험 격리: 켜짐')"
else
  bad "identity.key 읽기 실패(A ${#HA}자 · B ${#HB}자) — a0.log:"; tail -8 "$D/a0.log"
fi
printf 'v2 %s 0 0 - A e2e-b\n' "$HB" >"$XA/devices.txt"
printf 'v2 %s 0 0 - A e2e-a\n' "$HA" >"$XB/devices.txt"

# ── 3/5 본 실행: B(받는 쪽) 먼저 · A(보내는 쪽)가 15초 뒤부터 넣는다 ──────────────
BURST=30
# 대기(10초 단위 반복 수) — 세션 성립 전 · 큰 항목 뒤 · B 전체. 릴레이는 접속·랑데부와 서버 속도 한도(기본 1MiB/s)만큼 길게.
# NBIG = ④ 큰 폭주 건수(릴레이는 서버 속도 한도 때문에 0 = 생략 · env SYNC_E2E_NBIG로 바꿈).
if [ "$MODE" = relay ]; then W_CONN=3; W_BIG=3; W_B=9; LIM_A=130; LIM_B=150; EST=85; NBIG="${SYNC_E2E_NBIG:-0}"
else W_CONN=1; W_BIG=0; W_B=5; LIM_A=90; LIM_B=90; EST=60; NBIG="${SYNC_E2E_NBIG:-12}"; fi
A_CMDS=()
for _ in $(seq "$W_CONN"); do A_CMDS+=("shell.sleep:10000"); done   # 세션 성립 대기(LAN 비콘 5초 주기 · 릴레이 랑데부)
A_CMDS+=("shell.sleep:5000" "clip.push:E2E-single" "shell.sleep:2000")   # ① 단건
for i in $(seq -w "$BURST"); do A_CMDS+=("clip.push:E2E-burst-$i"); done   # ② 폭주(16ms 틱마다 하나)
A_CMDS+=("shell.sleep:4000" "clip.pushn:$BIG")                              # ③ 큰 항목
for _ in $(seq "$W_BIG"); do A_CMDS+=("shell.sleep:10000"); done
if [ "$NBIG" -gt 0 ]; then                                                  # ④ 큰 폭주(크기가 달라 내용도 다르다)
  A_CMDS+=("shell.sleep:3000")
  for i in $(seq "$NBIG"); do A_CMDS+=("clip.pushn:$((1000000+i))"); done
  A_CMDS+=("shell.sleep:8000")
fi
A_CMDS+=("shell.sleep:6000" "shell.quit")
B_CMDS=()
for _ in $(seq "$W_B"); do B_CMDS+=("shell.sleep:10000"); done
B_CMDS+=("shell.sleep:5000" "shell.quit")
step 3 "본 실행 — B 기동 → A 기동(단건 · 폭주 ${BURST}건 · 큰 항목 $((BIG/1000000))MB) · 예상 ≈${EST}초"
launch "$PB" b.log "$(IFS=,; echo "${B_CMDS[*]}")"; PID_B=$RUN_PID
sleep 1
launch "$PA" a.log "$(IFS=,; echo "${A_CMDS[*]}")"; PID_A=$RUN_PID
echo "  프로세스: A pid $PID_A · B pid $PID_B · 로그 $D"
waitpid "$PID_A" "$LIM_A" "A"; RC_A=$?
step 4 "A 종료(exit $RC_A) — B 마감 대기"
waitpid "$PID_B" "$LIM_B" "B"; RC_B=$?

# ── 5/5 판정 ───────────────────────────────────────────────────────────────
step 5 "판정"
# ⓐ 격리 — 두 인스턴스 모두 스위치가 켜졌고, 실제 클립보드 게시가 한 번도 없다
PUB=$(( $(cnt a.log '동기화: 클립보드 게시 —') + $(cnt b.log '동기화: 클립보드 게시 —') ))
[ "$(cnt a.log '시험 격리: 켜짐')" -eq 1 ] && [ "$(cnt b.log '시험 격리: 켜짐')" -eq 1 ] && [ "$PUB" -eq 0 ] \
  && ok "ⓐ 시험 격리 켜짐(A·B) · 실제 클립보드 게시 0" || bad "ⓐ 격리 줄 A $(cnt a.log '시험 격리: 켜짐')·B $(cnt b.log '시험 격리: 켜짐') · 게시 $PUB"
# ⓑ 세션 — 양쪽에 그 경로($VIA)의 연결 줄, A에서는 첫 push보다 먼저 · 다른 경로의 연결은 0
[ "$MODE" = relay ] && OTHER='★ 기기 연결(LAN)' || OTHER='★ 기기 연결(relay)'
LC=$(line a.log "★ 기기 연결($VIA)"); LP=$(line a.log '기동 명령: clip.push:E2E-single')
NOTHER=$(( $(cnt a.log "$OTHER") + $(cnt b.log "$OTHER") ))
if [ -n "$LC" ] && [ -n "$LP" ] && [ "$LC" -lt "$LP" ] && [ "$(cnt b.log "★ 기기 연결($VIA)")" -ge 1 ] && [ "$NOTHER" -eq 0 ]; then
  ok "ⓑ $VIA 세션 성립(A 줄 $LC < 첫 push 줄 $LP · B 연결 $(cnt b.log "★ 기기 연결($VIA)") · 다른 경로 0)"
else
  bad "ⓑ $VIA 세션 미성립 또는 늦음(A 연결 줄 '${LC:-없음}' · 첫 push 줄 '${LP:-없음}' · B 연결 $(cnt b.log "★ 기기 연결($VIA)") · 다른 경로 연결 $NOTHER · 비콘 수신 A $(cnt a.log '비콘 수신')/B $(cnt b.log '비콘 수신') · LAN 끔 줄 A $(cnt a.log '시험: LAN 직결 끔')/B $(cnt b.log '시험: LAN 직결 끔'))"
fi
# ⓒ 승인 — 승인 전 버림 0
[ "$(cnt b.log '승인 전이라 버림')" -eq 0 ] && ok "ⓒ 승인 게이트 통과(버림 0)" || bad "ⓒ 승인 전 버림 $(cnt b.log '승인 전이라 버림')건 — devices.txt 사전 승인이 먹지 않음"
# ① 단건 — B가 받고 이력에 넣는다(게시는 격리로 생략)
[ "$(cnt b.log '이력: New — "E2E-single"')" -eq 1 ] \
  && ok "① 단건 수신 → B 이력 등재(E2E-single)" || bad "① B 이력에 E2E-single $(cnt b.log '이력: New — "E2E-single"')건(기대 1)"
# ② 폭주 — 마지막 것은 반드시 도착 · 받은 수 = 보낸 수 · B에서 폭주 항목의 마지막 등재 = 마지막 번호
LASTN=$(printf '%0*d' "${#BURST}" "$BURST")
RX_B=$(grep -c '이력: New — "E2E-burst-' "$D/b.log" 2>/dev/null || true)
LAST_B=$(grep -o '이력: New — "E2E-burst-[0-9]*' "$D/b.log" 2>/dev/null | tail -1 | grep -o '[0-9]*$')
[ "$RX_B" -ge 1 ] && [ "$RX_B" -le "$BURST" ] && [ "$LAST_B" = "$LASTN" ] \
  && ok "② 폭주 ${BURST}건 → B 수신 ${RX_B}건 · 마지막 등재 = burst-$LAST_B(최신 보장)" \
  || bad "② 폭주: B 수신 ${RX_B}건 · 마지막 등재 burst-'${LAST_B:-없음}'(기대 $LASTN)"
# ②′ 회계(참고) — 보낸 줄 + 셸 생략 + 세션 건너뜀 = 넣은 수(단건 1 + 폭주 + 큰 항목 1)
TX_A=$(cnt a.log '동기화: → e2e-b'); SK1=$(sum_re a.log '전파 대기 [0-9]\+건 생략'); SK2=$(sum_re a.log '밀린 [0-9]\+개 건너뜀')
RX_ALL=$(cnt b.log '동기화: ← e2e-a 항목 수신')
TOTAL=$((BURST+2+NBIG))
[ $((TX_A+SK1+SK2)) -eq "$TOTAL" ] && [ "$RX_ALL" -eq "$TX_A" ] \
  && ok "②′ 회계 일치 — 보냄 $TX_A + 셸 생략 $SK1 + 세션 건너뜀 $SK2 = $TOTAL · B 수신 $RX_ALL" \
  || warn "②′ 회계 불일치(참고) — 보냄 $TX_A + 셸 생략 $SK1 + 세션 건너뜀 $SK2 ≠ $TOTAL 또는 B 수신 $RX_ALL ≠ 보냄"
# ③ 큰 항목 — 조각 조립 뒤 글자 수 그대로 · 수신 예산 초과 0
[ "$(cnt b.log "항목 수신 — text ${BIG}자")" -eq 1 ] && [ "$(cnt b.log '수신 예산 초과')" -eq 0 ] \
  && ok "③ 큰 항목 $((BIG/1000000))MB 수신(text ${BIG}자 · 예산 초과 0)" \
  || bad "③ 큰 항목: 'text ${BIG}자' 수신 $(cnt b.log "항목 수신 — text ${BIG}자")건 · 예산 초과 $(cnt b.log '수신 예산 초과') · A 보냄 줄: $(grep -- '동기화: → e2e-b' "$D/a.log" | tail -1)"
# ③′ 참고 — 큰 항목이 A의 push에서 B의 수신까지 걸린 시간(로그 시각 · NEXA_CLIP_DIAG 시각 접두)
TS_TX=$(grep -m1 -B0 -A40 "기동 명령: clip.pushn:" "$D/a.log" | grep -m1 -o '^\[[0-9:.]*\] 이력' | grep -o '[0-9:]\{8\}')
TS_RX=$(grep -m1 "항목 수신 — text ${BIG}자" "$D/b.log" | grep -o '^\[[0-9:]*' | grep -o '[0-9:]\{8\}')
echo "  · 큰 항목 시각: A 등재 ${TS_TX:-?} → B 수신 ${TS_RX:-?} · A 송신 줄: $(grep -- "동기화: → e2e-b" "$D/a.log" | tail -1 | sed 's/^.*동기화: //')"
# ④ 큰 폭주 — 마지막 것은 반드시 도착 · 셸 대기 칸 덮어쓰기(T-100) 관찰 여부는 참고
if [ "$NBIG" -gt 0 ]; then
  LAST4=$((1000000+NBIG))
  RX4=$(grep -c '항목 수신 — text 10000[0-9][0-9]자' "$D/b.log" 2>/dev/null || true)
  [ "$(cnt b.log "항목 수신 — text ${LAST4}자")" -eq 1 ] && [ "$RX4" -le "$NBIG" ] \
    && ok "④ 큰 폭주 1MB×${NBIG} → B 수신 ${RX4}건 · 마지막(${LAST4}자) 도착 · 셸 대기 칸 생략 ${SK1}건(T-100 덮어쓰기 $([ "$SK1" -gt 0 ] && echo 관찰 || echo 미관찰))" \
    || bad "④ 큰 폭주: 마지막(${LAST4}자) 수신 $(cnt b.log "항목 수신 — text ${LAST4}자")건 · B 수신 ${RX4}건 · 셸 생략 ${SK1} · 예산 초과 $(cnt b.log '수신 예산 초과')"
fi
# ⓓ 되돌려 보내기 없음 — B는 받은 것을 A로 전파하지 않는다(B 송신 0 · A 수신 0)
[ "$(cnt b.log '동기화: → e2e-a')" -eq 0 ] && [ "$(cnt a.log '동기화: ← e2e-b 항목 수신')" -eq 0 ] \
  && ok "ⓓ 에코 없음(B→A 송신 0)" || bad "ⓓ 에코: B→A 송신 $(cnt b.log '동기화: → e2e-a') · A 수신 $(cnt a.log '동기화: ← e2e-b 항목 수신')"
# ⓔ 종료 · 명령 수 · 모르는 명령 0 · 패닉 0
NA=$(cnt a.log '기동 명령:'); NB=$(cnt b.log '기동 명령:')
NUNK=$(( $(grep -c -E '모름|모르는' "$D/a.log") + $(grep -c -E '모름|모르는' "$D/b.log") ))
NPANIC=$(( $(cnt a.log 'panicked at') + $(cnt b.log 'panicked at') ))
[ "$RC_A" -eq 0 ] && [ "$RC_B" -eq 0 ] && [ "$NA" -eq "${#A_CMDS[@]}" ] && [ "$NB" -eq "${#B_CMDS[@]}" ] && [ "$NUNK" -eq 0 ] && [ "$NPANIC" -eq 0 ] \
  && ok "ⓔ exit 0/0 · 기동 명령 A ${NA}/${#A_CMDS[@]} · B ${NB}/${#B_CMDS[@]} · 모르는 명령 0 · 패닉 0" \
  || bad "ⓔ exit A=$RC_A B=$RC_B · 기동 명령 A $NA/${#A_CMDS[@]} · B $NB/${#B_CMDS[@]} · 모르는 명령 $NUNK · 패닉 $NPANIC"

echo "모드: $MODE(경로 $VIA · sync.relay=$RELAY_CFG · 큰 항목 ${BIG}B)"
echo "결과: 통과 $PASS · 실패 $FAIL · 경고 $WARN · 소요 $(( $(date +%s) - T0 ))s · 로그 = $D (a.log · b.log)"
if [ "$FAIL" -ne 0 ]; then
  echo "── A 동기화 줄(끝 12) ──"; grep -E '동기화|LAN 직결|시험' "$D/a.log" | tail -12
  echo "── B 동기화 줄(끝 12) ──"; grep -E '동기화|LAN 직결|시험' "$D/b.log" | tail -12
fi
exit "$FAIL"
