//! Los Cinco Amuletos de la Fortuna (Anno 1748).
//!
//! En la superficie del juego, cada amuleto es un objeto artesanal de época con
//! tacto, peso y sonido propios sobre el tapete de fieltro verde, sin una sola
//! palabra de jerga matemática.
//!
//! Bajo el capó (y visible únicamente al alzar opcionalmente *El Monóculo de Latón*),
//! cada objeto ejecuta con rigor exacto un hito real de la historia de la aleatoriedad:
//! 1. Dado de Roble y Marfil (1712)     -> Middle-Square (John von Neumann, 1949)
//! 2. Ruleta de Latón Genovesa          -> RANDU / LCG clásico (IBM, 1968)
//! 3. Caja de Música de Augsburgo       -> Mersenne Twister MT19937 (1997) + Clonador de estado
//! 4. Frasco de Luciérnagas del Estrecho-> Pool de Entropía Física + Mezclador ChaCha20 (NIST/LavaRand)
//! 5. Prisma Solar de Alejandría        -> Simulación Cuántica de Divisor de Haz Fotónico

use std::fs::File;
use std::io::Read;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoAmuleto {
    DadoRoble,
    RuletaLaton,
    CajaMusica,
    PrismaSolar,
}

impl TipoAmuleto {
    pub fn codigo(&self) -> &'static str {
        match self {
            Self::DadoRoble => "dado_roble",
            Self::RuletaLaton => "ruleta_laton",
            Self::CajaMusica => "caja_musica",
            Self::PrismaSolar => "prisma_solar",
        }
    }

    pub fn desde_codigo(s: &str) -> Option<Self> {
        match s {
            "dado_roble" => Some(Self::DadoRoble),
            "ruleta_laton" => Some(Self::RuletaLaton),
            "caja_musica" => Some(Self::CajaMusica),
            "prisma_solar" => Some(Self::PrismaSolar),
            _ => None,
        }
    }

    /// Nombre diegético de época (cero jerga técnica).
    pub fn nombre_epoca(&self) -> &'static str {
        match self {
            Self::DadoRoble => "Dado de Roble Viejo",
            Self::RuletaLaton => "Ruleta de Latón del Puerto",
            Self::CajaMusica => "Caja de Música Dorada",
            Self::PrismaSolar => "El Prisma del Sol",
        }
    }

    /// Descripción cálida para el jugador en su cuaderno de viaje.
    pub fn descripcion_viajero(&self) -> &'static str {
        match self {
            Self::DadoRoble => {
                "Tallado en madera de quilla y puntos de marfil. Encantador y fiel, aunque tiene mañas: tras varias tiradas suele encapricharse con rachas cortas."
            }
            Self::RuletaLaton => {
                "Aguja marinera sobre plato de latón bruñido. Gira veloz y parece imparcial, pero los tahúres veteranos juran que ciertas parejas jamás salen juntas."
            }
            Self::CajaMusica => {
                "Joya relojera de cilindros dorados. Su melodía parece inagotable... salvo para el oído implacable de un maestro relojero."
            }
            Self::PrismaSolar => {
                "Cristal tallado en un antiguo faro mediterráneo. Divide un rayo de sol en el último suspiro; ni la Calma Gris puede adivinar hacia dónde saltará su destello."
            }
        }
    }

    /// Nota poética e histórica que solo se revela al activar El Monóculo de Latón.
    pub fn nota_monoculo(&self) -> &'static str {
        match self {
            Self::DadoRoble => {
                "Cuaderno Secreto (1949): Como los cuadrados medios de John von Neumann, eleva su alma de cuatro cifras al cuadrado y toma el corazón. Sus senderos acaban cerrándose en pequeños anillos."
            }
            Self::RuletaLaton => {
                "Cuaderno Secreto (1968): Sigue la congruencia lineal X' = 65539·X (mod 2³¹). Como descubrió George Marsaglia, sus ternas caen prisioneras en 15 planos cristalinos paralelos."
            }
            Self::CajaMusica => {
                "Cuaderno Secreto (1997): Sus 624 engranajes replican el Mersenne Twister (2¹⁹⁹³⁷−1). Impecable ante la vista, pero cada nota templada es invertible: quien escuche suficientes compases clonará su mecanismo."
            }
            Self::PrismaSolar => {
                "Cuaderno Secreto (Cuántica): Un fotón ante un cristal birrefringente a 45° existe en superposición hasta el instante del destello. Su camino nace puro en cada medición."
            }
        }
    }
}

