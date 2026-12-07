//! Encuentros y Minijuegos Táctiles de las Islas (Anno 1748).
//!
//! Cada isla propone un juguete corto donde la personalidad real de cada amuleto
//! se siente en las manos sin necesidad de explicar fórmulas:
//! - El Pescador necesita cubrir sectores variados sin repetir el mismo rincón.
//! - La Regata de Barquitos premia ráfagas audaces (¡incluso aprovechar una buena racha del dado viejo!).
//! - El Marqués del Café memoriza parejas repetidas y cadencias rígidas.
//! - El Cofre Genovés exige abrir 3 pestillos sin caer en repetición mecánica.
//! - El Jardín de Limoneros despierta sus 4 acequias con chispas vivas de luciérnaga.
//! - El Relojero Ciego del Faro clona en tiempo real los 624 cilindros de la Caja de Música
//!   hasta que el jugador mezcla entropía física del Frasco de Luciérnagas o usa el Prisma del Sol.

use crate::amuletos::{MaletinAmuletos, ResultadoTirada, TipoAmuleto};
use crate::archipielago::TipoEncuentroIsla;

#[derive(Debug, Clone)]
pub struct EstadoEncuentro {
    pub id_isla: usize,
    pub tipo: TipoEncuentroIsla,
    pub titulo: &'static str,
    pub objetivo_corto: &'static str,
    pub progreso_jugador: u32,
    pub meta_jugador: u32,
    pub progreso_gris: u32,
    pub meta_gris: u32,
    pub sectores_visitados: [bool; 6],
    pub historial_caras: Vec<u8>,
    pub completado_con_exito: bool,
    pub narrativa_turno: String,
    pub pista_sutil: String,
}

impl EstadoEncuentro {
    pub fn iniciar(id_isla: usize, tipo: TipoEncuentroIsla) -> Self {
        match tipo {
            TipoEncuentroIsla::PuertoNatal => Self {
                id_isla,
                tipo,
                titulo: "Taberna «El Astrolabio» — Puerto de Villa Áurea",
                objetivo_corto: "Descansa, prueba tus amuletos sobre el fieltro o recarga luciérnagas con la brisa del puerto.",
                progreso_jugador: 1,
                meta_jugador: 1,
                progreso_gris: 0,
                meta_gris: 10,
                sectores_visitados: [true; 6],
                historial_caras: Vec::new(),
                completado_con_exito: true,
                narrativa_turno: "La Capitana Sofía te sirve limonada tibia junto a las cartas marinas. Tu tartana está lista para zarpar.".to_string(),
                pista_sutil: "Elige cualquier rumbo en la niebla crema y lanza boyas de acuarela desde cubierta.".to_string(),
            },
            TipoEncuentroIsla::BancosPescador => Self {
                id_isla,
                tipo,
                titulo: "Almadraba de San Telmo — Bancos Impredecibles",
                objetivo_corto: "Lanza la red a 5 caladeros distintos (caras 1 a 6) antes de que la marea gris agote 8 lances.",
                progreso_jugador: 0,
                meta_jugador: 5,
                progreso_gris: 0,
                meta_gris: 8,
                sectores_visitados: [false; 6],
                historial_caras: Vec::new(),
                completado_con_exito: false,
                narrativa_turno: "Don Cipriano prepara las redes de cáñamo: «¡Sorprended al cardumen en cinco aguas distintas!»".to_string(),
                pista_sutil: "Si un dado viejo se encapricha con los mismos dos números, agítalo o combínalo con el frasco.".to_string(),
            },
            TipoEncuentroIsla::RegataBarquitos => Self {
                id_isla,
                tipo,
                titulo: "Regata de Galeones de Papel",
                objetivo_corto: "Impulsa tu barquito de pergamino hasta 18 codos antes que la Barcaza Gris (que avanza siempre 4).",
                progreso_jugador: 0,
                meta_jugador: 18,
                progreso_gris: 0,
                meta_gris: 18,
                sectores_visitados: [false; 6],
                historial_caras: Vec::new(),
                completado_con_exito: false,
                narrativa_turno: "Los grumetes sueltan los barquitos de papel doblado sobre el canal de piedra.".to_string(),
                pista_sutil: "Una buena racha alta —o agitar las luciérnagas para sumar brisa viva (+2)— deja atrás al péndulo gris.".to_string(),
            },
            TipoEncuentroIsla::CafeTahures => Self {
                id_isla,
                tipo,
                titulo: "Café «La Rosa de los Vientos» — Duelo con el Marqués",
                objetivo_corto: "Gana 4 manos sorprendentes antes de que el Marqués adivine 4 de tus tiradas.",
                progreso_jugador: 0,
                meta_jugador: 4,
                progreso_gris: 0,
                meta_gris: 4,
                sectores_visitados: [false; 6],
                historial_caras: Vec::new(),
                completado_con_exito: false,
                narrativa_turno: "El Marqués apoya su tabaquera de plata sobre el fieltro: «Veamos si vuestra fortuna tiene espíritu propio.»".to_string(),
                pista_sutil: "El Marqués caza al vuelo bucles del dado viejo y rigideces de la ruleta barata tras un par de lances.".to_string(),
            },
            TipoEncuentroIsla::CofreGenoves => Self {
                id_isla,
                tipo,
                titulo: "Arcón Naval del Almirante Doria",
                objetivo_corto: "Abre los 3 pestillos seguidos con tres caras distintas y sin repetir cadencia mecánica.",
                progreso_jugador: 0,
                meta_jugador: 3,
                progreso_gris: 0,
                meta_gris: 6,
                sectores_visitados: [false; 6],
                historial_caras: Vec::new(),
                completado_con_exito: false,
                narrativa_turno: "Tres cerraduras de bronce aguardan sobre la madera salina del siglo XVII.".to_string(),
                pista_sutil: "Si sale una cara ya usada en los pestillos abiertos, el resorte genovés retrocede un paso.".to_string(),
            },
            TipoEncuentroIsla::JardinLimoneros => Self {
                id_isla,
                tipo,
                titulo: "Acequias Cantoras del Jardín de Azahar",
                objetivo_corto: "Despierta las 4 fuentes del invernadero con tiradas vivas y luminosas.",
                progreso_jugador: 0,
                meta_jugador: 4,
                progreso_gris: 0,
                meta_gris: 7,
                sectores_visitados: [false; 6],
                historial_caras: Vec::new(),
                completado_con_exito: false,
                narrativa_turno: "Doña Clara abre las compuertas de cerámica vidriada entre limoneros dormidos.".to_string(),
                pista_sutil: "Acoplar el Frasco de Luciérnagas o el Prisma Solar despierta dos chorros cantarines de golpe.".to_string(),
            },
            TipoEncuentroIsla::FaroRelojero => Self {
                id_isla,
                tipo,
                titulo: "La Cámara del Péndulo — Maestro Horacio",
                objetivo_corto: "Logra 4 campanadas impredecibles antes de que la trompetilla del Relojero adivine 4 jugadas.",
                progreso_jugador: 0,
                meta_jugador: 4,
                progreso_gris: 0,
                meta_gris: 4,
                sectores_visitados: [false; 6],
                historial_caras: Vec::new(),
                completado_con_exito: false,
                narrativa_turno: "Maestro Horacio alza su trompetilla de latón hacia tu tapete: «¡Haced sonar vuestros juguetes, navegante!»".to_string(),
                pista_sutil: "Incluso la Caja de Música Dorada será clonada por su oído experto... salvo que la limpies con el Frasco de Luciérnagas o uses el Prisma del Sol.".to_string(),
            },
        }
    }

