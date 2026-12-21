// xemfg_port.dll: installs MFG-Unlocker's ported multi frame model (16) into an already loaded libxess_fg.dll.
// Port code from realdody/dlssg-to-xefg-xmx (GPL-3.0) after dashdogy/MFG-Unlocker (MIT). See NOTICE.md.
#include <Windows.h>
#include "MfgKernels.h"

// 1 = installed, 0 = not installed (XeFG keeps its own model; the log beside this dll says why).
// Must run after libxess_fg.dll is loaded and before its first context is made.
extern "C" __declspec(dllexport) int XemfgPortInstall(HMODULE xessFg)
{
	return xessFg && MfgKernels::Install(xessFg) ? 1 : 0;
}

BOOL WINAPI DllMain(HINSTANCE self, DWORD reason, LPVOID)
{
	if (reason == DLL_PROCESS_ATTACH) DisableThreadLibraryCalls(self);
	return TRUE;
}
