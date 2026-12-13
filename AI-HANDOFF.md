# Handoff: disegni dei controller in `ratatui-gamepad-tester`

Questo documento spiega tutto il lavoro fatto sul progetto, per passarlo a un'altra IA.
Leggilo prima di toccare il codice. Descrive obiettivo, stato attuale, problemi noti e cosa fare dopo.

---

## 1. Obiettivo

L'app `ratatui-gamepad-tester` (base: <https://github.com/sermuns/ratatui-gamepad-tester>, licenza GPL-3.0-or-later) mostra l'input di un gamepad in una TUI Rust.

Obiettivo del lavoro:

1. Il disegno del controller deve **cambiare in base al controller collegato**.
2. Modelli richiesti: **PS1, PS2, PS3, PS4, PS5, Xbox 360, Xbox One/Series** e un modello **standard** di fallback.
3. Ogni modello deve avere un **aspetto fedele all'originale**, non un corpo generico riadattato.
4. Il giudizio dell'utente è il criterio finale. Ha detto due volte: «i modelli sono distorti e storti, fanno schifo, non sono fedeli agli originali».

**Stato attuale: il requisito 3 NON è soddisfatto secondo l'utente.**
La rilevazione (1 e 2) funziona. I disegni (3) sono ancora troppo approssimativi.

---

## 2. Dove si trova il progetto

```
elfix/ratatui-gamepad-tester        # clone shallow del repo upstream
```

- Branch `main`, ultimo commit upstream `5a5dbbe`.
- **Nessun commit creato**: tutte le modifiche sono locali e non committate.
- `git status`:

```
 M README.md
 M src/app.rs
 M src/gamepad.rs
 M src/main.rs
?? src/controller.rs
```

- Ambiente: Linux, Rust 1.99.1, `cargo` 1.99.1.
- Dipendenze: `ratatui 0.30` (feature `crossterm`), `gilrs 0.11`, `color-eyre`, `tui-widgets 0.7` (`big-text`), `uuid 1`.
- **Nessun controller fisico collegato all'ambiente di sviluppo**: il cambio dal vivo non è mai stato provato. Senza hardware `gilrs` non emette eventi e l'app mostra `No gamepad detected.`

Comandi:

```sh
cd ~/ratatui-gamepad-tester
cargo run                 # avvio
cargo test                # 2 test
cargo clippy --workspace --all-features -- -D warnings
cargo fmt
```

Test di avvio in pseudo-terminale (senza hardware):

```sh
(sleep 0.6; printf 'q') | timeout 8 script -qec "stty rows 40 cols 120; ./target/debug/ratatui-gamepad-tester" /dev/null
```

---

## 3. Architettura dei file

| File | Ruolo |
|---|---|
| `src/main.rs` | Avvio del terminale. Contiene `mod app; mod controller; mod gamepad;`. |
| `src/app.rs` | Ciclo eventi, layout, `Model:` nella colonna dettagli, canvas. |
| `src/gamepad.rs` | Stato input (`Buttons`, `Axises`), mappatura eventi `gilrs`, tasto Konami. |
| `src/controller.rs` | **Tutto il disegno** e la rilevazione del modello. ~943 righe. |
| `README.md` | Aggiunta la sezione "Controller models". |

### 3.1 Rilevazione (`ControllerModel::detect`)

Firma: `detect(name: &str, vendor_id: Option<u16>, product_id: Option<u16>) -> ControllerModel`.

L'app passa `format!("{} {}", pad.name(), pad.os_name())` (vedi `model_for_gamepad` in `app.rs`), così funzionano sia il nome mappato sia quello del sistema operativo.

Vendor ID:

| Vendor | Product ID | Modello |
|---|---|---|
| Sony `0x054c` | `0x0ce6`, `0x0df2` | PS5 |
| Sony `0x054c` | `0x05c4`, `0x09cc`, `0x0ba0` | PS4 |
| Sony `0x054c` | `0x0268` | PS3 |
| Sony `0x054c` | `0x0cda` | PS1 (PlayStation Classic) |
| Microsoft `0x045e` | `0x028e`, `0x028f`, `0x0719` | Xbox 360 |
| Microsoft `0x045e` | qualsiasi altro | Xbox One/Series |

