// Installs MFG-Unlocker's ported multi frame model (16) into an already loaded libxess_fg.dll.
// Port code from realdody/dlssg-to-xefg-xmx (GPL-3.0) after dashdogy/MFG-Unlocker (MIT). See NOTICE.md.
#include <Windows.h>
#include "MfgKernels.h"

// 1 = installed, 0 = not installed (XeFG keeps its own model; XeFG-XMX\xemfg_port.log says why).
// Must run after libxess_fg.dll is loaded and before its first context is made.
extern "C" int XemfgPortInstall(HMODULE xessFg)
{
	return xessFg && MfgKernels::Install(xessFg) ? 1 : 0;
}
