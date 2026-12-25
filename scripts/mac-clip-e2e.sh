#!/usr/bin/env bash
# mac-clip-e2e.sh — macOS 복사·붙여넣기 경로 자동 시험(12-26 · T-111 · T-99 · T-107).
#   상주 셸을 격리 프로필 + **전용 파스텔보드**(env `NEXA_CLIP_TEST_PASTEBOARD`)로 띄운다.
#   ★ 시스템 클립보드를 읽지도 쓰지도 않고, 붙여넣기 키도 보내지 않는다. 창을 띄우지 않는다(포커스를 가져가지 않는다).
#   판정 대상 = "주인 앱이 내용을 늦게 주는 동안(원격 데스크톱 등) 고른 항목의 게시가 밀리지 않는가"와 그 주변:
#     ① 감시가 지연 제공 내용을 기다리는 중에 항목을 고르면 바로 게시된다(종전 = 감시가 끝날 때까지 잠금 대기)
#     ② 그때 감시는 나머지 타입을 청하지 않는다(버릴 내용을 받아 오지 않는다)
#     ③ 섞인 스냅숏이 이력에 들어가지 않고, 고른 항목이 맨 위로 올라간다
#     ④ 다른 프로세스의 보통 복사는 그대로 잡힌다  ⑤ 방해가 없으면 지연 제공 내용도 온전히 잡힌다
#     ⑥ 순차 붙여넣기가 화면 스레드를 잡지 않는다  ⑦ 큰 그림(4K)을 복사해도 화면 스레드가 멈추지 않는다
#     ⑧ 가장 최근 항목을 골라 붙여도 그 항목을 다시 저장하지 않는다
#     ⑨ 그림을 복사한 직후 이어진 복사 두 건이 하나도 빠지지 않는다
#     ⑩ 주인 앱이 오래 답하지 않아도 그 뒤의 복사가 제때 잡힌다  ⑪ 종료
# 쓰는 법: scripts/mac-clip-e2e.sh [실행 파일(기본 target/debug/nexa-clip)] — 먼저 `cargo build -p nexa-clip`. clang 필요.
# 종료 코드 = 실패 수(0 = 전부 통과).

set -uo pipefail
cd "$(dirname "$0")/.."
[ "$(uname -s)" = Darwin ] || { echo "macOS 전용" >&2; exit 99; }

BIN="${1:-target/debug/nexa-clip}"
[ -x "$BIN" ] || { echo "실행 파일 없음: $BIN — 먼저 cargo build -p nexa-clip" >&2; exit 99; }
PROFILE=mac-clip-e2e
X="$(cd "$(dirname "$BIN")" && pwd)/data/profiles/$PROFILE"
case "$X" in */data/profiles/mac-clip-e2e) rm -rf "$X";; esac   # 이력 0에서 출발(격리 프로필만 지운다)
D="$(mktemp -d "${TMPDIR:-/tmp}/nclip-mac-e2e.XXXXXX")"
PB="com.sosomlab.nexa-clip.e2e.$$"
TOOL="$D/pb-tool"
clang -fobjc-arc -framework AppKit scripts/mac/pb-tool.m -o "$TOOL" || { echo "pb-tool 빌드 실패" >&2; exit 99; }

PASS=0; FAIL=0
ok(){ PASS=$((PASS+1)); echo "  ✓ $1"; }
bad(){ FAIL=$((FAIL+1)); echo "  ✗ $1"; }
val(){ grep -m1 "^$2=" "$D/$1" 2>/dev/null | cut -d= -f2-; }
ms(){ awk -F'[:.]' '{print (($1*60+$2)*60+$3)*1000+$4}' <<<"$1"; }   # HH:MM:SS.mmm → ms
waitfor(){ for _ in $(seq 100); do "$@" && return 0; sleep 0.1; done; return 1; }   # 최대 10초

