# MeltFit Einpresshülsen (M3–M5)

Im Plugin-Dialog ist ein gemeinsames Auswahlfeld aktiv: Klicke zuerst den **Körper** und danach direkt den **Bohrpunkt auf der gewünschten Fläche**. Ein Umschalten zwischen Auswahlfeldern ist nicht nötig. Das Plugin erstellt die Bohrung am angeklickten Punkt mit SolidCrafts Hole-Befehl, einschließlich optionaler 90°-Einführfase.

## Aktive Standardwerte im Paket

- **Material:** PLA (215–230 °C Lötkolben-Richtwert)
- **Düse:** 0.4 mm
- **Manuelle Korrektur:** +0.00 mm
- **Bohrungsart:** Sackloch (+1.0 mm Schmelztasche)
- **Einführfase (45°):** 0.40 mm

| Hülse | Außen-Ø Hülse | CAD-Bohrungs-Ø | Tiefe | Min. Dom-Ø |
| :--- | ---: | ---: | ---: | ---: |
| M3 × 4,0 Kurz | 4.6 mm | 4.20 mm | 5.0 mm | 7.4 mm |
| M3 × 5,7 Standard | 4.6 mm | 4.20 mm | 6.7 mm | 7.4 mm |
| M4 × 4,0 Kurz | 6.3 mm | 5.80 mm | 5.0 mm | 9.8 mm |
| M4 × 8,1 Standard | 6.3 mm | 5.80 mm | 9.1 mm | 10.0 mm |
| M5 × 5,8 Kurz | 7.1 mm | 6.60 mm | 6.8 mm | 11.4 mm |
| M5 × 9,5 Standard | 7.1 mm | 6.60 mm | 10.5 mm | 11.6 mm |

## Installierbares Plugin bauen (Option A: Lokal mit Rust)

1. Rust & `cargo-component` installieren:
   ```bash
   rustup target add wasm32-unknown-unknown
   cargo install cargo-component
   ```
2. `wit/plugin.wit` und die Befehlsnamen in `src/lib.rs` müssen zur SolidCraft-Plugin-API passen.
3. Kompilieren und **flaches** Installations-ZIP erstellen (ohne Unterordner!):
   ```bash
   cargo component build --release --target wasm32-unknown-unknown
   cp target/wasm32-unknown-unknown/release/meltfit_inserts.wasm plugin.wasm
   zip -j meltfit-inserts.zip plugin.json plugin.wasm
   ```

## In SolidCraft installieren

1. Öffne **SolidCraft Desktop v0.68.0**.
2. Gehe zu **Preferences → Plugins → Install plugin...**.
3. Wähle das **fertig gebaute** `meltfit-inserts.zip` (enthält `plugin.json` + `plugin.wasm` direkt im Root) aus und bestätige die Berechtigungen.
4. Starte den Befehl über das Menü **Plugins**.