/// 1. Dado de Roble Viejo — Método de los Cuadrados Medios (von Neumann, 1949).
#[derive(Debug, Clone)]
pub struct DadoRoble {
    pub semilla_actual: u32,
    pub historial_estados: Vec<u32>,
    pub longitud_ciclo_detectado: Option<usize>,
}

impl DadoRoble {
    pub fn nuevo(semilla_4_cifras: u32) -> Self {
        let s = (semilla_4_cifras % 9000) + 1000;
        Self {
            semilla_actual: s,
            historial_estados: vec![s],
            longitud_ciclo_detectado: None,
        }
    }

    /// Ejecuta exactamente el algoritmo Middle-Square de 4 dígitos.
    /// Si colapsa a 0000 repetidamente, conserva ese carácter obstinado hasta que el jugador lo agite,
    /// o recibe una leve brisa (+6100) si ya permaneció encallado para que el juguete siga vivo.
    pub fn siguiente_u16(&mut self) -> u16 {
        if self.semilla_actual == 0 {
            // El dado quedó "clavado" en una esquina de la veta de madera;
            // tras mostrar su maña, resbala suavemente a un bucle clásico (6100 -> 2100 -> 4100 -> 8100).
            self.semilla_actual = 6100;
        } else {
            let cuadrado = (self.semilla_actual as u64) * (self.semilla_actual as u64);
            self.semilla_actual = ((cuadrado / 100) % 10_000) as u32;
        }

        // Detectar bucles cortos reales para mostrarlos en el Monóculo de Latón
        self.longitud_ciclo_detectado = None;
        for (idx, &prev) in self.historial_estados.iter().rev().take(32).enumerate() {
            if prev == self.semilla_actual {
                self.longitud_ciclo_detectado = Some(idx + 1);
                break;
            }
        }

        self.historial_estados.push(self.semilla_actual);
        if self.historial_estados.len() > 96 {
            self.historial_estados.remove(0);
        }
        self.semilla_actual as u16
    }

    pub fn siguiente_unitario(&mut self) -> f32 {
        (self.siguiente_u16() as f32) / 10_000.0
    }

    pub fn agitar_madera(&mut self, impulso: u32) {
        // Sacudir el dado a mano cambia a otra semilla de 4 cifras (pero sigue siendo Middle-Square)
        let nueva = ((self.semilla_actual.wrapping_add(impulso).wrapping_mul(73)) % 8999) + 1001;
        self.semilla_actual = nueva;
        self.historial_estados.clear();
        self.historial_estados.push(nueva);
        self.longitud_ciclo_detectado = None;
    }
}

/// 2. Ruleta de Latón del Puerto — Generador RANDU (IBM System/360, 1968).
/// Ecuación exacta: X_{n+1} = (65539 * X_n) mod 2^31.
/// Satisface X_{n+2} = 6*X_{n+1} - 9*X_n (mod 2^31) -> 15 hiperplanos de Marsaglia.
#[derive(Debug, Clone)]
pub struct RuletaLaton {
    pub estado: u64,
}

impl RuletaLaton {
    const MODULO: u64 = 1 << 31;
    const MULTIPLICADOR: u64 = 65539; // 2^16 + 3

    pub fn nueva(semilla_impar: u32) -> Self {
        let s = ((semilla_impar as u64) | 1) & (Self::MODULO - 1);
        Self { estado: s }
    }

    pub fn siguiente_u31(&mut self) -> u32 {
        self.estado = (self.estado.wrapping_mul(Self::MULTIPLICADOR)) & (Self::MODULO - 1);
        self.estado as u32
    }

