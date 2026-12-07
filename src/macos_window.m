// Backend nativo Cocoa / CoreGraphics para macOS (Apple Silicon arm64 e Intel x86_64).
// Cero dependencias externas: enlaza únicamente con los frameworks del sistema Cocoa y CoreGraphics.

#import <Cocoa/Cocoa.h>
#import <CoreGraphics/CoreGraphics.h>
#include <mach/mach.h>
#include <stdint.h>
#include <stdlib.h>

uint64_t macos_leer_rss_bytes(void) {
    struct mach_task_basic_info info;
    mach_msg_type_number_t count = MACH_TASK_BASIC_INFO_COUNT;
    if (task_info(mach_task_self(), MACH_TASK_BASIC_INFO, (task_info_t)&info, &count) == KERN_SUCCESS) {
        return (uint64_t)info.resident_size;
    }
    return 0;
}

@interface BahiaCanvasView : NSView {
@public
    CGImageRef currentImage;
}
@end

@implementation BahiaCanvasView
- (BOOL)acceptsFirstResponder {
    return YES;
}

- (void)keyDown:(NSEvent *)event {
    (void)event;
}

- (void)drawRect:(NSRect)dirtyRect {
    (void)dirtyRect;
    if (!currentImage) {
        return;
    }
    NSGraphicsContext *nsCtx = [NSGraphicsContext currentContext];
    if (!nsCtx) {
        return;
    }
    CGContextRef cg = [nsCtx CGContext];
    if (!cg) {
        return;
    }
    CGContextSetInterpolationQuality(cg, kCGInterpolationLow);
    CGContextDrawImage(cg, self.bounds, currentImage);
}

- (void)dealloc {
    if (currentImage) {
        CGImageRelease(currentImage);
        currentImage = NULL;
    }
    [super dealloc];
}
@end

@interface BahiaWinDelegate : NSObject <NSWindowDelegate> {
@public
    int closed;
}
@end

@implementation BahiaWinDelegate
- (BOOL)windowShouldClose:(NSWindow *)sender {
    (void)sender;
    closed = 1;
    return YES;
}
@end

typedef struct {
    NSWindow *window;
    BahiaCanvasView *view;
    BahiaWinDelegate *delegate;
    CGColorSpaceRef colorSpace;
    int targetW;
    int targetH;
} BahiaMacCtx;

// Códigos de evento devueltos a Rust:
// 0 = sin más eventos en cola
// 1 = ventana cerrada (Esc / Cmd+Q / botón rojo)
// 2 = tecla pulsada   (out_a = keycode macOS)
// 3 = tecla soltada   (out_a = keycode macOS)
// 4 = clic izquierdo  (out_a = x, out_b = y)
// 5 = clic derecho    (out_a = x, out_b = y)
// 6 = movimiento ratón(out_a = x, out_b = y)

void *macos_ventana_abrir(const char *titulo, int ancho, int alto) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];

        NSRect rect = NSMakeRect(100.0, 100.0, (CGFloat)ancho, (CGFloat)alto);
        NSWindowStyleMask mask = NSWindowStyleMaskTitled
                               | NSWindowStyleMaskClosable
                               | NSWindowStyleMaskMiniaturizable
                               | NSWindowStyleMaskResizable;

        NSWindow *win = [[NSWindow alloc] initWithContentRect:rect
                                                    styleMask:mask
                                                      backing:NSBackingStoreBuffered
                                                        defer:NO];
        if (!win) {
            return NULL;
        }

        NSString *nsTitle = titulo
            ? [NSString stringWithUTF8String:titulo]
            : @"Bahía Montecarlo (Anno 1748)";
        [win setTitle:nsTitle];
        [win setAcceptsMouseMovedEvents:YES];

        BahiaCanvasView *view = [[BahiaCanvasView alloc] initWithFrame:rect];
        view->currentImage = NULL;
        [win setContentView:view];
        [win makeFirstResponder:view];

        BahiaWinDelegate *del = [[BahiaWinDelegate alloc] init];
        del->closed = 0;
        [win setDelegate:del];

        [win center];
        [win makeKeyAndOrderFront:nil];
        [NSApp finishLaunching];
        [NSApp activateIgnoringOtherApps:YES];

        BahiaMacCtx *ctx = (BahiaMacCtx *)calloc(1, sizeof(BahiaMacCtx));
        ctx->window = win;
        ctx->view = view;
        ctx->delegate = del;
        ctx->colorSpace = CGColorSpaceCreateDeviceRGB();
        ctx->targetW = ancho;
        ctx->targetH = alto;
        return (void *)ctx;
    }
}

