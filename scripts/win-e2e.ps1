# win-e2e.ps1 — Windows 자동 실기(10-10 사용자 "전체 자동화") · mac-paste-e2e.sh의 Windows 판.
#
# 무엇을 재나(전부 실제 제품 경로 · `--profile e2e`로 격리 — 데이터 폴더 data\profiles\e2e · 단일 인스턴스 가드 분리):
#   S1 기동     : tray 시작 → "클립보드 감시: ok"까지 시간 · 저장소 복원 줄 · 전역 단축키 줄
#   S2 캡처     : 실제 클립보드에 텍스트 3건 복사(Set-Clipboard) → 감시가 잡는다(검증은 S4에서 결과로)
#   S3 팝업     : ★ 스크립트 전용 대상 창(win-e2e-target.ps1 · 기본)을 앞에 두고 Shift+Alt+C(기본 퀵 팝업) → 팝업 창 등장 → Enter = 최근 항목 붙여넣기
#   S4 붙여넣기 : 대상 창 본문에 마지막 복사 텍스트가 들어갔는가(대상이 200ms마다 덤프하는 파일로 읽어 비교 · 키로 읽지 않는다) + 로그 "키 주입 ok"
#   S5 설정 창  : `settings` 단독 실행 → 창 표시 시간 · 검색어 입력 · ★[닫기] 버튼 **마우스 클릭** → 프로세스 종료(P2-9 회귀)
#   S6 둘째 인스턴스: 같은 프로필 tray 재실행 = 열기 위임 뒤 즉시 종료
#   S7 메모리   : tray WS/Private(기동 직후 · 끝) · 설정 창 프로세스 WS
#
# 사용:  pwsh scripts/win-e2e.ps1 -Exe target\e2e\0.2.0\nexa-clip.exe     # 포터블(공식 zip 풀어 둔 것)
#        pwsh scripts/win-e2e.ps1                                           # 기본 = target\release\nexa-clip.exe
# 주의:  실제 클립보드를 쓴다(끝에 텍스트였으면 원복) · 키 주입(SendKeys)은 이 스크립트가 띄운 대상 창·우리 창에만 ·
#        전역 단축키(Shift+Alt+C)는 **한 프로세스만** 등록할 수 있다 → 다른 nexa-clip(설치본·Debug)이 떠 있으면 팝업이
#        그쪽에 뜬다 — 돌리기 전에 끈다(감시 둘도 피한다).
# 🔴 10-10 사고: 메모장을 대상으로 쓴 1판이 **사용자의 미저장 메모장 문서**에 붙여넣고 메모장 프로세스를 끝냈다 — Win11 메모장은
#   한 프로세스·탭이라 Start-Process가 돌려준 PID도 제목 패턴(*메모장*)도 우리 창을 가리키지 않았다. 그 뒤 규칙:
#   ① 기본 대상 = 스크립트 전용 창(win-e2e-target.ps1 · HWND·PID를 대상이 직접 파일로 알려 준다 · 정리 = 그 프로세스만).
#   ② -Target notepad(실제 메모장 재현이 꼭 필요할 때만): 시작 전에 notepad.exe가 **하나라도 떠 있으면 중단**(exit 2) ·
#      창은 우리가 띄운 뒤 생긴 notepad PID로만 식별 · 정리도 그 PID만.
#   ③ 제목 패턴·시작 시각 범위로 남의 창을 집거나 프로세스를 끝내는 코드는 두지 않는다.
# 결과:  콘솔 표 + target\e2e\result-<시각>.json · 로그 target\e2e\tray-<시각>.log