CMDS=(
  "clip.push:alpha" "clip.push:bravo"
  "shell.sleep:2500" "clip.pick:1"                     # 감시가 지연 제공을 기다리는 중에 alpha를 고른다
  "shell.sleep:4500" "clip.dump:$D/1.txt"
  "shell.sleep:3000" "clip.dump:$D/2.txt"              # 그 사이 스크립트가 charlie를 보통 복사로 올린다
  "shell.sleep:4000" "clip.dump:$D/3.txt"              # 그 사이 스크립트가 delta를 지연 제공으로 올린다(방해 없음)
  "clip.stack:2" "shell.sleep:1500" "clip.dump:$D/4.txt"
  "shell.sleep:4000" "clip.dump:$D/5.txt"              # 그 사이 스크립트가 4K 그림(PNG+TIFF)을 올린다
  "clip.pick:0" "shell.sleep:1500" "clip.dump:$D/6.txt"   # 방금 그 그림(맨 앞)을 고른다
  "shell.sleep:7000" "clip.dump:$D/7.txt"
  "shell.sleep:9000" "clip.dump:$D/8.txt" "shell.quit"  # 그 사이: 30초 뒤에야 주는 주인 → 2초 → 글 → 2.5초 → 글  # 그 사이 스크립트가 다른 그림 → 0.7초 → 글 → 0.7초 → 글
)
JOINED="$(IFS=,; echo "${CMDS[*]}")"

echo "▶ mac 복사·붙여넣기 시험 — $BIN --profile $PROFILE tray · 파스텔보드 $PB · 기록 $D"
"$TOOL" write "$PB" "seed"                              # 시작 기준선(감시는 시작 시점 내용을 새 복사로 보지 않는다)
"$TOOL" watch "$PB" 50 >"$D/changes.log" &
WATCH=$!
NEXA_CLIP_TEST_PASTEBOARD="$PB" NEXA_CLIP_DIAG=1 NEXA_CLIP_STARTUP_CMD="$JOINED" \
  "$BIN" --profile "$PROFILE" tray >"$D/console.log" 2>&1 &
PID=$!

# 1막 — bravo가 들어간 직후, 3초 늦게 주는 주인이 내용을 올린다. 2.5초 뒤 앱이 alpha를 고른다.
waitfor grep -q "기동 명령: clip.push:bravo" "$D/console.log" || bad "기동 명령이 시작되지 않음"
"$TOOL" owner "$PB" 3 9 "lazy-one" >"$D/owner1.log" &
# 2막 — 첫 덤프가 나오면 보통 복사.
waitfor test -f "$D/1.txt"; waitfor test -f "$D/1.txt"
"$TOOL" write "$PB" "charlie"
# 3막 — 둘째 덤프가 나오면 0.4초 늦게 주는 주인(아무도 방해하지 않는다).
waitfor test -f "$D/2.txt"
"$TOOL" owner "$PB" 0.4 5 "delta" >"$D/owner2.log" &
# 4막 — 순차 붙여넣기가 끝나면 4K 그림.
waitfor test -f "$D/4.txt"
"$TOOL" png "$PB" 3840 2160
# 5막 — 맨 앞 고르기가 끝나면 다른 그림 바로 뒤에 글 두 건(감시가 그림에 붙들려 있으면 가운데 글을 놓친다).
waitfor test -f "$D/6.txt"
"$TOOL" png "$PB" 3840 2400; sleep 0.7; "$TOOL" write "$PB" "xray"; sleep 0.7; "$TOOL" write "$PB" "yankee"
# 6막 — 답하지 않는 주인(30초 = 시험이 끝난 뒤) 다음에 글 두 건. 감시가 그 주인에 붙들려 있어도 둘 다 잡혀야 한다.
waitfor test -f "$D/7.txt"
"$TOOL" owner "$PB" 30 40 "hung" >"$D/owner3.log" &
HUNG=$!
sleep 2; "$TOOL" write "$PB" "mike"; sleep 2.5; "$TOOL" write "$PB" "november"
sleep 1.5; "$TOOL" clear "$PB"      # 비우기 — 따로 읽어도 넘길 것이 없다(자식을 거듭 띄우면 안 된다)
for _ in $(seq 65); do kill -0 "$PID" 2>/dev/null || break; sleep 1; done
if kill -0 "$PID" 2>/dev/null; then kill "$PID"; bad "65초 안에 끝나지 않음(shell.quit 미도달)"; fi
wait "$PID"; RC=$?
kill "$WATCH" "$HUNG" 2>/dev/null; wait 2>/dev/null
"$TOOL" release "$PB"

# ① 고른 뒤 게시까지 — 감시가 주인을 기다리는 중이었다(주인이 청을 받은 뒤 · 답하기 전).
PICK=$(grep -m1 "고르기: 1번" "$D/console.log" | sed -E 's/^\[([0-9:.]+)\].*/\1/')
ASK=$(awk '$1=="ask"{print $3; exit}' "$D/owner1.log")
PUB=""
if [ -n "$PICK" ]; then
  while read -r _ _ t; do [ "$(ms "$t")" -ge "$(ms "$PICK")" ] && { PUB=$t; break; }; done <"$D/changes.log"
