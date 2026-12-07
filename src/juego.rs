//! Bucle principal de «Bahía Montecarlo: Crónicas de la Brújula de Azar» (Anno 1748).
//!
//! Orquesta la tartana «La Fortuna», el archipiélago, la niebla de Montecarlo,
//! el maletín de amuletos, el cuaderno de viaje ilustrado y los encuentros de isla.

use crate::amuletos::{MaletinAmuletos, ResultadoTirada, TipoAmuleto};
use crate::archipielago::{Archipielago, InformeLanzamientoBoyas};
use crate::barco::{TartanaEpoca, VientoLocal};
use crate::encuentros::EstadoEncuentro;

#[derive(Debug, Clone)]
pub struct EntradaCuaderno {
    pub dia: u32,
    pub texto: String,
}

#[derive(Debug, Clone)]
pub struct EstadoJuego {
    pub tiempo_s: f32,
    pub dia_travesia: u32,
    pub monedas_sol: u32,
    pub boyas_disponibles: u32,
    pub barco: TartanaEpoca,
    pub archipielago: Archipielago,
    pub maletin: MaletinAmuletos,
    pub viento_actual: VientoLocal,
    pub encuentro_activo: Option<EstadoEncuentro>,
    pub cuaderno: Vec<EntradaCuaderno>,
    pub archipielago_liberado: bool,
}

impl EstadoJuego {
    pub fn nuevo() -> Self {
        let arch = Archipielago::construir_anno_1748();
        let barco = TartanaEpoca::nueva_en_villa_aurea();
        let viento_actual = barco.viento_en_posicion(0.0, &arch);
        let mut juego = Self {
            tiempo_s: 0.0,
            dia_travesia: 1,
            monedas_sol: 65,
            boyas_disponibles: 80,
            barco,
            archipielago: arch,
            maletin: MaletinAmuletos::nuevo(),
            viento_actual,
            encuentro_activo: None,
            cuaderno: Vec::with_capacity(32),
            archipielago_liberado: false,
        };
        juego.anotar_cuaderno(
            "Día 1 en Villa Áurea: La Calma Gris ha adormecido las islas del horizonte. Lanza boyas de acuarela a la bruma crema para hallar sus costas.",
        );
        juego
    }

    pub fn anotar_cuaderno(&mut self, msg: impl Into<String>) {
        self.cuaderno.push(EntradaCuaderno {
            dia: self.dia_travesia,
            texto: msg.into(),
        });
        if self.cuaderno.len() > 24 {
            self.cuaderno.remove(0);
        }
    }

    pub fn actualizar(&mut self, dt: f32) {
        self.tiempo_s += dt;
        // Cada 55 segundos de navegación apacible avanza un día mediterráneo en el cuaderno
        self.dia_travesia = 1 + (self.tiempo_s / 55.0) as u32;

        self.viento_actual = self
            .barco
            .navegar_paso(dt, self.tiempo_s, &mut self.archipielago);

        // En aguas libres, la brisa marina mece suavemente el Frasco de Luciérnagas
        if !self.viento_actual.bajo_rutina_gris && self.barco.velocidad > 15.0 {
            self.maletin.frasco_luciernagas.carga_luminica =
                (self.maletin.frasco_luciernagas.carga_luminica + dt * 0.018).min(1.0);
        }

        // Rescate automático de cofres sumergidos cuando la tartana pasa sobre ellos
        let mut rescatados = Vec::new();
        for pecio in &mut self.archipielago.pecios {
            if !pecio.rescatado {
                let d2 = (self.barco.x - pecio.x).powi(2) + (self.barco.y - pecio.y).powi(2);
                if d2 <= 42.0 * 42.0 {
                    pecio.rescatado = true;
                    pecio.avistado_con_boyas = true;
                    self.monedas_sol += pecio.doblones;
                    self.boyas_disponibles += 20;
                    rescatados.push((pecio.nombre, pecio.doblones));
                }
            }
        }
        for (nombre, dob) in rescatados {
            self.anotar_cuaderno(format!(
                "¡Izamos a bordo el {}! (+{} Escudos de Sol y +20 boyas de pintura).",
                nombre, dob
            ));
        }

        // En Puerto de Villa Áurea siempre reponemos boyas gratuitamente hasta al menos 60
        if self.barco.isla_en_rango_amarre(&self.archipielago) == Some(0)
            && self.boyas_disponibles < 60
        {
            self.boyas_disponibles = 60;
        }
    }

