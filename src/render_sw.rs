//! Renderizador 2D por Software «Acuarela, Madera y Latón» para Hardware Modesto (Steam / Steam Deck).
//!
//! Dibuja directamente sobre un framebuffer ARGB de 32 bits sin requerir GPU dedicada,
//! shaders pesados ni dependencias externas (< 15 MB de RAM total en ejecución).

use crate::amuletos::TipoAmuleto;
use crate::archipielago::{MUNDO_ALTO, MUNDO_ANCHO};
use crate::juego::EstadoJuego;

pub struct LienzoAcuarela {
    pub ancho: usize,
    pub alto: usize,
    pub pixeles: Vec<u32>,
}

impl LienzoAcuarela {
    pub fn nuevo(ancho: usize, alto: usize) -> Self {
        Self {
            ancho,
            alto,
            pixeles: vec![0x00F4_EAD5; ancho * alto],
        }
    }

    #[inline]
    pub fn mezclar_rgb(fondo: u32, color: u32, alpha: u8) -> u32 {
        if alpha == 255 {
            return color;
        }
        if alpha == 0 {
            return fondo;
        }
        let a = alpha as u32;
        let inv = 255 - a;
        let r = (((fondo >> 16) & 0xFF) * inv + ((color >> 16) & 0xFF) * a) / 255;
        let g = (((fondo >> 8) & 0xFF) * inv + ((color >> 8) & 0xFF) * a) / 255;
        let b = ((fondo & 0xFF) * inv + (color & 0xFF) * a) / 255;
        (r << 16) | (g << 8) | b
    }

    pub fn limpiar(&mut self, color: u32) {
        self.pixeles.fill(color);
    }

    pub fn rect(&mut self, x0: i32, y0: i32, w: i32, h: i32, color: u32, alpha: u8) {
        let xmin = x0.max(0) as usize;
        let ymin = y0.max(0) as usize;
        let xmax = (x0 + w).min(self.ancho as i32).max(0) as usize;
        let ymax = (y0 + h).min(self.alto as i32).max(0) as usize;
        for y in ymin..ymax {
            let fila = y * self.ancho;
            for x in xmin..xmax {
                self.pixeles[fila + x] = Self::mezclar_rgb(self.pixeles[fila + x], color, alpha);
            }
        }
    }

    pub fn circulo_acuarela(&mut self, cx: i32, cy: i32, r: i32, color: u32, alpha_max: u8) {
        if r <= 0 {
            return;
        }
        let r2 = r * r;
        let xmin = (cx - r).max(0);
        let xmax = (cx + r).min(self.ancho as i32 - 1);
        let ymin = (cy - r).max(0);
        let ymax = (cy + r).min(self.alto as i32 - 1);
        for y in ymin..=ymax {
            let dy = y - cy;
            let fila = (y as usize) * self.ancho;
            for x in xmin..=xmax {
                let dx = x - cx;
                let d2 = dx * dx + dy * dy;
                if d2 <= r2 {
                    // Borde pigmentado estilo acuarela húmeda
                    let t = (d2 as f32) / (r2 as f32);
                    let perfil = if t > 0.72 { 0.95 } else { 0.68 - 0.15 * t };
                    let a = ((alpha_max as f32) * perfil) as u8;
                    let idx = fila + (x as usize);
                    self.pixeles[idx] = Self::mezclar_rgb(self.pixeles[idx], color, a);
                }
            }
        }
    }

    pub fn linea(&mut self, mut x0: i32, mut y0: i32, x1: i32, y1: i32, color: u32) {
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            if x0 >= 0 && y0 >= 0 && (x0 as usize) < self.ancho && (y0 as usize) < self.alto {
                self.pixeles[(y0 as usize) * self.ancho + (x0 as usize)] = color;
            }
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }

