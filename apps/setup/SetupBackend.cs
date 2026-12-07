// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
using Microsoft.Win32;
using System;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.IO.Compression;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Windows.Media;

namespace MultiHearSetup
{
    enum Job { Install, Update, Repair, Remove, CleanRemove, Cleanup }

    sealed class Installation
    {
        internal string Location, Version;
        internal string Executable { get { return Path.Combine(Location, "multihear-desktop.exe"); } }
        internal string Uninstaller { get { return Path.Combine(Location, "uninstall.exe"); } }
    }

    sealed class SetupBackend : IDisposable
    {
        const string UninstallKey = @"Software\Microsoft\Windows\CurrentVersion\Uninstall\MultiHear";
        const string RunKey = @"Software\Microsoft\Windows\CurrentVersion\Run";
        const string VendorKey = @"Software\multihear\MultiHear";
        readonly string scratch = Path.Combine(Path.GetTempPath(), "MultiHear.setup-" + Guid.NewGuid().ToString("N"));

        internal SetupBackend() { Directory.CreateDirectory(scratch); }
        internal static string LocalData { get { return Environment.GetEnvironmentVariable("LOCALAPPDATA"); } }
        internal static string SuggestedPath { get { return Path.Combine(LocalData, "Programs", "MultiHear"); } }

        internal FontFamily LoadFonts()
        {
            string folder = Path.Combine(scratch, "Fonts");
            Directory.CreateDirectory(folder);
            Extract("Inter-Regular.ttf", Path.Combine(folder, "Inter-Regular.ttf"), false);
            Extract("Inter-SemiBold.ttf", Path.Combine(folder, "Inter-SemiBold.ttf"), false);
            Extract("Inter-OFL.txt", Path.Combine(folder, "OFL.txt"), false);
            return new FontFamily(new Uri(folder + Path.DirectorySeparatorChar), "./#Inter");
        }

        internal static Installation Find()
        {
            using (RegistryKey key = Registry.CurrentUser.OpenSubKey(UninstallKey))
            {
                if (key == null) return null;
                var state = new Installation {
                    Location = Normalize((key.GetValue("InstallLocation") as string ?? "").Trim('"')),
                    Version = key.GetValue("DisplayVersion") as string ?? ""
                };
                if (!SamePath((key.GetValue("UninstallString") as string ?? "").Trim('"'), state.Uninstaller))
                    throw new IOException("The current-user registration does not identify a MultiHear uninstaller.");
                return state;
            }
        }

        internal static bool HasSavedData()
        {
            return File.Exists(Path.Combine(LocalData, "MultiHear", "settings.json"))
                || File.Exists(Path.Combine(LocalData, "MultiHear", "devices.json"))
                || File.Exists(Path.Combine(LocalData, "MultiHear", "diagnostics.json"))
                || File.Exists(Path.Combine(LocalData, "MultiHear", "recent-events.json"))
                || File.Exists(Path.Combine(LocalData, "MultiHear", "update-history.json"))
                || Directory.Exists(Path.Combine(LocalData, "app.multihear.desktop"))
                || Directory.Exists(Path.Combine(Environment.GetEnvironmentVariable("APPDATA") ?? LocalData, "app.multihear.desktop"));
        }

        internal void Run(Job job, string requestedPath, bool shortcuts, bool startup, Action<string> progress)
        {
            using (var gate = new System.Threading.Mutex(false, @"Local\MultiHear.Setup.Maintenance"))
            {
                bool entered;
                try { entered = gate.WaitOne(0); }
                catch (System.Threading.AbandonedMutexException) { entered = true; }
                if (!entered) throw new IOException("Another MultiHear setup operation is already running.");
                try { ExecuteJob(job, requestedPath, shortcuts, startup, progress); }
                finally { gate.ReleaseMutex(); }
            }
        }

