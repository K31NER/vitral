//! Pasa una escena a píxeles con Direct2D por software y la pone en una ventana transparente.
use std::path::Path;
use vitral_nucleo::{Alinear, Color, Cuadro, Escena, Letra, Paso, Rect, Trazo, caja_mascota, funda};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows::Win32::UI::WindowsAndMessaging::{ULW_ALPHA, UpdateLayeredWindow};
use windows::core::{HSTRING, Result, w};
use windows_numerics::{Matrix3x2, Vector2};

const FORMATO: D2D1_PIXEL_FORMAT =
    D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED };

/// Memoria donde se dibuja una ventana.
pub struct Lienzo {
    dc: HDC,
    mapa: HBITMAP,
    bits: *mut u8,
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
            Ok(Lienzo { dc, mapa, bits: bits.cast(), ancho, alto })
        }
    }

    fn bits(&mut self) -> &mut [u8] {
        let n = (self.ancho * self.alto * 4) as usize;
        // La sección vive lo mismo que el lienzo y mide justo esto
        unsafe {
            let _ = GdiFlush();
            std::slice::from_raw_parts_mut(self.bits, n)
        }
    }
    pub fn copia(&mut self) -> Vec<u8> {
        self.bits().to_vec()
    }

    /// `x` e `y`, en coordenadas de la ventana madre.
    pub fn mostrar(&self, v: HWND, x: i32, y: i32) -> Result<()> {
        self.mostrar_con(v, x, y, 255)
    }
    pub fn mostrar_con(&self, v: HWND, x: i32, y: i32, alfa: u8) -> Result<()> {
        let mezcla = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            SourceConstantAlpha: alfa,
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
    Imagen(&'a Dibujo),
}

/// Una mascota propia, lista para pintar.
pub struct Dibujo {
    imagen: ID2D1Bitmap,
    pub caja: Rect,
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

/// Vuelve transparente lo que queda fuera de unas esquinas redondeadas, con el borde suave.
fn redondear(px: &mut [u8], lado: u32, radio: f32) {
    if radio < 0.5 {
        return;
    }
    let medio = lado as f32 / 2.0;
    let q = medio - radio;
    for (i, p) in px.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let fuera = |n: u32| ((n as f32 + 0.5 - medio).abs() - q).max(0.0);
        let (x, y) = (fuera(i as u32 % lado), fuera(i as u32 / lado));
        let dentro = (radio - x.hypot(y) + 0.5).clamp(0.0, 1.0);
        if dentro < 1.0 {
            p.iter_mut().for_each(|c| *c = (*c as f32 * dentro).round() as u8);
        }
    }
}

/// Una foto de algo que se abre o se cierra, y dónde queda su fondo dentro de ella.
pub struct Foto {
    imagen: ID2D1Bitmap,
    ancho: f32,
    alto: f32,
    dx: f32,
    dy: f32,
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

    /// Lee cualquier imagen recortada a un cuadrado de `lado` con las esquinas redondeadas.
    pub fn leer_cuadrada(&self, bytes: &[u8], lado: u32, radio: f32) -> Result<ID2D1Bitmap> {
        unsafe {
            let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
            let s = SHCreateMemStream(Some(bytes)).ok_or(E_OUTOFMEMORY)?;
            let d = f.CreateDecoderFromStream(&s, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?.GetFrame(0)?;
            let (mut w, mut h) = (0, 0);
            d.GetSize(&mut w, &mut h)?;
            let m = w.min(h) as i32;
            let c = f.CreateBitmapClipper()?;
            let centro = WICRect { X: (w as i32 - m) / 2, Y: (h as i32 - m) / 2, Width: m, Height: m };
            c.Initialize(&d, &centro)?;
            let e = f.CreateBitmapScaler()?;
            e.Initialize(&c, lado, lado, WICBitmapInterpolationModeFant)?;
            let b = f.CreateFormatConverter()?;
            let formato = &GUID_WICPixelFormat32bppPBGRA;
            b.Initialize(&e, formato, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
            let mut px = vec![0u8; (lado * lado * 4) as usize];
            b.CopyPixels(std::ptr::null(), lado * 4, &mut px)?;
            redondear(&mut px, lado, radio);
            self.imagen(&(lado, lado, px))
        }
    }

    pub fn leer_mascota(&self, png: &Path, escala: f32) -> Result<Dibujo> {
        let caja = caja_mascota(png);
        let lado = |x: f32| (x * escala).round().max(1.0) as u32;
        Ok(Dibujo { imagen: self.leer_png(png, lado(caja.w), lado(caja.h))?, caja })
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
        // Casi invisible, para que toda la caja reciba el ratón
        self.pintar_sobre(1.0 / 255.0, &e.trazos, l, e, escala, detalle, mascota, imagenes)
    }

    #[allow(clippy::too_many_arguments)]
    fn pintar_sobre(
        &self,
        fondo: f32,
        trazos: &[Trazo],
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
            d.Clear(Some(&D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: fondo }));
            let base = mover(-e.caja.x, -e.caja.y) * poner(0.0, 0.0, 0.0, escala);
            let mut r = self.trazos(trazos, base, detalle, imagenes);
            if let Some(m) = e.mascota {
                r = r.and(self.mascota(mascota, poner(m.x, m.y, m.giro, m.escala) * base, detalle));
            }
            d.SetTransform(&mover(0.0, 0.0));
            d.EndDraw(None, None)?;
            r
        }
    }

    /// Foto de una escena sin mascota, con o sin su fondo.
    pub fn foto(
        &self,
        e: &Escena,
        escala: f32,
        detalle: u32,
        imagenes: &[Option<ID2D1Bitmap>],
        con_fondo: bool,
    ) -> Result<Foto> {
        let mut l = Lienzo::nuevo((e.caja.w * escala).ceil() as i32, (e.caja.h * escala).ceil() as i32)?;
        let f = funda(e);
        let quita = f.as_ref().filter(|_| !con_fondo).map_or(0, |f| f.trazos);
        self.pintar_sobre(0.0, &e.trazos[quita..], &l, e, escala, detalle, Mascota::Trazos(&[]), imagenes)?;
        let (w, h) = (l.ancho, l.alto);
        let r = f.map_or(e.caja, |f| f.r);
        Ok(Foto {
            imagen: self.imagen(&(w as u32, h as u32, l.copia()))?,
            ancho: w as f32,
            alto: h as f32,
            dx: (r.x - e.caja.x) * escala,
            dy: (r.y - e.caja.y) * escala,
        })
    }

    /// Un instante de algo que se abre o se cierra. `x` e `y`, la esquina del lienzo en la pantalla.
    #[allow(clippy::too_many_arguments)]
    pub fn volar(
        &self,
        l: &Lienzo,
        (x, y): (f32, f32),
        q: &Cuadro,
        fondo: &[Trazo],
        detalle: u32,
        grande: &Foto,
        chica: Option<(&Foto, Rect)>,
    ) -> Result<()> {
        unsafe {
            let d = &self.destino;
            d.BindDC(l.dc, &RECT { left: 0, top: 0, right: l.ancho, bottom: l.alto })?;
            d.BeginDraw();
            d.Clear(Some(&D2D1_COLOR_F::default()));
            let base = mover(-x, -y);
            let r = self.trazos(fondo, base, detalle, &[]);
            d.SetTransform(&base);
            let poner = |f: &Foto, px: f32, py: f32, k: f32, opacidad: f32| {
                if opacidad > 0.0 {
                    let r = Rect::new(px - f.dx * k, py - f.dy * k, f.ancho * k, f.alto * k);
                    let modo = D2D1_BITMAP_INTERPOLATION_MODE_LINEAR;
                    d.DrawBitmap(&f.imagen, Some(&marco(&r)), opacidad, modo, None);
                }
            };
            if let Some((f, r)) = chica {
                poner(f, r.x, r.y, 1.0, q.chico);
            }
            let recorta = !fondo.is_empty();
            if recorta {
                d.PushAxisAlignedClip(&marco(&q.r), D2D1_ANTIALIAS_MODE_ALIASED);
            }
            poner(grande, q.r.x, q.r.y, q.k, q.grande);
            if recorta {
                d.PopAxisAlignedClip();
            }
            d.SetTransform(&mover(0.0, 0.0));
            d.EndDraw(None, None)?;
            r
        }
    }

    /// Lo mismo que `pintar`, partiendo de `fondo`: una copia del lienzo sin la mascota.
    pub fn pintar_mascota(
        &self,
        l: &mut Lienzo,
        fondo: &[u8],
        e: &Escena,
        escala: f32,
        detalle: u32,
        mascota: Mascota,
    ) -> Result<()> {
        if l.bits().len() == fondo.len() {
            l.bits().copy_from_slice(fondo);
        }
        let Some(m) = e.mascota else { return Ok(()) };
        // Solo se toca el trozo donde cabe, gire como gire
        let radio = ALCANCE_MASCOTA * m.escala * escala;
        let (cx, cy) = ((m.x - e.caja.x) * escala, (m.y - e.caja.y) * escala);
        let (x0, y0) = (((cx - radio).floor() as i32).max(0), ((cy - radio).floor() as i32).max(0));
        let (x1, y1) = (((cx + radio).ceil() as i32).min(l.ancho), ((cy + radio).ceil() as i32).min(l.alto));
        if x1 <= x0 || y1 <= y0 {
            return Ok(());
        }
        unsafe {
            let d = &self.destino;
            d.BindDC(l.dc, &RECT { left: x0, top: y0, right: x1, bottom: y1 })?;
            d.BeginDraw();
            let base = mover(-e.caja.x, -e.caja.y) * poner(0.0, 0.0, 0.0, escala) * mover(-x0 as f32, -y0 as f32);
            let r = self.mascota(mascota, poner(m.x, m.y, m.giro, m.escala) * base, detalle);
            d.SetTransform(&mover(0.0, 0.0));
            d.EndDraw(None, None)?;
            r
        }
    }

    unsafe fn mascota(&self, mascota: Mascota, t: Matrix3x2, detalle: u32) -> Result<()> {
        unsafe {
            match mascota {
                Mascota::Trazos(v) => self.trazos(v, t, detalle, &[]),
                Mascota::Imagen(i) => {
                    self.destino.SetTransform(&t);
                    self.poner_imagen(&i.imagen, &i.caja);
                    Ok(())
                }
            }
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
                    Trazo::Degradado { r, radio, de, a } => {
                        let p =
                            |c, posicion| D2D1_GRADIENT_STOP { position: posicion, color: color(Color::Fijo(c), 0) };
                        let v = [p(*de, 0.0), p(*a, 1.0)];
                        let v = d.CreateGradientStopCollection(&v, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)?;
                        let puntos = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                            startPoint: punto(r.x, r.y),
                            endPoint: punto(r.x + r.w, r.y + r.h),
                        };
                        let b = d.CreateLinearGradientBrush(&puntos, None, &v)?;
                        let r = D2D1_ROUNDED_RECT { rect: marco(r), radiusX: *radio, radiusY: *radio };
                        d.FillRoundedRectangle(&r, &b);
                    }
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
            let clara = tinta.rgba(detalle).to_be_bytes()[..3].iter().any(|c| *c > 0x80);
            let sombra =
                (clara && matches!(letra, Letra::Fina | Letra::Normal)).then_some((1.2, Color::Fijo(0x000000a0)));
            for (dy, c) in sombra.into_iter().chain([(0.0, *tinta)]) {
                let b = self.destino.CreateSolidColorBrush(&color(c, detalle), None)?;
                let o = punto(x0, y - m.baseline + dy);
                self.destino.DrawTextLayout(o, &l, &b, D2D1_DRAW_TEXT_OPTIONS_NONE);
            }
            Ok(())
        }
    }
}