param(
    [string]$Exe = "",
    [string]$Profile = "e2e",
    [ValidateSet('own', 'notepad')][string]$Target = 'own',
    [int]$ReadyTimeoutSec = 40
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Windows.Forms
$root = Split-Path -Parent $PSScriptRoot
if (-not $Exe) { $Exe = Join-Path $root "target\release\nexa-clip.exe" }
$Exe = (Resolve-Path $Exe).Path
$outDir = Join-Path $root "target\e2e"
New-Item -ItemType Directory -Force $outDir | Out-Null
$stamp = Get-Date -Format "MMdd-HHmmss"
$trayLog = Join-Path $outDir "tray-$stamp.log"
$trayErr = Join-Path $outDir "tray-$stamp.err"
$results = [ordered]@{}
$metrics = [ordered]@{}
# 승격(관리자) 여부 — 승격 셸에서는 WinForms SendKeys가 전역 단축키를 못 울린다(12-13 · S3는 keybd_event 화음으로 보냄).
$metrics.elevated = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
Write-Host ("승격(관리자) 셸: {0}" -f $metrics.elevated)

Add-Type @"
using System;
using System.Text;
using System.Runtime.InteropServices;
using System.Collections.Generic;
public static class W32 {
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc cb, IntPtr l);
    delegate bool EnumProc(IntPtr h, IntPtr l);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowTextW(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref POINT p);
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr h);
    [DllImport("user32.dll")] static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] static extern void mouse_event(uint f, uint x, uint y, uint d, UIntPtr e);
    [DllImport("user32.dll")] static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
    [StructLayout(LayoutKind.Sequential)] public struct GUITHREADINFO { public uint cbSize, flags; public IntPtr hwndActive, hwndFocus, hwndCapture, hwndMenuOwner, hwndMoveSize, hwndCaret; public RECT rcCaret; }
    [DllImport("user32.dll")] static extern bool GetGUIThreadInfo(uint tid, ref GUITHREADINFO gi);
    // 진단(12-13): 창 hwnd가 속한 GUI 스레드의 활성·포커스 창 — 판정에는 쓰지 않고 출력만.
    public static string FocusInfo(IntPtr h) {
        uint pid; uint tid = GetWindowThreadProcessId(h, out pid);
        var gi = new GUITHREADINFO(); gi.cbSize = (uint)Marshal.SizeOf(typeof(GUITHREADINFO));
        if (!GetGUIThreadInfo(tid, ref gi)) return "GetGUIThreadInfo 실패";
        return string.Format("popup 0x{0:X} · fg 0x{1:X} · active 0x{2:X} · focus 0x{3:X}", h.ToInt64(), GetForegroundWindow().ToInt64(), gi.hwndActive.ToInt64(), gi.hwndFocus.ToInt64());
    }
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
    public static List<Tuple<IntPtr,string,uint>> Visible() {
        var list = new List<Tuple<IntPtr,string,uint>>();
        EnumWindows((h, l) => {
            if (!IsWindowVisible(h)) return true;
            var sb = new StringBuilder(512); GetWindowTextW(h, sb, 512);
            if (sb.Length == 0) return true;
            uint pid; GetWindowThreadProcessId(h, out pid);
            list.Add(Tuple.Create(h, sb.ToString(), pid));
            return true;
        }, IntPtr.Zero);
        return list;
    }
    public static IntPtr Fg() { return GetForegroundWindow(); }
    public static uint FgPid() { uint pid; GetWindowThreadProcessId(GetForegroundWindow(), out pid); return pid; }
    public static void AltTap() { keybd_event(0x12, 0, 0, UIntPtr.Zero); keybd_event(0x12, 0, 2, UIntPtr.Zero); }
    public static string FgTitle() {
        var sb = new StringBuilder(512); GetWindowTextW(GetForegroundWindow(), sb, 512); return sb.ToString();
    }
    // 키 화음 — 순서대로 누르고(30ms) 역순으로 뗀다(KEYEVENTF_KEYUP = 2). 하드웨어 입력 경로라 RegisterHotKey가 받는다.
    public static void Chord(byte[] vks) {
        foreach (var k in vks) keybd_event(k, 0, 0, UIntPtr.Zero);
        System.Threading.Thread.Sleep(30);
        for (int i = vks.Length - 1; i >= 0; i--) keybd_event(vks[i], 0, 2, UIntPtr.Zero);
    }
    public static void Click(int x, int y) {
        SetCursorPos(x, y);
        System.Threading.Thread.Sleep(60);
        mouse_event(0x0002, 0, 0, 0, UIntPtr.Zero); // LEFTDOWN
        System.Threading.Thread.Sleep(60);
        mouse_event(0x0004, 0, 0, 0, UIntPtr.Zero); // LEFTUP
    }
}
"@

