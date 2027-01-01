<img src="assets/icons/drzreplaywin.svg" width="96" alt="DrzReplayWIN">

```text
DrzReplayWIN keeps the last minute of your screen in memory. Alt+Z saves
it as a video file. Windows 10 and 11, 64-bit.

The Linux version is https://github.com/upidddd/drzreplay


install

    irm https://github.com/upidddd/drzreplaywin/releases/latest/download/install.ps1 | iex

Paste it into PowerShell. It installs the latest release for your user,
no admin rights, and starts recording. From then on it starts with
Windows and sits in the tray.

Also on the releases page:

    DrzReplayWIN-Setup.exe          installer; Windows may say "Windows
                                    protected your PC": More info, Run
                                    anyway (the app isn't code-signed)
    DrzReplayWIN-portable.zip       unpack anywhere, run DrzReplayWIN.exe

To take it off: Settings > Apps > Installed apps > DrzReplayWIN.
Your clips and your settings (%APPDATA%\DrzReplayWIN) stay.

Any graphics card: without NVENC, AMF or Quick Sync the CPU encodes.


keys

    Alt+Z           save the last minute (length is set on the record tab)
    Alt+R           start or stop recording a full video
    tray icon       click opens the window, right click the menu,
                    middle click saves
    close button    hides the window, recording goes on in the tray

Clips go to Videos\DrzReplay. Both keys can be changed in settings. The
NVIDIA overlay uses Alt+Z too: turn its key off, or pick another one here.


what it does

    the screen is grabbed and encoded by the graphics card (NVENC, AMF,
    Quick Sync) and kept in RAM, the disk is only touched when you save

    a save copies the stream without encoding again, ready in a second

    a replay empties the buffer, so the next one holds only what came
    after it (can be turned off)

    what you hear and the microphone, each with its own device and
    volume; it follows the default device when headphones come and go,
    and a device that disappears is picked up again by itself

    clips tab: play, trim, rename, copy into a chat, drag out of the
    window, show in Explorer, move to the Recycle Bin

    old clips can go by themselves: keep the last N, or at most N GB

    a small box in the corner says "replay saved", also over fullscreen
    games where Windows hides notifications

    checks GitHub for a new version every 6 hours; Update in the tray
    or the window installs it (turn the check off in settings)


from the command line

    DrzReplayWIN save       save a replay now
    DrzReplayWIN record     start or stop recording a full video
    DrzReplayWIN restart    restart the recorder
    DrzReplayWIN quit       stop the recorder

Handy for a macro key or a script; --help lists them. save, record and
quit need the recorder to be running; restart starts it when it is not.

The program is not on PATH. Use its full path, or run it from there:

    %LOCALAPPDATA%\Programs\DrzReplayWIN\DrzReplayWIN.exe save


how it works

    ffmpeg grabs the screen with Desktop Duplication (ddagrab) and hands
    the frames to the hardware encoder without a copy to the CPU; the
    stream comes back through a pipe and is kept in one-second pieces,
    the oldest one dropped

    sound comes from WASAPI (loopback and the microphone), mixed and fed
    to ffmpeg by the clock, with silence where a device sends nothing

    on save the newest pieces are joined into an MP4 without encoding


when something is wrong

    the hotkey does nothing     settings > controls says "not working"
                                when another program has the key
    no sound                    record > sound: is the right output on
    anything else               the menu in the window opens the log


build

    stable Rust, on Windows: cargo build --release
    the program is target\release\DrzReplayWIN.exe, it runs without installing
    ffmpeg.exe next to the program (the release has one)


license

    MIT. click.wav: Brian MacIntosh, CC0.
```