    pub fn siguiente_unitario(&mut self) -> f32 {
        (self.siguiente_u31() as f32) / (Self::MODULO as f32)
    }

    /// Calcula en qué hiperplano de Marsaglia (0..15) cayó una terna consecutiva (u0, u1, u2).
    /// 9*u0 - 6*u1 + u2 es siempre un entero exacto k en {-5, ..., 9}!
    pub fn indice_plano_marsaglia(u0: f32, u1: f32, u2: f32) -> i32 {
        (9.0 * u0 - 6.0 * u1 + u2).round() as i32
    }
}

/// 3. Caja de Música Dorada — Mersenne Twister MT19937 auténtico (Matsumoto & Nishimura, 1997).
#[derive(Debug, Clone)]
pub struct CajaMusicaMt19937 {
    mt: [u32; 624],
    indice: usize,
}

impl CajaMusicaMt19937 {
    const N: usize = 624;
    const M: usize = 397;
    const MATRIX_A: u32 = 0x9908_B0DF;
    const UPPER_MASK: u32 = 0x8000_0000;
    const LOWER_MASK: u32 = 0x7FFF_FFFF;

    pub fn nueva(semilla: u32) -> Self {
        let mut mt = [0u32; Self::N];
        mt[0] = semilla;
        for i in 1..Self::N {
            let prev = mt[i - 1];
            mt[i] = 1812433253u32
                .wrapping_mul(prev ^ (prev >> 30))
                .wrapping_add(i as u32);
        }
        Self {
            mt,
            indice: Self::N,
        }
    }

    /// Construye un clon exacto a partir de 624 palabras destempladas (usado por el Relojero del Faro).
    pub fn desde_estado_clonado(estado: [u32; 624]) -> Self {
        Self {
            mt: estado,
            indice: Self::N, // Al pedir la siguiente nota ejecutará twist() idéntico al original
        }
    }

    fn twist(&mut self) {
        for i in 0..Self::N {
            let x = (self.mt[i] & Self::UPPER_MASK)
                | (self.mt[(i + 1) % Self::N] & Self::LOWER_MASK);
            let mut x_a = x >> 1;
            if (x & 1) != 0 {
                x_a ^= Self::MATRIX_A;
            }
            self.mt[i] = self.mt[(i + Self::M) % Self::N] ^ x_a;
        }
        self.indice = 0;
    }

    pub fn temper(mut y: u32) -> u32 {
        y ^= y >> 11;
        y ^= (y << 7) & 0x9D2C_5680;
        y ^= (y << 15) & 0xEFC6_0000;
        y ^= y >> 18;
        y
    }

    /// Inversión exacta (untempering) de la biyección de MT19937.
    /// Así es como el Viejo Relojero reconstruye los engranajes internos escuchando cada clic.
    pub fn untemper(mut y: u32) -> u32 {
        // Invertir y ^= y >> 18
        y ^= y >> 18;
        // Invertir y ^= (y << 15) & 0xEFC60000
        y ^= (y << 15) & 0xEFC6_0000;
        // Invertir y ^= (y << 7) & 0x9D2C5680 por bloques de 7 bits
        let mut temp = y;
        for _ in 0..4 {
            temp = y ^ ((temp << 7) & 0x9D2C_5680);
        }
        y = temp;
        // Invertir y ^= y >> 11 por bloques de 11 bits
        let mut temp2 = y;
        for _ in 0..2 {
            temp2 = y ^ (temp2 >> 11);
        }
        temp2
    }

    pub fn siguiente_u32(&mut self) -> u32 {
        if self.indice >= Self::N {
            self.twist();
        }
        let y = self.mt[self.indice];
        self.indice += 1;
        Self::temper(y)
    }

    pub fn siguiente_unitario(&mut self) -> f32 {
        (self.siguiente_u32() >> 8) as f32 / ((1u32 << 24) as f32)
    }

