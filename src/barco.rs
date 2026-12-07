//! La Tartana Mediterránea «La Fortuna» (Anno 1748).
//!
//! Embarcación de época de casco de roble y caoba, aparejo de vela latina mayor,
//! foque de proa, fanal de popa de latón y timón de caña.
//! Permite gobierno manual (timón + velas) o navegación por rumbo trazado con
//! compás sobre la carta náutica, deslizándose con suavidad junto a los cabos y muelles.

use crate::archipielago::{Archipielago, MUNDO_ALTO, MUNDO_ANCHO};

#[derive(Debug, Clone, Copy)]
pub struct EstelaEspuma {
    pub x: f32,
    pub y: f32,
    pub vida: f32, // 1.0 -> 0.0
    pub ancho: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct VientoLocal {
    pub direccion_rad: f32,
    pub fuerza_nudos: f32,
    pub nombre_epoca: &'static str,
    pub bajo_rutina_gris: bool,
}

#[derive(Debug, Clone)]
pub struct TartanaEpoca {
    pub nombre: &'static str,
    pub x: f32,
    pub y: f32,
    pub rumbo_rad: f32,
    pub velocidad: f32,
    /// Despliegue de paño: 0.0 (al pairo / anclada), 0.5 (media vela), 1.0 (todo el trapo).
    pub despliegue_velas: f32,
    /// Ángulo actual del timón (-1.0 babor .. +1.0 estribor).
    pub timon: f32,
    /// Ángulo visual de la entena/vela latina respecto a la crujía.
    pub angulo_vela_latina: f32,
    /// Escora suave del casco bajo el viento lateral.
    pub escora: f32,
    /// Punto de destino opcional marcado con el compás en la carta náutica.
    pub rumbo_carta: Option<(f32, f32)>,
    pub estela: Vec<EstelaEspuma>,
    acumulador_estela: f32,
}

impl TartanaEpoca {
    pub fn nueva_en_villa_aurea() -> Self {
        Self {
            nombre: "La Fortuna (Tartana de 1748)",
            x: 505.0,
            y: 855.0,
            rumbo_rad: -0.18,
            velocidad: 0.0,
            despliegue_velas: 0.0,
            timon: 0.0,
            angulo_vela_latina: 0.32,
            escora: 0.0,
            rumbo_carta: None,
            estela: Vec::with_capacity(64),
            acumulador_estela: 0.0,
        }
    }

    /// Calcula el viento que siente el barco en su posición actual.
    /// En aguas grises el viento es mecánico e invariable; en aguas libres respira con armónicos vivos.
    pub fn viento_en_posicion(&self, tiempo_s: f32, arch: &Archipielago) -> VientoLocal {
        let gris = arch.intensidad_rutina_gris_en(self.x, self.y);
        // Viento libre mediterráneo (oscilación cálida y orgánica)
        let dir_libre = 0.25
            + 0.48 * (tiempo_s * 0.11 + self.x * 0.0015).sin()
            + 0.24 * (tiempo_s * 0.27 + self.y * 0.0021).cos();
        let nudos_libres =
            14.5 + 4.2 * (tiempo_s * 0.33).sin() + 2.1 * (tiempo_s * 0.71 + 1.2).cos();

        // Viento maldito de La Calma Gris: inmóvil, repetitivo al milímetro
        let dir_gris = 0.0;
        let nudos_grises = 11.0;

        let direccion_rad = dir_libre * (1.0 - gris) + dir_gris * gris;
        let fuerza_nudos = nudos_libres * (1.0 - gris) + nudos_grises * gris;
        let bajo_rutina_gris = gris > 0.45;

        let nombre_epoca = if bajo_rutina_gris {
            "Calma Gris (Soplo Mecánico)"
        } else if fuerza_nudos > 17.0 {
            "Garbí Fresco y Alegre"
        } else if direccion_rad > 0.35 {
            "Brisa Dorada de Levante"
        } else {
            "Terral Templado de Poniente"
        };

        VientoLocal {
            direccion_rad,
            fuerza_nudos,
            nombre_epoca,
            bajo_rutina_gris,
        }
    }

