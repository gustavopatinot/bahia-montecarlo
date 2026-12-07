//! El Archipiélago de Bahía Montecarlo (Anno 1748) y la Niebla de Acuarela.
//!
//! Modela un mar mediterráneo del siglo XVIII cubierto por una bruma color pergamino
//! y acechado por *La Calma Gris* (la maldición de la rutina eterna).
//! Cada isla posee una silueta costera orgánica de cabos, calas y penínsulas que el
//! navegante descubre lanzando boyas y bengalas de colores (muestreo de Montecarlo real).

use crate::amuletos::MaletinAmuletos;

pub const MUNDO_ANCHO: f32 = 2400.0;
pub const MUNDO_ALTO: f32 = 1600.0;

pub const NIEBLA_COLS: usize = 120;
pub const NIEBLA_FILAS: usize = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PigmentoAcuarela {
    AzulUltramar,     // Mar abierto profundo
    TurquesaBajio,    // Aguas someras cerca de arrecifes o costa
    VerdeSalvia,      // Tierra firme, pinares y olivares de isla
    TerracotaPuerto,  // Muelle de piedra, tejados o fortificación de época
    OroDoblones,      // Pecio sumergido o cofre de escudos de sol
}

impl PigmentoAcuarela {
    pub fn codigo(&self) -> &'static str {
        match self {
            Self::AzulUltramar => "ultramar",
            Self::TurquesaBajio => "turquesa",
            Self::VerdeSalvia => "salvia",
            Self::TerracotaPuerto => "terracota",
            Self::OroDoblones => "oro",
        }
    }

    pub fn rgb_u32(&self) -> u32 {
        match self {
            Self::AzulUltramar => 0x1D4E68,
            Self::TurquesaBajio => 0x2E8B88,
            Self::VerdeSalvia => 0x5E7D52,
            Self::TerracotaPuerto => 0xB85D3B,
            Self::OroDoblones => 0xD4AF37,
        }
    }
}

/// Mancha individual de acuarela pintada por una boya o gaviota sobre la carta náutica.
#[derive(Debug, Clone, Copy)]
pub struct ManchaBoya {
    pub x: f32,
    pub y: f32,
    pub pigmento: PigmentoAcuarela,
    pub radio: f32,
    pub instante: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoEncuentroIsla {
    PuertoNatal,
    BancosPescador,
    RegataBarquitos,
    CafeTahures,
    CofreGenoves,
    JardinLimoneros,
    FaroRelojero,
}

impl TipoEncuentroIsla {
    pub fn codigo(&self) -> &'static str {
        match self {
            Self::PuertoNatal => "puerto_natal",
            Self::BancosPescador => "pescador",
            Self::RegataBarquitos => "regata",
            Self::CafeTahures => "cafe_tahures",
            Self::CofreGenoves => "cofre_genoves",
            Self::JardinLimoneros => "jardin_limoneros",
            Self::FaroRelojero => "faro_relojero",
        }
    }
}

/// Isla de época con silueta armónica de Fourier (calas, cabos y puerto de atraque).
#[derive(Debug, Clone)]
pub struct IslaEpoca {
    pub id: usize,
    pub nombre: &'static str,
    pub subtitulo_epoca: &'static str,
    pub personaje: &'static str,
    pub saludo_gris: &'static str,
    pub saludo_liberada: &'static str,
    pub cx: f32,
    pub cy: f32,
    pub radio_base: f32,
    /// Armónicos [a2, f2, a3, f3, a5, f5] que esculpen calas, bahías y cabos reales.
    pub armonicos: [f32; 6],
    pub angulo_muelle_rad: f32,
    pub encuentro: TipoEncuentroIsla,
    pub afectada_por_rutina_gris: bool,
    pub descubierta: bool,
    pub impactos_tierra_mc: u32,
    pub muestras_cercanas_mc: u32,
    pub area_real_leguas2: f32,
    pub area_estimada_mc: f32,
}