    pub fn lanzar_boyas(&mut self, x: f32, y: f32, cantidad: usize, radio: f32) -> InformeLanzamientoBoyas {
        // Nunca dejamos al jugador atascado sin boyas: los artesanos del barco tallan boyas de corcho de reserva
        if self.boyas_disponibles < cantidad as u32 {
            if self.monedas_sol >= 5 {
                self.monedas_sol -= 5;
                self.boyas_disponibles += 30;
                self.anotar_cuaderno("Tallamos 30 nuevas boyas de corcho y pigmento a bordo (-5 Escudos de Sol).");
            } else {
                self.boyas_disponibles += 20;
                self.anotar_cuaderno("Las gaviotas amigas del barco nos prestan sus alas para sondear la bruma (+20 boyas).");
            }
        }
        self.boyas_disponibles = self.boyas_disponibles.saturating_sub(cantidad as u32);

        let informe = self.archipielago.lanzar_boyas_montecarlo(
            x,
            y,
            radio,
            cantidad,
            self.tiempo_s,
            &mut self.maletin,
        );
        if !informe.islas_recien_descubiertas.is_empty() || informe.impactos_tesoro > 0 {
            self.anotar_cuaderno(informe.cronica.clone());
        }
        informe
    }

    pub fn atracar_en_isla_cercana(&mut self) -> Option<usize> {
        let id = self.barco.isla_en_rango_amarre(&self.archipielago)?;
        self.barco.aferrar_velas_y_anclar();
        if let Some(isla) = self.archipielago.islas.get_mut(id) {
            isla.descubierta = true;
            let tipo = isla.encuentro;
            let nombre = isla.nombre;
            let (cx, cy, rad) = (isla.cx, isla.cy, isla.radio_base * 1.9);
            self.archipielago.despejar_radio_suave(cx, cy, rad, 1.0);
            self.encuentro_activo = Some(EstadoEncuentro::iniciar(id, tipo));
            self.anotar_cuaderno(format!("Echamos el ancla de hierro en {}.", nombre));
            return Some(id);
        }
        None
    }

    pub fn atracar_en_isla_id(&mut self, id: usize) -> bool {
        if let Some(isla) = self.archipielago.islas.get(id) {
            let (mx, my) = isla.posicion_muelle();
            let d = ((self.barco.x - mx).powi(2) + (self.barco.y - my).powi(2)).sqrt();
            let dc = ((self.barco.x - isla.cx).powi(2) + (self.barco.y - isla.cy).powi(2)).sqrt();
            if d <= 125.0 || dc <= isla.radio_base + 80.0 {
                let tipo = isla.encuentro;
                self.barco.aferrar_velas_y_anclar();
                self.encuentro_activo = Some(EstadoEncuentro::iniciar(id, tipo));
                return true;
            }
        }
        false
    }

    pub fn zarpar_de_isla(&mut self) {
        self.encuentro_activo = None;
    }