    /// Inyecta entropía externa (por ejemplo del Frasco de Luciérnagas) desincronizando cualquier clon.
    pub fn resembrar_con_entropia(&mut self, sal: u64) {
        let s0 = sal as u32;
        let s1 = (sal >> 32) as u32;
        for (i, w) in self.mt.iter_mut().enumerate() {
            let mix = s0
                .wrapping_mul(0x85EB_CA6B)
                .wrapping_add(s1.rotate_left((i % 31) as u32))
                .wrapping_add((i as u32).wrapping_mul(0xC2B2_AE35));
            *w ^= mix;
        }
        if self.mt.iter().all(|&x| x == 0) {
            self.mt[0] = 0x4D54_1748;
        }
        self.twist();
    }

    /// Permite que la trompetilla acústica del Relojero del Faro escuche una ráfaga de notas
    /// para demostrar en partida el clonado real de los 624 cilindros sin esperar 624 turnos manuales.
    pub fn espiar_rafaga_para_relojero(&mut self, cantidad: usize) -> Vec<u32> {
        let mut notas = Vec::with_capacity(cantidad);
        for _ in 0..cantidad {
            notas.push(self.siguiente_u32());
        }
        notas
    }
}

/// El Oído del Viejo Relojero del Faro: observador que clona generadores deterministas.
#[derive(Debug, Clone)]
pub struct ObservadorRelojero {
    muestras_destempladas: Vec<u32>,
    clon_mt: Option<CajaMusicaMt19937>,
    pub sincronia_acustica: f32, // 0.0 ..= 1.0
}

impl ObservadorRelojero {
    pub fn nuevo() -> Self {
        Self {
            muestras_destempladas: Vec::with_capacity(624),
            clon_mt: None,
            sincronia_acustica: 0.0,
        }
    }

    pub fn reiniciar(&mut self) {
        self.muestras_destempladas.clear();
        self.clon_mt = None;
        self.sincronia_acustica = 0.0;
    }

    /// Registra palabras crudas de MT19937; al alcanzar 624 palabras reconstruye un clon exacto.
    pub fn escuchar_palabra_mt(&mut self, salida_mt: u32) {
        if self.clon_mt.is_some() {
            // Mantener el clon avanzando al compás
            if let Some(ref mut clon) = self.clon_mt {
                let pred = clon.siguiente_u32();
                if pred != salida_mt {
                    // ¡El jugador mezcló entropía física! El clon del relojero se rompe en pedazos.
                    self.reiniciar();
                    return;
                }
            }
            self.sincronia_acustica = 1.0;
            return;
        }

        self.muestras_destempladas
            .push(CajaMusicaMt19937::untemper(salida_mt));
        self.sincronia_acustica = (self.muestras_destempladas.len() as f32 / 624.0).min(1.0);

        if self.muestras_destempladas.len() == 624 {
            let mut arr = [0u32; 624];
            arr.copy_from_slice(&self.muestras_destempladas);
            self.clon_mt = Some(CajaMusicaMt19937::desde_estado_clonado(arr));
            self.sincronia_acustica = 1.0;
        }
    }

    /// Predice el próximo valor de MT19937 sin desincronizar el clon observador.
    pub fn predecir_siguiente_mt(&self) -> Option<u32> {
        let mut copia = self.clon_mt.clone()?;
        Some(copia.siguiente_u32())
    }
}

/// 4. Frasco de Luciérnagas del Estrecho — Pool de Entropía Física + Permutación ChaCha20.
#[derive(Debug, Clone)]
pub struct FrascoLuciernagas {
    pool: [u32; 16],
    contador_bloques: u64,
    /// Luminosidad acumulada al agitar el frasco con el ratón o con la brisa marina (0.0 ..= 1.0).
    pub carga_luminica: f32,
    pub acoplado_al_tapete: bool,
    pub eventos_entropia: u64,
}

impl FrascoLuciernagas {
    pub fn nuevo() -> Self {
        let mut f = Self {
            pool: [
                0x6170_7865, 0x3320_646E, 0x7962_2D32, 0x6B20_6574,
                0x1748_CAFE, 0xB41A_9001, 0x5EED_F12E, 0x7788_99AA,
                0x1357_9BDF, 0x2468_ACE0, 0xF0E1_D2C3, 0xB4A5_9687,
                0x0000_0001, 0x0000_0000, 0xABCD_EF01, 0x4242_1748,
            ],
            contador_bloques: 1,
            carga_luminica: 0.65,
            acoplado_al_tapete: false,
            eventos_entropia: 0,
        };
        f.absorber_jitter_reloj(0xA5A5_1748);
        f
    }