impl IslaEpoca {
    pub fn radio_en_angulo(&self, theta: f32) -> f32 {
        let [a2, p2, a3, p3, a5, p5] = self.armonicos;
        let factor = 1.0
            + a2 * (2.0 * theta + p2).cos()
            + a3 * (3.0 * theta + p3).sin()
            + a5 * (5.0 * theta + p5).cos();
        self.radio_base * factor.max(0.48)
    }

    pub fn contiene_punto(&self, x: f32, y: f32) -> bool {
        let dx = x - self.cx;
        let dy = y - self.cy;
        let dist2 = dx * dx + dy * dy;
        let r_max = self.radio_base * 1.55;
        if dist2 > r_max * r_max {
            return false;
        }
        let dist = dist2.sqrt();
        let theta = dy.atan2(dx);
        dist <= self.radio_en_angulo(theta)
    }

    pub fn en_bajio_costero(&self, x: f32, y: f32) -> bool {
        let dx = x - self.cx;
        let dy = y - self.cy;
        let dist = (dx * dx + dy * dy).sqrt();
        let theta = dy.atan2(dx);
        let r_costa = self.radio_en_angulo(theta);
        dist > r_costa && dist <= r_costa + 44.0
    }

    pub fn posicion_muelle(&self) -> (f32, f32) {
        let r = self.radio_en_angulo(self.angulo_muelle_rad);
        (
            self.cx + r * self.angulo_muelle_rad.cos(),
            self.cy + r * self.angulo_muelle_rad.sin(),
        )
    }

    /// Calcula el área exacta integrando polarmente ½ ∫ r(θ)² dθ (para contrastar con Montecarlo).
    pub fn calcular_area_exacta(&self) -> f32 {
        let pasos = 180;
        let dtheta = std::f32::consts::TAU / (pasos as f32);
        let mut acum = 0.0f32;
        for i in 0..pasos {
            let th = (i as f32 + 0.5) * dtheta;
            let r = self.radio_en_angulo(th);
            acum += 0.5 * r * r * dtheta;
        }
        // Expresado en "leguas cuadradas" cartográficas (1 legua = 50 unidades náuticas)
        acum / 2500.0
    }

    pub fn poligono_costa(&self, vertices: usize) -> Vec<(f32, f32)> {
        let mut pts = Vec::with_capacity(vertices);
        for i in 0..vertices {
            let th = (i as f32) * std::f32::consts::TAU / (vertices as f32);
            let r = self.radio_en_angulo(th);
            pts.push((self.cx + r * th.cos(), self.cy + r * th.sin()));
        }
        pts
    }
}

/// Pecio o cofre español del siglo XVII oculto bajo las aguas turquesas.
#[derive(Debug, Clone)]
pub struct PecioTesoro {
    pub id: usize,
    pub nombre: &'static str,
    pub x: f32,
    pub y: f32,
    pub radio_deteccion: f32,
    pub doblones: u32,
    pub avistado_con_boyas: bool,
    pub rescatado: bool,
}

/// Resumen estadístico de un lanzamiento de boyas de Montecarlo.
#[derive(Debug, Clone)]
pub struct InformeLanzamientoBoyas {
    pub lanzadas: usize,
    pub impactos_mar: usize,
    pub impactos_tierra: usize,
    pub impactos_tesoro: usize,
    pub islas_recien_descubiertas: Vec<String>,
    pub cronica: String,
}

#[derive(Debug, Clone)]
pub struct Archipielago {
    pub islas: Vec<IslaEpoca>,
    pub pecios: Vec<PecioTesoro>,
    /// Claridad de la carta en cada celda (0.0 = niebla crema intacta, 1.0 = acuarela nítida).
    pub niebla_claridad: Vec<f32>,
    pub manchas_boyas: Vec<ManchaBoya>,
    pub total_boyas_lanzadas: u32,
}