# 제목이 패턴 중 하나와 맞는 보이는 창(최대 WaitSec 동안 150ms 간격으로 다시 본다).
function Find-Window([string[]]$Patterns, [int]$WaitSec = 5) {
    $deadline = (Get-Date).AddSeconds($WaitSec)
    do {
        foreach ($w in [W32]::Visible()) {
            foreach ($p in $Patterns) { if ($w.Item2 -like $p) { return $w } }
        }
        Start-Sleep -Milliseconds 150
    } while ((Get-Date) -lt $deadline)
    return $null
}
function Wait-LogLine([string]$Path, [string]$Pattern, [int]$TimeoutSec) {
    $deadline = (Get-Date).AddSeconds($TimeoutSec)
    do {
        if ((Test-Path $Path) -and (Select-String -Path $Path -Pattern $Pattern -Quiet -ErrorAction SilentlyContinue)) { return $true }
        Start-Sleep -Milliseconds 200
    } while ((Get-Date) -lt $deadline)
    return $false
}
function Log-Line([string]$Path, [string]$Pattern) {
    $m = Select-String -Path $Path -Pattern $Pattern -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($m) { return $m.Line } else { return "" }
}
function Mem([int]$ProcId) {
    $p = Get-Process -Id $ProcId -ErrorAction SilentlyContinue
    if (-not $p) { return $null }
    return [ordered]@{ ws_mb = [math]::Round($p.WorkingSet64 / 1MB, 1); private_mb = [math]::Round($p.PrivateMemorySize64 / 1MB, 1); peak_mb = [math]::Round($p.PeakWorkingSet64 / 1MB, 1) }
}
function Mark([string]$Step, [bool]$Ok, [string]$Note) {
    $results[$Step] = [ordered]@{ ok = $Ok; note = $Note }
    $tag = if ($Ok) { "PASS" } else { "FAIL" }
    Write-Host ("[{0}] {1} — {2}" -f $tag, $Step, $Note)
}
# ★ 키는 **우리 창이 포그라운드일 때만** 보낸다(10-10 협업 세션 제안 · 사고 후속): SetForegroundWindow가 거부되면(포그라운드 잠금 ·
#   사용자가 그 순간 다른 창을 쓰는 중) SendKeys는 그때 앞에 있는 창(= 사용자 창)으로 가므로, 확인 실패 = **입력 없이 예외**(그 단계 FAIL·중단).
#   스크립트의 모든 키 전송은 이 함수 하나를 거친다(맨 SendWait 호출 금지).
# 포그라운드 확보(Send-To·Send-Chord 공통). 거부되면(포그라운드 잠금 · 12-13 S5) **지금 전면이 우리 것일 때만**
#   — 스크립트 대상 창 또는 우리가 띄운 nexa-clip(tray·settings) 프로세스의 창(PID 대조) — Alt 한 번 탭 뒤 1회 재시도.
#   전면이 사용자 창이면 Alt를 보내지 않는다(33 §12 사용자 창 접촉 0). 그래도 아니면 입력 없이 예외.
function Get-Fg([IntPtr]$Hwnd, [int]$WaitMs) {
    for ($try = 0; $try -lt 2; $try++) {
        [void][W32]::SetForegroundWindow($Hwnd)
        $deadline = (Get-Date).AddMilliseconds($WaitMs)
        while ([W32]::Fg() -ne $Hwnd -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 50 }
        if ([W32]::Fg() -eq $Hwnd) { return }
        $ours = @($script:targetProc, $tray, $settings) | Where-Object { $_ } | ForEach-Object { [uint32]$_.Id }
        if ($try -gt 0 -or -not ($ours -contains [W32]::FgPid())) { break }
        Write-Host ("  포그라운드 잠금 — 전면이 우리 창('{0}')이라 Alt 탭 뒤 재시도" -f [W32]::FgTitle())
        [W32]::AltTap(); Start-Sleep -Milliseconds 100
    }
    throw ("키 전송 중단 — 대상 창(hwnd {0})이 포그라운드가 아님(지금 '{1}') · 입력을 보내지 않았다" -f $Hwnd, [W32]::FgTitle())
}
function Send-To([IntPtr]$Hwnd, [string]$KeysText, [int]$WaitMs = 1500) {
    Get-Fg $Hwnd $WaitMs
    Start-Sleep -Milliseconds 120
    [System.Windows.Forms.SendKeys]::SendWait($KeysText)
}
# Send-To와 같은 포그라운드 확인 뒤 키 화음(keybd_event) — 전역 단축키 전용(12-13).
function Send-Chord([IntPtr]$Hwnd, [byte[]]$Vks, [int]$WaitMs = 1500) {
    Get-Fg $Hwnd $WaitMs
    Start-Sleep -Milliseconds 120
    [W32]::Chord($Vks)
}
# ── 붙여넣기 대상 창(10-10 사고 뒤 재설계 · 머리말 🔴) ──
$script:targetProc = $null; $script:targetHwnd = [IntPtr]::Zero; $script:targetText = ""
# 대상 창을 띄우고 HWND를 돌려준다. own = scripts/win-e2e-target.ps1(전용 WinForms 창 · HWND·PID를 파일로 보고) · notepad = 우리가 띄운 뒤 생긴 PID의 창만.
function Start-Target([string]$Title) {
    if ($Target -eq 'own') {
        $hwndFile = Join-Path $outDir "target-$stamp.hwnd"
        $script:targetText = Join-Path $outDir "target-$stamp.txt"
        Remove-Item $hwndFile, $script:targetText -ErrorAction SilentlyContinue
        $script:targetProc = Start-Process pwsh -ArgumentList @('-NoProfile', '-File', (Join-Path $PSScriptRoot 'win-e2e-target.ps1'), ('"{0}"' -f $hwndFile), ('"{0}"' -f $script:targetText), ('"{0}"' -f $Title)) -PassThru # 인자에 공백이 있을 수 있어 따옴표로 감싼다
        $deadline = (Get-Date).AddSeconds(15)
        while (-not (Test-Path $hwndFile) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 150 }
        if (-not (Test-Path $hwndFile)) { throw "대상 창이 15초 안에 뜨지 않음(win-e2e-target.ps1)" }
        $lines = @(Get-Content $hwndFile)
        $script:targetHwnd = [IntPtr]::new([int64]$lines[0])
        Start-Sleep -Milliseconds 400
        return $script:targetHwnd
    }
    # notepad: 전제 0(시작 전 notepad 0개)을 지났으므로 지금부터 생기는 notepad 프로세스는 전부 우리가 띄운 것.
    $script:targetProc = Start-Process notepad.exe -PassThru
    $deadline = (Get-Date).AddSeconds(8)
    do {
        $pids = @(Get-Process notepad -ErrorAction SilentlyContinue | ForEach-Object { [uint32]$_.Id })
        foreach ($w in [W32]::Visible()) { if ($pids -contains $w.Item3) { $script:targetHwnd = $w.Item1; return $w.Item1 } }
        Start-Sleep -Milliseconds 150
    } while ((Get-Date) -lt $deadline)
    throw "우리가 띄운 메모장(PID $($script:targetProc.Id))의 창을 못 찾음"
}
# 대상 본문 읽기 — own = 대상이 200ms마다 덤프한 파일 · notepad = 우리 창(HWND 고정 · PID로 보장)에서 Ctrl+A·Ctrl+C.
function Read-Target {
    if ($Target -eq 'own') {
        Start-Sleep -Milliseconds 500
        try { return (Get-Content $script:targetText -Raw -ErrorAction Stop) } catch { return "" }
    }
    Send-To $script:targetHwnd "^a"; Start-Sleep -Milliseconds 150
    Send-To $script:targetHwnd "^c"; Start-Sleep -Milliseconds 500
    try { return (Get-Clipboard -Raw) } catch { return "" }
}
# 대상 정리(규칙 10-10 "쓴 창은 모두 닫는다") — **우리가 띄운 프로세스만**. own = 그 pwsh 종료(자동 저장·복원 없음) ·
# notepad = 우리 창 본문 비우기(Ctrl+A·Del) → 탭 닫기(Ctrl+W) → 전제 0 덕에 지금 있는 notepad 프로세스(= 전부 우리 것) 종료.
function Close-Target {
    if (-not $script:targetProc) { return }
    if ($Target -eq 'notepad') {
        if ($script:targetHwnd -ne [IntPtr]::Zero) {
            try {
                Send-To $script:targetHwnd "^a"; Start-Sleep -Milliseconds 120
                Send-To $script:targetHwnd "{DEL}"; Start-Sleep -Milliseconds 200
                Send-To $script:targetHwnd "^w"; Start-Sleep -Milliseconds 500
            } catch {}
        }
        Get-Process notepad -ErrorAction SilentlyContinue | ForEach-Object { Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue }
        return
    }
    if (-not $script:targetProc.HasExited) { Stop-Process -Id $script:targetProc.Id -Force -ErrorAction SilentlyContinue }
}