/// Lo más lejos que llega cualquier dibujo de la mascota desde sus pies.
const ALCANCE_MASCOTA: f32 = 21.0;

#[cfg(test)]
mod pruebas {
    use super::*;
    use vitral_nucleo::*;

    #[test]
    fn cuadrado_puro_no_se_transparenta() {
        let mut px = vec![200; 20 * 20 * 4];
        redondear(&mut px, 20, 0.0);
        assert!(px.iter().all(|c| *c == 200));
    }
    #[test]
    fn esquinas_redondeadas() {
        let mut px = vec![200u8; 20 * 20 * 4];
        redondear(&mut px, 20, 10.0);
        let en = |x: usize, y: usize| px[(y * 20 + x) * 4 + 3];
        assert_eq!((en(0, 0), en(19, 19), en(10, 10), en(10, 1)), (0, 0, 200, 200));
        assert!(en(2, 3) > 0 && en(2, 3) < 200);
    }

    #[test]
    fn el_vuelo_acaba_en_lo_mismo_que_se_pinta() {
        let p = Pintor::nuevo().unwrap();
        let a = AjusteWidget::default();
        let e = componer_widget(Cual::Pendientes, &a, false, &Datos::default()).0;
        let mut l = Lienzo::nuevo(e.caja.w as i32, e.caja.h as i32).unwrap();
        let f = funda(&e).unwrap();
        let v = Vuelo::nuevo((Rect::new(4.0, 4.0, 64.0, 64.0), 32.0), (f.r, f.radio), true, Movimiento::Rebote);
        let foto = p.foto(&e, 1.0, 0xe07a55, &[], false).unwrap();
        let q = v.cuadro(1000.0);
        p.volar(&l, (0.0, 0.0), &q, &vestir(&e, q.r, q.radio, 1.0), 0xe07a55, &foto, None).unwrap();
        let vuelo = l.copia();
        p.pintar(&l, &e, 1.0, 0xe07a55, Mascota::Trazos(&[]), &[]).unwrap();
        let peor = l.copia().iter().zip(&vuelo).map(|(a, b)| a.abs_diff(*b)).max();
        assert!(peor <= Some(3), "{peor:?}");
    }