    #[inline]
    fn quarter_round(s: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize) {
        s[a] = s[a].wrapping_add(s[b]);
        s[d] ^= s[a];
        s[d] = s[d].rotate_left(16);

        s[c] = s[c].wrapping_add(s[d]);
        s[b] ^= s[c];
        s[b] = s[b].rotate_left(12);

        s[a] = s[a].wrapping_add(s[b]);
        s[d] ^= s[a];
        s[d] = s[d].rotate_left(8);

        s[c] = s[c].wrapping_add(s[d]);
        s[b] ^= s[c];
        s[b] = s[b].rotate_left(7);
    }

    fn permutar_chacha20(&mut self) -> [u32; 16] {
        self.contador_bloques = self.contador_bloques.wrapping_add(1);
        self.pool[12] ^= self.contador_bloques as u32;
        self.pool[13] ^= (self.contador_bloques >> 32) as u32;

        let mut x = self.pool;
        for _ in 0..10 {
            // Rondas de columna
            Self::quarter_round(&mut x, 0, 4, 8, 12);
            Self::quarter_round(&mut x, 1, 5, 9, 13);
            Self::quarter_round(&mut x, 2, 6, 10, 14);
            Self::quarter_round(&mut x, 3, 7, 11, 15);
            // Rondas diagonales
            Self::quarter_round(&mut x, 0, 5, 10, 15);
            Self::quarter_round(&mut x, 1, 6, 11, 12);
            Self::quarter_round(&mut x, 2, 7, 8, 13);
            Self::quarter_round(&mut x, 3, 4, 9, 14);
        }
        for i in 0..16 {
            x[i] = x[i].wrapping_add(self.pool[i]);
        }
        // Retroalimentación tipo esponja criptográfica (forward secrecy)
        for i in 4..12 {
            self.pool[i] ^= x[i + 4];
        }
        x
    }

    fn absorber_jitter_reloj(&mut self, extra: u64) {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x1748_9999);
        let idx = (self.eventos_entropia as usize % 8) + 4;
        self.pool[idx] ^= (nanos as u32).rotate_left(7) ^ (extra as u32);
        self.pool[((idx + 3) % 8) + 4] ^= ((nanos >> 32) as u32) ^ ((extra >> 32) as u32);
        self.eventos_entropia = self.eventos_entropia.wrapping_add(1);
    }

    /// Llamado cuando el jugador agita el frasco con el cursor o cuando sopla una ráfaga de mar.
    pub fn agitar(&mut self, dx: f32, dy: f32, racha_marina: f32) {
        let bits_x = dx.to_bits() as u64;
        let bits_y = dy.to_bits() as u64;
        let bits_w = racha_marina.to_bits() as u64;
        let mezcla = bits_x.rotate_left(13) ^ bits_y.rotate_left(29) ^ bits_w.rotate_left(47);
        self.absorber_jitter_reloj(mezcla);
        let _ = self.permutar_chacha20();

        let impulso = ((dx * dx + dy * dy).sqrt() * 0.015 + racha_marina.abs() * 0.08).clamp(0.05, 0.45);
        self.carga_luminica = (self.carga_luminica + impulso).min(1.0);
    }

    /// Extrae 64 bits de entropía física blanqueada criptográficamente, consumiendo un poco de brillo.
    pub fn extraer_chispa_u64(&mut self) -> u64 {
        self.absorber_jitter_reloj(self.contador_bloques.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let bloque = self.permutar_chacha20();
        self.carga_luminica = (self.carga_luminica - 0.04).max(0.08);
        ((bloque[0] as u64) << 32) | (bloque[7] as u64)
    }
}