# ── 전제 0(10-10 사고 뒤): -Target notepad 는 notepad.exe 가 하나라도 떠 있으면 **시작하지 않는다**(Win11 메모장 = 한 프로세스·탭 → 사용자 문서를 건드릴 수 있다). ──
if ($Target -eq 'notepad') {
    $np0 = @(Get-Process notepad -ErrorAction SilentlyContinue)
    if ($np0.Count -gt 0) {
        Write-Host ("중단: 메모장이 이미 떠 있음(PID {0}) — 저장하고 닫은 뒤 다시 실행하거나 기본 -Target own 을 쓴다" -f ($np0.Id -join ","))
        exit 2
    }
}

# ── 전제: 같은 프로필 인스턴스가 남아 있으면 정리(다른 프로필·설치본은 건드리지 않는다) ──
Get-CimInstance Win32_Process -Filter "Name='nexa-clip.exe'" | Where-Object { $_.CommandLine -like "*--profile $Profile*" } |
    ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
$others = @(Get-Process nexa-clip -ErrorAction SilentlyContinue)
if ($others.Count -gt 0) { Write-Host ("경고: 다른 nexa-clip {0}개가 떠 있음(PID {1}) — 전역 단축키를 그쪽이 쥐면 S3가 실패한다" -f $others.Count, ($others.Id -join ",")) }
$origClip = $null
try { $origClip = Get-Clipboard -Raw -ErrorAction SilentlyContinue } catch {}
$tray = $null; $settings = $null