    #[test]
    fn repintar_solo_la_mascota_se_ve_igual() {
        let p = Pintor::nuevo().unwrap();
        let m = Momento { hora: 23, minuto: 47, dia_semana: 5, dia: 25, mes: 12 };
        let o = Opciones { h24: true, fecha: true, mascota: true };
        for (i, estilo) in Estilo::TODOS.into_iter().enumerate() {
            let k = [1.0, 0.75, 1.3, 1.1, 1.0][i];
            let e = componer(estilo, &m, &o);
            let mut l = Lienzo::nuevo((e.caja.w * k).ceil() as i32, (e.caja.h * k).ceil() as i32).unwrap();
            let fin = e.mascota.unwrap();
            let sola = Escena { mascota: None, ..e.clone() };
            p.pintar(&l, &sola, k, 0xe07a55, Mascota::Trazos(&[]), &[]).unwrap();
            let base = l.copia();
            let pose = [Pose::Duerme, Pose::Cafe, Pose::Trabaja, Pose::Camina, Pose::Musica][i];
            for (paso, dx) in [(true, -31.4), (false, 12.7), (true, 0.0)] {
                let sitio = SitioMascota { x: fin.x + dx, giro: fin.giro + dx, ..fin };
                let e = Escena { mascota: Some(sitio), ..e.clone() };
                let t = cuco(pose, paso);
                p.pintar(&l, &e, k, 0xe07a55, Mascota::Trazos(&t), &[]).unwrap();
                let entero = l.copia();
                p.pintar_mascota(&mut l, &base, &e, k, 0xe07a55, Mascota::Trazos(&t)).unwrap();
                let igual = l.copia() == entero;
                assert!(igual, "{estilo:?} {dx}");
                assert!(entero != base);
            }
        }
    }
}