fi
if [ -n "$PICK" ] && [ -n "$ASK" ] && [ -n "$PUB" ]; then
  LAT=$(( $(ms "$PUB") - $(ms "$PICK") )); INTO=$(( $(ms "$PICK") - $(ms "$ASK") ))
  [ "$INTO" -ge 0 ] && [ "$INTO" -lt 3000 ] && [ "$LAT" -lt 300 ] \
    && ok "① 감시가 주인을 기다린 지 ${INTO}ms에 고름 → ${LAT}ms 뒤 게시(주인은 3000ms 뒤에야 답한다)" \
    || bad "① 고른 뒤 게시까지 ${LAT}ms · 감시 대기 시작 뒤 ${INTO}ms(조건: 0~3000 · 300 미만)"
else
  bad "① 시각을 못 얻음 — 고르기 '$PICK' · 주인 청 '$ASK' · 게시 '$PUB'"
fi
# ② 내용이 바뀐 뒤 나머지 타입을 청하지 않았다
N1=$(grep -c '^ask ' "$D/owner1.log")
[ "$N1" -eq 1 ] && grep -q "읽는 중 내용이 바뀌어 중단" "$D/console.log" \
  && ok "② 감시는 타입 1개만 청하고 중단(나머지는 청하지 않음)" || bad "② 주인이 받은 청 ${N1}개(기대 1) · 중단 줄 $(grep -c '읽는 중 내용이 바뀌어 중단' "$D/console.log")"
# ③ 이력 — 섞인 스냅숏 없음 · 고른 항목이 맨 위
[ "$(val 1.txt rows)" = "2" ] && [ "$(val 1.txt 0)" = "alpha" ] && [ "$(val 1.txt 1)" = "bravo" ] \
  && ok "③ 이력 2개 그대로 · 고른 alpha가 맨 위" || bad "③ rows=$(val 1.txt rows) 0=$(val 1.txt 0) 1=$(val 1.txt 1)"
# ④ 다른 프로세스의 보통 복사
[ "$(val 2.txt rows)" = "3" ] && [ "$(val 2.txt 0)" = "charlie" ] \
  && ok "④ 보통 복사가 잡힘(charlie)" || bad "④ rows=$(val 2.txt rows) 0=$(val 2.txt 0)"
# ⑤ 방해 없는 지연 제공 — 두 타입 다 청해 온전히 잡는다
N2=$(grep -c '^ask ' "$D/owner2.log")
[ "$(val 3.txt rows)" = "4" ] && [ "$(val 3.txt 0)" = "delta" ] && [ "$N2" -eq 2 ] \
  && ok "⑤ 지연 제공 내용이 온전히 잡힘(delta · 타입 2개)" || bad "⑤ rows=$(val 3.txt rows) 0=$(val 3.txt 0) · 주인이 받은 청 ${N2}개(기대 2)"
# ⑥ 순차 붙여넣기 — 화면 스레드를 잡지 않는다 · 키는 보내지 않는다
UI=$(grep -m1 "순차 붙여넣기 요청: 화면 스레드" "$D/console.log" | sed -E 's/.*화면 스레드 ([0-9]+)ms.*/\1/')
grep -q "순차 붙여넣기: 2/2개" "$D/console.log" && [ -n "$UI" ] && [ "$UI" -lt 50 ] && grep -q "붙여넣기 키: 보내지 않음" "$D/console.log" \
  && ok "⑥ 순차 붙여넣기 2/2 · 화면 스레드 ${UI}ms · 키 미전송" || bad "⑥ 화면 스레드 '${UI}'ms · $(grep -c '순차 붙여넣기: 2/2개' "$D/console.log")"
# ⑦ 큰 그림 — 이력에 그림으로 들어가고(TIFF는 청하지 않는다) 화면 스레드를 200ms 넘게 잡지 않는다
SLOW=$(grep -c "느린 캡처 처리" "$D/console.log")
[ "$(val 5.txt 0)" = "[이미지] 3840×2160" ] && [ "$SLOW" -eq 0 ] && ! grep -q "가장 느린 형식 public.tiff" "$D/console.log" \
  && ok "⑦ 4K 그림이 잡힘 · 화면 스레드 멈춤(200ms 이상) 0회 · TIFF 미요청" \
  || bad "⑦ 0=$(val 5.txt 0) · 느린 캡처 처리 ${SLOW}회: $(grep -m1 '느린 캡처 처리' "$D/console.log" | cut -c1-80)"
