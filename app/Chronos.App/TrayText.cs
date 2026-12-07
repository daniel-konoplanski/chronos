namespace Chronos.App;

/// <summary>Builds the text shown when hovering over the tray icon.</summary>
internal static class TrayText
{
    /// <summary>Longest tooltip every Windows version accepts.</summary>
    public const int MaxLength = 63;

    private const string Title = "Chronos";

    public static string Error { get; } = $"{Title}\nMouse: error";

    /// <summary>Returns the tooltip for a snapshot, e.g. "Chronos\nMouse: 30% (charging)".</summary>
    /// <remarks>
    /// With no mouse known yet, says "waiting…" if a receiver is plugged in (the mouse may be
    /// asleep) and "not found" otherwise.
    /// </remarks>
    public static string Build(MonitorSnapshot snapshot)
    {
        IEnumerable<string> lines = snapshot.Devices.Count switch
        {
            > 0 => snapshot.Devices.Select(MouseLine),
            _ when snapshot.InterfaceCount > 0 => ["Mouse: waiting…"],
            _ => ["Mouse: not found"],
        };
        var text = string.Join('\n', lines.Prepend(Title));
        return text.Length <= MaxLength ? text : text[..(MaxLength - 1)] + "…";
    }

    private static string MouseLine(DeviceStatus m)
    {
        var battery = m.Battery is { } b ? $"{b}%" : "?";
        if (!m.Online)
        {
            var since = m.LastSeen is { } t ? $", {t.LocalDateTime:HH:mm}" : "";
            return $"Mouse: {battery} (offline{since})";
        }

        return m.Charging ? $"Mouse: {battery} (charging)" : $"Mouse: {battery}";
    }
}
