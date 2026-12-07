//! Cliente Nativo de Escritorio para Steam (macOS Cocoa / Apple Silicon, Linux X11 y Steam Deck).
//!
//! Cero crates externos pesados:
//! - En macOS (Apple Silicon arm64 e Intel x86_64): usa Cocoa + CoreGraphics nativos del sistema
//!   (sin requerir X11, XQuartz ni Homebrew).
//! - En Linux / SteamOS: usa libX11 directo.
//! - Incluye modo `--bench` multiplataforma para medir FPS por software y consumo real de RAM.

use bahia_montecarlo::amuletos::TipoAmuleto;
use bahia_montecarlo::archipielago::{MUNDO_ALTO, MUNDO_ANCHO};
use bahia_montecarlo::juego::EstadoJuego;
use bahia_montecarlo::render_sw::LienzoAcuarela;
use std::env;
use std::time::Instant;

fn aplicar_clic_carta(
    juego: &mut EstadoJuego,
    bx: i32,
    by: i32,
    ancho: usize,
    alto: usize,
    es_secundario: bool,
) {
    let mapa_w = (ancho as i32 - 250).max(320);
    let mapa_h = (alto as i32 - 140).max(240);
    if bx >= 0 && by >= 0 && bx < mapa_w && by < mapa_h {
        let wx = (bx as f32 / mapa_w as f32) * MUNDO_ANCHO;
        let wy = (by as f32 / mapa_h as f32) * MUNDO_ALTO;
        if es_secundario {
            let _ = juego.lanzar_boyas(wx, wy, 18, 150.0);
        } else {
            if juego.encuentro_activo.is_some() {
                juego.zarpar_de_isla();
            }
            juego.barco.trazar_rumbo_carta(wx, wy);
        }
    }
}

#[cfg(target_os = "linux")]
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

