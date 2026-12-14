<div align="center">

# `gamepad-tui`

_Tester di gamepad per terminale con disegni fedeli di ogni modello._

</div>

![Screenshot PS5 nel terminale](media/ps5-terminal.png)

## Cos'è

`gamepad-tui` è un'applicazione TUI che mostra il controller collegato al computer
disegnandone la sagoma reale, invece di usare un'icona generica uguale per tutti.
Quando premi un tasto o sposti una levetta, il corrispondente controllo si illumina
a schermo.

L'app legge nome e ID USB del gamepad tramite `gilrs`, sceglie il modello tra
PlayStation, Xbox o uno standard di fallback, e renderizza tutto con i marcatori
Braille per contorni nitidi in un normale terminale.

## Controller supportati

- PlayStation 1, 2 (DualShock 2), 3 (DualShock 3)
- PlayStation 4 (DualShock 4)
- PlayStation 5 (DualSense)
- Xbox 360
- Xbox One / Xbox Series
- Standard (fallback per ogni altro gamepad)

## Installazione

```sh
cargo install --git https://github.com/Elfix1700/gamepad-tui
```

## Utilizzo

```sh
gamepad-tui
```

Tasti:

- `q` — esci
- `m` / `M` — passa al modello successivo / precedente
- `r` — torna al modello rilevato automaticamente
- `d` — attiva/disattiva la vista debug degli input
- `f` — attiva/disattiva force feedback

Se il controller non viene riconosciuto, o è un pad PlayStation-style non
ufficiale, puoi scegliere il modello con `m`/`M`: la scelta viene salvata per
quel controller (identificato dal suo UUID) in
`$XDG_CONFIG_HOME/gamepad-tui/models.conf` (di solito
`~/.config/gamepad-tui/models.conf`) e riapplicata al prossimo avvio.

## Licenza

GPL-3.0-or-later
