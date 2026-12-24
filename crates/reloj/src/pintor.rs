//! Pasa una escena a píxeles con Direct2D por software y la pone en una ventana transparente.
use std::path::Path;
use vitral_nucleo::{Alinear, Color, Escena, Letra, Paso, Rect, Trazo};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::UI::WindowsAndMessaging::{ULW_ALPHA, UpdateLayeredWindow};
use windows::core::{HSTRING, Result, w};
use windows_numerics::{Matrix3x2, Vector2};

const FORMATO: D2D1_PIXEL_FORMAT =
    D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED };

/// Memoria donde se dibuja una ventana.
pub struct Lienzo {
    dc: HDC,
    mapa: HBITMAP,
    pub ancho: i32,
    pub alto: i32,
}

impl Lienzo {
    pub fn nuevo(ancho: i32, alto: i32) -> Result<Self> {
        unsafe {
            let dc = CreateCompatibleDC(None);
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: ancho,
                    biHeight: -alto,
                    biPlanes: 1,
                    biBitCount: 32,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits = std::ptr::null_mut();
            let mapa = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0).inspect_err(|_| {
                let _ = DeleteDC(dc);
            })?;
            SelectObject(dc, mapa.into());
            Ok(Lienzo { dc, mapa, ancho, alto })
        }
    }

    /// `x` e `y`, en coordenadas de la ventana madre.
    pub fn mostrar(&self, v: HWND, x: i32, y: i32) -> Result<()> {
        let mezcla = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
            ..Default::default()
        };
        unsafe {
            UpdateLayeredWindow(
                v,
                None,
                Some(&POINT { x, y }),
                Some(&SIZE { cx: self.ancho, cy: self.alto }),
                Some(self.dc),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&mezcla),
                ULW_ALPHA,
            )
        }
    }
}

impl Drop for Lienzo {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteDC(self.dc);
            let _ = DeleteObject(self.mapa.into());
        }
    }
}

