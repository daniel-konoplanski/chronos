using System.Runtime.CompilerServices;
using Chronos.App.Native;

namespace Chronos.App;

/// <summary>What a device is. Declared in the order the tooltip lists them.</summary>
internal enum DeviceKind
{
    Keyboard,
    Mouse,
}

/// <summary>Battery status of one mouse or keyboard, independent of the native struct.</summary>
/// <param name="Battery">Percentage 0–100, or <c>null</c> when unknown.</param>
/// <param name="LastSeen">When the last valid battery reading arrived.</param>
internal sealed record DeviceStatus(
    DeviceKind Kind,
    ushort ProductId,
    int? Battery,
    bool Charging,
    bool Online,
    DateTimeOffset? LastSeen);

/// <summary>Everything the monitor knows at one moment.</summary>
/// <param name="Devices">Mice and keyboards that have answered at least once.</param>
/// <param name="InterfaceCount">Plugged-in receivers and devices on cable, including those whose device hasn't answered yet.</param>
internal sealed record MonitorSnapshot(IReadOnlyList<DeviceStatus> Devices, int InterfaceCount);

/// <summary>Runs the Rust battery monitor and reads its latest results.</summary>
internal sealed class BatteryMonitor : IDisposable
{
    private readonly MonitorHandle _handle;
    private KcDevice[] _buffer = new KcDevice[8];

    /// <summary>Starts the native monitor.</summary>
    /// <param name="pollIntervalSecs">How often to ask each device; 0 uses the core's default (60 s).</param>
    /// <exception cref="DllNotFoundException">keychron_core.dll is missing.</exception>
    /// <exception cref="InvalidOperationException">The DLL doesn't match this app or failed to start.</exception>
    public BatteryMonitor(uint pollIntervalSecs = 0)
    {
        var version = KeychronCore.GetAbiVersion();
        if (version != KeychronCore.AbiVersion || Unsafe.SizeOf<KcDevice>() != 16)
        {
            throw new InvalidOperationException(
                $"keychron_core.dll has interface version {version}, but this app needs {KeychronCore.AbiVersion}.");
        }

        _handle = KeychronCore.Start(pollIntervalSecs);
        if (_handle.IsInvalid)
        {
            throw new InvalidOperationException("keychron_core.dll failed to start the monitor.");
        }
    }

    /// <summary>Returns the latest status of every known device and the number of plugged-in interfaces.</summary>
    /// <exception cref="InvalidOperationException">A native call failed.</exception>
    public MonitorSnapshot Snapshot()
    {
        var interfaces = KeychronCore.InterfaceCount(_handle);
        if (interfaces < 0)
        {
            throw new InvalidOperationException("kc_interface_count failed.");
        }

        return new MonitorSnapshot(ReadDevices(), (int)interfaces);
    }

    private unsafe IReadOnlyList<DeviceStatus> ReadDevices()
    {
        while (true)
        {
            nint count;
            fixed (KcDevice* buffer = _buffer)
            {
                count = KeychronCore.Snapshot(_handle, buffer, (nuint)_buffer.Length);
            }

            if (count < 0)
            {
                throw new InvalidOperationException("kc_snapshot failed.");
            }

            if (count <= _buffer.Length)
            {
                return _buffer.Take((int)count).Select(ToStatus).ToArray();
            }

            // More devices than fit: grow and ask again.
            _buffer = new KcDevice[count];
        }
    }

    public void Dispose() => _handle.Dispose();

    private static DeviceStatus ToStatus(KcDevice d) => new(
        d.Protocol == KeychronCore.ProtocolKeyboard ? DeviceKind.Keyboard : DeviceKind.Mouse,
        d.ProductId,
        d.Battery == KeychronCore.BatteryUnknown ? null : d.Battery,
        d.Charging != 0,
        d.Online != 0,
        d.LastSeenUnix > 0 ? DateTimeOffset.FromUnixTimeSeconds(d.LastSeenUnix) : null);
}
