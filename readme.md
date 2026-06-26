# DVD Screen Saver – Missile Edition

> Fork of [dvd-screensaver](https://github.com/lemonyte/dvd-screensaver) by Lemonyte, with an animated missile, an explosion on impact, and a fade-in respawn.

Bouncing DVD logo screen saver for Windows in Rust 🦀

![missiledemo](https://github.com/VALLL67/dvd-screensaver-missile/blob/main/example.gif)

## Installation

1. Download the `dvd-screensaver-missile.scr` file from the [latest release](https://github.com/valll67/dvd-screensaver-missile/releases/latest)
2. Right-click the file and select "Install"
3. In the screen saver settings menu select "dvd-screensaver-missile"

You can also clone the repository and build the project for your platform with `cargo build --release`.

## Features

- Bouncing DVD logo
- It could hit the corner if you look at it long enough
- A missile that launches from the farthest corner of the screen and homes in on the logo
- Animated launch flames trailing behind the missile
- An explosion on impact that destroys the logo
- The logo fades back in when it respawns

## Planned features

- Configurable logo image
- Retro screen effects

## Where is the Python version?

See the [v1 release](https://github.com/lemonyte/dvd-screensaver/releases/tag/v1.0.1) for the Python version and 32-bit Windows support.

## License

[MIT License](license.txt)

This project retains the original MIT License and copyright notice. All modifications are released under the same license.

## Credits

This project is a fork of [dvd-screensaver](https://github.com/lemonyte/dvd-screensaver)
by [Lemonyte](https://github.com/lemonyte), licensed under the MIT License.

Modifications: an animated missile that launches from the farthest corner and
destroys the DVD logo, an explosion effect on impact, and a fade-in when the
logo respawns.