    pub fn trazar_rumbo_carta(&mut self, destino_x: f32, destino_y: f32) {
        let dx = destino_x.clamp(45.0, MUNDO_ANCHO - 45.0);
        let dy = destino_y.clamp(45.0, MUNDO_ALTO - 45.0);
        self.rumbo_carta = Some((dx, dy));
        if self.despliegue_velas < 0.45 {
            self.despliegue_velas = 0.85;
        }
    }

    pub fn aferrar_velas_y_anclar(&mut self) {
        self.despliegue_velas = 0.0;
        self.rumbo_carta = None;
        self.timon = 0.0;
    }

    /// Actualiza la física naval de época un paso `dt` (en segundos).
    pub fn navegar_paso(&mut self, dt: f32, tiempo_s: f32, arch: &mut Archipielago) -> VientoLocal {
        let dt = dt.clamp(0.001, 0.1);
        let viento = self.viento_en_posicion(tiempo_s, arch);

        // Si hay un destino trazado con el compás en la carta, gobernar la caña del timón suavemente
        if let Some((tx, ty)) = self.rumbo_carta {
            let dx = tx - self.x;
            let dy = ty - self.y;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < 26.0 {
                // Hemos llegado al punto marcado: arriar suavemente
                self.rumbo_carta = None;
                self.despliegue_velas = 0.0;
                self.timon = 0.0;
            } else {
                let deseado = dy.atan2(dx);
                let mut diff = (deseado - self.rumbo_rad) % std::f32::consts::TAU;
                if diff > std::f32::consts::PI {
                    diff -= std::f32::consts::TAU;
                } else if diff < -std::f32::consts::PI {
                    diff += std::f32::consts::TAU;
                }
                self.timon = (diff * 1.8).clamp(-1.0, 1.0);
                // Reducir paño al aproximarse a puerto
                if dist < 95.0 {
                    self.despliegue_velas = (dist / 95.0).clamp(0.30, 0.85);
                }
            }
        }

        // Eficiencia de la vela latina: incluso ciñendo contra el viento navega dignamente (nunca queda bloqueada)
        let angulo_relativo = (viento.direccion_rad - self.rumbo_rad).cos();
        // Vela latina mediterránea aprovecha viento de popa, través y ceñida (factor entre 0.62 y 1.18)
        let rendimiento_latino = 0.90 + 0.28 * angulo_relativo;
        let vel_objetivo =
            self.despliegue_velas * (viento.fuerza_nudos * 8.2) * rendimiento_latino;

        // Inercia noble de casco de madera
        let tasa_acel = if vel_objetivo > self.velocidad { 2.4 } else { 3.2 };
        self.velocidad += (vel_objetivo - self.velocidad) * (tasa_acel * dt).min(1.0);
        if self.velocidad < 0.8 && self.despliegue_velas == 0.0 {
            self.velocidad = 0.0;
        }

        // Giro del timón de caña (permite virar incluso a poca marcha gracias a los remos de maniobra)
        let capacidad_giro = 1.15 + (self.velocidad / 130.0) * 1.15;
        self.rumbo_rad += self.timon * capacidad_giro * dt;
        if self.rumbo_rad > std::f32::consts::PI {
            self.rumbo_rad -= std::f32::consts::TAU;
        } else if self.rumbo_rad < -std::f32::consts::PI {
            self.rumbo_rad += std::f32::consts::TAU;
        }

        // Hinchazón visual de la vela latina y escora lateral
        let seno_viento = (viento.direccion_rad - self.rumbo_rad).sin();
        let vela_deseada = (-seno_viento * 0.65).clamp(-0.72, 0.72);
        self.angulo_vela_latina += (vela_deseada - self.angulo_vela_latina) * (5.0 * dt).min(1.0);
        self.escora = seno_viento * self.despliegue_velas * 0.16;

        // Desplazamiento con prevención suave de encallamiento contra islas
        let nx = (self.x + self.rumbo_rad.cos() * self.velocidad * dt)
            .clamp(32.0, MUNDO_ANCHO - 32.0);
        let ny = (self.y + self.rumbo_rad.sin() * self.velocidad * dt)
            .clamp(32.0, MUNDO_ALTO - 32.0);

        let mut bloqueado = false;
        for isla in &arch.islas {
            let dx = nx - isla.cx;
            let dy = ny - isla.cy;
            let dist = (dx * dx + dy * dy).sqrt();
            let th = dy.atan2(dx);
            let r_seguro = isla.radio_en_angulo(th) + 16.0;
            if dist < r_seguro {
                bloqueado = true;
                // Deslizar suavemente el casco bordeando la escollera y revelar la isla al tocar su costa
                let empuje_x = isla.cx + th.cos() * (r_seguro + 2.0);
                let empuje_y = isla.cy + th.sin() * (r_seguro + 2.0);
                self.x = empuje_x.clamp(32.0, MUNDO_ANCHO - 32.0);
                self.y = empuje_y.clamp(32.0, MUNDO_ALTO - 32.0);
                self.velocidad *= 0.45;
                if self.rumbo_carta.is_some() {
                    self.rumbo_carta = None;
                    self.despliegue_velas = 0.0;
                }
                break;
            }
        }

        if !bloqueado {
            self.x = nx;
            self.y = ny;
        }

        // El vigía de proa despeja un halo corto de niebla inmediata alrededor de la tartana
        arch.despejar_radio_suave(self.x, self.y, 105.0, 0.85);

        // Si nos acercamos a ras de costa de una isla oculta, el vigía avista tierra firme
        for isla in &mut arch.islas {
            if !isla.descubierta {
                let d = ((self.x - isla.cx).powi(2) + (self.y - isla.cy).powi(2)).sqrt();
                if d <= isla.radio_base * 1.45 {
                    isla.descubierta = true;
                }
            }
        }

        // Actualizar estela de espuma blanca y turquesa a popa
        self.acumulador_estela += self.velocidad * dt;
        if self.acumulador_estela >= 16.0 {
            self.acumulador_estela = 0.0;
            let popa_x = self.x - self.rumbo_rad.cos() * 18.0;
            let popa_y = self.y - self.rumbo_rad.sin() * 18.0;
            self.estela.push(EstelaEspuma {
                x: popa_x,
                y: popa_y,
                vida: 1.0,
                ancho: 6.0 + (self.velocidad * 0.05),
            });
            if self.estela.len() > 56 {
                self.estela.remove(0);
            }
        }

        for gota in &mut self.estela {
            gota.vida -= dt * 0.42;
            gota.ancho += dt * 5.5;
        }
        self.estela.retain(|e| e.vida > 0.02);

        viento
    }

    /// Devuelve el ID de la isla cuyo muelle está a distancia de amarre (si la hay).
    pub fn isla_en_rango_amarre(&self, arch: &Archipielago) -> Option<usize> {
        let mut mejor: Option<(usize, f32)> = None;
        for isla in &arch.islas {
            let (mx, my) = isla.posicion_muelle();
            let d_muelle = ((self.x - mx).powi(2) + (self.y - my).powi(2)).sqrt();
            let d_centro = ((self.x - isla.cx).powi(2) + (self.y - isla.cy).powi(2)).sqrt();
            if d_muelle <= 95.0 || d_centro <= isla.radio_base + 58.0 {
                if mejor.map_or(true, |(_, best_d)| d_muelle < best_d) {
                    mejor = Some((isla.id, d_muelle));
                }
            }
        }
        mejor.map(|(id, _)| id)
    }
}
