<div align="center">

# `gamepad-tui`

_Terminal UI gamepad tester with accurate per-model controller silhouettes_

[![Built With Ratatui](https://img.shields.io/badge/Built_With_Ratatui-000?logo=ratatui&logoColor=fff)](https://ratatui.rs/)

</div>

![demo video](media/demo.avif)

## Usage

Install

```sh
cargo install --git https://github.com/Elfix1700/gamepad-tui
```

and run it with

```
ratatui-gamepad-tester
```

## Controller models

The drawing changes to match the connected controller:

- PlayStation 1, 2, 3, 4 and 5
- Xbox 360 and Xbox One / Series
- A standard gamepad for all other controllers

The app reads the controller name and USB IDs reported by `gilrs`. Each model has its own layout, labels and buttons. The screen uses Braille dots, so the outline stays sharp in a normal terminal font.

## Disclaimer

This code is 100% certified human-slop. **No artificial intelligence was used in the making of this.**

<a href="https://brainmade.org/">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://brainmade.org/white-logo.svg">
  <source media="(prefers-color-scheme: light)" srcset="https://brainmade.org/black-logo.svg">
  <img alt="brainmade" src="https://brainmade.org/white-logo.svg">
</picture>
</a>
