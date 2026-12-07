//! Servidor de Simulación Autoritativo en Rust para «Bahía Montecarlo (Anno 1748)».
//!
//! Ejecuta toda la física naval de la tartana, los 5 algoritmos históricos de aleatoriedad,
//! el muestreo de Montecarlo, el clonador de estado del Relojero Ciego y los minijuegos
//! nativamente en Rust, sirviendo la mesa interactiva de Acuarela, Madera y Latón en HTTP.

use bahia_montecarlo::amuletos::TipoAmuleto;
use bahia_montecarlo::juego::EstadoJuego;
use std::collections::HashMap;
use std::env;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const HTML_MESA_CAPITAN: &str = include_str!("../../assets/web_ui.html");

fn parsear_query(qs: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for par in qs.split('&') {
        if par.is_empty() {
            continue;
        }
        let mut it = par.splitn(2, '=');
        let k = it.next().unwrap_or("").to_string();
        let v = it.next().unwrap_or("").to_string();
        if !k.is_empty() {
            map.insert(k, v);
        }
    }
    map
}

fn responder_http(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) {
    let cabecera = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        status,
        content_type,
        body.len()
    );
    let _ = stream.write_all(cabecera.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

fn atender_conexion(mut stream: TcpStream, juego_arc: Arc<Mutex<EstadoJuego>>) {
    let _ = stream.set_read_timeout(Some(Duration::from_millis(1500)));
    let mut buf = [0u8; 4096];
    let leidos = match stream.read(&mut buf) {
        Ok(n) if n > 0 => n,
        _ => return,
    };

    let req = String::from_utf8_lossy(&buf[..leidos]);
    let primera_linea = req.lines().next().unwrap_or("");
    let partes: Vec<&str> = primera_linea.split_whitespace().collect();
    if partes.len() < 2 {
        return;
    }

    let ruta_completa = partes[1];
    let (ruta, qs) = match ruta_completa.split_once('?') {
        Some((r, q)) => (r, q),
        None => (ruta_completa, ""),
    };
    let params = parsear_query(qs);

    if ruta == "/" || ruta == "/index.html" {
        responder_http(
            &mut stream,
            "200 OK",
            "text/html; charset=utf-8",
            HTML_MESA_CAPITAN.as_bytes(),
        );
        return;
    }

    let mut juego = match juego_arc.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };

    match ruta {
        "/api/state" => {}
        "/api/navegar" => {
            if let (Some(xs), Some(ys)) = (params.get("x"), params.get("y")) {
                if let (Ok(x), Ok(y)) = (xs.parse::<f32>(), ys.parse::<f32>()) {
                    if juego.encuentro_activo.is_some() {
                        juego.zarpar_de_isla();
                    }
                    juego.barco.trazar_rumbo_carta(x, y);
                }
            }
        }
        "/api/timon" => {
            let t = params
                .get("t")
                .and_then(|s| s.parse::<f32>().ok())
                .unwrap_or(0.0);
            let dv = params
                .get("dv")
                .and_then(|s| s.parse::<f32>().ok())
                .unwrap_or(0.0);
            juego.barco.rumbo_carta = None;
            juego.barco.timon = t.clamp(-1.0, 1.0);
            juego.barco.despliegue_velas = (juego.barco.despliegue_velas + dv).clamp(0.0, 1.0);
        }
        "/api/boyas" => {
            let x = params
                .get("x")
                .and_then(|s| s.parse::<f32>().ok())
                .unwrap_or(juego.barco.x + 150.0);
            let y = params
                .get("y")
                .and_then(|s| s.parse::<f32>().ok())
                .unwrap_or(juego.barco.y);
            let n = params
                .get("n")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(18)
                .clamp(1, 60);
            let _ = juego.lanzar_boyas(x, y, n, 155.0);
        }
        "/api/amuleto" => {
            if let Some(cod) = params.get("tipo") {
                if let Some(tipo) = TipoAmuleto::desde_codigo(cod) {
                    juego.maletin.seleccionar_amuleto(tipo);
                }
            }
        }
        "/api/frasco_toggle" => {
            juego.maletin.frasco_luciernagas.acoplado_al_tapete =
                !juego.maletin.frasco_luciernagas.acoplado_al_tapete;
            let est = if juego.maletin.frasco_luciernagas.acoplado_al_tapete {
                "Conectamos el Frasco de Luciérnagas al tapete: sus destellos limpiarán las mañas de cualquier amuleto."
            } else {
                "Separamos el Frasco de Luciérnagas del tapete."
            };
            juego.anotar_cuaderno(est);
        }
        "/api/agitar" => {
            let dx = params
                .get("dx")
                .and_then(|s| s.parse::<f32>().ok())
                .unwrap_or(28.0);
            let dy = params
                .get("dy")
                .and_then(|s| s.parse::<f32>().ok())
                .unwrap_or(-22.0);
            juego.agitar_amuleto_y_frasco(dx, dy);
        }
        "/api/lanzar_tapete" => {
            let _ = juego.lanzar_amuleto_en_tapete();
        }
        "/api/atracar" => {
            let _ = juego.atracar_en_isla_cercana();
        }
        "/api/zarpar" => {
            juego.zarpar_de_isla();
        }
        "/api/monoculo" => {
            juego.maletin.monoculo_activo = !juego.maletin.monoculo_activo;
        }
        "/api/reiniciar" => {
            *juego = EstadoJuego::nuevo();
        }
        _ => {
            responder_http(&mut stream, "404 Not Found", "text/plain", b"No hallado");
            return;
        }
    }

    let json = juego.exportar_json();
    drop(juego);
    responder_http(
        &mut stream,
        "200 OK",
        "application/json; charset=utf-8",
        json.as_bytes(),
    );
}

fn main() {
    let puerto: u16 = env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(8080);

    let dir = format!("0.0.0.0:{}", puerto);
    let listener = TcpListener::bind(&dir).expect("No se pudo abrir el puerto del servidor Rust");
    println!(
        "⚓ Bahía Montecarlo (Anno 1748) — Motor Rust escuchando en http://localhost:{}",
        puerto
    );

    let juego = Arc::new(Mutex::new(EstadoJuego::nuevo()));

    // Hilo de física naval de época a 30 Hz constantes
    let juego_fisica = Arc::clone(&juego);
    thread::spawn(move || {
        let mut ultimo = Instant::now();
        loop {
            thread::sleep(Duration::from_millis(33));
            let ahora = Instant::now();
            let dt = (ahora - ultimo).as_secs_f32().min(0.1);
            ultimo = ahora;
            if let Ok(mut g) = juego_fisica.lock() {
                g.actualizar(dt);
            }
        }
    });

    for stream in listener.incoming().flatten() {
        let j = Arc::clone(&juego);
        thread::spawn(move || {
            atender_conexion(stream, j);
        });
    }
}
