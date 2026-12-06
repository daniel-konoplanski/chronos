namespace Chronos.App;

internal static class Program
{
    [STAThread]
    private static int Main()
    {
        using var instance = new Mutex(initiallyOwned: true, @"Local\Chronos.Tray", out var isFirstInstance);
        if (!isFirstInstance)
        {
            return 0;
        }

        ApplicationConfiguration.Initialize();
        Application.SetUnhandledExceptionMode(UnhandledExceptionMode.CatchException);
        Application.ThreadException += (_, e) => Log.Error("Unhandled exception on the UI thread", e.Exception);
        AppDomain.CurrentDomain.UnhandledException +=
            (_, e) => Log.Error("Unhandled exception", (Exception)e.ExceptionObject);

        BatteryMonitor monitor;
        try
        {
            monitor = new BatteryMonitor();
        }
        catch (Exception e) when (e is DllNotFoundException or EntryPointNotFoundException
                                      or BadImageFormatException or InvalidOperationException)
        {
            Log.Error("Starting the battery monitor failed", e);
            MessageBox.Show(
                $"Chronos can't start:\n{e.Message}\n\nDetails are in {Log.FilePath}",
                "Chronos",
                MessageBoxButtons.OK,
                MessageBoxIcon.Error);
            return 1;
        }

        Log.Info("Started");
        using (monitor)
        using (var app = new TrayApp(monitor))
        {
            Application.Run(app);
        }

        Log.Info("Exited");
        return 0;
    }
}