Se il vendor ID non basta, si cerca nel nome in minuscolo: `dualsense`, `playstation 5`, `ps5`; `dualshock 4`, `ds4`, `playstation 4`, `ps4`, e `wireless controller` con vendor Sony; `dualshock 3`, `sixaxis`, `ps3`; `dualshock 2`, `ps2`; `dualshock`, `playstation`, `ps1`, `psx`, `playstation classic`; `xbox 360`, `x-box 360`; `xbox`, `x-box`, `xinput`. Altrimenti `Standard`.

I test in `src/controller.rs` coprono questa tabella (`detects_playstation_generations`, `detects_xbox_and_standard_pads`).

### 3.2 Canvas (`app.rs`)

```rust
Canvas::default()
    .x_bounds([-31.5, 31.5])
    .y_bounds([-14., 22.])
    .marker(Marker::Braille)
    .paint(|ctx| self.gamepad.paint_to_canvas(ctx, gamepad_area))
    .render(gamepad_area, buf);
```

- Marker **Braille**: obbligatorio. Con `Marker::Octant` o con blocchi Unicode il rendering esce come glifi sconosciuti in molti font. Non tornare indietro.
- L'area del canvas viene prima forzata a un rapporto **3.5:1** (`GAMEPAD_AREA_ASPECT_RATIO`). Un carattere è circa 2 punti larghi e 4 alti, quindi un'unità canvas risulta quasi quadrata a schermo.
- Coordinate: x da -31.5 a +31.5 (63 unità), y da -14 a +22 (36 unità). Origine al centro, **y cresce verso l'alto**.
- Il corpo dei controller sta circa tra y = -13.5 (fine manici) e y = +15.5 (bordo alto).

### 3.3 Disegno (`controller.rs`)

`paint(gamepad, ctx, area)` crea un `Art` e chiama il metodo del modello.
`area` serve solo a calcolare `cell_w` e `cell_h`, usati per centrare il testo: **il testo occupa celle di terminale, non scala con il canvas**.

Helper di `Art`:

| Helper | Cosa fa |
|---|---|
| `line`, `polyline`, `closed_polyline` | Segmenti e contorni. |
| `rectangle`, `fill_rectangle`, `pill` | Rettangoli; `fill_rectangle` riempie con righe orizzontali a passo 0.3. |
| `circle`, `fill_circle` | Cerchi; il riempimento è a scanline. |
| `text`, `text_center` | Testo; `text_center` compensa la larghezza con `cell_w`. |
| `body(right_half, color)` | Prende la **metà destra** dei punti di controllo, la specchia, unisce il contorno chiuso e lo passa a una **spline Catmull-Rom** (8 campioni per segmento). |
| `shoulders(xbox)` | Solo etichette: `L1/R1`, `L2/R2` oppure `LB/RB`, `LT/RT`, a x = ±24.2, y = 15.6 e 17.4. |
| `d_pad(cx, cy, half, arm)` | Croce direzionale con disco scuro dietro; i bracci premuti diventano gialli. |
| `ps_face(cx, cy)` | Triangolo, cerchio, croce, quadrato disegnati come forme; colori originali (verde, rosso, blu, magenta). |
| `xbox_face(cx, cy)` | Quattro cerchi con lettere Y/B/A/X. |
| `stick(cx, cy, left)` | Anello + pomello che si sposta con gli assi (max 1.4 unità). |
| `ps_button`, `guide_button` | Tasto PS / tasto guida, con colore del modello. |
| `small_button(cx, cy, label, down)` | Pillola con etichetta **sotto** (y - 2.6). |
| `touchpad(cx, cy, w, h)` | Rettangolo arrotondato (spline su 8 punti). |

Funzioni libere: `spline`, `catmull_rom`, `rounded_rect`, `active`, `label_color`.
Dati: 8 costanti `PS1_BODY`, `PS2_BODY`, `PS3_BODY`, `PS4_BODY`, `PS5_BODY`, `XBOX360_BODY`, `XBOX_BODY`, `STANDARD_BODY`, ognuna con la metà destra del contorno.

### 3.4 Layout per modello (posizioni principali)