try {
    # ── S1 기동 ──
    $t0 = Get-Date
    $tray = Start-Process -FilePath $Exe -ArgumentList "--profile", $Profile, "tray" -PassThru -RedirectStandardOutput $trayLog -RedirectStandardError $trayErr -WindowStyle Hidden
    $ready = Wait-LogLine $trayLog "클립보드 감시: ok" $ReadyTimeoutSec
    $tReady = ((Get-Date) - $t0).TotalSeconds
    Start-Sleep -Milliseconds 800 # 단축키 등록 줄은 감시 ok 뒤에 찍힌다
    $restore = Log-Line $trayLog "저장소: "
    $hotkey = Log-Line $trayLog "전역 단축키: "
    $metrics.start_to_ready_sec = [math]::Round($tReady, 2)
    $metrics.restore_line = $restore
    $metrics.hotkey_line = $hotkey
    Mark "S1 기동" $ready ("{0:N2}s · {1} · {2}" -f $tReady, $restore, $hotkey)
    if (-not $ready) { throw "기동 실패 — $trayErr 확인" }
    Start-Sleep -Seconds 1
    $metrics.mem_tray_ready = Mem $tray.Id

    # ── S2 캡처 — 실제 클립보드에 3건 ──
    $marker = "E2E-$stamp"
    foreach ($i in 1..3) { Set-Clipboard -Value "$marker-$i"; Start-Sleep -Milliseconds 800 }
    Start-Sleep -Seconds 2
    Mark "S2 캡처(복사 3건)" $true "$marker-1..3 복사 완료(검증은 S4 결과로)"

    # ── S3 팝업 — 대상 창(기본 = 스크립트 전용 창) 앞에 두고 Shift+Alt+C → Enter ──
    $tgt = Start-Target "nexa-clip e2e target $stamp"
    Send-To $tgt "e2e: "
    Start-Sleep -Milliseconds 600
    $metrics.fg_before_hotkey = [W32]::FgTitle()
    $tPop0 = Get-Date
    # ★ 승격 셸에서 SendKeys("+%c")는 WM_HOTKEY를 못 일으킨다(12-13 · 6/8 S3 — 등록 ✓ · "팝업: 열기" 0줄) →
    #   전역 단축키만 keybd_event 화음으로 보낸다(다른 SendKeys 줄은 그대로). 기본 Shift+Alt+C · 설정이 다르면 VK를 맞춘다.
    Send-Chord $tgt @(0x10, 0x12, 0x43) # Shift · Alt · C — 대상 창이 앞에 있을 때만 누른다
    $popup = Find-Window @("Nexa Clip*[$Profile]*", "Nexa Clip*") 5
    $tPop = ((Get-Date) - $tPop0).TotalSeconds
    $metrics.popup_show_sec = [math]::Round($tPop, 2)
    Mark "S3 팝업(Shift+Alt+C)" ($null -ne $popup) ("창 '{0}' · {1:N2}s · 직전 포그라운드 '{2}'" -f $popup.Item2, $tPop, $metrics.fg_before_hotkey)
    if ($popup) {
        Start-Sleep -Milliseconds 800
        Write-Host ("  진단(팝업 포커스): {0}" -f [W32]::FocusInfo($popup.Item1)); $metrics.popup_focus = [W32]::FocusInfo($popup.Item1)
        # ★ 승격 셸의 SendKeys Enter는 winit 팝업에 안 닿는다(12-13 · 7/8 S4) → keybd_event로(VK_RETURN).
        Send-Chord $popup.Item1 @(0x0D)
        Start-Sleep -Milliseconds 300
        $metrics.fg_after_enter = [W32]::FgTitle()
    }
    $pasted = Wait-LogLine $trayLog "키 주입 ok" 6
    Start-Sleep -Milliseconds 2500 # 주입 뒤 대상 앱이 처리할 시간(10-10 1차 E2E: 1초는 짧았다)

    # ── S4 붙여넣기 검증 — 대상 창 본문 읽기 ──
    try { $metrics.clip_after_paste = Get-Clipboard -Raw } catch { $metrics.clip_after_paste = "" }
    $body = Read-Target
    $okPaste = $pasted -and ($body -like "*$marker-3*")
    Mark "S4 붙여넣기(최근 항목 → 대상 창)" $okPaste ("로그 주입 ok={0} · 본문='{1}' · Enter 뒤 포그라운드 '{2}' · 클립보드 '{3}'" -f $pasted, ($body -replace "`r?`n", "⏎"), $metrics.fg_after_enter, $metrics.clip_after_paste)

    # ── S5 설정 창 — 열기 시간 · 검색 입력 · [닫기] 클릭 → 종료 ──
    $tSet0 = Get-Date
    $settings = Start-Process -FilePath $Exe -ArgumentList "--profile", $Profile, "settings" -PassThru -WindowStyle Normal
    $sw = Find-Window @("Nexa Clip*Settings*", "Nexa Clip*설정*") 15
    $tSet = ((Get-Date) - $tSet0).TotalSeconds
    $metrics.settings_show_sec = [math]::Round($tSet, 2)
    Mark "S5a 설정 창 표시" ($null -ne $sw) ("'{0}' · {1:N2}s" -f $sw.Item2, $tSet)
    if ($sw) {
        Start-Sleep -Milliseconds 800
        $metrics.mem_settings = Mem $settings.Id
        Send-To $sw.Item1 "theme"
        Start-Sleep -Milliseconds 800
        # [닫기] = 하단 줄 오른쪽 끝(settings.rs layout: 우측 여백 PAD 12 · 폭 90 · 하단 줄 44 — 논리 px × DPI 배율).
        $cr = New-Object W32+RECT; [void][W32]::GetClientRect($sw.Item1, [ref]$cr)
        $pt = New-Object W32+POINT; $pt.X = 0; $pt.Y = 0; [void][W32]::ClientToScreen($sw.Item1, [ref]$pt)
        $dpi = [W32]::GetDpiForWindow($sw.Item1); if ($dpi -eq 0) { $dpi = 96 }
        $s = $dpi / 96.0
        $cx = [int]($pt.X + $cr.R - (12 + 45) * $s)
        $cy = [int]($pt.Y + $cr.B - 22 * $s)
        [W32]::Click($cx, $cy)
        $exited = $settings.WaitForExit(4000)
        if (-not $exited) {
            try { Send-To $sw.Item1 "{ESC}" } catch { Write-Host $_.Exception.Message }
            $escExited = $settings.WaitForExit(3000)
            Mark "S5b [닫기] 클릭 → 종료" $false ("클릭({0},{1}) 뒤 4초 안 종료 안 함 · Esc 종료={2}" -f $cx, $cy, $escExited)
        } else {
            Mark "S5b [닫기] 클릭 → 종료" $true ("클릭({0},{1}) · DPI {2}" -f $cx, $cy, $dpi)
        }
    }

    # ── S6 둘째 인스턴스 = 열기 위임 뒤 종료 ──
    $second = Start-Process -FilePath $Exe -ArgumentList "--profile", $Profile, "tray" -PassThru -WindowStyle Hidden
    $secondExited = $second.WaitForExit(8000)
    Mark "S6 둘째 인스턴스(열기 위임)" $secondExited ("8초 안 종료={0}" -f $secondExited)
    $mw = Find-Window @("Nexa Clip*[$Profile]*") 3
    if ($mw) { try { Send-To $mw.Item1 "{ESC}" } catch { Write-Host $_.Exception.Message } }

    # ── S7 메모리·오류 ──
    Start-Sleep -Seconds 2
    $metrics.mem_tray_end = Mem $tray.Id
    $errLines = @(); if (Test-Path $trayErr) { $errLines = @(Get-Content $trayErr | Where-Object { $_.Trim() }) }
    $panic = @(Select-String -Path $trayLog, $trayErr -Pattern "panicked|RUST_BACKTRACE" -ErrorAction SilentlyContinue)
    Mark "S7 오류·패닉 0" (($errLines.Count -eq 0) -and ($panic.Count -eq 0)) ("stderr {0}줄 · panic {1}" -f $errLines.Count, $panic.Count)
    $metrics.tray_alive_at_end = -not $tray.HasExited
}
finally {
    if ($settings -and -not $settings.HasExited) { Stop-Process -Id $settings.Id -Force -ErrorAction SilentlyContinue }
    # 대상 창 정리(규칙 10-10 "쓴 창은 모두 닫는다" · 10-10 사고 뒤 = **우리가 띄운 프로세스만**).
    try { Close-Target } catch {}
    if ($tray -and -not $tray.HasExited) { Stop-Process -Id $tray.Id -Force -ErrorAction SilentlyContinue }
    if ($null -ne $origClip -and $origClip -is [string]) { try { Set-Clipboard -Value $origClip } catch {} }
}

$pass = @($results.Values | Where-Object { $_.ok }).Count
$total = $results.Count
Write-Host ""
Write-Host ("결과: {0}/{1} PASS · exe {2}" -f $pass, $total, $Exe)
Write-Host ("기동 {0}s · 팝업 {1}s · 설정 창 {2}s · tray WS {3}→{4} MB(peak {5}) · settings WS {6} MB" -f $metrics.start_to_ready_sec, $metrics.popup_show_sec, $metrics.settings_show_sec, $metrics.mem_tray_ready.ws_mb, $metrics.mem_tray_end.ws_mb, $metrics.mem_tray_end.peak_mb, $metrics.mem_settings.ws_mb)
$json = Join-Path $outDir "result-$stamp.json"
[ordered]@{ exe = $Exe; profile = $Profile; results = $results; metrics = $metrics; log = $trayLog } | ConvertTo-Json -Depth 5 | Set-Content -Encoding UTF8 $json
Write-Host "JSON: $json · 로그: $trayLog"
if ($pass -ne $total) { exit 1 }
