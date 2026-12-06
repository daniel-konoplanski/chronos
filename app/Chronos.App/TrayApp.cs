namespace Chronos.App;

/// <summary>The tray icon: battery status on hover, Exit on right-click.</summary>
internal sealed class TrayApp : ApplicationContext
{
    // Reading the snapshot is cheap; the core itself polls the mice far less often.
    private const int RefreshIntervalMs = 2000;

    private readonly BatteryMonitor _monitor;
    private readonly NotifyIcon _icon;
    private readonly ContextMenuStrip _menu;
    private readonly System.Windows.Forms.Timer _timer;

    public TrayApp(BatteryMonitor monitor)
    {
        _monitor = monitor;

        _menu = new ContextMenuStrip();
        _menu.Items.Add("Exit", null, (_, _) => ExitThread());

        _icon = new NotifyIcon
        {
            Icon = LoadIcon(SystemInformation.SmallIconSize),
            Text = "Chronos",
            ContextMenuStrip = _menu,
            Visible = true,
        };

        _timer = new System.Windows.Forms.Timer { Interval = RefreshIntervalMs };
        _timer.Tick += (_, _) => Refresh();
        _timer.Start();
        Refresh();
    }

    protected override void ExitThreadCore()
    {
        _timer.Stop();
        // Hide first so the icon doesn't linger while the native monitor shuts down.
        _icon.Visible = false;
        base.ExitThreadCore();
    }

    protected override void Dispose(bool disposing)
    {
        if (disposing)
        {
            _timer.Dispose();
            _icon.Icon?.Dispose();
            _icon.Dispose();
            _menu.Dispose();
        }

        base.Dispose(disposing);
    }

    private void Refresh()
    {
        try
        {
            _icon.Text = TrayText.Build(_monitor.Snapshot());
        }
        catch (InvalidOperationException e)
        {
            Log.Error("Reading the battery status failed", e);
            _icon.Text = TrayText.Error;
        }
    }

    private static Icon LoadIcon(Size size)
    {
        using var stream = typeof(TrayApp).Assembly.GetManifestResourceStream("Chronos.App.chronos.ico")
            ?? throw new InvalidOperationException("The tray icon resource is missing.");
        return new Icon(stream, size);
    }
}