        void ExecuteJob(Job job, string requestedPath, bool shortcuts, bool startup, Action<string> progress)
        {
            var installed = Find();
            if (job == Job.Cleanup)
            {
                if (installed != null) throw new IOException("Uninstall the current copy before clearing its profile.");
                Clean(progress);
                return;
            }
            if (job == Job.Remove || job == Job.CleanRemove)
            {
                if (installed == null || !File.Exists(installed.Uninstaller))
                    throw new IOException("Repair the current installation before removing it.");
                CheckPath(installed.Location);
                CheckPath(installed.Uninstaller);
                progress("removing");
                // Running this private copy with _?= keeps the NSIS process synchronous,
                // and lets it remove the original uninstaller from the install directory.
                string copy = Path.Combine(scratch, "uninstall.exe");
                File.Copy(installed.Uninstaller, copy, true);
                RequireSuccess(copy, "/S _?=" + installed.Location);
                if (Find() != null || File.Exists(installed.Executable) || File.Exists(installed.Uninstaller))
                    throw new IOException("Windows still reports files or registration for the installed copy.");
                if (job == Job.CleanRemove) Clean(progress);
                return;
            }

            string target;
            if (job == Job.Install)
            {
                if (installed != null) throw new IOException("Setup found an existing installation. Reopen Setup to continue.");
                target = ValidateNewPath(requestedPath);
            }
            else
            {
                if (installed == null) throw new IOException("The installed copy changed. Reopen Setup to continue.");
                if (VersionOrder(installed.Version) > 0)
                    throw new IOException("The installed release is newer than this setup package.");
                if (job == Job.Repair && VersionOrder(installed.Version) != 0)
                    throw new IOException("Repair requires the same version as the installed copy.");
                target = installed.Location;
                CheckPath(target);
                CheckPath(installed.Executable);
                CheckPath(installed.Uninstaller);
            }

            progress("preparing");
            string payload = Extract("MultiHear.Nsis.exe", Path.Combine(scratch, "MultiHear.Nsis.exe"), false);
            progress(job == Job.Install ? "installing" : job == Job.Repair ? "repairing" : "updating");
            string flags = job == Job.Install ? (shortcuts ? "/S" : "/S /NS") : "/S /UPDATE /NS";
            RequireSuccess(payload, flags + " /D=" + target); // NSIS requires an unquoted /D as the final argument.
            progress("verifying");
            var result = Find();
            if (result == null || !SamePath(result.Location, target) || result.Version != BuildInfo.Version
                || !File.Exists(result.Executable) || !File.Exists(result.Uninstaller))
                throw new IOException("The installer exited without registering the expected MultiHear build.");
            if (job == Job.Install && startup)
            {
                using (RegistryKey run = Registry.CurrentUser.CreateSubKey(RunKey))
                {
                    string value = Quote(result.Executable) + " --startup";
                    string previous = run.GetValue("MultiHear") as string;
                    if (!String.IsNullOrEmpty(previous) && !String.Equals(previous, value, StringComparison.OrdinalIgnoreCase))
                        throw new IOException("A different MultiHear sign-in entry is already registered.");
                    run.SetValue("MultiHear", value);
                }
            }
        }

        void Clean(Action<string> progress)
        {
            progress("cleaning");
            string helper = Extract("MultiHear.Cleanup.gz", Path.Combine(scratch, "profile-maintenance.exe"), true);
            RequireSuccess(helper, "--complete-cleanup");
            using (RegistryKey key = Registry.CurrentUser.OpenSubKey(VendorKey, true))
            {
                if (key != null)
                {
                    key.DeleteValue("", false);
                    key.DeleteValue("Installer Language", false);
                }
            }
            using (RegistryKey owner = Registry.CurrentUser.OpenSubKey(@"Software\multihear", true))
            using (RegistryKey key = owner == null ? null : owner.OpenSubKey("MultiHear"))
            {
                if (key != null && key.ValueCount == 0 && key.SubKeyCount == 0)
                    owner.DeleteSubKey("MultiHear", false);
            }
        }

        internal int ForwardSilent(string arguments)
        {
            string backend = Extract("MultiHear.Nsis.exe", Path.Combine(scratch, "MultiHear.Nsis.exe"), false);
            return RunProcess(backend, arguments);
        }

