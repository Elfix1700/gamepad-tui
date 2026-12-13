<div align="center">

# `gamepad-tui`

_Terminal UI gamepad tester with accurate per-model controller silhouettes_

[![Built With Ratatui](https://img.shields.io/badge/Built_With_Ratatui-000?logo=ratatui&logoColor=fff)](https://ratatui.rs/)

</div>

![demo video](media/demo.avif)

## Usage

Install from source:

```sh
cargo install --git https://github.com/Elfix1700/gamepad-tui
```

Then launch:

```sh
gamepad-tui
```

## Supported controllers

The on-screen drawing changes to match the hardware you plug in. Each model has its own traced silhouette, button layout and labels instead of a generic shared body:

- PlayStation 1, PlayStation 2 (DualShock 2), PlayStation 3 (DualShock 3)
- PlayStation 4 (DualShock 4)
- PlayStation 5 (DualSense)
- Xbox 360
- Xbox One / Xbox Series
- Standard fallback for any other gamepad

The app reads the controller name and USB vendor/product IDs through `gilrs`, then selects the matching layout. Every control is drawn with Braille markers so the outline stays crisp in a regular terminal font.

## Controls

- `q` — quit
- `d` — toggle the debug input view
- `f` — toggle force feedback

## License

GPL-3.0-or-later
