# Dev helper: click at a screen point, restore the cursor, report the foreground window before/after.
param([int]$X, [int]$Y)
Add-Type @"
using System; using System.Text; using System.Runtime.InteropServices;
public class M {
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern bool GetCursorPos(out POINT p);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint dx, uint dy, uint d, IntPtr e);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
  public static string Fg() { var sb = new StringBuilder(256); GetWindowText(GetForegroundWindow(), sb, 256); return sb.ToString(); }
}
"@
[M]::SetProcessDPIAware() | Out-Null
$before = [M]::Fg()
$p = New-Object M+POINT; [M]::GetCursorPos([ref]$p) | Out-Null
[M]::SetCursorPos($X, $Y) | Out-Null; Start-Sleep -Milliseconds 120
[M]::mouse_event(2, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 60; [M]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero)
Start-Sleep -Milliseconds 150
[M]::SetCursorPos($p.X, $p.Y) | Out-Null
"foreground before: '$before'  after: '$([M]::Fg())'"
