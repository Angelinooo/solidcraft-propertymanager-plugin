using System;
using System.Diagnostics;
using System.IO;
static class LaunchPropertyManager {
  static void Main() {
    try {
      var script = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "Assistente-automatico.ps1");
      if (!File.Exists(script)) return;
      var info = new ProcessStartInfo {
        FileName = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.System), @"WindowsPowerShell\v1.0\powershell.exe"),
        Arguments = "-NoProfile -NonInteractive -ExecutionPolicy Bypass -File \"" + script + "\"",
        UseShellExecute = false, CreateNoWindow = true, WindowStyle = ProcessWindowStyle.Hidden
      };
      Process.Start(info);
    } catch { }
  }
}