        string Extract(string resource, string destination, bool compressed)
        {
            using (Stream embedded = Assembly.GetExecutingAssembly().GetManifestResourceStream(resource))
            {
                if (embedded == null) throw new IOException("Setup is missing an embedded file.");
                using (var output = new FileStream(destination, FileMode.Create, FileAccess.Write, FileShare.None))
                {
                    if (compressed)
                    {
                        using (var input = new GZipStream(embedded, CompressionMode.Decompress)) input.CopyTo(output);
                    }
                    else embedded.CopyTo(output);
                }
            }
            return destination;
        }

        static void RequireSuccess(string file, string arguments)
        {
            int code = RunProcess(file, arguments);
            if (code != 0) throw new IOException("Windows setup operation returned exit code " + code.ToString(CultureInfo.InvariantCulture) + ".");
        }

        static int RunProcess(string file, string arguments)
        {
            using (Process process = Process.Start(new ProcessStartInfo(file, arguments) {
                UseShellExecute = false, CreateNoWindow = true, WorkingDirectory = Path.GetDirectoryName(file)
            }))
            {
                process.WaitForExit();
                return process.ExitCode;
            }
        }

        internal static string ValidateNewPath(string path)
        {
            string full = Normalize(path);
            CheckPath(full);
            if (Directory.Exists(full))
            {
                using (var entries = Directory.EnumerateFileSystemEntries(full).GetEnumerator())
                    if (entries.MoveNext()) throw new IOException("Choose an empty folder or enter a new folder name.");
            }
            if (File.Exists(full)) throw new IOException("Choose a folder, not a file.");
            return full;
        }

        static string Normalize(string path)
        {
            if (String.IsNullOrWhiteSpace(path) || !Regex.IsMatch(path, @"^[A-Za-z]:[\\/]") || path.IndexOf('"') >= 0)
                throw new IOException("Choose an absolute path on a local drive.");
            string full = Path.GetFullPath(path).TrimEnd('\\', '/');
            if (full.Length < 4 || full.Length > 220)
                throw new IOException("Choose a folder inside the drive with a shorter path.");
            return full;
        }

        static void CheckPath(string path)
        {
            for (string current = path; current != null; current = Path.GetDirectoryName(current))
            {
                if ((File.Exists(current) || Directory.Exists(current))
                    && (File.GetAttributes(current) & FileAttributes.ReparsePoint) != 0)
                    throw new IOException("Setup cannot use a folder or file redirected through a link.");
            }
        }

        static bool SamePath(string a, string b) { return String.Equals(a, b, StringComparison.OrdinalIgnoreCase); }
        static string Quote(string path) { return "\"" + path + "\""; }

        internal static int VersionOrder(string installed)
        {
            const string pattern = @"^(\d+\.\d+\.\d+)(?:-([0-9A-Za-z.-]+))?(?:\+[0-9A-Za-z.-]+)?$";
            Match a = Regex.Match(installed, pattern), b = Regex.Match(BuildInfo.Version, pattern);
            Version left, right;
            if (!a.Success || !b.Success || !Version.TryParse(a.Groups[1].Value, out left)
                || !Version.TryParse(b.Groups[1].Value, out right)) return 1;
            int result = left.CompareTo(right);
            if (result != 0) return result;
            if (!a.Groups[2].Success || !b.Groups[2].Success)
                return b.Groups[2].Success.CompareTo(a.Groups[2].Success);
            string[] first = a.Groups[2].Value.Split('.'), second = b.Groups[2].Value.Split('.');
            for (int index = 0; index < Math.Min(first.Length, second.Length); index++)
            {
                string x = first[index], y = second[index];
                bool xNumber = Regex.IsMatch(x, @"^\d+$"), yNumber = Regex.IsMatch(y, @"^\d+$");
                if (xNumber != yNumber) return xNumber ? -1 : 1;
                if (xNumber && x.Length != y.Length) return x.Length.CompareTo(y.Length);
                result = StringComparer.Ordinal.Compare(x, y);
                if (result != 0) return result;
            }
            return first.Length.CompareTo(second.Length);
        }

        public void Dispose()
        {
            try { Directory.Delete(scratch, true); }
            catch (IOException) { }
            catch (UnauthorizedAccessException) { }
        }
    }
}
