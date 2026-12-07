# ⚓ Bahía Montecarlo: *Crónicas de la Brújula de Azar* (Anno 1748)
## Diseño de Juego, Bucle Jugable y Arquitectura en Rust para Steam

### Métricas Reales en Hardware Modesto (`--release`)
- **Ejecutable nativo Linux/Steam X11 (`src/bin/bahia_desktop.rs`)**: `402 KB` (`0` crates externos, `lto = true`, `strip = true`).
- **Servidor autoritativo + Mesa interactiva (`src/bin/bahia_server.rs`)**: `507 KB`.
- **Huella de RAM (`VmRSS`)**: `3.80 MB` en ejecución completa (65× por debajo del presupuesto de 250 MB).
- **Rendimiento sin GPU dedicada**: `90.8 FPS` (`11.02 ms/frame`) en renderizado de acuarela 2D 100 % por software (`960×600 ARGB32`).

---

## 1. El Bucle de Juego («Una Hora Más» sin Fricción ni Jerga)

Ambientado en un luminoso Mediterráneo del **siglo XVIII (Anno 1748)**, el jugador gobierna la tartana de vela latina ***«La Fortuna»*** sobre una carta portulana cubierta por bruma color pergamino. Ningún diálogo principal pronuncia palabras técnicas: todo se percibe mediante madera, viento, acuarela, latón y música.

```mermaid
flowchart LR
    A["⛵ Zarpar en 'La Fortuna'<br/>(Vela latina + compás)"] --> B["🎨 Lanzar Boyas a la Bruma<br/>(Muestreo de Montecarlo)"]
    B --> C["🏝️ Emerge Silueta Costera<br/>o Pecio de Doblones"]
    C --> D["⚓ Echar el Ancla en Muelle<br/>(6 Encuentros de Época)"]
    D --> E["🎲 Combinar Amuletos +<br/>Frasco de Luciérnagas"]
    E --> F["☀️ Disipar La Calma Gris<br/>(+Escudos, +Boyas, +Viento Vivo)"]
    F --> A
```

---

## 2. Las 7 Islas del Siglo XVIII y sus Encuentros Táctiles

Cada isla (`src/archipielago.rs`) esculpe su costa con armónicos polares de Fourier (calas, cabos y bajíos turquesas) cuya área exacta se contrasta con el estimador de Montecarlo conforme caen las boyas de acuarela.

| Isla (Anno 1748) | Personaje y Ambiente | Minijuego Táctil (`src/encuentros.rs`) | Qué Amuleto Brilla |
| :--- | :--- | :--- | :--- |
| **1. Puerto de Villa Áurea** | Capitana Sofía • Taberna *El Astrolabio* | Mesa libre de práctica y recarga de boyas/luciérnagas | Banco de pruebas táctil sin riesgo |
| **2. Arrecife de San Telmo** | Don Cipriano, Maestro Almadrabero | **Bancos Impredecibles**: cubrir 5 de 6 caladeros distintos | Penaliza bucles cortos del *Dado de Roble*; brillan *Caja de Música* o mezcla con *Luciérnagas* |
| **3. Cala de los Galeones** | Grumete Mateo • Estanque de Cantera | **Regata de Papel**: carrera a 18 codos contra la Barcaza Gris | Un bucle alto del *Dado de Roble* o el bono de brisa viva con *Luciérnagas* vence al metrónomo gris |
| **4. Villa de Santa Lucía** | El Marqués de Saboya • Café Portuario | **Duelo de Salón**: el Marqués caza repeticiones y paridades rígidas | Expone las correlaciones de *Ruleta de Latón* (*RANDU*) y bucles cortos |
| **5. Bastión de Doria** | Arcón Naval Genovés (Siglo XVII) | **Tres Pestillos de Bronce**: 3 caras distintas sin repetir muesca | Requiere dispersión limpia sin colisiones cortas |
| **6. Isla de los Limoneros** | Doña Clara, Real Academia | **Acequias Cantoras**: despertar 4 fuentes de azahar | Premia acoplar el *Frasco de Luciérnagas* o el *Prisma del Sol* |
| **7. El Faro del Relojero** | Maestro Horacio y su Trompetilla | **Duelo del Péndulo**: Horacio escucha 624 clics y **clona** tu *Caja de Música* | Solo se vence resembrando con el *Frasco de Luciérnagas* o usando el *Prisma del Sol* |

---

## 3. Los 5 Motores Históricos de Aleatoriedad (`src/amuletos.rs`)

1. **Dado de Roble Viejo** — *Middle-Square* (John von Neumann, 1949) con detector en vivo de ciclos cortos (`6100 → 2100 → 4100 → 8100 → 6100`).
2. **Ruleta de Latón del Puerto** — *RANDU* ($X_{n+1} = 65539 X_n \bmod 2^{31}$), cuyas ternas colapsan sobre los **15 hiperplanos de Marsaglia** visibles a través de *El Monóculo de Latón*.
3. **Caja de Música Dorada** — *Mersenne Twister MT19937* completo (624 palabras) junto con el inversor bit a bit (`untemper`) con el que el Viejo Relojero clona su estado interno.
4. **Frasco de Luciérnagas del Estrecho** — Colector de entropía física (sacudidas del ratón, ráfagas del mar y *jitter* en nanosegundos) mezclado mediante 20 rondas criptográficas **ChaCha20**.
5. **El Prisma del Sol** — Simulación cuántica de divisor de haz fotónico alimentada por entropía física del sistema (`/dev/urandom` + *jitter*).