impl Archipielago {
    pub fn construir_anno_1748() -> Self {
        let mut islas = vec![
            IslaEpoca {
                id: 0,
                nombre: "Puerto de Villa Áurea",
                subtitulo_epoca: "Muelle Real de Caoba y Taberna «El Astrolabio»",
                personaje: "Capitana Sofía de Alborán",
                saludo_gris: "",
                saludo_liberada: "«¡Buen viento a tu tartana! Zarpa hacia la bruma color crema y lanza tus boyas de acuarela: donde caiga el verde salvia o el oro viejo, hallarás tierra e historias.»",
                cx: 360.0,
                cy: 840.0,
                radio_base: 108.0,
                armonicos: [0.18, 0.4, -0.14, 1.1, 0.08, 2.0],
                angulo_muelle_rad: 0.15,
                encuentro: TipoEncuentroIsla::PuertoNatal,
                afectada_por_rutina_gris: false,
                descubierta: true,
                impactos_tierra_mc: 40,
                muestras_cercanas_mc: 60,
                area_real_leguas2: 0.0,
                area_estimada_mc: 0.0,
            },
            IslaEpoca {
                id: 1,
                nombre: "Arrecife de San Telmo",
                subtitulo_epoca: "Caladero de las Sardinas de Plata",
                personaje: "Don Cipriano, Maestro Almadrabero",
                saludo_gris: "«La marea parece hoy un péndulo de plomo, capitán... Los peces nadan en procesión cuadrada y nuestras redes siempre caen donde ya no están. ¡Necesitamos lances con sorpresa!»",
                saludo_liberada: "«¡Mirad cómo saltan las sardinas al sol! El mar volvió a bailar con capricho mediterráneo.»",
                cx: 840.0,
                cy: 470.0,
                radio_base: 96.0,
                armonicos: [0.24, 1.2, 0.15, 0.5, -0.10, 0.9],
                angulo_muelle_rad: 2.35,
                encuentro: TipoEncuentroIsla::BancosPescador,
                afectada_por_rutina_gris: true,
                descubierta: false,
                impactos_tierra_mc: 0,
                muestras_cercanas_mc: 0,
                area_real_leguas2: 0.0,
                area_estimada_mc: 0.0,
            },
            IslaEpoca {
                id: 2,
                nombre: "Cala de los Galeones de Papel",
                subtitulo_epoca: "Escalinata de Cantera y Estanque de Regatas",
                personaje: "Grumete Mateo y el Gremio de Cartógrafos",
                saludo_gris: "«Nuestros barquitos de pergamino navegan en fila india bajo esta brisa gris y monótona. ¡Si soplas ráfagas vivas con tus amuletos volverá la emoción a la regata!»",
                saludo_liberada: "«¡Qué regata memorable! Cada ráfaga dobló las velitas de papel por un canal distinto.»",
                cx: 960.0,
                cy: 1150.0,
                radio_base: 102.0,
                armonicos: [-0.20, 0.7, 0.19, 2.1, 0.09, 1.4],
                angulo_muelle_rad: -1.9,
                encuentro: TipoEncuentroIsla::RegataBarquitos,
                afectada_por_rutina_gris: true,
                descubierta: false,
                impactos_tierra_mc: 0,
                muestras_cercanas_mc: 0,
                area_real_leguas2: 0.0,
                area_estimada_mc: 0.0,
            },
            IslaEpoca {
                id: 3,
                nombre: "Villa de Santa Lucía",
                subtitulo_epoca: "Café Portuario «La Rosa de los Vientos»",
                personaje: "El Marqués de Saboya",
                saludo_gris: "«Qué tedio mortal, amigo mío... Llevo semanas adivinando cada dado en esta terraza. Si vuestro amuleto repite mañas o parejas rígidas, os ganaré a ojos cerrados.»",
                saludo_liberada: "«¡Bravo, por Júpiter! Hacía años que una mano sobre el fieltro me dejaba verdaderamente perplejo.»",
                cx: 1440.0,
                cy: 760.0,
                radio_base: 116.0,
                armonicos: [0.15, 2.5, -0.18, 0.8, 0.11, 0.3],
                angulo_muelle_rad: 3.05,
                encuentro: TipoEncuentroIsla::CafeTahures,
                afectada_por_rutina_gris: true,
                descubierta: false,
                impactos_tierra_mc: 0,
                muestras_cercanas_mc: 0,
                area_real_leguas2: 0.0,
                area_estimada_mc: 0.0,
            },
            IslaEpoca {
                id: 4,
                nombre: "Bastión del Corsario Doria",
                subtitulo_epoca: "Ruinas Genovesas del Siglo XVII",
                personaje: " Guardián Autómata del Arcón Naval",
                saludo_gris: "«Tres pestillos de bronce protegen el tesoro del almirante Doria. Sus resortes memorizan cualquier cadencia previsible y se cierran de golpe si repites compás.»",
                saludo_liberada: "«¡Los tres pestillos genoveses cedieron con un chasquido musical! El bastión reluce entre buganvillas.»",
                cx: 1580.0,
                cy: 310.0,
                radio_base: 92.0,
                armonicos: [0.22, 0.2, 0.12, 1.9, -0.12, 2.7],
                angulo_muelle_rad: 2.1,
                encuentro: TipoEncuentroIsla::CofreGenoves,
                afectada_por_rutina_gris: true,
                descubierta: false,
                impactos_tierra_mc: 0,
                muestras_cercanas_mc: 0,
                area_real_leguas2: 0.0,
                area_estimada_mc: 0.0,
            },
            IslaEpoca {
                id: 5,
                nombre: "Isla de los Limoneros Dormidos",
                subtitulo_epoca: "Invernadero de Cristal y Acequias Cantoras",
                personaje: "Doña Clara, Naturalista de la Real Academia",
                saludo_gris: "«Las acequias caen gota a gota con la misma cadencia gris y las luciérnagas del huerto han dejado de danzar. ¡Traed azar fresco para despertar la flor de azahar!»",
                saludo_liberada: "«¡El aroma de azahar inunda toda la bahía y nuestros frascos rebosan luciérnagas vivas!»",
                cx: 1690.0,
                cy: 1270.0,
                radio_base: 106.0,
                armonicos: [-0.16, 1.7, 0.21, 0.4, 0.07, 1.1],
                angulo_muelle_rad: -2.4,
                encuentro: TipoEncuentroIsla::JardinLimoneros,
                afectada_por_rutina_gris: true,
                descubierta: false,
                impactos_tierra_mc: 0,
                muestras_cercanas_mc: 0,
                area_real_leguas2: 0.0,
                area_estimada_mc: 0.0,
            },
            IslaEpoca {
                id: 6,
                nombre: "El Faro del Relojero Ciego",
                subtitulo_epoca: "Torre de Escollera en el Confín de la Niebla",
                personaje: "Maestro Horacio, Guardián del Péndulo Gris",
                saludo_gris: "«Escucho cada tictac del mundo con mi trompetilla de latón... Dadme unos compases de cualquier artificio mecánico —incluso vuestra preciosa Caja de Música— y adivinaré vuestra próxima jugada antes de que soltéis la mano.»",
                saludo_liberada: "«¡Increíble! Ni mis 624 ruedas dentadas pudieron prever ese destello vivo. Tal vez... la incertidumbre sea la verdadera música del mar.»",
                cx: 2110.0,
                cy: 790.0,
                radio_base: 114.0,
                armonicos: [0.19, 3.0, -0.21, 1.5, 0.13, 0.6],
                angulo_muelle_rad: std::f32::consts::PI,
                encuentro: TipoEncuentroIsla::FaroRelojero,
                afectada_por_rutina_gris: true,
                descubierta: false,
                impactos_tierra_mc: 0,
                muestras_cercanas_mc: 0,
                area_real_leguas2: 0.0,
                area_estimada_mc: 0.0,
            },
        ];

        for isla in &mut islas {
            let exacta = isla.calcular_area_exacta();
            isla.area_real_leguas2 = exacta;
            if isla.descubierta {
                isla.area_estimada_mc = exacta;
            }
        }

        let pecios = vec![
            PecioTesoro {
                id: 0,
                nombre: "Arcón de la Carraca Napolitana (1692)",
                x: 620.0,
                y: 1090.0,
                radio_deteccion: 48.0,
                doblones: 45,
                avistado_con_boyas: false,
                rescatado: false,
            },
            PecioTesoro {
                id: 1,
                nombre: "Astrolabio y Escudos del Galeón San Marcos",
                x: 1195.0,
                y: 590.0,
                radio_deteccion: 50.0,
                doblones: 60,
                avistado_con_boyas: false,
                rescatado: false,
            },
            PecioTesoro {
                id: 2,
                nombre: "Cofre Coralino del Estrecho Oriental",
                x: 1865.0,
                y: 545.0,
                radio_deteccion: 52.0,
                doblones: 85,
                avistado_con_boyas: false,
                rescatado: false,
            },
            PecioTesoro {
                id: 3,
                nombre: "Ánforas Doradas del Cabo Sur",
                x: 1320.0,
                y: 1340.0,
                radio_deteccion: 48.0,
                doblones: 55,
                avistado_con_boyas: false,
                rescatado: false,
            },
        ];

        let mut arch = Self {
            islas,
            pecios,
            niebla_claridad: vec![0.0; NIEBLA_COLS * NIEBLA_FILAS],
            manchas_boyas: Vec::with_capacity(1024),
            total_boyas_lanzadas: 0,
        };
        // Despejar suavemente las aguas natales alrededor de Puerto de Villa Áurea
        arch.despejar_radio_suave(360.0, 840.0, 260.0, 1.0);
        arch
    }

