Boobie
======

A compatibility layer that runs one Xbox Series title on Windows, tuned for
frame rate on 8 GB NVIDIA cards. No game files are included, and none will
be: bring your own copy.

What you need
-------------
- Your own copy of the title (its folder with the .exe).
- Windows 11, 64-bit, or Windows 10 with Microsoft's D3D12 runtime folder
  (the launcher offers to fetch it), a DirectX 12 graphics card with current
  drivers and a CPU with AVX2.
- 32 GB of RAM (keep the page file on: the game commits about 27 GB), an SSD
  for the title's files.
- 8 GB of video memory or more. On 8 to 11 GB the launcher's "Recommended
  settings" picks what fits.
- Only for DLSS: NVIDIA's Streamline SDK, downloaded by you from NVIDIA
  (github.com/NVIDIA-RTX/Streamline, a release .zip; its licence does not let
  it be shipped here).
- Only for AMD FSR 3 frame generation: amd_fidelityfx_loader_dx12.dll and
  amd_fidelityfx_framegeneration_dx12.dll from AMD's FidelityFX SDK (MIT) in
  a folder named fidelityfx beside victory.exe.

Tuned on: Ryzen 9 5900X, RTX 3070 8 GB, 32 GB RAM, Windows 11, 1440p,
Series X profile.

Start
-----
1. Unpack the .zip anywhere. Keep Boobie.exe and victory.exe together.
2. Start Boobie.exe. Windows may warn about an unknown publisher (the
   programs are not signed): "More info" > "Run anyway". You can build both
   programs yourself from the source instead (see the repository's README).
3. First start: choose the folder that holds your copy of the title. This is
   asked once. A shortcut "Boobie" is put on the desktop.
   "Cache folder" (optional): where the translated shaders and compiled
   pipelines are kept (several GB). The default is on drive C:; choose a
   folder on another drive if C: is short of room.
4. Choose your settings and press Play.
   "Recommended settings" (top right) checks this PC (graphics card and its
   memory, monitor, RAM, processor threads, Windows' GPU scheduling), shows
   what it would set, and sets it only if you agree.
   - First time, and after an update: the title's shaders are translated
     behind a loading screen (2 to 5 minutes).
   - Every time: the pipelines earlier runs asked for are compiled (seconds;
     minutes after an update or a new graphics driver).
   - The first time you reach a scene, its pipelines are compiled while you
     play (short hitches). They are remembered; the next start compiles them
     ahead.
5. While playing, F1 opens the settings. Each one says whether it takes
   effect "at once" or "after restart". "Controls", "Restart the game" and
   "Quit the game" are there too. The window's title shows the frame rate.

Controls
--------
A gamepad works. For keyboard and mouse, "Controls" in the launcher or the F1
menu gives every pad function two keys or mouse buttons and sets mouse look
(on/off, sensitivity, invert). Changes apply at once. Defaults: WASD move,
mouse or IJKL look, Enter or Space = A, Backspace = B, X = X, Y = Y,
Esc = Menu, Tab = View, Q/E = bumpers, right/left mouse button or Z/C =
left/right trigger, F or Shift = left stick press, H or middle button = right
stick press, arrow keys = d-pad.

Settings
--------
Resolution       1080p class = Series S profile (lightest);
                 1440p, 3440x1440 or 4K = Series X profile.
DLSS             Off / DLAA / Quality / Balanced / Performance. NVIDIA only,
                 needs the Streamline folder.
Frame Generation DLSS (RTX 40 or later), AMD FSR 3 2x (any card, needs the
                 fidelityfx folder) or Lossless Scaling (started by you).
                 Doubles the frames shown, not the frames rendered.
Display          Fullscreen (borderless) / borderless window / window.
VRAM limit       The most video memory the layer plans with. Auto = what
                 Windows reports for your card (best on 8 GB cards).
Texture loading  All detail loaded / detail on demand.
Frame rate       The title's own 30 fps / 40 / 60 (experimental).
Process priority Normal / above normal / high.
Further switches One NAME=value a line; see the repository's README.

Where things are
----------------
Settings   %LOCALAPPDATA%\Boobie\launcher.ini
Logs       %LOCALAPPDATA%\Boobie\logs     (attach the newest to a bug report)
Controls   %LOCALAPPDATA%\Boobie\controls.txt
Caches     %LOCALAPPDATA%\victory\cache   (shaders and pipelines; safe to delete)
Saves      %LOCALAPPDATA%\victory\data

Known problems are listed in the repository's README.