#[cfg(target_os = "macos")]
fn leer_rss_mb() -> f64 {
    let bytes = unsafe { macos::macos_leer_rss_bytes() };
    (bytes as f64) / (1024.0 * 1024.0)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn leer_rss_mb() -> f64 {
    0.0
}

pub fn ejecutar_benchmark() {
    println!("=== BAHÍA MONTECARLO (Anno 1748) — Benchmark Hardware Modesto (Steam) ===");
    let mut juego = EstadoJuego::nuevo();
    let mut lienzo = LienzoAcuarela::nuevo(960, 600);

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

    println!(
        "Plataforma           : {} ({})",
        env::consts::OS,
        env::consts::ARCH
    );
    println!(
        "Resolución Lienzo 2D : {}x{} ARGB32 (Software Puro sin GPU)",
        lienzo.ancho, lienzo.alto
    );
    println!("Fotogramas simulados : {}", fotogramas);
    println!(
        "Tiempo medio / frame : {:.2} ms ({:.1} FPS equivalentes)",
        ms_por_frame, fps
    );
    println!(
        "Consumo RAM (RSS)    : {:.2} MB (Objetivo Steam modesto: < 250 MB)",
        rss_mb
    );
    println!(
        "Islas descubiertas   : {}/{} | Boyas Montecarlo pintadas: {}",
        juego.archipielago.islas_descubiertas_conteo(),
        juego.archipielago.islas.len(),
        juego.archipielago.total_boyas_lanzadas
    );
}

// ============================================================================
// BACKEND NATIVO MACOS (Cocoa + CoreGraphics, Apple Silicon & Intel, sin X11)
// ============================================================================
#[cfg(target_os = "macos")]
mod macos {
    use super::*;
    use std::ffi::{c_char, c_int, c_void, CString};
    use std::thread;
    use std::time::Duration;

    #[link(name = "macos_window", kind = "static")]
    #[link(name = "Cocoa", kind = "framework")]
    #[link(name = "AppKit", kind = "framework")]
    #[link(name = "Foundation", kind = "framework")]
    #[link(name = "CoreGraphics", kind = "framework")]
    #[link(name = "objc")]
    extern "C" {
        pub fn macos_leer_rss_bytes() -> u64;
        fn macos_ventana_abrir(titulo: *const c_char, ancho: c_int, alto: c_int) -> *mut c_void;
        fn macos_ventana_eventos(
            ctx: *mut c_void,
            out_a: *mut c_int,
            out_b: *mut c_int,
        ) -> c_int;
        fn macos_ventana_presentar(
            ctx: *mut c_void,
            pixeles: *const u32,
            ancho: c_int,
            alto: c_int,
        ) -> c_int;
        fn macos_ventana_cerrar(ctx: *mut c_void);
    }

    pub fn ejecutar_ventana() {
        let ancho: usize = 1024;
        let alto: usize = 640;
        let titulo = CString::new(
            "Bahía Montecarlo (Anno 1748) — Brújula de Azar [macOS Native Rust]",
        )
        .unwrap();

        unsafe {
            let ctx = macos_ventana_abrir(titulo.as_ptr(), ancho as c_int, alto as c_int);
            if ctx.is_null() {
                println!("No fue posible abrir ventana Cocoa. Ejecutando verificación --bench...");
                ejecutar_benchmark();
                return;
            }

            let mut juego = EstadoJuego::nuevo();
            let mut lienzo = LienzoAcuarela::nuevo(ancho, alto);
            let mut corriendo = true;
            let mut ultimo = Instant::now();
            let mut prev_mx = 0i32;
            let mut prev_my = 0i32;

            while corriendo {
                loop {
                    let mut a: c_int = 0;
                    let mut b: c_int = 0;
                    let ev = macos_ventana_eventos(ctx, &mut a, &mut b);
                    match ev {
                        0 => break,
                        1 => {
                            corriendo = false;
                            break;
                        }
                        2 => {
                            // KeyDown (virtual keycodes de macOS)
                            match a {
                                18 => juego.maletin.seleccionar_amuleto(TipoAmuleto::DadoRoble),
                                19 => juego.maletin.seleccionar_amuleto(TipoAmuleto::RuletaLaton),
                                20 => juego.maletin.seleccionar_amuleto(TipoAmuleto::CajaMusica),
                                21 => juego.maletin.seleccionar_amuleto(TipoAmuleto::PrismaSolar),
                                3 => {
                                    // F
                                    juego.maletin.frasco_luciernagas.acoplado_al_tapete =
                                        !juego.maletin.frasco_luciernagas.acoplado_al_tapete;
                                }
                                46 => {
                                    // M
                                    juego.maletin.monoculo_activo = !juego.maletin.monoculo_activo;
                                }
                                49 => {
                                    // Espacio
                                    let _ = juego.lanzar_amuleto_en_tapete();
                                }
                                14 => {
                                    // E
                                    if juego.encuentro_activo.is_some() {
                                        juego.zarpar_de_isla();
                                    } else {
                                        let _ = juego.atracar_en_isla_cercana();
                                    }
                                }
                                0 | 123 => {
                                    // A o Flecha Izquierda
                                    juego.barco.rumbo_carta = None;
                                    juego.barco.timon = -0.85;
                                }
                                2 | 124 => {
                                    // D o Flecha Derecha
                                    juego.barco.rumbo_carta = None;
                                    juego.barco.timon = 0.85;
                                }
                                13 | 126 => {
                                    // W o Flecha Arriba
                                    juego.barco.despliegue_velas =
                                        (juego.barco.despliegue_velas + 0.25).min(1.0);
                                }
                                1 | 125 => {
                                    // S o Flecha Abajo
                                    juego.barco.despliegue_velas =
                                        (juego.barco.despliegue_velas - 0.25).max(0.0);
                                }
                                _ => {}
                            }
                        }
                        3 => {
                            // KeyUp
                            if matches!(a, 0 | 2 | 123 | 124) {
                                juego.barco.timon = 0.0;
                            }
                        }
                        4 => aplicar_clic_carta(&mut juego, a, b, ancho, alto, false),
                        5 => aplicar_clic_carta(&mut juego, a, b, ancho, alto, true),
                        6 => {
                            let dx = (a - prev_mx) as f32;
                            let dy = (b - prev_my) as f32;
                            prev_mx = a;
                            prev_my = b;
                            if dx.abs() + dy.abs() > 18.0 {
                                juego.maletin.frasco_luciernagas.agitar(dx, dy, 0.2);
                            }
                        }
                        _ => {}
                    }
                }

                if !corriendo {
                    break;
                }

                let ahora = Instant::now();
                let dt = (ahora - ultimo).as_secs_f32().min(0.05);
                ultimo = ahora;

                juego.actualizar(dt);
                lienzo.renderizar_juego(&juego);

                if macos_ventana_presentar(
                    ctx,
                    lienzo.pixeles.as_ptr(),
                    ancho as c_int,
                    alto as c_int,
                ) != 0
                {
                    break;
                }
                thread::sleep(Duration::from_millis(16));
            }

            macos_ventana_cerrar(ctx);
        }
    }
}

// ============================================================================
// BACKEND NATIVO LINUX / STEAM DECK (libX11 directo)
// ============================================================================
#[cfg(target_os = "linux")]
mod linux_x11 {
    use super::*;
    use std::ffi::{c_char, c_int, c_long, c_uint, c_ulong, c_void, CString};
    use std::ptr;
    use std::thread;
    use std::time::Duration;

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

    pub fn ejecutar_ventana() {
        let ancho: usize = 1024;
        let alto: usize = 640;

        unsafe {
            let display = XOpenDisplay(ptr::null());
            if display.is_null() {
                println!(
                    "No se detectó servidor gráfico X11 activo (DISPLAY vacío). Ejecutando verificación --bench..."
                );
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

            let titulo = CString::new(
                "Bahia Montecarlo (Anno 1748) — Brujula de Azar [Steam Native Rust]",
            )
            .unwrap();
            XStoreName(display, win, titulo.as_ptr());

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
                2,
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
                            let ks = XLookupKeysym(&mut ev.xkey, 0);
                            match ks {
                                0xFF1B => corriendo = false,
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
                                0x0061 | 0xFF51 => {
                                    juego.barco.rumbo_carta = None;
                                    juego.barco.timon = -0.85;
                                }
                                0x0064 | 0xFF53 => {
                                    juego.barco.rumbo_carta = None;
                                    juego.barco.timon = 0.85;
                                }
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
                            juego.barco.timon = 0.0;
                        }
                        4 => {
                            let es_sec = ev.xbutton.button == 3;
                            aplicar_clic_carta(
                                &mut juego,
                                ev.xbutton.x,
                                ev.xbutton.y,
                                ancho,
                                alto,
                                es_sec,
                            );
                        }
                        6 => {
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
                }
                XFlush(display);
                thread::sleep(Duration::from_millis(16));
            }

            if !ximage.is_null() {
                (*ximage).data = ptr::null_mut();
            }
            XCloseDisplay(display);
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.iter().any(|a| a == "--bench") {
        ejecutar_benchmark();
        return;
    }

    #[cfg(target_os = "macos")]
    {
        macos::ejecutar_ventana();
    }

    #[cfg(target_os = "linux")]
    {
        linux_x11::ejecutar_ventana();
    }

    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        let _ = aplicar_clic_carta;
        println!("Ejecutando modo benchmark; para la mesa interactiva completa ejecuta `cargo run --release --bin bahia_server`.");
        ejecutar_benchmark();
    }
}