    /// Renderiza un fotograma completo de época (carta marina, islas, niebla crema, tartana y tapete de fieltro).
    pub fn renderizar_juego(&mut self, juego: &EstadoJuego) {
        let w = self.ancho as i32;
        let h = self.alto as i32;
        let alto_tapete = 140;
        let ancho_panel = 250;
        let mapa_w = (w - ancho_panel).max(320);
        let mapa_h = (h - alto_tapete).max(240);

        // 1. Mar Mediterráneo base (turquesa luminoso mezclado con gris plomo en zonas malditas)
        for py in 0..mapa_h {
            let wy = (py as f32 / mapa_h as f32) * MUNDO_ALTO;
            let fila = (py as usize) * self.ancho;
            for px in 0..mapa_w {
                let wx = (px as f32 / mapa_w as f32) * MUNDO_ANCHO;
                let onda = ((wx * 0.035 + juego.tiempo_s * 1.4).sin()
                    + (wy * 0.045 - juego.tiempo_s * 1.1).cos())
                    * 0.5;
                let base_mar = if onda > 0.55 { 0x3596_94 } else { 0x2478_7D };
                let cl = juego.archipielago.claridad_en(wx, wy);
                if cl < 0.98 {
                    let niebla_crema = 0xEFE3_C8;
                    let alpha_niebla = ((1.0 - cl) * 238.0) as u8;
                    self.pixeles[fila + (px as usize)] =
                        Self::mezclar_rgb(base_mar, niebla_crema, alpha_niebla);
                } else {
                    self.pixeles[fila + (px as usize)] = base_mar;
                }
            }
        }

        let a_pantalla = |wx: f32, wy: f32| -> (i32, i32) {
            (
                ((wx / MUNDO_ANCHO) * (mapa_w as f32)) as i32,
                ((wy / MUNDO_ALTO) * (mapa_h as f32)) as i32,
            )
        };

        // 2. Islas descubiertas (costa verde salvia, arena cálida y tejados terracota)
        for isla in &juego.archipielago.islas {
            if isla.descubierta {
                let (icx, icy) = a_pantalla(isla.cx, isla.cy);
                let rx = ((isla.radio_base / MUNDO_ANCHO) * (mapa_w as f32)) as i32;
                let color_tierra = if isla.afectada_por_rutina_gris {
                    0x7A82_79 // Salvia apagada por la Calma Gris
                } else {
                    0x5E84_53 // Verde salvia mediterráneo vivo
                };
                self.circulo_acuarela(icx, icy, rx + 5, 0xD8C3_96, 210);
                self.circulo_acuarela(icx, icy, rx, color_tierra, 245);
                let (mx, my) = isla.posicion_muelle();
                let (pmx, pmy) = a_pantalla(mx, my);
                self.circulo_acuarela(pmx, pmy, 6, 0xB85D_3B, 250);
            }
        }

        // 3. Manchas de boyas de acuarela (Montecarlo)
        for m in &juego.archipielago.manchas_boyas {
            let (bx, by) = a_pantalla(m.x, m.y);
            let br = ((m.radio / MUNDO_ANCHO) * (mapa_w as f32)).max(3.0) as i32;
            self.circulo_acuarela(bx, by, br, m.pigmento.rgb_u32(), 195);
        }

        // 4. Estela y Tartana «La Fortuna» (casco de caoba + vela latina color crema)
        for e in &juego.barco.estela {
            let (ex, ey) = a_pantalla(e.x, e.y);
            self.circulo_acuarela(ex, ey, 3, 0xF5F2_E8, (e.vida * 150.0) as u8);
        }
        let (sx, sy) = a_pantalla(juego.barco.x, juego.barco.y);
        let proa_x = sx + (juego.barco.rumbo_rad.cos() * 14.0) as i32;
        let proa_y = sy + (juego.barco.rumbo_rad.sin() * 14.0) as i32;
        let popa_x = sx - (juego.barco.rumbo_rad.cos() * 11.0) as i32;
        let popa_y = sy - (juego.barco.rumbo_rad.sin() * 11.0) as i32;
        self.circulo_acuarela(sx, sy, 8, 0x6B3E_26, 255); // Casco de caoba
        self.linea(popa_x, popa_y, proa_x, proa_y, 0xD4AF_37); // Quilla y bauprés de latón
        let vela_x = sx + ((juego.barco.rumbo_rad + 1.3).cos() * 13.0) as i32;
        let vela_y = sy + ((juego.barco.rumbo_rad + 1.3).sin() * 13.0) as i32;
        self.linea(sx, sy, vela_x, vela_y, 0xFFF8_E7); // Entena de vela latina

        // 5. Panel lateral: Cuaderno de Viaje sobre pergamino cálido
        self.rect(mapa_w, 0, ancho_panel, h, 0xF3E7_CE, 255);
        self.rect(mapa_w, 0, 3, h, 0x8C62_39, 255);

        // Si el Monóculo de Latón está activo, dibujar diagrama de retorno de Leonardo en tinta sepia
        if juego.maletin.monoculo_activo {
            let caja_x = mapa_w + 25;
            let caja_y = 40;
            let tam = 190;
            self.rect(caja_x, caja_y, tam, tam, 0xEAD8_B3, 255);
            self.linea(caja_x, caja_y, caja_x + tam, caja_y, 0x6E4B_2A);
            self.linea(caja_x, caja_y + tam, caja_x + tam, caja_y + tam, 0x6E4B_2A);
            self.linea(caja_x, caja_y, caja_x, caja_y + tam, 0x6E4B_2A);
            self.linea(caja_x + tam, caja_y, caja_x + tam, caja_y + tam, 0x6E4B_2A);
            for t in &juego.maletin.ternas_monoculo {
                // Proyección que revela nítidamente los 15 hiperplanos de Marsaglia cuando es RuletaLaton
                let px_norm = if t.amuleto == TipoAmuleto::RuletaLaton && !t.mezclado {
                    ((9.0 * t.x - 6.0 * t.y + t.z + 5.5) / 15.0).clamp(0.02, 0.98)
                } else {
                    t.x
                };
                let dx = caja_x + (px_norm * (tam as f32)) as i32;
                let dy = caja_y + (t.y * (tam as f32)) as i32;
                self.circulo_acuarela(dx, dy, 2, 0x4A2E_16, 220);
            }
        }

        // 6. Franja inferior: El Tapete de Fieltro Verde y los Amuletos de Madera y Latón
        self.rect(0, mapa_h, mapa_w, alto_tapete, 0x2653_3B, 255);
        self.rect(0, mapa_h, mapa_w, 4, 0xB68D_40, 255);

        // Amuletos sobre el fieltro
        let amuletos = [
            (TipoAmuleto::DadoRoble, 0x8B5A_2B),
            (TipoAmuleto::RuletaLaton, 0xC9A2_3F),
            (TipoAmuleto::CajaMusica, 0xE0B8_4C),
            (TipoAmuleto::PrismaSolar, 0x7AD7_F0),
        ];
        for (i, (tipo, col)) in amuletos.iter().enumerate() {
            let ax = 55 + (i as i32) * 115;
            let ay = mapa_h + 70;
            if juego.maletin.activo == *tipo {
                self.circulo_acuarela(ax, ay, 34, 0xF5D7_7F, 220);
            }
            self.circulo_acuarela(ax, ay, 26, *col, 255);
        }

        // Frasco de Luciérnagas
        let fx = 55 + 4 * 115;
        let fy = mapa_h + 70;
        let col_frasco = if juego.maletin.frasco_luciernagas.acoplado_al_tapete {
            0xFFE0_66
        } else {
            0x4F7A_65
        };
        self.circulo_acuarela(fx, fy, 25, col_frasco, 240);
    }
}