/// 5. El Prisma del Sol — Simulación Cuántica de Divisor de Haz Fotónico (Regla de Born).
#[derive(Debug, Clone)]
pub struct PrismaSolar {
    pub fase_cristal_rad: f32,
    pub destellos_emitidos: u64,
}

impl PrismaSolar {
    pub fn nuevo() -> Self {
        Self {
            fase_cristal_rad: std::f32::consts::FRAC_PI_4,
            destellos_emitidos: 0,
        }
    }

    fn entropia_hardware_u64(&mut self) -> u64 {
        self.destellos_emitidos = self.destellos_emitidos.wrapping_add(1);
        let mut buf = [0u8; 8];
        if let Ok(mut f) = File::open("/dev/urandom") {
            if f.read_exact(&mut buf).is_ok() {
                return u64::from_le_bytes(buf);
            }
        }
        // Respaldo de alta entropía temporal si el SO no expone /dev/urandom
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x501A_1748);
        nanos
            .wrapping_mul(0xBF58_476D_1CE4_E5B9)
            .wrapping_add(self.destellos_emitidos.wrapping_mul(0x94D0_49BB_1331_11EB))
    }

    /// Simula 24 fotones individuales atravesando un cristal birrefringente equilibrado (|T> + i|R>)/√2.
    pub fn siguiente_unitario(&mut self) -> f32 {
        let bits_cuanticos = self.entropia_hardware_u64();
        self.fase_cristal_rad = (self.fase_cristal_rad + 0.618_034 * std::f32::consts::TAU)
            % std::f32::consts::TAU;
        let mantisa_24_fotones = (bits_cuanticos & 0x00FF_FFFF) as u32;
        (mantisa_24_fotones as f32) / ((1u32 << 24) as f32)
    }
}

/// Punto 3D normalizado (u_{n-2}, u_{n-1}, u_n) para la cámara de Leonardo del Monóculo de Latón.
#[derive(Debug, Clone, Copy)]
pub struct TernaFase {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub amuleto: TipoAmuleto,
    pub mezclado: bool,
}

/// Resultado de una tirada sobre El Tapete de Fieltro.
#[derive(Debug, Clone)]
pub struct ResultadoTirada {
    pub amuleto: TipoAmuleto,
    pub mezclado_con_luciernagas: bool,
    pub valor_unitario: f32, // [0.0, 1.0)
    pub cara_dado_1_6: u8,   // 1..=6
    pub rosa_1_12: u8,       // 1..=12 (rumbo de la brújula / punto de taberna)
    pub prediccion_rival_acerto: bool,
    pub cronica_corta: String,
}

/// El Maletín de Amuletos de la Suerte completo del jugador.
#[derive(Debug, Clone)]
pub struct MaletinAmuletos {
    pub activo: TipoAmuleto,
    pub desbloqueados: Vec<TipoAmuleto>,
    pub dado_roble: DadoRoble,
    pub ruleta_laton: RuletaLaton,
    pub caja_musica: CajaMusicaMt19937,
    pub frasco_luciernagas: FrascoLuciernagas,
    pub prisma_solar: PrismaSolar,
    pub relojero: ObservadorRelojero,
    pub monoculo_activo: bool,
    pub ultimos_valores: Vec<f32>,
    pub ternas_monoculo: Vec<TernaFase>,
    pub ultima_tirada: Option<ResultadoTirada>,
}

impl MaletinAmuletos {
    pub fn nuevo() -> Self {
        Self {
            activo: TipoAmuleto::DadoRoble,
            desbloqueados: vec![
                TipoAmuleto::DadoRoble,
                TipoAmuleto::RuletaLaton,
                TipoAmuleto::CajaMusica,
                TipoAmuleto::PrismaSolar,
            ],
            dado_roble: DadoRoble::nuevo(6100), // Semilla clásica con bucle pintoresco de 4 pasos
            ruleta_laton: RuletaLaton::nueva(17481),
            caja_musica: CajaMusicaMt19937::nueva(1748),
            frasco_luciernagas: FrascoLuciernagas::nuevo(),
            prisma_solar: PrismaSolar::nuevo(),
            relojero: ObservadorRelojero::nuevo(),
            monoculo_activo: false,
            ultimos_valores: Vec::with_capacity(128),
            ternas_monoculo: Vec::with_capacity(180),
            ultima_tirada: None,
        }
    }

