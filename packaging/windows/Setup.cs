// Per-user Digifold installer. Files are embedded. No admin. No wallet keys.
using System;
using System.Diagnostics;
using System.IO;
using System.Reflection;
using System.Windows.Forms;
using Microsoft.Win32;

internal static class Setup
{
    [STAThread]
    static int Main(string[] args)
    {
        bool uninstall = false;
        foreach (var a in args)
        {
            if (a == "/uninstall" || a == "--uninstall" || a == "/u")
                uninstall = true;
        }

        string dest = Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
            "Programs",
            "Digifold"
        );
        string startMenu = Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.StartMenu),
            "Programs",
            "Digifold.lnk"
        );
        string desktop = Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory),
            "Digifold.lnk"
        );

        try
        {
            if (uninstall)
            {
                TryDelete(startMenu);
                TryDelete(desktop);
                if (Directory.Exists(dest))
                    Directory.Delete(dest, true);
                using (var key = Registry.CurrentUser.OpenSubKey(
                    @"Software\Microsoft\Windows\CurrentVersion\Uninstall", true))
                {
                    if (key != null)
                        key.DeleteSubKeyTree("Digifold", false);
                }
                MessageBox.Show("Digifold was removed.", "Digifold");
                return 0;
            }

            Directory.CreateDirectory(dest);
            Extract("gui", Path.Combine(dest, "digifold-gui.exe"));
            Extract("cli", Path.Combine(dest, "digifold.exe"));
            Extract("ico", Path.Combine(dest, "digifold.ico"));
            Extract("lic", Path.Combine(dest, "LICENSE"));

            string exe = Path.Combine(dest, "digifold-gui.exe");
            string ico = Path.Combine(dest, "digifold.ico");
            Shortcut(startMenu, exe, ico, dest);
            Shortcut(desktop, exe, ico, dest);

            string self = Assembly.GetExecutingAssembly().Location;
            if (!string.IsNullOrEmpty(self) && File.Exists(self))
                File.Copy(self, Path.Combine(dest, "Uninstall.exe"), true);

            using (var key = Registry.CurrentUser.CreateSubKey(
                @"Software\Microsoft\Windows\CurrentVersion\Uninstall\Digifold"))
            {
                key.SetValue("DisplayName", "Digifold");
                key.SetValue("Publisher", "Digifold");
                key.SetValue("DisplayIcon", ico);
                key.SetValue("InstallLocation", dest);
                key.SetValue("UninstallString", "\"" + Path.Combine(dest, "Uninstall.exe") + "\" /uninstall");
                key.SetValue("NoModify", 1, RegistryValueKind.DWord);
                key.SetValue("NoRepair", 1, RegistryValueKind.DWord);
            }

            Process.Start(new ProcessStartInfo(exe) { UseShellExecute = true });
            return 0;
        }
        catch (Exception ex)
        {
            MessageBox.Show(ex.Message, "Digifold setup");
            return 1;
        }
    }

    static void Extract(string resource, string dest)
    {
        var asm = Assembly.GetExecutingAssembly();
        using (var s = asm.GetManifestResourceStream(resource))
        {
            if (s == null)
                throw new InvalidOperationException("missing resource " + resource);
            using (var f = File.Create(dest))
                s.CopyTo(f);
        }
    }

    static void TryDelete(string path)
    {
        try { if (File.Exists(path)) File.Delete(path); } catch { }
    }

    static void Shortcut(string lnk, string target, string icon, string workdir)
    {
        string icoArg = File.Exists(icon) ? icon : target;
        string ps =
            "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('" + Esc(lnk) + "');" +
            "$s.TargetPath='" + Esc(target) + "';" +
            "$s.WorkingDirectory='" + Esc(workdir) + "';" +
            "$s.IconLocation='" + Esc(icoArg) + "';" +
            "$s.Save()";
        var p = Process.Start(new ProcessStartInfo
        {
            FileName = "powershell.exe",
            Arguments = "-NoProfile -STA -ExecutionPolicy Bypass -Command " + ps,
            UseShellExecute = false,
            CreateNoWindow = true
        });
        if (p != null)
            p.WaitForExit();
    }

    static string Esc(string s)
    {
        return s.Replace("'", "''");
    }
}