    /// Ejecuta una jugada del amuleto activo dentro del encuentro de la isla.
    pub fn jugar_turno(&mut self, maletin: &mut MaletinAmuletos) -> ResultadoTirada {
        if self.completado_con_exito && self.tipo != TipoEncuentroIsla::PuertoNatal {
            return maletin.lanzar_sobre_tapete(false);
        }

        // En el Faro, si el jugador usa la Caja de Música SIN luciérnagas,
        // tras la primera campanada la trompetilla acústica de Horacio escucha los 624 cilindros internos!
        let es_faro = self.tipo == TipoEncuentroIsla::FaroRelojero;
        if es_faro
            && maletin.activo == TipoAmuleto::CajaMusica
            && !maletin.frasco_luciernagas.acoplado_al_tapete
            && maletin.relojero.sincronia_acustica < 1.0
            && !self.historial_caras.is_empty()
        {
            let rafaga = maletin.caja_musica.espiar_rafaga_para_relojero(624);
            for w in rafaga {
                maletin.relojero.escuchar_palabra_mt(w);
            }
        }

        let tirada = maletin.lanzar_sobre_tapete(es_faro);
        let cara = tirada.cara_dado_1_6;
        let idx_sector = (cara as usize).saturating_sub(1).min(5);

        match self.tipo {
            TipoEncuentroIsla::PuertoNatal => {
                maletin.frasco_luciernagas.carga_luminica =
                    (maletin.frasco_luciernagas.carga_luminica + 0.20).min(1.0);
                self.narrativa_turno = format!(
                    "Sobre la mesa de caoba de la taberna pruebas tu {}: sale un {}. Las luciérnagas descansan alegres.",
                    tirada.amuleto.nombre_epoca(),
                    cara
                );
            }
            TipoEncuentroIsla::BancosPescador => {
                self.progreso_gris += 1;
                if !self.sectores_visitados[idx_sector] {
                    self.sectores_visitados[idx_sector] = true;
                    self.progreso_jugador += 1;
                    self.narrativa_turno = format!(
                        "¡Lance al caladero {}! Las redes brillan repletas de sardinas de plata ({}/{}).",
                        cara, self.progreso_jugador, self.meta_jugador
                    );
                } else {
                    self.narrativa_turno = format!(
                        "La red vuelve a caer en el caladero {}, ya vacío. Don Cipriano suspira: «¡Esa racha se repite, capitán!»",
                        cara
                    );
                }
                if self.progreso_jugador >= self.meta_jugador {
                    self.completado_con_exito = true;
                    self.narrativa_turno = "¡Cestas llenas! El Arrecife de San Telmo recobra sus aguas turquesas y danzarinas.".to_string();
                } else if self.progreso_gris >= self.meta_gris {
                    // Reinicio amable y acogedor (sin castigo punitivo: estilo cozy)
                    self.progreso_jugador = 0;
                    self.progreso_gris = 0;
                    self.sectores_visitados = [false; 6];
                    self.narrativa_turno = "El banco de peces se escurrió con la marea gris. ¡Probemos otra combinación de amuletos en un nuevo lance!".to_string();
                }
            }
            TipoEncuentroIsla::RegataBarquitos => {
                let bono_brisa = if tirada.mezclado_con_luciernagas
                    || tirada.amuleto == TipoAmuleto::PrismaSolar
                    || cara != 4
                {
                    1
                } else {
                    0
                };
                let avance = (cara as u32) + bono_brisa;
                self.progreso_jugador = (self.progreso_jugador + avance).min(self.meta_jugador);
                if self.progreso_jugador >= self.meta_jugador {
                    self.completado_con_exito = true;
                    self.narrativa_turno = format!(
                        "¡Ráfaga gloriosa de {} codos! Tu galeón de papel cruza primero el arco de piedra entre vítores.",
                        avance
                    );
                } else {
                    self.progreso_gris = (self.progreso_gris + 4).min(self.meta_gris);
                    if self.progreso_gris >= self.meta_gris {
                        self.progreso_jugador = 0;
                        self.progreso_gris = 0;
                        self.narrativa_turno = "La Barcaza Gris llegó al puente con su paso de metrónomo (4-4-4). ¡Los grumetes doblan otro barquito para la revancha!".to_string();
                    } else {
                        self.narrativa_turno = format!(
                            "Tu velero de papel vuela {} codos ({}/{}); la Barcaza Gris avanza sus monótonos 4 ({}/{}).",
                            avance, self.progreso_jugador, self.meta_jugador, self.progreso_gris, self.meta_gris
                        );
                    }
                }
            }
            TipoEncuentroIsla::CafeTahures => {
                let repetida = self.historial_caras.last().copied() == Some(cara);
                let marques_adivina = !tirada.mezclado_con_luciernagas
                    && match tirada.amuleto {
                        TipoAmuleto::DadoRoble => {
                            repetida || maletin.dado_roble.longitud_ciclo_detectado.is_some()
                        }
                        TipoAmuleto::RuletaLaton => {
                            // El Marqués nota rápido las parejas rígidas de la ruleta barata tras 2 tiradas
                            self.historial_caras.len() >= 2 && (cara % 2 == self.historial_caras[self.historial_caras.len() - 1] % 2)
                        }
                        TipoAmuleto::CajaMusica | TipoAmuleto::PrismaSolar => false,
                    };

                if marques_adivina {
                    self.progreso_gris += 1;
                    self.narrativa_turno = format!(
                        "El Marqués sonríe antes de que el amuleto repose: «Sabía que saldría un {}. Vuestro objeto tiene costumbres fijas.»",
                        cara
                    );
                } else {
                    self.progreso_jugador += 1;
                    self.narrativa_turno = format!(
                        "¡Un {} inesperado! El Marqués alza la ceja maravillado: «¡Imposible prever ese giro!» ({}/{})",
                        cara, self.progreso_jugador, self.meta_jugador
                    );
                }

                if self.progreso_jugador >= self.meta_jugador {
                    self.completado_con_exito = true;
                    self.narrativa_turno = "¡El Café entero brinda con vino dulce! La música y la conversación impredecible vuelven a Villa de Santa Lucía.".to_string();
                } else if self.progreso_gris >= self.meta_gris {
                    self.progreso_jugador = 0;
                    self.progreso_gris = 0;
                    self.historial_caras.clear();
                    self.narrativa_turno = "El Marqués ganó esta ronda leyendo tus mañas. «¡Cambiad de amuleto o agitad esas luciérnagas, capitán!»".to_string();
                }
            }
            TipoEncuentroIsla::CofreGenoves => {
                self.progreso_gris += 1;
                let ultimas_abiertas = &self.historial_caras;
                if ultimas_abiertas.contains(&cara) {
                    self.progreso_jugador = self.progreso_jugador.saturating_sub(1);
                    self.historial_caras.pop();
                    self.narrativa_turno = format!(
                        "¡Chasquido metálico! El número {} repite una muesca anterior y un pestillo genovés vuelve a cerrarse.",
                        cara
                    );
                } else {
                    self.progreso_jugador += 1;
                    self.historial_caras.push(cara);
                    self.narrativa_turno = format!(
                        "¡Pestillo {} desbloqueado con la muesca {}! ({}/{})",
                        self.progreso_jugador, cara, self.progreso_jugador, self.meta_jugador
                    );
                }

                if self.progreso_jugador >= self.meta_jugador {
                    self.completado_con_exito = true;
                    self.narrativa_turno = "¡El arcón del Almirante Doria se abre revelando doblones antiguos y cartas estelares!".to_string();
                } else if self.progreso_gris >= self.meta_gris {
                    self.progreso_jugador = 0;
                    self.progreso_gris = 0;
                    self.historial_caras.clear();
                    self.narrativa_turno = "Los resortes del cofre se reajustaron. ¡Probemos una secuencia fresca sin repeticiones!".to_string();
                }
            }
            TipoEncuentroIsla::JardinLimoneros => {
                self.progreso_gris += 1;
                let impulso = if tirada.mezclado_con_luciernagas || tirada.amuleto == TipoAmuleto::PrismaSolar {
                    2
                } else if self.historial_caras.last().copied() != Some(cara) {
                    1
                } else {
                    0
                };
                self.progreso_jugador = (self.progreso_jugador + impulso).min(self.meta_jugador);
                if impulso == 0 {
                    self.narrativa_turno = format!(
                        "La gota {} repite el compás gris y la acequia sigue adormecida.",
                        cara
                    );
                } else {
                    self.narrativa_turno = format!(
                        "¡El agua canta con tono {} y despierta {} fuente(s) entre flores de azahar! ({}/{})",
                        cara, impulso, self.progreso_jugador, self.meta_jugador
                    );
                }

                if self.progreso_jugador >= self.meta_jugador {
                    self.completado_con_exito = true;
                    maletin.frasco_luciernagas.carga_luminica = 1.0;
                    self.narrativa_turno = "¡Todo el invernadero florece de golpe! Nuevas luciérnagas doradas llenan tu frasco hasta el borde.".to_string();
                } else if self.progreso_gris >= self.meta_gris {
                    self.progreso_jugador = 0;
                    self.progreso_gris = 0;
                    self.narrativa_turno = "La bruma gris adormeció las acequias. ¡Agita tu Frasco de Luciérnagas y acóplalo en el tapete!".to_string();
                }
            }
            TipoEncuentroIsla::FaroRelojero => {
                if tirada.prediccion_rival_acerto {
                    self.progreso_gris += 1;
                    let motivo = if tirada.amuleto == TipoAmuleto::CajaMusica {
                        "«¡Escuché los 624 clics de vuestra Caja de Música y cloné su cilindro entero! Sabía que saldría ese número.»"
                    } else {
                        "«¡Demasiado mecánico, navegante! Mi péndulo adivinó vuestra mano sin esfuerzo.»"
                    };
                    self.narrativa_turno = format!(
                        "Maestro Horacio bloquea tu {} con exactitud escalofriante: {}",
                        cara, motivo
                    );
                } else {
                    self.progreso_jugador += 1;
                    self.narrativa_turno = format!(
                        "¡Campanada de luz ({})! La trompetilla de Horacio tiembla desconcertada: «¿Qué brisa viva ha roto mis cálculos?» ({}/{})",
                        cara, self.progreso_jugador, self.meta_jugador
                    );
                }

                if self.progreso_jugador >= self.meta_jugador {
                    self.completado_con_exito = true;
                    self.narrativa_turno = "¡LA CALMA GRIS SE DISIPA! La lente del Faro irradia oro y turquesa sobre toda Bahía Montecarlo.".to_string();
                } else if self.progreso_gris >= self.meta_gris {
                    self.progreso_jugador = 0;
                    self.progreso_gris = 0;
                    self.narrativa_turno = "Horacio anticipó cuatro jugadas seguidas. Pista: ¡Agita el Frasco de Luciérnagas y acóplalo a tu amuleto, o usa el Prisma del Sol!".to_string();
                }
            }
        }

        if self.tipo != TipoEncuentroIsla::CofreGenoves {
            self.historial_caras.push(cara);
            if self.historial_caras.len() > 24 {
                self.historial_caras.remove(0);
            }
        }

        tirada
    }
}