    /// Lanza el amuleto activo sobre el tapete de fieltro (ya sea en alta mar o en un encuentro de isla).
    pub fn lanzar_amuleto_en_tapete(&mut self) -> ResultadoTirada {
        if let Some(mut enc) = self.encuentro_activo.take() {
            let estaba_completo = enc.completado_con_exito;
            let tirada = enc.jugar_turno(&mut self.maletin);

            if !estaba_completo && enc.completado_con_exito {
                // ¡Acabamos de romper La Calma Gris en esta isla!
                if let Some(isla) = self.archipielago.islas.get_mut(enc.id_isla) {
                    if isla.afectada_por_rutina_gris {
                        isla.afectada_por_rutina_gris = false;
                        let nombre_isla = isla.nombre;
                        let cx = isla.cx;
                        let cy = isla.cy;
                        let rad = isla.radio_base * 2.8;
                        self.archipielago.despejar_radio_suave(cx, cy, rad, 1.0);
                        self.monedas_sol += 50;
                        self.boyas_disponibles += 35;
                        self.anotar_cuaderno(format!(
                            "¡La Calma Gris se desvanece en {}! El color, la música y el viento vivo regresan (+50 Escudos de Sol, +35 boyas).",
                            nombre_isla
                        ));
                    }
                }
                if self.archipielago.islas_liberadas_conteo() == self.archipielago.islas.len()
                    && !self.archipielago_liberado
                {
                    self.archipielago_liberado = true;
                    self.anotar_cuaderno(
                        "¡VICTORIA EN BAHÍA MONTECARLO! Las siete islas respiran libres de la Rutina Gris bajo un sol dorado.",
                    );
                }
            }

            self.encuentro_activo = Some(enc);
            tirada
        } else {
            let tirada = self.maletin.lanzar_sobre_tapete(false);
            self.anotar_cuaderno(tirada.cronica_corta.clone());
            tirada
        }
    }

    pub fn agitar_amuleto_y_frasco(&mut self, dx: f32, dy: f32) {
        let racha = self.viento_actual.fuerza_nudos * 0.05;
        self.maletin.frasco_luciernagas.agitar(dx, dy, racha);
        if self.maletin.activo == TipoAmuleto::DadoRoble {
            let imp = ((dx.abs() + dy.abs()) * 17.0) as u32 + 37;
            self.maletin.dado_roble.agitar_madera(imp);
        }
    }

