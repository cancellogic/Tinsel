# Tinsel

Tinsel is a polar bear.   Tinsel lives amongst elves, sent by someone to decorate his forest home.  Tinsel is a screen idyl or screen saver - watch stories unfold across 1 or perhaps 5 monitors in popup book scenes.   Tinsel is a visual puzzle - open preferences and learn what the glyphs do - they usually immediately effect the background screen and characters.  Tinsel is quite customizable, featuring roughly 10^1810 unique preference states, for any person that just wants everything just so.     

Tinsel features Paper-puppet elves in a blue-hour winter, out to decorate the pines, more or less well. Polar bears keep a den, reindeer graze, and penguins drill in 3 × 3 invasive species formations.  The northern lights come and go as they like.  The sky features real constellations obscured by snow and aurora glow.  You can dress the flora and fauna in prints of your design- in a paint by number way.  

Tinsel can be as relaxing or dark comedy as you like - a study in unique snowflakes (cut randomly by toddler elves) falling from a sky ablaze with aurora, a near empty stretch of nature covered in snow glitter mylar, or penguins throwing snowballs at shivering elves edging them closer to a polar bear... you can adjust these things in settings (or just compile and run tinsel without parameters to reach preference settings).

TINSEL NEW FEATURES: in preference mode - space bar launches paint by number thing picker, actor & object painting & visual effects = tartan christmas trees & plaid polar bears.  Weather changes. 

Tinsel runs as:
a Windows screen saver (.scr) from windows/system32

- a screen idle on macOS and Linux;   
    run compiled code with ./tinsel for pref pane 
	or './tinsel idyl' for a outdoor projector holiday display   
- an XScreenSaver hack on Linux under X11.
- on a raspberry pi 5 with rust, wayland, vulkan and wgpu build requirements met at 1280x720 and 20fps on one display.  compile time about 5 minutes (actually less with a pcie nvme ssd).

Tinsel drives as many monitors as you have, each showing its own scene - deer park, bear den, elves decorate, penguin park, great bear sky or a tour across the land.

In the preference settings, tinsel's PULP, there are no words: every key is a picture to decipher, a tiny puzzle.  Tinsel does not make any sound even when the elves make music.  
 
Pip, the elf on the 'I' (info) key will pull up credits, & pip is what Claude thought it might look like if it were an elf. 

Learning what does everything does is part of the fun-  BUT I will tell you that Great Bear mode (big dipper) is safe for elven place's of work, and that you can change from popup book page turn tour mode to settle on one scene you find peaceful.
Please find settings that make you happy.   

You can paint and shape your puppets, drag and drop textiles, pick a favorite park, get a tour, use a loom to make designer fashions, tag your elf inedible, focus on the aurora in the sky, put a heart or letters on the elf's jersey or cut your hair, plant a custom .png sign in the ground that features your own low res 100x100 pixel artwork you made in a different program.

---

## What you need

