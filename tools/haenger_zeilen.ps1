# Löst die Stellen eines Hänger-Berichts (Fehlerprotokoll, Eintrag „haenger:…“) mit der vollen Namensdatei auf:
# aus `versekit.exe+0x3c45dc` wird Funktion, Datei und Zeile, auch für Funktionen, die der Compiler in andere
# eingebettet hat. Der Bericht eines Spielers trägt nur Modul und Offset (oder dazu die Rust-Kodierung des
# Funktionsnamens); die Zeilen stehen nur in der vollen Namensdatei derselben Fassung (Lauf-Datei „symbole“ des
# Release-Laufs, tools/symbole_holen.ps1 legt sie ab).
#
# Aufruf:
#   pwsh tools/haenger_zeilen.ps1 -Spur bericht.txt -Exe <versekit.exe der Fassung> -Pdb <versekit.pdb voll>
#   pwsh tools/haenger_zeilen.ps1 -Spur "Faden main (7):`n  versekit.exe+0x3c45dc" -Exe … -Pdb …
#
# -Spur   die Spur des Eintrags (Feld „spur“ in fehler.json) als Datei oder als Text.
# -Exe    die VerseKit.exe genau dieser Fassung (der installierte Programmordner des Spielers oder die Datei des
#         Release); nur ihre Kennung (GUID) wird gebraucht, damit die Namensdatei dazu passt.
# -Pdb    die volle versekit.pdb desselben Baus.
# Es wird nichts verändert; die beiden Dateien werden in einen Wegwerf-Ordner unter %TEMP% kopiert und mit dbghelp
# gelesen (Suchpfad nur dieser Ordner, nie ein Symbolserver).

param(
    [Parameter(Mandatory)][string]$Spur,
    [Parameter(Mandatory)][string]$Exe,
    [Parameter(Mandatory)][string]$Pdb
)
$ErrorActionPreference = 'Stop'

$code = @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;