    pub fn despejar_radio_suave(&mut self, wx: f32, wy: f32, radio: f32, intensidad: f32) {
        let paso_x = MUNDO_ANCHO / (NIEBLA_COLS as f32);
        let paso_y = MUNDO_ALTO / (NIEBLA_FILAS as f32);
        let c_min = (((wx - radio) / paso_x).floor() as isize).max(0) as usize;
        let c_max = (((wx + radio) / paso_x).ceil() as isize).min(NIEBLA_COLS as isize - 1) as usize;
        let r_min = (((wy - radio) / paso_y).floor() as isize).max(0) as usize;
        let r_max = (((wy + radio) / paso_y).ceil() as isize).min(NIEBLA_FILAS as isize - 1) as usize;

        for r in r_min..=r_max {
            let cy = (r as f32 + 0.5) * paso_y;
            for c in c_min..=c_max {
                let cx = (c as f32 + 0.5) * paso_x;
                let dist = ((cx - wx).powi(2) + (cy - wy).powi(2)).sqrt();
                if dist <= radio {
                    let t = (1.0 - dist / radio).powf(0.75) * intensidad;
                    let idx = r * NIEBLA_COLS + c;
                    if t > self.niebla_claridad[idx] {
                        self.niebla_claridad[idx] = (self.niebla_claridad[idx] + t).min(1.0);
                    }
                }
            }
        }
    }

