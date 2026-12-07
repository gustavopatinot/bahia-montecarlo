# ⚓ Bahía Montecarlo: Crónicas de la Brújula de Azar (Anno 1748)

Aventura libre de exploración náutica de época (*Siglo XVIII*) y estrategia acogedora construida íntegramente en **Rust puro** (`0` dependencias externas pesadas), optimizada para **Steam** y **Steam Deck** en hardware modesto.

## Los 3 Pilares Jugables Implementados en Rust

1. **La Tartana *«La Fortuna»* y la Niebla de Montecarlo** (`src/barco.rs`, `src/archipielago.rs`):
   - Navegación a vela latina por un archipiélago mediterráneo de 1748 cubierto por bruma color pergamino.
   - Lanzamiento de **Boyas y Gaviotas de Acuarela** (5, 18 o 40 muestras): muestreo real de Montecarlo que tiñe ultramar, turquesa, verde salvia, terracota u oro viejo y estima el área y la silueta exacta de las 7 islas ocultas.
2. **Los 5 Amuletos de la Suerte sobre el Tapete de Fieltro** (`src/amuletos.rs`):
   - **Dado de Roble Viejo**: *Middle-Square* de John von Neumann (1949), con detección real de sus pintorescos bucles cortos.
   - **Ruleta de Latón del Puerto**: *RANDU* ($X_{n+1} = 65539 X_n \bmod 2^{31}$), cuyas ternas caen en los 15 hiperplanos de Marsaglia.
   - **Caja de Música Dorada**: *Mersenne Twister MT19937* completo (624 cilindros), vulnerable al oído destemplador (*untempering*) del **Maestro Horacio** en el Faro.
   - **Frasco de Luciérnagas del Estrecho**: Colector de entropía física (movimiento del cursor, brisa marina y *jitter* temporal en nanosegundos) mezclado con permutación criptográfica **ChaCha20** para limpiar malas rachas y cegar clones deterministas.
   - **El Prisma del Sol**: Simulación cuántica de divisor de haz fotónico birrefringente alimentado por entropía física del sistema.
3. **Encuentros de Época y *El Monóculo de Latón*** (`src/encuentros.rs`):
   - 7 islas con siluetas armónicas de Fourier, puertos, pecios sumergidos de doblones y 6 minijuegos táctiles donde cada tipo de azar brilla sin una sola palabra de jerga técnica.
   - **El Monóculo de Latón** (100 % opcional): lente estilo Leonardo da Vinci en tinta sepia que revela anillos de von Neumann, los 15 planos de Marsaglia y las notas históricas reales.

## Ejecución y Empaquetado Steam (macOS Apple Silicon/Intel y Linux)

- **macOS (`aarch64-apple-darwin` / `x86_64-apple-darwin`)**: Enlaza nativamente con `Cocoa` y `CoreGraphics` del sistema (vía `build.rs` + `src/macos_window.m`). **No requiere X11, XQuartz ni Homebrew**.
- **Linux / Steam Deck**: Enlaza con `libX11` (`sudo apt-get install libx11-dev`).

```bash
# 1. Ejecutar batería de pruebas matemáticas y de juego
cargo test

# 2. Compilar binarios nativos ultraligeros (LTO + strip)
cargo build --release

# 3. Ventana nativa de escritorio (Cocoa en macOS / X11 en Linux) o benchmark en consola
#    Controles: Clic izq = Navegar | Clic der (o Ctrl+Clic en Mac) = Lanzar boyas
#    1..4 = Amuletos | F = Luciérnagas | Espacio = Lanzar en tapete | E = Atracar | M = Monóculo
./target/release/bahia_desktop
./target/release/bahia_desktop --bench

# 4. Servidor autoritativo en Rust + Mesa interactiva de Acuarela, Madera y Latón (con audio acústico)
./target/release/bahia_server 8080

# 5. Generar depot para SteamPipe (.app en macOS / binario en Linux y Steam Deck)
bash scripts/package_steam_depot.sh
```