public static class Aufloeser {
    [DllImport("dbghelp.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool SymInitializeW(IntPtr p, string path, bool invade);
    [DllImport("dbghelp.dll")] static extern bool SymCleanup(IntPtr p);
    [DllImport("dbghelp.dll")] static extern uint SymSetOptions(uint o);
    [DllImport("dbghelp.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern ulong SymLoadModuleExW(IntPtr p, IntPtr f, string image, string module, ulong b, uint size, IntPtr data, uint flags);
    [DllImport("dbghelp.dll", CharSet = CharSet.Unicode)]
    static extern bool SymFromAddrW(IntPtr p, ulong a, out ulong d, IntPtr info);
    [DllImport("dbghelp.dll", CharSet = CharSet.Unicode)]
    static extern bool SymFromInlineContextW(IntPtr p, ulong a, uint ctx, out ulong d, IntPtr info);
    [DllImport("dbghelp.dll", CharSet = CharSet.Unicode)]
    static extern bool SymGetLineFromAddrW64(IntPtr p, ulong a, out uint d, IntPtr line);
    [DllImport("dbghelp.dll", CharSet = CharSet.Unicode)]
    static extern bool SymGetLineFromInlineContextW(IntPtr p, ulong a, uint ctx, ulong b, out uint d, IntPtr line);
    [DllImport("dbghelp.dll")] static extern uint SymAddrIncludeInlineTrace(IntPtr p, ulong a);
    [DllImport("dbghelp.dll")]
    static extern bool SymQueryInlineTrace(IntPtr p, ulong start, uint startCtx, ulong startRet, ulong cur, out uint curCtx, out uint curIndex);

    const ulong Base = 0x140000000;
    const int Name = 1024;
    static IntPtr process = new IntPtr(4713);
    static IntPtr info = Marshal.AllocHGlobal(88 + 2 * Name);
    static IntPtr line = Marshal.AllocHGlobal(40);

    public static void Open(string folder, string exe) {
        SymSetOptions(0x2 | 0x10 | 0x200 | 0x80000);   // UNDNAME, LOAD_LINES, FAIL_CRITICAL_ERRORS, NO_PROMPTS
        if (!SymInitializeW(process, folder, false)) throw new Exception("SymInitialize " + Marshal.GetLastWin32Error());
        if (SymLoadModuleExW(process, IntPtr.Zero, exe, null, Base, 0, IntPtr.Zero, 0) == 0)
            throw new Exception("SymLoadModule " + Marshal.GetLastWin32Error());
    }
    public static void Close() { SymCleanup(process); }

    static string Function(ulong address, uint? context) {
        for (int b = 0; b < 88; b++) Marshal.WriteByte(info, b, 0);
        Marshal.WriteInt32(info, 0, 88);
        Marshal.WriteInt32(info, 80, Name);
        ulong d;
        bool found = context.HasValue ? SymFromInlineContextW(process, address, context.Value, out d, info)
                                      : SymFromAddrW(process, address, out d, info);
        if (!found) return null;
        int length = Math.Min(Marshal.ReadInt32(info, 76), Name);
        return Marshal.PtrToStringUni(IntPtr.Add(info, 84), length).TrimEnd('\0') + "+0x" + d.ToString("x");
    }

    static string Line(ulong address, uint? context) {
        for (int b = 0; b < 40; b++) Marshal.WriteByte(line, b, 0);
        Marshal.WriteInt32(line, 0, 40);
        uint d;
        bool found = context.HasValue ? SymGetLineFromInlineContextW(process, address, context.Value, Base, out d, line)
                                      : SymGetLineFromAddrW64(process, address, out d, line);
        IntPtr file = Marshal.ReadIntPtr(line, 24);
        if (!found || file == IntPtr.Zero) return null;
        string path = Marshal.PtrToStringUni(file);
        int cut = Math.Max(path.LastIndexOf('\\'), path.LastIndexOf('/'));
        return path.Substring(cut + 1) + ":" + Marshal.ReadInt32(line, 16);
    }

    // The places of one offset, the innermost first: the functions put inline, then the function itself.
    // `returns`: the address is where a call returns to; the call lies one byte before.
    public static List<string> Stellen(ulong offset, bool returns) {
        ulong address = Base + offset;
        ulong at = returns ? address - 1 : address;
        var result = new List<string>();
        uint count = SymAddrIncludeInlineTrace(process, at);
        uint context, index;
        if (count > 0 && SymQueryInlineTrace(process, at, 0, at, at, out context, out index)) {
            for (uint n = 0; n < Math.Min(count, 16u); n++) {
                string function = Function(address, context + n);
                string where = Line(at, context + n);
                result.Add("[eingebettet] " + (function ?? "?") + (where != null ? " (" + where + ")" : ""));
            }
        }
        string main = Function(address, null);
        string mainLine = Line(at, null);
        result.Add((main ?? "?") + (mainLine != null ? " (" + mainLine + ")" : ""));
        return result;
    }
}
'@
Add-Type -TypeDefinition $code -Language CSharp

$text = if (Test-Path -LiteralPath $Spur -PathType Leaf) { Get-Content -LiteralPath $Spur -Raw -Encoding UTF8 } else { $Spur }
$work = Join-Path ([System.IO.Path]::GetTempPath()) ("versekit-haenger-" + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $work | Out-Null
Copy-Item -LiteralPath $Exe (Join-Path $work 'versekit.exe')
Copy-Item -LiteralPath $Pdb (Join-Path $work 'versekit.pdb')
[Aufloeser]::Open($work, (Join-Path $work 'versekit.exe'))
$named = 0; $wanted = 0
try {
    $first = $true
    foreach ($row in ($text -split "\r?\n")) {
        if ($row -match '^Faden ') { $first = $true; $row; continue }
        # A place of the program file: `versekit.exe+0x3c45dc`, case of the file name as the system gives it.
        if ($row -match '^(\s*)versekit\.exe\+0x([0-9a-fA-F]+)') {
            $wanted++
            $places = [Aufloeser]::Stellen([Convert]::ToUInt64($Matches[2], 16), -not $first)
            if ($places[$places.Count - 1] -ne '?') { $named++ }
            $row
            foreach ($place in $places) { "$($Matches[1])    -> $place" }
        } else {
            $row
        }
        if ($row.Trim() -ne '') { $first = $false }
    }
} finally {
    [Aufloeser]::Close()
}
if ($wanted -gt 0 -and $named -eq 0) {
    Write-Warning 'Keine Stelle des Programms ließ sich benennen: passt die Namensdatei zu genau dieser Fassung (gleicher Bau)?'
    exit 2
}
"Aufgelöst: $named von $wanted Stellen des Programms."