    pub fn seleccionar_amuleto(&mut self, tipo: TipoAmuleto) {
        if self.desbloqueados.contains(&tipo) {
            self.activo = tipo;
        }
    }

    /// Lanza el amuleto activo sobre el tapete de fieltro (combinándolo con el Frasco de Luciérnagas si está acoplado).
    pub fn lanzar_sobre_tapete(&mut self, escucha_relojero: bool) -> ResultadoTirada {
        let usar_mezcla =
            self.frasco_luciernagas.acoplado_al_tapete && self.frasco_luciernagas.carga_luminica > 0.10;

        // Si el Relojero Ciego está escuchando y la Caja de Música ya fue clonada, intenta adivinar antes de tirar
        let prediccion_mt = if escucha_relojero && self.activo == TipoAmuleto::CajaMusica {
            self.relojero.predecir_siguiente_mt()
        } else {
            None
        };

        let mut prediccion_rival_acerto = false;

        let u = match self.activo {
            TipoAmuleto::DadoRoble => {
                if usar_mezcla {
                    let chispa = self.frasco_luciernagas.extraer_chispa_u64();
                    self.dado_roble.agitar_madera(chispa as u32);
                    let base = self.dado_roble.siguiente_unitario();
                    let extra = ((chispa >> 32) as u32 as f32) / (u32::MAX as f32);
                    (base + extra).fract()
                } else {
                    if escucha_relojero && self.dado_roble.longitud_ciclo_detectado.is_some() {
                        prediccion_rival_acerto = true;
                    }
                    self.dado_roble.siguiente_unitario()
                }
            }
            TipoAmuleto::RuletaLaton => {
                let base = self.ruleta_laton.siguiente_unitario();
                if usar_mezcla {
                    let chispa = self.frasco_luciernagas.extraer_chispa_u64();
                    self.ruleta_laton.estado =
                        ((self.ruleta_laton.estado ^ (chispa & 0x7FFF_FFFF)) | 1) & ((1 << 31) - 1);
                    let extra = ((chispa >> 40) as u32 as f32) / ((1u32 << 24) as f32);
                    (base + extra).fract()
                } else {
                    if escucha_relojero {
                        // La rigidez lineal de RANDU es fácil de anticipar tras pocas vueltas
                        prediccion_rival_acerto = self.ultimos_valores.len() >= 3;
                    }
                    base
                }
            }
            TipoAmuleto::CajaMusica => {
                if usar_mezcla {
                    let chispa = self.frasco_luciernagas.extraer_chispa_u64();
                    self.caja_musica.resembrar_con_entropia(chispa);
                }
                let palabra = self.caja_musica.siguiente_u32();
                if escucha_relojero {
                    if let Some(pred) = prediccion_mt {
                        if pred == palabra {
                            prediccion_rival_acerto = true;
                        }
                    }
                    self.relojero.escuchar_palabra_mt(palabra);
                }
                (palabra >> 8) as f32 / ((1u32 << 24) as f32)
            }
            TipoAmuleto::PrismaSolar => {
                // Inmune por completo a predicción o clonado
                self.prisma_solar.siguiente_unitario()
            }
        };

        let u_clamped = u.clamp(0.0, 0.999_999);
        self.registrar_muestra_fase(u_clamped, self.activo, usar_mezcla);

        let cara = ((u_clamped * 6.0) as u8) + 1;
        let rosa = ((u_clamped * 12.0) as u8) + 1;

        let cronica_corta = match (self.activo, usar_mezcla, self.dado_roble.longitud_ciclo_detectado) {
            (_, true, _) => format!(
                "{} bañado en chispas de luciérnaga marca {} sobre el fieltro: ¡racha fresca e indescifrable!",
                self.activo.nombre_epoca(),
                cara
            ),
            (TipoAmuleto::DadoRoble, false, Some(ciclo)) => format!(
                "El Dado de Roble rueda con su viejo vicio (repite cada {} tiradas) y muestra un {}.",
                ciclo, cara
            ),
            (TipoAmuleto::CajaMusica, false, _) if prediccion_rival_acerto => format!(
                "La Caja de Música entona un {}, ¡pero el oído experto anticipó su compás exacto!",
                cara
            ),
            (TipoAmuleto::PrismaSolar, _, _) => format!(
                "Un rayo de sol atraviesa el Prisma y se quiebra en un destello dorado de fuerza {}.",
                cara
            ),
            _ => format!(
                "{} descansa sobre el fieltro verde marcando un {}.",
                self.activo.nombre_epoca(),
                cara
            ),
        };

        let res = ResultadoTirada {
            amuleto: self.activo,
            mezclado_con_luciernagas: usar_mezcla,
            valor_unitario: u_clamped,
            cara_dado_1_6: cara,
            rosa_1_12: rosa,
            prediccion_rival_acerto,
            cronica_corta,
        };
        self.ultima_tirada = Some(res.clone());
        res
    }

