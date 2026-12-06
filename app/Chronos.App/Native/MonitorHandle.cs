using Microsoft.Win32.SafeHandles;

namespace Chronos.App.Native;

/// <summary>Owns the native monitor returned by <c>kc_start</c> and stops it when released.</summary>
internal sealed class MonitorHandle : SafeHandleZeroOrMinusOneIsInvalid
{
    public MonitorHandle()
        : base(ownsHandle: true)
    {
    }

    protected override bool ReleaseHandle()
    {
        KeychronCore.Stop(handle);
        return true;
    }
}