- **A graphics card with any modern API.** Tinsel uses wgpu, which picks
  Vulkan, Metal, DirectX 12 or OpenGL ES 3 for you:
  - Windows 10 or 11;
  - a Mac with Metal (any Mac from the last decade or so);
  - Linux with Mesa or vendor drivers;
  - a Raspberry Pi 5 (Vulkan through Mesa's v3dv driver and Wayland).
- **Rust** to build it, stable channel. Installing it is covered below.
- **For building:** about 2 GB of disk for the build folder, and a few GB
  of memory. The release build links everything at once (fat LTO), so the
  first build takes a few minutes on a desktop and much longer on a Pi.
- **For running:** very little. It's one program, with no installer and no
  runtime.

## Getting Rust

The official way, on every system, is **rustup**:
<https://www.rust-lang.org/tools/install>. The Rust Book's installation
chapter walks through it gently:
<https://doc.rust-lang.org/book/ch01-01-installation.html>.

### Windows
1. Download and run `rustup-init.exe` from <https://rustup.rs>.
2. When it asks, let it install the **Visual Studio C++ Build Tools**.
   Rust uses Microsoft's linker on Windows.
3. Open a new terminal and check that it worked: `rustc --version`.

### macOS
1. Install Apple's command-line tools: `xcode-select --install`.
2. Install Rust:
   `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
3. Open a new terminal and run `rustc --version`.

### Linux, including Raspberry Pi OS on a Pi 5
1. Install a C toolchain and the graphics and keyboard libraries. On
   Debian, Ubuntu or Raspberry Pi OS:
   `sudo apt install build-essential pkg-config libxkbcommon-x11-0 mesa-vulkan-drivers`
2. Install Rust:
   `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
3. Open a new terminal and run `rustc --version`.

## Building

From this folder:

cargo build --release
cargo test --release      # optional: a few hundred checks, a few minutes

The program is `target/release/tinsel` (`tinsel.exe` on Windows).

If a build ever hangs for many minutes with no progress, `cargo clean`
and build again. It has happened once, on a Mac.

## Running it

| You type | What happens |
|---|---|
| ` tinsel ` (no arguments) | PULP, the settings screen |
| ` tinsel s ` (Windows: `/s`) | the screen saver, full screen on every monitor |
| ` tinsel w ` | Tinsel in an ordinary window |
| ` tinsel p ` | Peek: a small window that stays on top |
| ` tinsel idyl ` | full screen on every monitor, like `s`, but deaf to the mouse and keyboard: for a projector, a shop window or a party |

In `s`:
- **Windows:** any key, click or nudge of the mouse ends it, as a screen
  saver should.
- **macOS and Linux:** the Space bar opens PULP over the running scene,
  and a quick tap of Space closes it again. Any other key ends it.

In `idyl`, nothing a passer-by does ends it. To stop it: Ctrl-Q (Cmd-Q on a
Mac), Alt-F4, or Ctrl-C in the terminal that started it. It keeps a Mac's or
an X11 desktop's display awake for a day. On Wayland (Raspberry Pi OS among
others) the desktop may still blank the screen: turn screen blanking off in
the desktop's settings (on a Pi, `raspi-config`, Display Options) for a long
evening.

### PULP, the settings screen, in words

Each column of letter keys is one setting: the top row means less, the
middle row means as it is, and the bottom row means more.

| Key | Setting |
|---|---|
| Q A Z | zoom |
| W S X | camera pan speed |
| E D C | how varied the elves are |
| R F V | how many elves |
| T G B | how well they decorate |
| F1–F4 | frame rate (12, 20, 30, 60) |
| 1–0 | your regulars, the cast |
| Tab, then a number | design that elf |
| P | paper or shine |
| `[` | temperature |
| `]` | look up at a strong aurora |
| `\` | marionette strings |
| `;` | the sign: your picture planted like a tree. Double-tap to find its file |
| `/` | look at disk: opens the sign picture's folder |
| `'` | the Great Bear: the quiet northern sky first, and every elf a friend of wildlife |
| `-` | the yards: the main screen's yard, face by face (two elves chatting, penguin, reindeer, bear, the stars), and last Pip2 on its clock: the tour, every screen taken round the yards, up through the turning sky every ten minutes (`tour_minutes` in the settings file) |
| `=` | the bulb: dim (a screen saver) or bright (for a projector: color full) |
| I | Pip (info): click its note, and then see the credits |
| Space (hold) | peek at the scene |
| Backspace | a fresh scene |
| Enter | save and close |
| Esc | close without saving |