    pub fn claridad_en(&self, wx: f32, wy: f32) -> f32 {
        let c = ((wx / MUNDO_ANCHO) * (NIEBLA_COLS as f32)).floor() as isize;
        let r = ((wy / MUNDO_ALTO) * (NIEBLA_FILAS as f32)).floor() as isize;
        if c < 0 || r < 0 || c >= NIEBLA_COLS as isize || r >= NIEBLA_FILAS as isize {
            return 0.0;
        }
        self.niebla_claridad[(r as usize) * NIEBLA_COLS + (c as usize)]
    }

    /// Determina qué hay exactamente bajo un punto (x, y) del mar para teñir la acuarela.
    pub fn muestrear_punto_carta(&self, x: f32, y: f32) -> (PigmentoAcuarela, Option<usize>, Option<usize>) {
        // 1. ¿Hay un pecio de doblones de oro?
        for pecio in &self.pecios {
            if !pecio.rescatado {
                let d2 = (x - pecio.x).powi(2) + (y - pecio.y).powi(2);
                if d2 <= pecio.radio_deteccion * pecio.radio_deteccion {
                    return (PigmentoAcuarela::OroDoblones, None, Some(pecio.id));
                }
            }
        }

        // 2. ¿Cae sobre tierra firme o muelle de una isla?
        for isla in &self.islas {
            if isla.contiene_punto(x, y) {
                let (mx, my) = isla.posicion_muelle();
                let cerca_muelle = (x - mx).powi(2) + (y - my).powi(2) <= 38.0 * 38.0;
                let pig = if cerca_muelle {
                    PigmentoAcuarela::TerracotaPuerto
                } else {
                    PigmentoAcuarela::VerdeSalvia
                };
                return (pig, Some(isla.id), None);
            }
        }

        // 3. ¿Cae sobre bajío turquesa cercano a costa?
        for isla in &self.islas {
            if isla.en_bajio_costero(x, y) {
                return (PigmentoAcuarela::TurquesaBajio, None, None);
            }
        }

        (PigmentoAcuarela::AzulUltramar, None, None)
    }

