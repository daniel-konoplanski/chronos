using System.Runtime.InteropServices;

namespace Chronos.App.Native;

/// <summary>Mirror of <c>KcDevice</c> in core/src/ffi.rs.</summary>
/// <remarks>Must stay 16 bytes and field-for-field identical to the Rust struct.</remarks>
[StructLayout(LayoutKind.Sequential)]
internal struct KcDevice
{
    public ushort ProductId;
    public ushort InterfaceProductId;
    public byte Protocol;
    public byte Battery;
    public byte Charging;
    public byte Online;
    public long LastSeenUnix;
}

/// <summary>Bindings for keychron_core.dll. The only place that knows about the DLL.</summary>
internal static partial class KeychronCore
{
    public const uint AbiVersion = 2;
    public const byte BatteryUnknown = 255;

    private const string Dll = "keychron_core";

    [LibraryImport(Dll, EntryPoint = "kc_abi_version")]
    public static partial uint GetAbiVersion();

    [LibraryImport(Dll, EntryPoint = "kc_start")]
    public static partial MonitorHandle Start(uint pollIntervalSecs);

    [LibraryImport(Dll, EntryPoint = "kc_snapshot")]
    public static unsafe partial nint Snapshot(MonitorHandle monitor, KcDevice* output, nuint capacity);

    [LibraryImport(Dll, EntryPoint = "kc_interface_count")]
    public static partial nint InterfaceCount(MonitorHandle monitor);

    [LibraryImport(Dll, EntryPoint = "kc_stop")]
    public static partial void Stop(nint monitor);
}