Your settings and cast are kept here:
- **Windows:** `%APPDATA%\tinsel\`
- **macOS:** `~/Library/Application Support/tinsel/`
- **Linux:** `~/.config/tinsel/`

With the Great Bear on, Tinsel is gentle enough for any room: the main
screen opens on the northern sky, and every elf on every screen is a friend of
wildlife, so the bears hunt only deer and penguins and no reindeer ever runs an
elf down.  With Great Bear off, elves may go missing should they harass a bear.
Saved regular cast respawn, unsaved cast effectively never do. 

The settings file is `naughty_list.txt`, plain text with a comment on
every line. Put a low res `plaque.png` there to plant your own sign.

## Installing as a screen saver

### Windows
1. if you have rust, in your extracted tinsel program directory, compile with  '  cargo build --release. '
2. Rename `(your program directory path to tinsel)\target\release\tinsel.exe` to `tinsel.scr`.
2. Right-click `tinsel.scr` and choose **Install**. Or copy the file into
   `C:\Windows\System32` (needs administrator), then choose
   tinsel in Settings → change screen saver → Screen saver
   
3. In that dialog, **Settings…** opens PULP, and the small preview shows Tinsel live.
  The spacebar shows a rough per frame cpu & GPU budget

### Linux (X11): as an XScreenSaver hack
XScreenSaver runs only in X11 sessions. GNOME and KDE don't take custom screen savers.
1. Install XScreenSaver: `sudo apt install xscreensaver`.
2. In `~/.xscreensaver`, under `programs:`, add a line:
   ```
     "Tinsel"   /full/path/to/tinsel -root   \n\
   ```
3. Choose Tinsel in `xscreensaver-settings`. Its preview pane works too.

### macOS, and Linux under Wayland: as a screen idle
There's no system screen-saver hook for Tinsel here yet. A native
`.saver` for macOS is sketched in `SESSION_3_HANDOFF.md`. Instead, run
`tinsel s` when you step away, from a terminal, a Dock shortcut, a hot
corner tool or a login item:
- On macOS it keeps the display awake for an hour, using `caffeinate`.
- On Linux under X11 it does the same with `xdg-screensaver`.
- Under Wayland it can't hold the display awake, so set your idle blanking
  to suit.

### Raspberry Pi 5 and a projector
- Build on the Pi itself: `cargo build --release`. The first build is slow \
  with nvme drive just under 4 minutes.
- Run ` ./tinsel `. Drop frame rate to 1 or 2 film sections in pulp.  Drop screen res to 1280x720 or similar (1920x1080 works… slowly) If frames can't keep up, PULP's frame guard steps the frame rate down by itself only on first run.
- Press `=` in PULP for the bright bulb: colours go to full, the sky goes
  darker and the actors are well lit. It stays bright until you dim it.
- If Tinsel can't find a graphics adapter, the screens log names what it
  found: `~/.config/tinsel/screens_log.txt`.
- To try OpenGL ES instead of Vulkan: `WGPU_BACKEND=gl tinsel s`.  

## Licence

Tinsel's code is under the MIT license (LICENSE). The star list and the libraries it's built on keep their own notices (CREDITS.md).

## Getting Tinsel safely

The only official builds are on this repository's Releases page, each with its SHA-256 checksum beside it. A screen saver from anywhere else may not be Tinsel, whatever it's called. If you're unsure, build it yourself from Github source: that's what the rest of this README is for.

## For the next pair of programmers
PULP is Tinsel's own name for its settings screen (it came over from an earlier project, Pumpkin Patch that featured ever growing vines). 

PULP is a small UI toolkit that Tinsel uses. It isn't a separate library, and there's nothing to install. It's plain Rust in `src/pulp/`, and draws itself the same way the scene does. Every key, glyph and the elf designer are shapes (circles, bars, fans of triangles) built on the CPU each frame (LYON turns curves into triangles). They go into the same vertex buffer as
the snow and the elves, and WGPU draws them with the same shader. winit supplies the window, the keys and the mouse. One table, `KNOBS` in
`src/pulp/mod.rs`, lists every setting once: its name in the settings file, how it steps, and which key it lives on.  RUST and LYON and PULP are part of the reason this runs cross platform as well as it does.

The `SESSION_*_HANDOFF.md` files are the plan, the path, the mistakes and
the confessions, in order. `YARDS_PLAN.md` and `WGPU_30_PLAN.md` cover two
big turns in the road. Test names read as sentences; `mirror_*` tests
(ignored by default) render scenes to PNG on the CPU, for looking at
without a screen.