    /// Ejecuta un lanzamiento de boyas/gaviotas de acuarela (Muestreo de Montecarlo real)
    /// desde el barco hacia la zona apuntada `(objetivo_x, objetivo_y)` dentro de un radio `radio_zona`.
    pub fn lanzar_boyas_montecarlo(
        &mut self,
        objetivo_x: f32,
        objetivo_y: f32,
        radio_zona: f32,
        cantidad: usize,
        tiempo_juego: f32,
        maletin: &mut MaletinAmuletos,
    ) -> InformeLanzamientoBoyas {
        let mut impactos_mar = 0usize;
        let mut impactos_tierra = 0usize;
        let mut impactos_tesoro = 0usize;
        let mut recien_descubiertas = Vec::new();

        // Área de la caja cuadrada de muestreo [objetivo ± radio_zona] en leguas cuadradas (1 legua = 50 u)
        let lado = 2.0 * radio_zona;
        let area_caja_leguas2 = (lado * lado) / 2500.0;

        for _ in 0..cantidad {
            // Tomamos un par (u, v) del amuleto activo:
            // Si el jugador usa un generador con defectos (ej. Dado de Roble en bucle corto),
            // ¡incluso verá sus boyas agruparse en líneas o rincones caprichosos!
            let (u, v) = maletin.muestra_rapida_boya();
            let px = (objetivo_x + (u * 2.0 - 1.0) * radio_zona).clamp(24.0, MUNDO_ANCHO - 24.0);
            let py = (objetivo_y + (v * 2.0 - 1.0) * radio_zona).clamp(24.0, MUNDO_ALTO - 24.0);

            let (pigmento, id_isla_hit, id_pecio_hit) = self.muestrear_punto_carta(px, py);

            match pigmento {
                PigmentoAcuarela::AzulUltramar | PigmentoAcuarela::TurquesaBajio => {
                    impactos_mar += 1;
                }
                PigmentoAcuarela::VerdeSalvia | PigmentoAcuarela::TerracotaPuerto => {
                    impactos_tierra += 1;
                }
                PigmentoAcuarela::OroDoblones => {
                    impactos_tesoro += 1;
                }
            }

            if let Some(pid) = id_pecio_hit {
                if let Some(pecio) = self.pecios.get_mut(pid) {
                    pecio.avistado_con_boyas = true;
                }
            }

            // Actualizar estimador de área de Montecarlo para cada isla cuya vecindad esté siendo muestreada
            for isla in &mut self.islas {
                let en_caja = (isla.cx - objetivo_x).abs() <= (radio_zona + isla.radio_base * 1.4)
                    && (isla.cy - objetivo_y).abs() <= (radio_zona + isla.radio_base * 1.4);
                if en_caja {
                    isla.muestras_cercanas_mc += 1;
                    if id_isla_hit == Some(isla.id) {
                        isla.impactos_tierra_mc += 1;
                    }
                    if isla.muestras_cercanas_mc > 0 {
                        let proporcion =
                            (isla.impactos_tierra_mc as f32) / (isla.muestras_cercanas_mc as f32);
                        isla.area_estimada_mc = area_caja_leguas2 * proporcion;
                    }
                    // Con ~14 impactos sobre tierra firme la silueta completa emerge mágicamente de la niebla
                    if !isla.descubierta && isla.impactos_tierra_mc >= 14 {
                        isla.descubierta = true;
                        recien_descubiertas.push(isla.nombre.to_string());
                    }
                }
            }

            let radio_mancha = match pigmento {
                PigmentoAcuarela::OroDoblones => 13.0,
                PigmentoAcuarela::VerdeSalvia | PigmentoAcuarela::TerracotaPuerto => 15.0,
                PigmentoAcuarela::TurquesaBajio => 14.0,
                PigmentoAcuarela::AzulUltramar => 11.0,
            };

            self.manchas_boyas.push(ManchaBoya {
                x: px,
                y: py,
                pigmento,
                radio: radio_mancha,
                instante: tiempo_juego,
            });
            if self.manchas_boyas.len() > 1400 {
                self.manchas_boyas.remove(0);
            }

            // Cada boya disipa un halo suave de acuarela en la niebla crema
            self.despejar_radio_suave(px, py, 46.0, 0.55);
            self.total_boyas_lanzadas += 1;
        }

        // Si alguna isla acaba de emerger, revelar con esplendor toda su costa y su puerto
        let ids_revelar: Vec<(f32, f32, f32)> = self
            .islas
            .iter()
            .filter(|i| recien_descubiertas.iter().any(|n| n == i.nombre))
            .map(|i| (i.cx, i.cy, i.radio_base * 1.85))
            .collect();
        for (cx, cy, rad) in ids_revelar {
            self.despejar_radio_suave(cx, cy, rad, 1.0);
        }

        let cronica = if !recien_descubiertas.is_empty() {
            format!(
                "¡Entre las salpicaduras verde salvia emerge la silueta de {}!",
                recien_descubiertas.join(" y ")
            )
        } else if impactos_tesoro > 0 {
            "¡Destellos de oro viejo en el agua! Tus boyas han rozado un cofre sumergido.".to_string()
        } else if impactos_tierra > 0 {
            format!(
                "{} manchas verde salvia asoman en la bruma: ¡hay una isla oculta ahí, lanza más boyas para perfilar su costa!",
                impactos_tierra
            )
        } else {
            format!(
                "{} boyas tiñen aguas ultramar y turquesa. El horizonte sigue guardando secretos.",
                impactos_mar
            )
        };

        InformeLanzamientoBoyas {
            lanzadas: cantidad,
            impactos_mar,
            impactos_tierra,
            impactos_tesoro,
            islas_recien_descubiertas: recien_descubiertas,
            cronica,
        }
    }

    pub fn islas_descubiertas_conteo(&self) -> usize {
        self.islas.iter().filter(|i| i.descubierta).count()
    }

    pub fn islas_liberadas_conteo(&self) -> usize {
        self.islas
            .iter()
            .filter(|i| !i.afectada_por_rutina_gris)
            .count()
    }

    /// Determina si una coordenada del mar sufre aún el hechizo de *La Calma Gris*.
    pub fn intensidad_rutina_gris_en(&self, x: f32, y: f32) -> f32 {
        let mut max_gris = 0.0f32;
        for isla in &self.islas {
            if isla.afectada_por_rutina_gris {
                let d = ((x - isla.cx).powi(2) + (y - isla.cy).powi(2)).sqrt();
                let alcance = isla.radio_base * 3.4;
                if d < alcance {
                    let g = (1.0 - d / alcance).clamp(0.0, 1.0);
                    if g > max_gris {
                        max_gris = g;
                    }
                }
            }
        }
        max_gris
    }
}