pub enum Mascota<'a> {
    Trazos(&'a [Trazo]),
    Imagen(&'a ID2D1Bitmap),
}

pub struct Pintor {
    fabrica: ID2D1Factory,
    destino: ID2D1DCRenderTarget,
    letras: IDWriteFactory,
    redondo: ID2D1StrokeStyle,
}

fn color(c: Color, detalle: u32) -> D2D1_COLOR_F {
    let [r, g, b, a] = c.rgba(detalle).to_be_bytes().map(|v| v as f32 / 255.0);
    D2D1_COLOR_F { r, g, b, a }
}
fn marco(r: &Rect) -> D2D_RECT_F {
    D2D_RECT_F { left: r.x, top: r.y, right: r.x + r.w, bottom: r.y + r.h }
}
fn punto(x: f32, y: f32) -> Vector2 {
    Vector2 { x, y }
}
fn mover(x: f32, y: f32) -> Matrix3x2 {
    Matrix3x2 { m11: 1.0, m12: 0.0, m21: 0.0, m22: 1.0, m31: x, m32: y }
}
/// Escala y gira alrededor del origen, y después lleva el origen a (x, y).
fn poner(x: f32, y: f32, giro: f32, k: f32) -> Matrix3x2 {
    let (s, c) = giro.to_radians().sin_cos();
    Matrix3x2 { m11: c * k, m12: s * k, m21: -s * k, m22: c * k, m31: x, m32: y }
}

impl Pintor {
    pub fn nuevo() -> Result<Self> {
        unsafe {
            let fabrica: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let destino = fabrica.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                pixelFormat: FORMATO,
                dpiX: 96.0,
                dpiY: 96.0,
                ..Default::default()
            })?;
            destino.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let redondo = fabrica.CreateStrokeStyle(
                &D2D1_STROKE_STYLE_PROPERTIES {
                    startCap: D2D1_CAP_STYLE_ROUND,
                    endCap: D2D1_CAP_STYLE_ROUND,
                    lineJoin: D2D1_LINE_JOIN_ROUND,
                    ..Default::default()
                },
                None,
            )?;
            Ok(Pintor { fabrica, destino, letras: DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?, redondo })
        }
    }

    /// Imagen a partir de BGRA premultiplicado.
    pub fn imagen(&self, (w, h, px): &(u32, u32, Vec<u8>)) -> Result<ID2D1Bitmap> {
        let p = D2D1_BITMAP_PROPERTIES { pixelFormat: FORMATO, dpiX: 96.0, dpiY: 96.0 };
        let t = D2D_SIZE_U { width: *w, height: *h };
        unsafe { self.destino.CreateBitmap(t, Some(px.as_ptr().cast()), w * 4, &p) }
    }

    /// Lee un PNG ya reducido a `w` x `h`.
    pub fn leer_png(&self, ruta: &Path, w: u32, h: u32) -> Result<ID2D1Bitmap> {
        unsafe {
            let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
            let d =
                f.CreateDecoderFromFilename(&HSTRING::from(ruta), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?;
            let c = f.CreateFormatConverter()?;
            c.Initialize(
                &d.GetFrame(0)?,
                &GUID_WICPixelFormat32bppPBGRA,
                WICBitmapDitherTypeNone,
                None,
                0.0,
                WICBitmapPaletteTypeCustom,
            )?;
            let e = f.CreateBitmapScaler()?;
            e.Initialize(&c, w, h, WICBitmapInterpolationModeFant)?;
            let mut px = vec![0u8; (w * h * 4) as usize];
            e.CopyPixels(std::ptr::null(), w * 4, &mut px)?;
            self.imagen(&(w, h, px))
        }
    }

    pub fn pintar(
        &self,
        l: &Lienzo,
        e: &Escena,
        escala: f32,
        detalle: u32,
        mascota: Mascota,
        imagenes: &[Option<ID2D1Bitmap>],
    ) -> Result<()> {
        unsafe {
            let d = &self.destino;
            d.BindDC(l.dc, &RECT { left: 0, top: 0, right: l.ancho, bottom: l.alto })?;
            d.BeginDraw();
            // Casi invisible, para que toda la caja reciba el ratón
            d.Clear(Some(&D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 1.0 / 255.0 }));
            let base = mover(-e.caja.x, -e.caja.y) * poner(0.0, 0.0, 0.0, escala);
            let mut r = self.trazos(&e.trazos, base, detalle, imagenes);
            if let Some(m) = e.mascota {
                let t = poner(m.x, m.y, m.giro, m.escala) * base;
                r = r.and(match mascota {
                    Mascota::Trazos(v) => self.trazos(v, t, detalle, &[]),
                    Mascota::Imagen(i) => {
                        d.SetTransform(&t);
                        self.poner_imagen(i, &CAJA_MASCOTA);
                        Ok(())
                    }
                });
            }
            d.SetTransform(&mover(0.0, 0.0));
            d.EndDraw(None, None)?;
            r
        }
    }

    unsafe fn poner_imagen(&self, i: &ID2D1Bitmap, r: &Rect) {
        unsafe { self.destino.DrawBitmap(i, Some(&marco(r)), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None) };
    }

    unsafe fn trazos(
        &self,
        trazos: &[Trazo],
        base: Matrix3x2,
        detalle: u32,
        imagenes: &[Option<ID2D1Bitmap>],
    ) -> Result<()> {
        unsafe {
            let d = &self.destino;
            d.SetTransform(&base);
            for t in trazos {
                match t {
                    Trazo::Rect { r, radio, color: c } => {
                        let b = d.CreateSolidColorBrush(&color(*c, detalle), None)?;
                        if *radio > 0.0 {
                            let r = D2D1_ROUNDED_RECT { rect: marco(r), radiusX: *radio, radiusY: *radio };
                            d.FillRoundedRectangle(&r, &b);
                        } else {
                            d.FillRectangle(&marco(r), &b);
                        }
                    }
                    Trazo::Circulo { x, y, r, relleno, grosor, color: c } => {
                        let b = d.CreateSolidColorBrush(&color(*c, detalle), None)?;
                        let o = D2D1_ELLIPSE { point: punto(*x, *y), radiusX: *r, radiusY: *r };
                        if *relleno {
                            d.FillEllipse(&o, &b);
                        } else {
                            d.DrawEllipse(&o, &b, *grosor, None);
                        }
                    }
                    Trazo::Camino { pasos, relleno, grosor, color: c } => {
                        let b = d.CreateSolidColorBrush(&color(*c, detalle), None)?;
                        let g = self.camino(pasos, *relleno)?;
                        if *relleno {
                            d.FillGeometry(&g, &b, None);
                        } else {
                            d.DrawGeometry(&g, &b, *grosor, &self.redondo);
                        }
                    }
                    Trazo::Texto { .. } => self.texto(t, detalle)?,
                    Trazo::Imagen { r, giro, cual } => {
                        if let Some(Some(i)) = imagenes.get(*cual) {
                            let (px, py) = (r.x + r.w / 2.0, r.y + r.h);
                            d.SetTransform(&(mover(-px, -py) * poner(px, py, *giro, 1.0) * base));
                            self.poner_imagen(i, r);
                            d.SetTransform(&base);
                        }
                    }
                }
            }
            Ok(())
        }
    }

    unsafe fn camino(&self, pasos: &[Paso], relleno: bool) -> Result<ID2D1PathGeometry> {
        unsafe {
            let g = self.fabrica.CreatePathGeometry()?;
            let s = g.Open()?;
            let modo = if relleno { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW };
            let mut abierta = false;
            for p in pasos {
                match *p {
                    Paso::Mover(x, y) => {
                        if abierta {
                            s.EndFigure(D2D1_FIGURE_END_OPEN);
                        }
                        s.BeginFigure(punto(x, y), modo);
                        abierta = true;
                    }
                    Paso::Linea(x, y) => s.AddLine(punto(x, y)),
                    Paso::Arco { rx, ry, grande, horario, x, y } => s.AddArc(&D2D1_ARC_SEGMENT {
                        point: punto(x, y),
                        size: D2D_SIZE_F { width: rx, height: ry },
                        rotationAngle: 0.0,
                        sweepDirection: if horario {
                            D2D1_SWEEP_DIRECTION_CLOCKWISE
                        } else {
                            D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE
                        },
                        arcSize: if grande { D2D1_ARC_SIZE_LARGE } else { D2D1_ARC_SIZE_SMALL },
                    }),
                    Paso::Curva { x1, y1, x2, y2, x, y } => s.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: punto(x1, y1),
                        point2: punto(x2, y2),
                        point3: punto(x, y),
                    }),
                    Paso::Cerrar => {
                        s.EndFigure(D2D1_FIGURE_END_CLOSED);
                        abierta = false;
                    }
                }
            }
            if abierta {
                s.EndFigure(D2D1_FIGURE_END_OPEN);
            }
            s.Close()?;
            Ok(g)
        }
    }

    unsafe fn texto(&self, t: &Trazo, detalle: u32) -> Result<()> {
        let Trazo::Texto { x, y, alto, alinear, texto, ancho, letra, color: tinta, tachado } = t else { return Ok(()) };
        let (x, y, alto, ancho) = (*x, *y, *alto, *ancho);
        unsafe {
            let f = self.letras.CreateTextFormat(
                &HSTRING::from(letra.familia()),
                None,
                DWRITE_FONT_WEIGHT(letra.peso()),
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                alto,
                w!("es"),
            )?;
            f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            f.SetTextAlignment(match alinear {
                Alinear::Izquierda => DWRITE_TEXT_ALIGNMENT_LEADING,
                Alinear::Centro => DWRITE_TEXT_ALIGNMENT_CENTER,
                Alinear::Derecha => DWRITE_TEXT_ALIGNMENT_TRAILING,
            })?;
            let mut w = ancho;
            if ancho > 0.0 {
                let puntos = self.letras.CreateEllipsisTrimmingSign(&f)?;
                let modo = DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, ..Default::default() };
                f.SetTrimming(&modo, &puntos)?;
            } else {
                w = 900.0;
            }
            let u: Vec<u16> = texto.encode_utf16().collect();
            let l = self.letras.CreateTextLayout(&u, &f, w, alto * 2.0)?;
            if *tachado {
                l.SetStrikethrough(true, DWRITE_TEXT_RANGE { startPosition: 0, length: u.len() as u32 })?;
            }
            let (mut m, mut n) = (DWRITE_LINE_METRICS::default(), 0);
            let _ = l.GetLineMetrics(Some(std::slice::from_mut(&mut m)), &mut n);
            let x0 = match alinear {
                Alinear::Izquierda => x,
                Alinear::Centro => x - w / 2.0,
                Alinear::Derecha => x - w,
            };
            // La sombra es para leer sobre el fondo de pantalla; ensucia los textos pequeños de color
            let sombra = matches!(letra, Letra::Fina | Letra::Normal).then_some((1.2, Color::Fijo(0x000000a0)));
            for (dy, c) in sombra.into_iter().chain([(0.0, *tinta)]) {
                let b = self.destino.CreateSolidColorBrush(&color(c, detalle), None)?;
                let o = punto(x0, y - m.baseline + dy);
                self.destino.DrawTextLayout(o, &l, &b, D2D1_DRAW_TEXT_OPTIONS_NONE);
            }
            Ok(())
        }
    }
}

/// Caja de una mascota propia, en las mismas unidades que Claude y con los pies en (0, 0).
pub const CAJA_MASCOTA: Rect = Rect::new(-9.0, -14.0, 18.0, 14.0);
