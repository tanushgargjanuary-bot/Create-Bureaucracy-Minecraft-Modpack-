using System;
using System.Diagnostics;
using System.IO;
using System.Reflection;
using System.Text;

internal static class Program
{
    private static int Main(string[] args)
    {
        try
        {
            string local = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
            if (String.IsNullOrEmpty(local))
                throw new InvalidOperationException("Windows Local AppData could not be resolved.");

            string runtime = Path.Combine(local, "CreateBureaucracy", "SyncRuntime");
            Directory.CreateDirectory(runtime);
            string scriptPath = Path.Combine(runtime, "sync_pack.ps1");

            using (Stream resource = Assembly.GetExecutingAssembly().GetManifestResourceStream("BureaucracySync.sync_pack.ps1"))
            {
                if (resource == null)
                    throw new InvalidOperationException("The embedded sync script is missing from this executable.");

                using (MemoryStream buffer = new MemoryStream())
                {
                    resource.CopyTo(buffer);
                    byte[] bytes = buffer.ToArray();
                    if (!File.Exists(scriptPath) || !FilesEqual(scriptPath, bytes))
                        File.WriteAllBytes(scriptPath, bytes);
                }
            }

            string powershell = Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.Windows),
                @"System32\WindowsPowerShell\v1.0\powershell.exe");
            if (!File.Exists(powershell))
                throw new FileNotFoundException("Windows PowerShell 5.1 was not found. This tool requires Windows.", powershell);

            StringBuilder command = new StringBuilder();
            command.Append("-NoLogo -NoProfile -ExecutionPolicy Bypass -File ");
            command.Append(Quote(scriptPath));
            foreach (string arg in args)
            {
                command.Append(' ');
                command.Append(Quote(arg));
            }

            ProcessStartInfo start = new ProcessStartInfo();
            start.FileName = powershell;
            start.Arguments = command.ToString();
            start.WorkingDirectory = runtime;
            start.UseShellExecute = false;
            start.CreateNoWindow = false;

            using (Process child = Process.Start(start))
            {
                if (child == null)
                    throw new InvalidOperationException("Could not start the sync engine.");
                child.WaitForExit();
                Console.WriteLine();
                Console.WriteLine(child.ExitCode == 0 ? "Bureaucracy Sync finished." : "Bureaucracy Sync failed. Review the error above.");
                Console.WriteLine("Press Enter to close this window.");
                Console.ReadLine();
                return child.ExitCode;
            }
        }
        catch (Exception error)
        {
            Console.Error.WriteLine("Bureaucracy Sync could not start:");
            Console.Error.WriteLine(error.Message);
            Console.WriteLine("Press Enter to close this window.");
            Console.ReadLine();
            return 1;
        }
    }

    private static bool FilesEqual(string path, byte[] expected)
    {
        byte[] current = File.ReadAllBytes(path);
        if (current.Length != expected.Length) return false;
        for (int i = 0; i < current.Length; i++)
            if (current[i] != expected[i]) return false;
        return true;
    }

    private static string Quote(string value)
    {
        if (value.Length == 0) return "\"\"";
        if (value.IndexOfAny(new char[] { ' ', '\t', '\n', '\v', '"' }) < 0) return value;

        StringBuilder result = new StringBuilder();
        result.Append('"');
        int slashes = 0;
        foreach (char ch in value)
        {
            if (ch == '\\')
            {
                slashes++;
            }
            else if (ch == '"')
            {
                result.Append('\\', slashes * 2 + 1);
                result.Append('"');
                slashes = 0;
            }
            else
            {
                if (slashes > 0) result.Append('\\', slashes);
                slashes = 0;
                result.Append(ch);
            }
        }
        if (slashes > 0) result.Append('\\', slashes * 2);
        result.Append('"');
        return result.ToString();
    }
}
