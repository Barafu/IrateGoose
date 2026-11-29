# Irate Goose - Virtual Surround Sound

This is quick reminder of application's basics. Full help is available on the homepage above. 

## Quick Start

Irate Goose configures a virtual sound device that processes sound and sends it to another, real, sound device. 
The application requires IR files to work. IR files are "examples" of surround sound in wav format. 
You can download a collection of IR files using links above. 

1. Options tab: Set IR files directory (click Select, then Rescan)
2. Files tab: Select an IR file from the list
3. Click "💾 Create device" button
4. In system sound settings, select "Virtual Surround Sink"

Managing Devices
----------------
**Create**: Select file, click "💾 Create device"
**Remove**: Click "❌ Remove device"
**Change**: Select new IR file, click "💾 Update device"
Note: Virtual device works system-wide. Irate Goose doesn't need to run after configuration.

Important Configuration
-----------------------
- In games: Use "7.1 Surround" or "Studio Speakers" settings
- Avoid "Headphones" or "Stereo" settings
- Try different IR files to find what works best for you

Troubleshooting
---------------
No virtual device?
- Some DE hide the virtual sound cards by default. In KDE, right-click the tray icon for sound and enable "Show virtual devices"
- Restart audio: systemctl --user restart wireplumber pipewire pipewire-pulse

No sound?
- Confirm the virtual device is selected as primary output
- Check output device selection in Options tab (try "Auto" if a specific device isn't working)
- Try a different IR file

No application icon?
- On Wayland, the app needs a .desktop entry in the start menu to show an icon
- Use your distro's AppImage integration tool

Can't find WAV files?
- Set WAV folder on Options tab
