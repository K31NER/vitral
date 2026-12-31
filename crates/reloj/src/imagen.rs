//! El icono de algo del escritorio. Lo usan el reloj y el panel.
use std::path::Path;
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::Shell::*;
use windows::core::{HSTRING, Result};

/// Icono de una carpeta o un acceso directo tal como lo muestra Windows, en BGRA premultiplicado: (ancho, alto, píxeles).
pub fn de(ruta: &Path, lado: i32) -> Result<(u32, u32, Vec<u8>)> {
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
