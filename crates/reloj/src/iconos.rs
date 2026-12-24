//! Iconos del escritorio: dónde están y cómo son los de las carpetas agrupadas.
use std::path::Path;
use vitral_nucleo::Rect;
use windows::Win32::Foundation::{HWND, POINT, SIZE};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::Common::{ITEMIDLIST, STRRET};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::GetWindowRect;
use windows::core::{HSTRING, Interface, Result};

pub struct Icono {
    pub nombre: String,
    /// Posición tal como la da y la espera Windows.
    pub posicion: (i32, i32),
    /// Celda que ocupa, en coordenadas de pantalla.
    pub zona: Rect,
}

fn vista() -> Result<(IFolderView2, HWND)> {
    unsafe {
        let v: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_ALL)?;
        let mut h = 0i32;
        let vacio = VARIANT::default();
        let d = v.FindWindowSW(&vacio, &vacio, SWC_DESKTOP, &mut h, SWFO_NEEDDISPATCH)?;
        let n: IShellBrowser = d.cast::<IServiceProvider>()?.QueryService(&SID_STopLevelBrowser)?;
        let s = n.QueryActiveShellView()?;
        Ok((s.cast()?, s.GetWindow()?))
    }
}

fn recorrer(v: &IFolderView2, mut f: impl FnMut(*const ITEMIDLIST, String, POINT)) -> Result<()> {
    unsafe {
        let carpeta: IShellFolder = v.GetFolder()?;
        for i in 0..v.ItemCount(SVGIO_ALLVIEW)? {
            let Ok(id) = v.Item(i) else { continue };
            let id = id as *const ITEMIDLIST;
            let mut r = STRRET::default();
            let mut b = [0u16; 1024];
            if carpeta.GetDisplayNameOf(id, SHGDN_FORPARSING, &mut r).is_ok()
                && StrRetToBufW(&mut r, Some(id), &mut b).is_ok()
                && let Ok(p) = v.GetItemPosition(id)
            {
                let ruta = String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(0)]);
                f(id, ruta, p);
            }
            CoTaskMemFree(Some(id.cast()));
        }
    }
    Ok(())
}

pub fn leer() -> Result<Vec<Icono>> {
    let (v, ventana) = vista()?;
    let (mut paso, mut lado, mut modo) = (POINT::default(), 0, FOLDERVIEWMODE::default());
    let mut marco = Default::default();
    unsafe {
        v.GetSpacing(&mut paso)?;
        v.GetViewModeAndIconSize(&mut modo, &mut lado)?;
        GetWindowRect(ventana, &mut marco)?;
    }
    // El tamaño viene en puntos lógicos; la posición, en píxeles
    let lado = lado as f32 * unsafe { windows::Win32::UI::HiDpi::GetDpiForWindow(ventana) } as f32 / 96.0;
    let mut iconos = Vec::new();
    recorrer(&v, |_, ruta, p| {
        let x = (marco.left + p.x) as f32 + lado / 2.0 - paso.x as f32 / 2.0;
        iconos.push(Icono {
            nombre: Path::new(&ruta).file_name().map_or(ruta.clone(), |n| n.to_string_lossy().into_owned()),
            posicion: (p.x, p.y),
            zona: Rect::new(x, (marco.top + p.y) as f32, paso.x as f32, paso.y as f32 - 8.0),
        });
    })?;
    Ok(iconos)
}

/// Devuelve a su sitio los iconos de las carpetas que vuelven a verse, si nadie lo ha ocupado.
/// Devuelve si ya no queda ninguno por aparecer.
pub fn volver(sitios: &[(String, (i32, i32))]) -> Result<bool> {
    let (v, _) = vista()?;
    let sitio_de = |ruta: &str| {
        let n = Path::new(ruta).file_name()?.to_str()?;
        sitios.iter().find(|(s, _)| s == n).map(|(_, p)| *p)
    };
    let (mut suyos, mut ajenos) = (vec![], vec![]);
    recorrer(&v, |id, ruta, p| match sitio_de(&ruta) {
        Some(s) => suyos.push((unsafe { ILClone(id) }, (p.x, p.y), s)),
        None => ajenos.push((p.x, p.y)),
    })?;
    let vistos = suyos.len();
    // Todas a la vez: una puede estar ahora en el hueco de otra
    let (ids, puntos): (Vec<*const ITEMIDLIST>, Vec<POINT>) = suyos
        .iter()
        .filter(|(_, p, s)| p != s && !ajenos.contains(s))
        .map(|(id, _, s)| (*id as *const _, POINT { x: s.0, y: s.1 }))
        .unzip();
    let r = if ids.is_empty() {
        Ok(())
    } else {
        let n = ids.len() as u32;
        unsafe { v.SelectAndPositionItems(n, ids.as_ptr(), Some(puntos.as_ptr()), SVSI_POSITIONITEM.0 as u32) }
    };
    suyos.iter().for_each(|(id, ..)| unsafe { ILFree(Some(*id as *const _)) });
    r.map(|_| vistos >= sitios.len())
}

/// Como `volver`, dando tiempo a que el Explorador enseñe las carpetas.
pub fn volver_con_calma(sitios: &[(String, (i32, i32))]) {
    if sitios.is_empty() {
        return;
    }
    for _ in 0..12 {
        std::thread::sleep(std::time::Duration::from_millis(150));
        if volver(sitios).unwrap_or(true) {
            break;
        }
    }
}

/// Pide al escritorio que vuelva a leer qué carpetas se ven.
pub fn refrescar(escritorio: &Path) {
    let r = HSTRING::from(escritorio);
    unsafe { SHChangeNotify(SHCNE_UPDATEDIR, SHCNF_PATHW | SHCNF_FLUSH, Some(r.as_ptr().cast()), None) };
}

/// Icono de una carpeta tal como lo muestra Windows, en BGRA premultiplicado: (ancho, alto, píxeles).
pub fn de_carpeta(ruta: &Path, lado: i32) -> Result<(u32, u32, Vec<u8>)> {
    unsafe {
        let f: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(ruta), None)?;
        let m = f.GetImage(SIZE { cx: lado, cy: lado }, SIIGBF_RESIZETOFIT)?;
        let mut b = BITMAP::default();
        GetObjectW(m.into(), size_of::<BITMAP>() as i32, Some((&raw mut b).cast()));
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: b.bmWidth,
                biHeight: -b.bmHeight.abs(),
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut px = vec![0u8; (b.bmWidth * b.bmHeight.abs() * 4) as usize];
        let dc = GetDC(None);
        let n = GetDIBits(dc, m, 0, b.bmHeight.unsigned_abs(), Some(px.as_mut_ptr().cast()), &mut info, DIB_RGB_COLORS);
        ReleaseDC(None, dc);
        let _ = DeleteObject(m.into());
        if n == 0 {
            return Err(windows::core::Error::from_thread());
        }
        Ok((b.bmWidth as u32, b.bmHeight.unsigned_abs(), px))
    }
}
