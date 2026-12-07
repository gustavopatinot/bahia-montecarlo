//! Motor principal de «Bahía Montecarlo: Crónicas de la Brújula de Azar» (Anno 1748).
//!
//! Diseñado en Rust puro sin dependencias pesadas para correr a 60+ FPS con < 25 MB de RAM
//! en portátiles modestos, Steam Deck y equipos sin GPU dedicada.

pub mod amuletos;
pub mod archipielago;
pub mod barco;
pub mod encuentros;
pub mod juego;
pub mod render_sw;

#[cfg(test)]
mod tests {
    use super::amuletos::*;
    use super::archipielago::*;
    use super::juego::*;

    #[test]
    fn test_dado_roble_von_neumann_bucle_corto() {
        // 6100^2 = 37_2100_00 -> 2100 -> 4100 -> 8100 -> 6100 (ciclo clásico de longitud 4)
        let mut dado = DadoRoble::nuevo(5100); // (5100 % 9000) + 1000 = 6100
        assert_eq!(dado.semilla_actual, 6100);
        assert_eq!(dado.siguiente_u16(), 2100);
        assert_eq!(dado.siguiente_u16(), 4100);
        assert_eq!(dado.siguiente_u16(), 8100);
        assert_eq!(dado.siguiente_u16(), 6100);
        assert_eq!(dado.longitud_ciclo_detectado, Some(4));
    }

    #[test]
    fn test_ruleta_laton_15_planos_marsaglia() {
        let mut ruleta = RuletaLaton::nueva(17481);
        let mut u0 = ruleta.siguiente_unitario();
        let mut u1 = ruleta.siguiente_unitario();
        let mut planos_vistos = std::collections::BTreeSet::new();

        for _ in 0..1000 {
            let u2 = ruleta.siguiente_unitario();
            // Combinación lineal de Marsaglia: 9*u0 - 6*u1 + u2 debe ser un entero exacto
            let comb = 9.0 * (u0 as f64) - 6.0 * (u1 as f64) + (u2 as f64);
            let error_entero = (comb - comb.round()).abs();
            assert!(
                error_entero < 1e-4,
                "La terna de RANDU se salió de los hiperplanos de Marsaglia: err={}",
                error_entero
            );
            planos_vistos.insert(RuletaLaton::indice_plano_marsaglia(u0, u1, u2));
            u0 = u1;
            u1 = u2;
        }
        assert!(
            planos_vistos.len() <= 15 && planos_vistos.len() >= 10,
            "Se esperaban hasta 15 planos paralelos de Marsaglia, obtenidos: {}",
            planos_vistos.len()
        );
    }

    #[test]
    fn test_caja_musica_mt19937_clonado_exacto_y_ruptura_con_luciernagas() {
        let mut caja = CajaMusicaMt19937::nueva(1748);
        let mut relojero = ObservadorRelojero::nuevo();

        // El Relojero Ciego escucha 624 notas consecutivas
        for _ in 0..624 {
            let nota = caja.siguiente_u32();
            assert_eq!(CajaMusicaMt19937::temper(CajaMusicaMt19937::untemper(nota)), nota);
            relojero.escuchar_palabra_mt(nota);
        }
        assert!((relojero.sincronia_acustica - 1.0).abs() < 1e-6);

        // Ahora predice con 100% de exactitud las siguientes 50 palabras de 32 bits
        for _ in 0..50 {
            let prediccion = relojero.predecir_siguiente_mt().expect("Clon activo");
            let real = caja.siguiente_u32();
            assert_eq!(prediccion, real, "El clon de MT19937 debe predecir exactamente cada nota");
            relojero.escuchar_palabra_mt(real);
        }

        // Al agitar y acoplar el Frasco de Luciérnagas, el clon del Relojero queda ciego al instante
        let mut frasco = FrascoLuciernagas::nuevo();
        frasco.agitar(42.5, -19.3, 1.4);
        let pred_antes = relojero.predecir_siguiente_mt().unwrap();
        caja.resembrar_con_entropia(frasco.extraer_chispa_u64());
        let real_mezclado = caja.siguiente_u32();
        assert_ne!(pred_antes, real_mezclado);
        relojero.escuchar_palabra_mt(real_mezclado);
        assert_eq!(relojero.sincronia_acustica, 0.0);
    }

    #[test]
    fn test_muestreo_montecarlo_descubre_isla_y_estima_area() {
        let mut arch = Archipielago::construir_anno_1748();
        let mut maletin = MaletinAmuletos::nuevo();
        maletin.seleccionar_amuleto(TipoAmuleto::CajaMusica);

        // Apuntamos a la zona de Arrecife de San Telmo (isla 1, inicialmente oculta)
        let cx = arch.islas[1].cx;
        let cy = arch.islas[1].cy;
        let area_real = arch.islas[1].area_real_leguas2;
        assert!(!arch.islas[1].descubierta);

        let inf = arch.lanzar_boyas_montecarlo(cx, cy, 170.0, 220, 10.0, &mut maletin);
        assert!(inf.impactos_tierra >= 14);
        assert!(arch.islas[1].descubierta);

        let est = arch.islas[1].area_estimada_mc;
        let error_rel = ((est - area_real) / area_real).abs();
        assert!(
            error_rel < 0.28,
            "Estimación de Montecarlo ({:.2}) debe aproximar el área real ({:.2})",
            est,
            area_real
        );
    }

    #[test]
    fn test_navegacion_tartana_y_duelo_faro_con_luciernagas() {
        let mut juego = EstadoJuego::nuevo();
        juego.barco.trazar_rumbo_carta(750.0, 620.0);
        for _ in 0..30 {
            juego.actualizar(0.05);
        }
        assert!(juego.barco.velocidad > 10.0);

        // Simulamos arribar al Faro del Relojero Ciego (isla 6)
        let (mx, my) = juego.archipielago.islas[6].posicion_muelle();
        juego.barco.x = mx;
        juego.barco.y = my;
        assert_eq!(juego.atracar_en_isla_cercana(), Some(6));

        // Con Caja de Música acoplada al Frasco de Luciérnagas vencemos al Relojero Ciego en 4 turnos
        juego.maletin.seleccionar_amuleto(TipoAmuleto::CajaMusica);
        juego.maletin.frasco_luciernagas.acoplado_al_tapete = true;
        juego.maletin.frasco_luciernagas.carga_luminica = 1.0;

        for _ in 0..4 {
            let res = juego.lanzar_amuleto_en_tapete();
            assert!(!res.prediccion_rival_acerto);
        }
        assert!(!juego.archipielago.islas[6].afectada_por_rutina_gris);
    }
}
