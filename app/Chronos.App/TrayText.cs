namespace Chronos.App;

/// <summary>Builds the text shown when hovering over the tray icon.</summary>
internal static class TrayText
{
    /// <summary>Longest tooltip every Windows version accepts.</summary>
    public const int MaxLength = 63;

    private const string Title = "Chronos";

    public static string Error { get; } = $"{Title}\nBattery: error";

    /// <summary>Returns the tooltip for a snapshot, e.g. "Chronos\nKeyboard: 55%\nMouse: 30% (charging)".</summary>
    /// <remarks>
    /// Keyboards come before mice. With no device known yet, says "waiting…" if a receiver is
    /// plugged in (the device may be asleep) and "not found" otherwise. The title line is left out
    /// when the text wouldn't fit with it.
    /// </remarks>
    public static string Build(MonitorSnapshot snapshot)
    {
        string[] lines = snapshot.Devices.Count switch
        {
            > 0 => snapshot.Devices
                .OrderBy(d => d.Kind)
                .ThenBy(d => d.ProductId)
                .Select(DeviceLine)
                .ToArray(),
            _ when snapshot.InterfaceCount > 0 => ["Devices: waiting…"],
            _ => ["Devices: not found"],
        };
        var text = string.Join('\n', lines.Prepend(Title));
        if (text.Length > MaxLength)
        {
            text = string.Join('\n', lines);
        }

        return text.Length <= MaxLength ? text : text[..(MaxLength - 1)] + "…";
    }

    private static string DeviceLine(DeviceStatus d)
    {
        var name = d.Kind == DeviceKind.Keyboard ? "Keyboard" : "Mouse";
        var battery = d.Battery is { } b ? $"{b}%" : "?";
        if (!d.Online)
        {
            var since = d.LastSeen is { } t ? $", {t.LocalDateTime:HH:mm}" : "";
            return $"{name}: {battery} (offline{since})";
        }

        return d.Charging ? $"{name}: {battery} (charging)" : $"{name}: {battery}";
    }
}