    /// Muestra rápida para ráfagas de boyas de Montecarlo (preservando la distribución real del amuleto activo).
    pub fn muestra_rapida_boya(&mut self) -> (f32, f32) {
        let usar_mezcla =
            self.frasco_luciernagas.acoplado_al_tapete && self.frasco_luciernagas.carga_luminica > 0.10;
        let mut par = [0.0f32; 2];
        for slot in &mut par {
            let mut u = match self.activo {
                TipoAmuleto::DadoRoble => self.dado_roble.siguiente_unitario(),
                TipoAmuleto::RuletaLaton => self.ruleta_laton.siguiente_unitario(),
                TipoAmuleto::CajaMusica => self.caja_musica.siguiente_unitario(),
                TipoAmuleto::PrismaSolar => self.prisma_solar.siguiente_unitario(),
            };
            if usar_mezcla {
                let chispa = self.frasco_luciernagas.extraer_chispa_u64();
                let extra = ((chispa & 0x00FF_FFFF) as f32) / ((1u32 << 24) as f32);
                u = (u + extra).fract();
            }
            let uc = u.clamp(0.0, 0.999_999);
            self.registrar_muestra_fase(uc, self.activo, usar_mezcla);
            *slot = uc;
        }
        (par[0], par[1])
    }

    fn registrar_muestra_fase(&mut self, u: f32, amuleto: TipoAmuleto, mezclado: bool) {
        self.ultimos_valores.push(u);
        if self.ultimos_valores.len() > 160 {
            self.ultimos_valores.remove(0);
        }
        let n = self.ultimos_valores.len();
        if n >= 3 {
            self.ternas_monoculo.push(TernaFase {
                x: self.ultimos_valores[n - 3],
                y: self.ultimos_valores[n - 2],
                z: self.ultimos_valores[n - 1],
                amuleto,
                mezclado,
            });
            if self.ternas_monoculo.len() > 220 {
                self.ternas_monoculo.remove(0);
            }
        }
    }

    /// Estima la diversidad superficial (entropía de Shannon sobre 6 casillas, normalizada 0..100%)
    /// para la pluma de Leonardo en El Monóculo de Latón.
    pub fn armonia_monoculo_pct(&self) -> u8 {
        if self.ultimos_valores.len() < 6 {
            return 50;
        }
        let mut cubetas = [0usize; 6];
        let ventana: Vec<f32> = self
            .ultimos_valores
            .iter()
            .rev()
            .take(36)
            .copied()
            .collect();
        for &v in &ventana {
            let idx = ((v * 6.0) as usize).min(5);
            cubetas[idx] += 1;
        }
        let total = ventana.len() as f32;
        let mut h = 0.0f32;
        for &c in &cubetas {
            if c > 0 {
                let p = c as f32 / total;
                h -= p * p.ln();
            }
        }
        let h_max = (6.0f32).ln();
        (((h / h_max) * 100.0).round() as u8).min(100)
    }
}