# ⑧ 맨 앞 항목을 고른 게시의 되읽기 — 승격일 뿐 교체(통째 재저장)가 아니다
PICK0=$(grep -n -m1 "고르기: 0번" "$D/console.log" | cut -d: -f1)
AFTER=$(tail -n "+${PICK0:-1}" "$D/console.log")
[ -n "$PICK0" ] && grep -q '이력: Promoted — "\[이미지\] 3840×2160"' <<<"$AFTER" && ! grep -q "이력: Replaced" <<<"$AFTER" \
  && [ "$(val 6.txt rows)" = "$(val 5.txt rows)" ] && [ "$(val 6.txt 0)" = "[이미지] 3840×2160" ] \
  && ok "⑧ 맨 앞 항목을 골라도 교체 없음(Promoted · 이력 $(val 6.txt rows)개 그대로)" \
  || bad "⑧ $(grep -E '이력: (Promoted|Replaced|New)' <<<"$AFTER" | tail -2 | tr '\n' ' ') rows $(val 5.txt rows)→$(val 6.txt rows)"
# ⑨ 그림 직후 이어진 복사 — 셋 다 순서대로 남는다
R6=$(val 6.txt rows)
[ -n "$R6" ] && [ "$(val 7.txt rows)" = "$((R6+3))" ] && [ "$(val 7.txt 0)" = "yankee" ] && [ "$(val 7.txt 1)" = "xray" ] \
  && [ "$(val 7.txt 2)" = "[이미지] 3840×2400" ] \
  && ok "⑨ 그림 → 0.7초 → 글 → 0.7초 → 글 = 셋 다 순서대로 남음" \
  || bad "⑨ rows ${R6}→$(val 7.txt rows)(기대 +3) · 0=$(val 7.txt 0) 1=$(val 7.txt 1) 2=$(val 7.txt 2)"
# ⑩ 답하지 않는 주인 — 그 뒤의 복사 두 건을 따로 읽어 잡는다(주인의 내용은 못 읽었으니 없다 · 주인에게는 청 1개뿐)
NEMPTY=$(grep -c '따로 읽었으나 비어 있음' "$D/console.log")
R7=$(val 7.txt rows); NRES=$(grep -c '바뀐 내용(seq [0-9]*)을 따로 읽음' "$D/console.log")
[ -n "$R7" ] && [ "$(val 8.txt rows)" = "$((R7+2))" ] && [ "$(val 8.txt 0)" = "november" ] && [ "$(val 8.txt 1)" = "mike" ] \
  && [ "$NRES" -ge 2 ] && [ "$(grep -c '^ask ' "$D/owner3.log")" -eq 1 ] && [ "$NEMPTY" -eq 1 ] \
  && ok "⑩ 30초째 답하지 않는 주인 뒤의 복사 두 건이 잡힘(따로 읽음 ${NRES}회 · 주인에게 청 1개 · 비운 뒤 다시 읽기 ${NEMPTY}회뿐)" \
  || bad "⑩ rows ${R7}→$(val 8.txt rows)(기대 +2) · 0=$(val 8.txt 0) 1=$(val 8.txt 1) · 따로 읽음 ${NRES}회 · 청 $(grep -c '^ask ' "$D/owner3.log") · 비어 있음 ${NEMPTY}회(기대 1)"
# ⑪ 종료 · 명령 수 · 모르는 명령 0 · 패닉 0
NCMD=$(grep -c '기동 명령:' "$D/console.log"); NUNK=$(grep -c -E '모름|모르는|무시|panicked' "$D/console.log")
[ "$RC" -eq 0 ] && [ "$NCMD" -eq "${#CMDS[@]}" ] && [ "$NUNK" -eq 0 ] \
  && ok "⑪ exit 0 · 기동 명령 ${NCMD}/${#CMDS[@]} · 모르는 명령·패닉 0" || bad "⑪ exit=$RC · 기동 명령 $NCMD/${#CMDS[@]} · 모름·패닉 $NUNK"

echo "결과: 통과 $PASS · 실패 $FAIL · 기록 = $D"
[ "$FAIL" -eq 0 ] || { grep -E "diag|고르기|재적재|이력:|순차" "$D/console.log" | tail -40; cat "$D/owner1.log" "$D/changes.log"; }
exit "$FAIL"
