![XeFG XMX: multi-frame generation for Radeon on VODKA. Diagram of the frames generated between two real ones, from 2x to 6x.](https://raw.githubusercontent.com/NeoScraids/XeFG-XMX/main/assets/banner.png)

# XeFG XMX — mod para VODKA / mod for VODKA

**Experimental.** Probado solo en una RX 9070 XT / tested only on one RX 9070 XT. [English below](#english)

## Español

Hace que la generación de frames de Intel XeSS (XeFG) use el **modelo multi-frame "XMX" portado a shaders normales** y permite **2x, 3x, 4x, 5x y 6x** cambiando en vivo. También activa el **ahorro de VRAM** de VODKA para tarjetas de más de 10 GB. No necesita OptiScaler y no modifica ningún archivo de VODKA ni de Intel.

**Instalar**
1. En VODKA, instala Intel XeSS (System → Runtimes) y elige **XeSS** como tipo de Frame generation, a **2x**.
2. Cierra el juego. En el launcher, en **Mods → Folders**, elige la carpeta donde tengas `XeFG-XMX.asi`, o abre la de VODKA con **Open folder** y cópialo ahí.
3. Juega. La primera vez, el mod descarga los shaders del modelo (5 MB, tarda unos segundos), los comprueba y ya no vuelve a usar internet. **RePág** sube el multiplicador y **AvPág** lo baja; F9 muestra el valor real.

**Quitar:** borra `XeFG-XMX.asi` y la carpeta `XeFG-XMX` que crea a su lado.

**Ajustes:** `XeFG-XMX\xemfg.ini`. Con `model = intel` usa el modelo normal, para comparar (reinicia el juego). Con `vram_saver = off` el mod no toca la VRAM.

**Sin descarga automática:** pon `download = off` en `xemfg.ini`, baja [MFGUnlocker-v1.7.0.zip](https://github.com/dashdogy/MFG-Unlocker/releases/tag/v1.7.0) y déjalo sin descomprimir en `XeFG-XMX`. El mod solo extrae los shaders y comprueba su SHA-256; no ejecuta nada de ese archivo. Sin los shaders funciona igual, pero con el modelo normal de Intel.

**Ahorro de VRAM:** pone `LARP_ALIAS_SHARE=1`, una opción experimental que VODKA ya trae y que `vodka-rdna` usa por defecto. Si ya tienes esa variable definida, se respeta la tuya. En una RX 9070 XT a 4K, el pool de texturas dejó de crecer (de +1 GB en 29 min a casi plano en una sesión de 25 min). Si ves parpadeos o colores raros, prueba a apagarlo.

**Medido en una RX 9070 XT** (4K, FSR Ultra Quality, VODKA v0.9.0-rc.2, sesiones y zonas distintas; orientativo)

| Modo | FPS reales | En pantalla |
|---|---|---|
| 2x | 39 | 83 |
| 3x | 37 | 111 |
| 4x | 33 | 130 |
| 6x | 28 | 170 |

Todavía no hay una comparación visual publicada entre `xmx` e `intel`.

**Ten en cuenta**
- Solo funciona con `libxess_fg.dll` 1.3.1.78 (XeSS SDK 3.0.1 / 3.0.2). Con otra versión no hace nada.
- Modifica XeFG en memoria: puede haber cierres. Guarda la partida.
- La sesión más larga con el mod ha sido de unos 8 minutos. Falta probarlo en partidas largas y en otras tarjetas.
- Reserva unos 170 MB más de VRAM a 4K que XeSS 2x.
- Más multiplicador no son más FPS reales. Evita que (FPS reales × multiplicador) supere los Hz de tu pantalla.
- El archivo no está firmado; algún antivirus puede avisar. El código está aquí para revisarlo y compilarlo.

**Reportes:** tarjeta, driver, versión de VODKA, resolución, FPS reales con 2x/3x/4x, y `XeFG-XMX\xefg-xmx.log` y `xemfg_port.log`. Revisa los logs antes de publicarlos: pueden incluir rutas con tu nombre de usuario. No reportes estos fallos a VODKA, Intel, dashdogy ni realdody.

## English

Makes Intel XeSS frame generation (XeFG) use the **"XMX" multi frame model ported to ordinary shaders**, with **2x, 3x, 4x, 5x and 6x** switchable while you play. It also turns on VODKA's **VRAM saver** for cards over 10 GB. No OptiScaler, and no VODKA or Intel file is changed.

**Install**
1. In VODKA, install Intel XeSS (System → Runtimes) and choose **XeSS** as the Frame generation type, at **2x**.
2. Close the game. In the launcher, under **Mods → Folders**, choose the folder where you keep `XeFG-XMX.asi`, or open VODKA's own with **Open folder** and copy it there.
3. Play. The first time, the mod downloads the model's shaders (5 MB, a few seconds), checks them and does not use the internet again. **PageUp** raises the multiplier, **PageDown** lowers it; F9 shows the real value.

**Remove:** delete `XeFG-XMX.asi` and the `XeFG-XMX` folder it makes beside itself.

**Settings:** `XeFG-XMX\xemfg.ini`. `model = intel` uses the normal model, for comparing (restart the game). With `vram_saver = off` the mod leaves VRAM alone.

**No automatic download:** set `download = off` in `xemfg.ini`, get [MFGUnlocker-v1.7.0.zip](https://github.com/dashdogy/MFG-Unlocker/releases/tag/v1.7.0) and leave it, still zipped, in `XeFG-XMX`. The mod only takes the shaders out and checks their SHA-256; nothing in that file is run. Without the shaders it still works, with Intel's normal model.

**VRAM saver:** sets `LARP_ALIAS_SHARE=1`, an experimental switch VODKA already has and `vodka-rdna` uses by default. A value you set yourself is kept. On an RX 9070 XT at 4K the texture pool stopped growing (from +1 GB in 29 min to nearly flat over a 25 min session). If you see flicker or wrong colours, try turning it off.

**Measured on an RX 9070 XT** (4K, FSR Ultra Quality, VODKA v0.9.0-rc.2, different sessions and places; a guide only)

| Mode | Real FPS | Shown |
|---|---|---|
| 2x | 39 | 83 |
| 3x | 37 | 111 |
| 4x | 33 | 130 |
| 6x | 28 | 170 |

No visual comparison between `xmx` and `intel` has been published yet.

**Limits:** works only with `libxess_fg.dll` 1.3.1.78 (XeSS SDK 3.0.1 / 3.0.2) and does nothing with any other. It changes XeFG in memory, so crashes are possible: save first. The longest session with the mod so far is about 8 minutes, on one card. About 170 MB more VRAM at 4K than XeSS 2x. The file is unsigned.

**Reports:** GPU, driver, VODKA version, resolution, real FPS at 2x/3x/4x, plus `xefg-xmx.log` and `xemfg_port.log` from `XeFG-XMX`. Check the logs for your user name first. Please do not report these problems to VODKA, Intel, dashdogy or realdody.

## Build

Rust (MSVC) and Visual Studio 2022 Build Tools with C++: `powershell -File build.ps1`. The result is in `dist`.

## Credits

- **dashdogy** — [MFG-Unlocker](https://github.com/dashdogy/MFG-Unlocker) (MIT): the ported multi frame model.
- **realdody** — [dlssg-to-xefg-xmx](https://github.com/realdody/dlssg-to-xefg-xmx) (GPL-3.0): the port as separate code, and the way its shaders are extracted.
- **VGLALALA and contributors** — [vodka-rdna](https://github.com/VGLALALA/vodka-rdna) (GPL-3.0-or-later): the unlock and the frame pacing, from HJY-hajiyang/VDL-FSR, after OptiScaler / AMD-NR (XeFGPacing by Coldwood1026).
- **skuza** — [VODKA](https://github.com/skuza-oss/vodka).
- Written with Claude Code (Claude Opus 5.5).

License: GPL-3.0, see [LICENSE](LICENSE) and [NOTICE.md](NOTICE.md). Not affiliated with Intel, AMD, NVIDIA, Rockstar or VODKA. Intel's XeSS files and the program data derived from them are **not included** and remain under Intel's terms.