| Modello | Elementi caratteristici |
|---|---|
| PS1 | Nessuno stick. D-pad a sinistra (-16.4, 8.2), facce a destra (16.4, 7.6), SELECT/START a ±5.8, y 11.2. |
| PS2 | Come PS1 + tasto ANALOG al centro (0, 5.4) con etichetta, stick a (-8.5, 1.4) e (8.5, 1.4). |
| PS3 | Tasto PS al centro (0, 5.4), stick a ±9.0, y 1.4, SELECT/START a ±6.8. |
| PS4 | Touchpad 16.6 x 8.0 a (0, 9.2), barra blu orizzontale a y 13.2; SHARE/OPTIONS a ±11.2, y 11.5; tasto PS a (0, 1.2); stick a ±8.7, y 1.5. |
| PS5 | Touchpad 18.4 x 7.8 a (0, 9.3), due strisce blu verticali a x ±9.6; CREATE/OPTIONS a ±12.4; pillola mute a (0, 4.2); tasto PS a (0, 1.0); stick a ±9.0, y 1.2. |
| Xbox 360 | Stick sinistro in alto a (-15.0, 8.0), D-pad in basso a (-15.2, 0.3), facce a (15.6, 7.6), stick destro a (7.8, 0.6), guida verde a (0, 10.8), BACK/START a ±7.6. |
| Xbox One/Series | Come 360, guida a (0, 11.8), VIEW/MENU a ±8.2, SHARE a (0, 7.4) con etichetta. |
| Standard | Facce ABXY, D-pad a sinistra, guida "M" a (0, 5.2), stick a ±8.7. |

La spalla è **solo un'etichetta**. Prima erano disegnate come barre sopra il corpo: le linee si sovrapponevano al contorno e il risultato era illeggibile a questa risoluzione. Se le vuoi disegnare, mettile sopra il bordo alto del corpo, corte e separate, e verifica a 120x40.

---

## 4. Cosa è stato provato

1. Prima versione con `Marker::Octant` e simboli: illeggibile, glifi non supportati.
2. Passaggio a Braille: leggibile.
3. Corpo unico per tutti i modelli: l'utente ha rifiutato.
4. Otto corpi distinti, ricavati da punti di controllo scritti a mano, con proporzioni prese da immagini di riferimento (DualShock 4 e Xbox 360 scaricate e poi cancellate): ancora rifiutati.
5. Correzioni successive: altezza del corpo da ~22 a ~28 unità, manici più lunghi, touchpad più grande, pulsanti distanziati, etichette spostate fuori dai pulsanti, spline applicata all'intero contorno (prima creava un nodo al centro alto).
6. Verifiche: `cargo test` (2 test), `cargo clippy -D warnings`, `cargo build`, `git diff --check`, avvio e uscita con `q` a 80x24, 120x40, 160x50. Anteprime di tutti gli 8 modelli renderizzate con `TestBackend` 87x25 e ispezionate.

---

## 5. Perché i modelli sembrano distorti (diagnosi)

Cause tecniche, in ordine di impatto:

1. **Contorni scritti a mano, non tracciati.** I punti nelle costanti `*_BODY` sono stimati a occhio. La curva passa per quei punti, quindi ogni errore di stima diventa una gobba o uno schiacciamento.
2. **Catmull-Rom va in overshoot.** Con punti ravvicinati o angoli netti la curva supera il punto di controllo. Succede in cima al corpo e sulle punte dei manici: il bordo "sbava" e sembra storto.
3. **Fondo del corpo quasi piatto.** Gli ultimi punti sono `(x, -3)` allineati: la parte tra i due manici è un segmento dritto, mentre i controller veri hanno un arco concavo. Questo è il difetto più visibile.
4. **Manici troppo corti e troppo larghi.** Nel modello reale i manici scendono e si stringono; qui sono quasi paralleli.
5. **Spalle e grilletti mancano come volume.** Ci sono solo le etichette: il profilo in alto resta una linea, quindi il controller sembra un blob.
6. **Testo non in scala.** A terminale piccolo le etichette (SELECT, OPTIONS, CREATE) si sovrappongono al contorno e alle forme.
7. **Un solo stile per tutti.** PS1, PS2 e Standard condividono quasi lo stesso corpo: la differenza si vede solo dai pulsanti.

---

## 6. Come verificare il disegno senza controller

Il test di anteprima è stato rimosso alla fine. Per riaverlo, aggiungi in `src/controller.rs`:

```rust
#[cfg(test)]
mod preview {
    use super::*;
    use crate::gamepad::Gamepad;
    use ratatui::{
        buffer::Buffer,
        layout::Rect,
        symbols::Marker,
        widgets::{Widget, canvas::Canvas},
    };

    #[test]
    #[ignore]
    fn preview_models() {
        let models = [
            ("ps1", ControllerModel::PlayStation1),
            ("ps2", ControllerModel::PlayStation2),
            ("ps3", ControllerModel::PlayStation3),
            ("ps4", ControllerModel::PlayStation4),
            ("ps5", ControllerModel::PlayStation5),
            ("xbox360", ControllerModel::Xbox360),
            ("xbox", ControllerModel::Xbox),
            ("standard", ControllerModel::Standard),
        ];
        std::fs::create_dir_all("target/preview").unwrap();
        for (name, model) in models {
            let mut pad = Gamepad::default();
            pad.model = model;
            let area = Rect::new(0, 0, 87, 25);
            let mut buf = Buffer::empty(area);
            Canvas::default()
                .x_bounds([-31.5, 31.5])
                .y_bounds([-14., 22.])
                .marker(Marker::Braille)
                .paint(|ctx| pad.paint_to_canvas(ctx, area))
                .render(area, &mut buf);
            let mut text = String::new();
            for y in 0..area.height {
                for x in 0..area.width {
                    text.push_str(buf[(x, y)].symbol());
                }
                text.push('\n');
            }
            std::fs::write(format!("target/preview/{name}.txt"), text).unwrap();
        }
    }
}
```

Poi:

```sh
cargo test preview_models -- --ignored --nocapture
# leggi target/preview/<modello>.txt
```

L'anteprima a 87x25 corrisponde all'area utile di un terminale 120x40. Controlla anche a 60x20 e 110x35: il disegno deve restare leggibile.

---

## 7. Cosa fare dopo (proposta concreta)

1. **Prima il righello, poi il codice.** Scarica una vista frontale di ogni controller (Wikimedia Commons ha i disegni vettoriali di DualShock 3/4, DualSense, Xbox 360 e Xbox One). Misura in percentuale: larghezza totale, altezza totale, larghezza del corpo centrale, punto di inizio e fine dei manici, posizione di stick, D-pad, facce, spalle.
2. **Sostituisci la stima con una traccia.** Estrai il contorno con un tool (Inkscape: *Path > Trace Bitmap*, oppure un piccolo script Python con Pillow), normalizza le coordinate in x ∈ [-1, 1] e y ∈ [-1, 1], poi mappa su 63 x 36 unità. Salva i punti come lista, non a mano.
3. **Non usare Catmull-Rom sui vertici tracciati.** Un contorno tracciato ha già abbastanza punti: disegnalo come polilinea, oppure usa una spline a tensione (es. centripeta) che non va in overshoot. In alternativa riduci i punti con Douglas-Peucker e poi arrotonda solo gli angoli.
4. **Definisci i punti di riferimento una volta sola.** Un `struct Landmarks` per modello (`center`, `body_top`, `body_bottom`, `grip_tip`, `pad_left`, `pad_right`, `stick_left`, `stick_right`...) e disponi i pezzi in percentuale di quei punti. Così correggere il corpo sposta anche i pulsanti e non si creano sovrapposizioni.
5. **Disegna le spalle come volumi separati.** Due archi sopra il corpo, con i grilletti dietro, senza toccare il contorno. Se a 60x20 diventano rumore, mostra solo le etichette a quella dimensione.
6. **Controlla la simmetria con un test.** Specchia i punti del contorno, confronta i due lati e verifica che la distanza massima sia < 0.05 unità. Un test così blocca le asimmetrie introdotte a mano.
7. **Verifica a occhio ogni volta.** Renderizza, guarda l'immagine, confronta con la foto. Il build che passa non dice niente sulla fedeltà.

Vincoli da rispettare:

- Non cambiare `Marker::Braille`.
- Non togliere il fallback `Standard`.
- Non rompere i due test di rilevazione.
- Non committare senza richiesta.
- Mantieni l'aspetto 3.5:1 dell'area; se lo cambi, cambia anche i bounds del canvas o le unità non saranno più quadrate.

---

## 8. Riepilogo per chi continua

- Rilevazione: fatta e testata.
- Layout per modello: fatto, ma con coordinate stimate a mano.
- Fedeltà al controller reale: **insufficiente**. È il punto aperto.
- Cambio dal vivo con hardware: mai provato (nessun controller nell'ambiente).
- File di progetto: `src/controller.rs` (disegno), `src/app.rs` (canvas e layout), `src/gamepad.rs` (input).
- Modifiche non committate: sì.