static void convertir_punto_raton(BahiaMacCtx *ctx, NSEvent *ev, int *out_x, int *out_y) {
    NSPoint p = [ctx->view convertPoint:[ev locationInWindow] fromView:nil];
    NSRect b = [ctx->view bounds];
    CGFloat bw = b.size.width > 1.0 ? b.size.width : (CGFloat)ctx->targetW;
    CGFloat bh = b.size.height > 1.0 ? b.size.height : (CGFloat)ctx->targetH;
    int mx = (int)((p.x / bw) * (CGFloat)ctx->targetW);
    int my = (int)(((bh - p.y) / bh) * (CGFloat)ctx->targetH);
    *out_x = mx;
    *out_y = my;
}

int macos_ventana_eventos(void *raw_ctx, int *out_a, int *out_b) {
    if (!raw_ctx) {
        return 1;
    }
    BahiaMacCtx *ctx = (BahiaMacCtx *)raw_ctx;
    if (ctx->delegate->closed) {
        return 1;
    }

    @autoreleasepool {
        while (1) {
            NSEvent *ev = [NSApp nextEventMatchingMask:NSEventMaskAny
                                             untilDate:[NSDate distantPast]
                                                inMode:NSDefaultRunLoopMode
                                               dequeue:YES];
            if (!ev) {
                return 0;
            }

            NSEventType t = [ev type];
            NSEventModifierFlags mods = [ev modifierFlags];

            if (t == NSEventTypeKeyDown) {
                unsigned short kc = [ev keyCode];
                // Cmd+Q (12) o Cmd+W (13) o Escape (53) cierran limpiamente
                if (((mods & NSEventModifierFlagCommand) && (kc == 12 || kc == 13)) || kc == 53) {
                    ctx->delegate->closed = 1;
                    return 1;
                }
                *out_a = (int)kc;
                *out_b = 0;
                return 2;
            }

            if (t == NSEventTypeKeyUp) {
                *out_a = (int)[ev keyCode];
                *out_b = 0;
                return 3;
            }

            // Enviar eventos de ventana y ratón a AppKit para arrastrar, cerrar o redimensionar
            [NSApp sendEvent:ev];

            if (ctx->delegate->closed) {
                return 1;
            }

            if (t == NSEventTypeLeftMouseDown) {
                int mx = 0, my = 0;
                convertir_punto_raton(ctx, ev, &mx, &my);
                if (mx >= 0 && mx < ctx->targetW && my >= 0 && my < ctx->targetH) {
                    *out_a = mx;
                    *out_b = my;
                    // En trackpad de Mac, Ctrl + Clic equivale a clic derecho (lanzar boyas)
                    if (mods & NSEventModifierFlagControl) {
                        return 5;
                    }
                    return 4;
                }
            } else if (t == NSEventTypeRightMouseDown || t == NSEventTypeOtherMouseDown) {
                int mx = 0, my = 0;
                convertir_punto_raton(ctx, ev, &mx, &my);
                if (mx >= 0 && mx < ctx->targetW && my >= 0 && my < ctx->targetH) {
                    *out_a = mx;
                    *out_b = my;
                    return 5;
                }
            } else if (t == NSEventTypeMouseMoved || t == NSEventTypeLeftMouseDragged || t == NSEventTypeRightMouseDragged) {
                int mx = 0, my = 0;
                convertir_punto_raton(ctx, ev, &mx, &my);
                *out_a = mx;
                *out_b = my;
                return 6;
            }
        }
    }
}

int macos_ventana_presentar(void *raw_ctx, const uint32_t *pixeles, int ancho, int alto) {
    if (!raw_ctx || !pixeles) {
        return -1;
    }
    BahiaMacCtx *ctx = (BahiaMacCtx *)raw_ctx;
    if (ctx->delegate->closed) {
        return -1;
    }

    @autoreleasepool {
        CGContextRef bmp = CGBitmapContextCreate(
            (void *)pixeles,
            (size_t)ancho,
            (size_t)alto,
            8,
            (size_t)(ancho * 4),
            ctx->colorSpace,
            kCGBitmapByteOrder32Host | kCGImageAlphaNoneSkipFirst
        );
        if (!bmp) {
            return -1;
        }
        CGImageRef img = CGBitmapContextCreateImage(bmp);
        CGContextRelease(bmp);

        if (img) {
            if (ctx->view->currentImage) {
                CGImageRelease(ctx->view->currentImage);
            }
            ctx->view->currentImage = img;
            [ctx->view setNeedsDisplay:YES];
            [ctx->view displayIfNeeded];
        }
        [NSApp updateWindows];
    }
    return 0;
}

void macos_ventana_cerrar(void *raw_ctx) {
    if (!raw_ctx) {
        return;
    }
    BahiaMacCtx *ctx = (BahiaMacCtx *)raw_ctx;
    @autoreleasepool {
        if (ctx->window) {
            [ctx->window setDelegate:nil];
            [ctx->window close];
            [ctx->window release];
        }
        if (ctx->view) {
            [ctx->view release];
        }
        if (ctx->delegate) {
            [ctx->delegate release];
        }
        if (ctx->colorSpace) {
            CGColorSpaceRelease(ctx->colorSpace);
        }
    }
    free(ctx);
}