    /// Serializador JSON ultraligero sin dependencias externas (0 crates externos).
    pub fn exportar_json(&self) -> String {
        fn esc(s: &str) -> String {
            let mut out = String::with_capacity(s.len() + 8);
            for ch in s.chars() {
                match ch {
                    '"' => out.push_str("\\\""),
                    '\\' => out.push_str("\\\\"),
                    '\n' => out.push_str("\\n"),
                    '\r' => {}
                    c => out.push(c),
                }
            }
            out
        }

        let mut j = String::with_capacity(32_768);
        j.push('{');
        j.push_str(&format!(
            "\"tiempo_s\":{:.2},\"dia\":{},\"monedas_sol\":{},\"boyas\":{},\"liberado\":{},",
            self.tiempo_s,
            self.dia_travesia,
            self.monedas_sol,
            self.boyas_disponibles,
            self.archipielago_liberado
        ));
        j.push_str(&format!(
            "\"islas_descubiertas\":{},\"islas_liberadas\":{},\"islas_total\":{},\"total_boyas_lanzadas\":{},",
            self.archipielago.islas_descubiertas_conteo(),
            self.archipielago.islas_liberadas_conteo(),
            self.archipielago.islas.len(),
            self.archipielago.total_boyas_lanzadas
        ));

        // Barco
        let isla_amarre = self
            .barco
            .isla_en_rango_amarre(&self.archipielago)
            .map(|i| i as isize)
            .unwrap_or(-1);
        j.push_str(&format!(
            "\"barco\":{{\"x\":{:.1},\"y\":{:.1},\"rumbo\":{:.3},\"vel\":{:.1},\"velas\":{:.2},\"timon\":{:.2},\"vela_ang\":{:.3},\"escora\":{:.3},\"isla_amarre\":{},",
            self.barco.x,
            self.barco.y,
            self.barco.rumbo_rad,
            self.barco.velocidad,
            self.barco.despliegue_velas,
            self.barco.timon,
            self.barco.angulo_vela_latina,
            self.barco.escora,
            isla_amarre
        ));
        if let Some((rx, ry)) = self.barco.rumbo_carta {
            j.push_str(&format!("\"destino\":[{:.1},{:.1}],", rx, ry));
        } else {
            j.push_str("\"destino\":null,");
        }
        j.push_str("\"estela\":[");
        for (i, e) in self.barco.estela.iter().enumerate() {
            if i > 0 {
                j.push(',');
            }
            j.push_str(&format!("[{:.1},{:.1},{:.2},{:.1}]", e.x, e.y, e.vida, e.ancho));
        }
        j.push_str("]},");

        // Viento
        j.push_str(&format!(
            "\"viento\":{{\"dir\":{:.3},\"nudos\":{:.1},\"nombre\":\"{}\",\"gris\":{}}},",
            self.viento_actual.direccion_rad,
            self.viento_actual.fuerza_nudos,
            esc(self.viento_actual.nombre_epoca),
            self.viento_actual.bajo_rutina_gris
        ));

        // Maletín y Monóculo
        j.push_str(&format!(
            "\"maletin\":{{\"activo\":\"{}\",\"nombre_activo\":\"{}\",\"desc_activo\":\"{}\",\"nota_monoculo\":\"{}\",\"frasco_acoplado\":{},\"frasco_carga\":{:.2},\"monoculo\":{},\"armonia_pct\":{},\"ciclo_dado\":{},\"sincronia_relojero\":{:.2},",
            self.maletin.activo.codigo(),
            esc(self.maletin.activo.nombre_epoca()),
            esc(self.maletin.activo.descripcion_viajero()),
            esc(self.maletin.activo.nota_monoculo()),
            self.maletin.frasco_luciernagas.acoplado_al_tapete,
            self.maletin.frasco_luciernagas.carga_luminica,
            self.maletin.monoculo_activo,
            self.maletin.armonia_monoculo_pct(),
            self.maletin.dado_roble.longitud_ciclo_detectado.map(|c| c as isize).unwrap_or(-1),
            self.maletin.relojero.sincronia_acustica
        ));
        if let Some(ref ut) = self.maletin.ultima_tirada {
            j.push_str(&format!(
                "\"ultima\":{{\"cara\":{},\"rosa\":{},\"u\":{:.4},\"mezclado\":{},\"predicho\":{},\"cronica\":\"{}\"}},",
                ut.cara_dado_1_6,
                ut.rosa_1_12,
                ut.valor_unitario,
                ut.mezclado_con_luciernagas,
                ut.prediccion_rival_acerto,
                esc(&ut.cronica_corta)
            ));
        } else {
            j.push_str("\"ultima\":null,");
        }
        j.push_str("\"ternas\":[");
        for (i, t) in self.maletin.ternas_monoculo.iter().rev().take(120).enumerate() {
            if i > 0 {
                j.push(',');
            }
            j.push_str(&format!(
                "[{:.4},{:.4},{:.4},\"{}\",{}]",
                t.x,
                t.y,
                t.z,
                t.amuleto.codigo(),
                if t.mezclado { 1 } else { 0 }
            ));
        }
        j.push_str("],\"estados_dado\":[");
        for (i, &st) in self.maletin.dado_roble.historial_estados.iter().rev().take(18).enumerate() {
            if i > 0 {
                j.push(',');
            }
            j.push_str(&format!("{}", st));
        }
        j.push_str("]},");

        // Islas (solo enviamos geometría completa de las descubiertas; las ocultas mantienen el misterio en la bruma)
        j.push_str("\"islas\":[");
        for (idx, isla) in self.archipielago.islas.iter().enumerate() {
            if idx > 0 {
                j.push(',');
            }
            let (mx, my) = isla.posicion_muelle();
            let saludo = if isla.afectada_por_rutina_gris {
                isla.saludo_gris
            } else {
                isla.saludo_liberada
            };
            j.push_str(&format!(
                "{{\"id\":{},\"nombre\":\"{}\",\"subtitulo\":\"{}\",\"personaje\":\"{}\",\"saludo\":\"{}\",\"cx\":{:.1},\"cy\":{:.1},\"r\":{:.1},\"mx\":{:.1},\"my\":{:.1},\"gris\":{},\"descubierta\":{},\"hits_mc\":{},\"area_mc\":{:.2},\"area_real\":{:.2},\"tipo\":\"{}\",\"costa\":[",
                isla.id,
                esc(isla.nombre),
                esc(isla.subtitulo_epoca),
                esc(isla.personaje),
                esc(saludo),
                isla.cx,
                isla.cy,
                isla.radio_base,
                mx,
                my,
                isla.afectada_por_rutina_gris,
                isla.descubierta,
                isla.impactos_tierra_mc,
                isla.area_estimada_mc,
                isla.area_real_leguas2,
                isla.encuentro.codigo()
            ));
            if isla.descubierta {
                let poly = isla.poligono_costa(40);
                for (pi, (px, py)) in poly.iter().enumerate() {
                    if pi > 0 {
                        j.push(',');
                    }
                    j.push_str(&format!("[{:.1},{:.1}]", px, py));
                }
            }
            j.push_str("]}");
        }
        j.push_str("],");

        // Pecios (solo los avistados o rescatados)
        j.push_str("\"pecios\":[");
        let mut primero_p = true;
        for p in &self.archipielago.pecios {
            if p.avistado_con_boyas || p.rescatado {
                if !primero_p {
                    j.push(',');
                }
                primero_p = false;
                j.push_str(&format!(
                    "{{\"id\":{},\"nombre\":\"{}\",\"x\":{:.1},\"y\":{:.1},\"doblones\":{},\"rescatado\":{}}}",
                    p.id,
                    esc(p.nombre),
                    p.x,
                    p.y,
                    p.doblones,
                    p.rescatado
                ));
            }
        }
        j.push_str("],");

        // Manchas de boyas de acuarela (últimas 650 para suavidad de red)
        j.push_str("\"boyas_mapa\":[");
        let total_m = self.archipielago.manchas_boyas.len();
        let inicio_m = total_m.saturating_sub(650);
        for (i, m) in self.archipielago.manchas_boyas[inicio_m..].iter().enumerate() {
            if i > 0 {
                j.push(',');
            }
            j.push_str(&format!(
                "[{:.1},{:.1},\"{}\",{:.1}]",
                m.x,
                m.y,
                m.pigmento.codigo(),
                m.radio
            ));
        }
        j.push_str("],");

        // Encuentro activo (si está amarrado en puerto)
        if let Some(ref enc) = self.encuentro_activo {
            j.push_str(&format!(
                "\"encuentro\":{{\"id_isla\":{},\"tipo\":\"{}\",\"titulo\":\"{}\",\"objetivo\":\"{}\",\"prog_j\":{},\"meta_j\":{},\"prog_g\":{},\"meta_g\":{},\"exito\":{},\"narrativa\":\"{}\",\"pista\":\"{}\",\"sectores\":[{},{},{},{},{},{}]}},",
                enc.id_isla,
                enc.tipo.codigo(),
                esc(enc.titulo),
                esc(enc.objetivo_corto),
                enc.progreso_jugador,
                enc.meta_jugador,
                enc.progreso_gris,
                enc.meta_gris,
                enc.completado_con_exito,
                esc(&enc.narrativa_turno),
                esc(&enc.pista_sutil),
                enc.sectores_visitados[0],
                enc.sectores_visitados[1],
                enc.sectores_visitados[2],
                enc.sectores_visitados[3],
                enc.sectores_visitados[4],
                enc.sectores_visitados[5]
            ));
        } else {
            j.push_str("\"encuentro\":null,");
        }

        // Rejilla compacta de niebla crema (120x80 codificada en nibbles hex 0..f = 9600 bytes)
        j.push_str("\"niebla_cols\":120,\"niebla_filas\":80,\"niebla_hex\":\"");
        for &cl in &self.archipielago.niebla_claridad {
            let nib = ((cl.clamp(0.0, 1.0) * 15.0).round() as u8).min(15);
            let ch = match nib {
                0..=9 => (b'0' + nib) as char,
                _ => (b'a' + (nib - 10)) as char,
            };
            j.push(ch);
        }
        j.push_str("\",");

        // Cuaderno de viaje
        j.push_str("\"cuaderno\":[");
        for (i, c) in self.cuaderno.iter().rev().take(8).enumerate() {
            if i > 0 {
                j.push(',');
            }
            j.push_str(&format!("{{\"dia\":{},\"texto\":\"{}\"}}", c.dia, esc(&c.texto)));
        }
        j.push_str("]}");
        j
    }
}
