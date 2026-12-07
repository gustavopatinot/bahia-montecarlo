//! Cliente Nativo de Escritorio para Steam / Linux / Steam Deck (X11 FFI directo, 0 crates externos).
//!
//! Demuestra el objetivo de hardware ultramodesto:
//! - Binario nativo < 1.5 MB
//! - Consumo de RAM < 20 MB
//! - Renderizado 2D por software a > 120 FPS en portátiles antiguos sin GPU dedicada.
//! - Incluye modo `--bench` para verificar FPS, tiempo de simulación y huella de memoria en consola.

use bahia_montecarlo::amuletos::TipoAmuleto;
use bahia_montecarlo::archipielago::{MUNDO_ALTO, MUNDO_ANCHO};
use bahia_montecarlo::juego::EstadoJuego;
use bahia_montecarlo::render_sw::LienzoAcuarela;
use std::env;
use std::ffi::{c_char, c_int, c_long, c_uchar, c_uint, c_ulong, c_void, CString};
use std::ptr;
use std::thread;
use std::time::{Duration, Instant};

#[repr(C)]
struct XImage {
    width: c_int,
    height: c_int,
    xoffset: c_int,
    format: c_int,
    data: *mut c_char,
    byte_order: c_int,
    bitmap_unit: c_int,
    bitmap_bit_order: c_int,
    bitmap_pad: c_int,
    depth: c_int,
    bytes_per_line: c_int,
    bits_per_pixel: c_int,
    red_mask: c_ulong,
    green_mask: c_ulong,
    blue_mask: c_ulong,
    obdata: *mut c_char,
    f: [*mut c_void; 6],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct XKeyEvent {
    type_: c_int,
    serial: c_ulong,
    send_event: c_int,
    display: *mut c_void,
    window: c_ulong,
    root: c_ulong,
    subwindow: c_ulong,
    time: c_ulong,
    x: c_int,
    y: c_int,
    x_root: c_int,
    y_root: c_int,
    state: c_uint,
    keycode: c_uint,
    same_screen: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct XButtonEvent {
    type_: c_int,
    serial: c_ulong,
    send_event: c_int,
    display: *mut c_void,
    window: c_ulong,
    root: c_ulong,
    subwindow: c_ulong,
    time: c_ulong,
    x: c_int,
    y: c_int,
    x_root: c_int,
    y_root: c_int,
    state: c_uint,
    button: c_uint,
    same_screen: c_int,
}

#[repr(C)]
union XEvent {
    type_: c_int,
    xkey: XKeyEvent,
    xbutton: XButtonEvent,
    pad: [c_long; 24],
}

#[link(name = "X11")]
extern "C" {
    fn XOpenDisplay(display_name: *const c_char) -> *mut c_void;
    fn XCloseDisplay(display: *mut c_void) -> c_int;
    fn XDefaultScreen(display: *mut c_void) -> c_int;
    fn XRootWindow(display: *mut c_void, screen_number: c_int) -> c_ulong;
    fn XDefaultVisual(display: *mut c_void, screen_number: c_int) -> *mut c_void;
    fn XDefaultDepth(display: *mut c_void, screen_number: c_int) -> c_int;
    fn XDefaultGC(display: *mut c_void, screen_number: c_int) -> *mut c_void;
    fn XBlackPixel(display: *mut c_void, screen_number: c_int) -> c_ulong;
    fn XWhitePixel(display: *mut c_void, screen_number: c_int) -> c_ulong;
    fn XCreateSimpleWindow(
        display: *mut c_void,
        parent: c_ulong,
        x: c_int,
        y: c_int,
        width: c_uint,
        height: c_uint,
        border_width: c_uint,
        border: c_ulong,
        background: c_ulong,
    ) -> c_ulong;
    fn XStoreName(display: *mut c_void, w: c_ulong, window_name: *const c_char) -> c_int;
    fn XSelectInput(display: *mut c_void, w: c_ulong, event_mask: c_long) -> c_int;
    fn XMapWindow(display: *mut c_void, w: c_ulong) -> c_int;
    fn XPending(display: *mut c_void) -> c_int;
    fn XNextEvent(display: *mut c_void, event_return: *mut XEvent) -> c_int;
    fn XLookupKeysym(key_event: *mut XKeyEvent, index: c_int) -> c_ulong;
    fn XCreateImage(
        display: *mut c_void,
        visual: *mut c_void,
        depth: c_uint,
        format: c_int,
        offset: c_int,
        data: *mut c_char,
        width: c_uint,
        height: c_uint,
        bitmap_pad: c_int,
        bytes_per_line: c_int,
    ) -> *mut XImage;
    fn XPutImage(
        display: *mut c_void,
        d: c_ulong,
        gc: *mut c_void,
        image: *mut XImage,
        src_x: c_int,
        src_y: c_int,
        dest_x: c_int,
        dest_y: c_int,
        width: c_uint,
        height: c_uint,
    ) -> c_int;
    fn XFlush(display: *mut c_void) -> c_int;
}

fn leer_rss_mb() -> f64 {
    if let Ok(statm) = std::fs::read_to_string("/proc/self/status") {
        for linea in statm.lines() {
            if let Some(rest) = linea.strip_prefix("VmRSS:") {
                let kb: f64 = rest
                    .split_whitespace()
                    .next()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0);
                return kb / 1024.0;
            }
        }
    }
    0.0
}

fn ejecutar_benchmark() {
    println!("=== BAHÍA MONTECARLO (Anno 1748) — Benchmark Hardware Modesto (Steam) ===");
    let mut juego = EstadoJuego::nuevo();
    let mut lienzo = LienzoAcuarela::nuevo(960, 600);

    // Simular navegación real, lanzamiento de 120 boyas de Montecarlo y tiradas de los 5 amuletos
    juego.barco.trazar_rumbo_carta(880.0, 520.0);
    juego.lanzar_boyas(840.0, 470.0, 40, 160.0);
    juego.maletin.seleccionar_amuleto(TipoAmuleto::RuletaLaton);
    juego.lanzar_boyas(960.0, 1150.0, 40, 160.0);
    juego.maletin.seleccionar_amuleto(TipoAmuleto::CajaMusica);
    juego.maletin.frasco_luciernagas.acoplado_al_tapete = true;
    juego.lanzar_boyas(1440.0, 760.0, 40, 160.0);

    let fotogramas = 180;
    let t0 = Instant::now();
    for i in 0..fotogramas {
        juego.actualizar(1.0 / 60.0);
        if i % 30 == 0 {
            let _ = juego.lanzar_amuleto_en_tapete();
        }
        lienzo.renderizar_juego(&juego);
    }
    let dur = t0.elapsed();
    let fps = (fotogramas as f64) / dur.as_secs_f64();
    let ms_por_frame = (dur.as_secs_f64() * 1000.0) / (fotogramas as f64);
    let rss_mb = leer_rss_mb();

    println!("Resolución Lienzo 2D : {}x{} ARGB32 (Software Puro sin GPU)", lienzo.ancho, lienzo.alto);
    println!("Fotogramas simulados : {}", fotogramas);
    println!("Tiempo medio / frame : {:.2} ms ({:.1} FPS equivalentes)", ms_por_frame, fps);
    println!("Consumo RAM (VmRSS)  : {:.2} MB (Objetivo Steam modesto: < 250 MB)", rss_mb);
    println!(
        "Islas descubiertas   : {}/{} | Boyas Montecarlo pintadas: {}",
        juego.archipielago.islas_descubiertas_conteo(),
        juego.archipielago.islas.len(),
        juego.archipielago.total_boyas_lanzadas
    );
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.iter().any(|a| a == "--bench") {
        ejecutar_benchmark();
        return;
    }

    let ancho: usize = 1024;
    let alto: usize = 640;

    unsafe {
        let display = XOpenDisplay(ptr::null());
        if display.is_null() {
            println!("No se detectó servidor gráfico X11 activo (DISPLAY vacío). Ejecutando verificación --bench...");
            ejecutar_benchmark();
            return;
        }

        let screen = XDefaultScreen(display);
        let root = XRootWindow(display, screen);
        let black = XBlackPixel(display, screen);
        let white = XWhitePixel(display, screen);

        let win = XCreateSimpleWindow(
            display,
            root,
            60,
            60,
            ancho as c_uint,
            alto as c_uint,
            1,
            black,
            white,
        );

        let titulo = CString::new("Bahia Montecarlo (Anno 1748) — Brujula de Azar [Steam Native Rust]").unwrap();
        XStoreName(display, win, titulo.as_ptr());

        // ExposureMask | KeyPressMask | KeyReleaseMask | ButtonPressMask | PointerMotionMask
        let mask: c_long = (1 << 15) | (1 << 0) | (1 << 1) | (1 << 2) | (1 << 6);
        XSelectInput(display, win, mask);
        XMapWindow(display, win);

        let visual = XDefaultVisual(display, screen);
        let depth = XDefaultDepth(display, screen) as c_uint;
        let gc = XDefaultGC(display, screen);

        let mut juego = EstadoJuego::nuevo();
        let mut lienzo = LienzoAcuarela::nuevo(ancho, alto);

        let ximage = XCreateImage(
            display,
            visual,
            depth,
            2, // ZPixmap
            0,
            lienzo.pixeles.as_mut_ptr() as *mut c_char,
            ancho as c_uint,
            alto as c_uint,
            32,
            (ancho * 4) as c_int,
        );

        let mut corriendo = true;
        let mut ultimo = Instant::now();
        let mut prev_mx = 0i32;
        let mut prev_my = 0i32;

        while corriendo {
            while XPending(display) > 0 {
                let mut ev = XEvent { pad: [0; 24] };
                XNextEvent(display, &mut ev);
                match ev.type_ {
                    2 => {
                        // KeyPress
                        let ks = XLookupKeysym(&mut ev.xkey, 0);
                        match ks {
                            0xFF1B => corriendo = false, // Escape
                            0x0031 => juego.maletin.seleccionar_amuleto(TipoAmuleto::DadoRoble),
                            0x0032 => juego.maletin.seleccionar_amuleto(TipoAmuleto::RuletaLaton),
                            0x0033 => juego.maletin.seleccionar_amuleto(TipoAmuleto::CajaMusica),
                            0x0034 => juego.maletin.seleccionar_amuleto(TipoAmuleto::PrismaSolar),
                            0x0066 | 0x0046 => {
                                juego.maletin.frasco_luciernagas.acoplado_al_tapete =
                                    !juego.maletin.frasco_luciernagas.acoplado_al_tapete;
                            }
                            0x006D | 0x004D => {
                                juego.maletin.monoculo_activo = !juego.maletin.monoculo_activo;
                            }
                            0x0020 => {
                                let _ = juego.lanzar_amuleto_en_tapete();
                            }
                            0x0065 | 0x0045 => {
                                if juego.encuentro_activo.is_some() {
                                    juego.zarpar_de_isla();
                                } else {
                                    let _ = juego.atracar_en_isla_cercana();
                                }
                            }
                            0x0061 | 0xFF51 => juego.barco.timon = -0.85,
                            0x0064 | 0xFF53 => juego.barco.timon = 0.85,
                            0x0077 | 0xFF52 => {
                                juego.barco.despliegue_velas =
                                    (juego.barco.despliegue_velas + 0.25).min(1.0)
                            }
                            0x0073 | 0xFF54 => {
                                juego.barco.despliegue_velas =
                                    (juego.barco.despliegue_velas - 0.25).max(0.0)
                            }
                            _ => {}
                        }
                    }
                    3 => {
                        // KeyRelease
                        juego.barco.timon = 0.0;
                    }
                    4 => {
                        // ButtonPress: Izquierdo = navegar a punto; Derecho = lanzar 15 boyas de Montecarlo
                        let bx = ev.xbutton.x;
                        let by = ev.xbutton.y;
                        let mapa_w = (ancho as i32 - 250).max(320);
                        let mapa_h = (alto as i32 - 140).max(240);
                        if bx < mapa_w && by < mapa_h {
                            let wx = (bx as f32 / mapa_w as f32) * MUNDO_ANCHO;
                            let wy = (by as f32 / mapa_h as f32) * MUNDO_ALTO;
                            if ev.xbutton.button == 1 {
                                juego.barco.trazar_rumbo_carta(wx, wy);
                            } else if ev.xbutton.button == 3 {
                                juego.lanzar_boyas(wx, wy, 18, 150.0);
                            }
                        }
                    }
                    6 => {
                        // MotionNotify: agitar luciérnagas suavemente con el cursor
                        let mx = ev.xbutton.x;
                        let my = ev.xbutton.y;
                        let dx = (mx - prev_mx) as f32;
                        let dy = (my - prev_my) as f32;
                        prev_mx = mx;
                        prev_my = my;
                        if dx.abs() + dy.abs() > 18.0 {
                            juego.maletin.frasco_luciernagas.agitar(dx, dy, 0.2);
                        }
                    }
                    _ => {}
                }
            }

            let ahora = Instant::now();
            let dt = (ahora - ultimo).as_secs_f32().min(0.05);
            ultimo = ahora;

            juego.actualizar(dt);
            lienzo.renderizar_juego(&juego);

            if !ximage.is_null() {
                (*ximage).data = lienzo.pixeles.as_mut_ptr() as *mut c_char;
                XPutImage(
                    display,
                    win,
                    gc,
                    ximage,
                    0,
                    0,
                    0,
                    0,
                    ancho as c_uint,
                    alto as c_uint,
                );
                let _ = c_uchar::MAX;
            }
            XFlush(display);
            thread::sleep(Duration::from_millis(16));
        }

        if !ximage.is_null() {
            // Evitar que XDestroyImage intente liberar el Vec<u32> gestionado por Rust
            (*ximage).data = ptr::null_mut();
        }
        XCloseDisplay(display);
    }
}
