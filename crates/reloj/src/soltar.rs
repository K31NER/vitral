//! Recibir archivos arrastrados y arrastrarlos a otro programa. Solo se pasan rutas: nada se mueve.
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Ole::*;
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::core::{HSTRING, Ref, Result};
use windows_core::implement;

thread_local! {
    static LISTO: Cell<bool> = const { Cell::new(false) };
    /// Sale de la Bandeja: no se puede soltar en ella misma.
    static NUESTRO: Cell<bool> = const { Cell::new(false) };
    static SOLTADO: RefCell<Vec<String>> = const { RefCell::new(vec![]) };
}

/// Lo soltado desde la última vez.
pub fn recoger() -> Vec<String> {
    SOLTADO.take()
}

/// Manda `mensaje` a `vigia` con 1 al entrar algo que se puede soltar, 0 al irse y 2 al soltarlo.
#[implement(IDropTarget)]
struct Destino {
    vigia: usize,
    mensaje: u32,
    vale: AtomicBool,
}

impl Destino {
    fn di(&self, n: usize) {
        let _ = unsafe { PostMessageW(Some(HWND(self.vigia as *mut _)), self.mensaje, WPARAM(n), LPARAM(0)) };
    }
    fn efecto(&self, e: *mut DROPEFFECT) {
        // Nunca «mover»: el programa de origen borraría el archivo
        unsafe {
            *e = match *e {
                _ if !self.vale.load(Relaxed) => DROPEFFECT_NONE,
                e if e.contains(DROPEFFECT_LINK) => DROPEFFECT_LINK,
                e if e.contains(DROPEFFECT_COPY) => DROPEFFECT_COPY,
                _ => DROPEFFECT_NONE,
            }
        }
    }
}

fn formato() -> FORMATETC {
    FORMATETC {
        cfFormat: CF_HDROP.0,
        ptd: std::ptr::null_mut(),
        dwAspect: DVASPECT_CONTENT.0,
        lindex: -1,
        tymed: TYMED_HGLOBAL.0 as u32,
    }
}

fn rutas(d: &IDataObject) -> Result<Vec<String>> {
    unsafe {
        let mut m = d.GetData(&formato())?;
        let h = HDROP(m.u.hGlobal.0);
        let n = DragQueryFileW(h, u32::MAX, None);
        let v = (0..n).map(|i| {
            let mut b = vec![0u16; DragQueryFileW(h, i, None) as usize + 1];
            let n = DragQueryFileW(h, i, Some(&mut b)) as usize;
            String::from_utf16_lossy(&b[..n])
        });
        let v = v.filter(|r| !r.is_empty()).collect();
        ReleaseStgMedium(&mut m);
        Ok(v)
    }
}

impl IDropTarget_Impl for Destino_Impl {
    fn DragEnter(&self, d: Ref<IDataObject>, _: MODIFIERKEYS_FLAGS, _: &POINTL, e: *mut DROPEFFECT) -> Result<()> {
        let trae = d.as_ref().is_some_and(|d| unsafe { d.QueryGetData(&formato()) }.is_ok());
        self.vale.store(trae && !NUESTRO.get(), Relaxed);
        if self.vale.load(Relaxed) {
            self.di(1);
        }
        self.efecto(e);
        Ok(())
    }
    fn DragOver(&self, _: MODIFIERKEYS_FLAGS, _: &POINTL, e: *mut DROPEFFECT) -> Result<()> {
        self.efecto(e);
        Ok(())
    }
    fn DragLeave(&self) -> Result<()> {
        self.di(0);
        Ok(())
    }
    fn Drop(&self, d: Ref<IDataObject>, _: MODIFIERKEYS_FLAGS, _: &POINTL, e: *mut DROPEFFECT) -> Result<()> {
        self.efecto(e);
        if self.vale.load(Relaxed)
            && let Some(v) = d.as_ref().and_then(|d| rutas(d).ok())
        {
            SOLTADO.with_borrow_mut(|s| s.extend(v));
            self.di(2);
        } else {
            self.di(0);
        }
        Ok(())
    }
}

/// Deja soltar archivos en `v`.
pub fn admitir(v: HWND, vigia: HWND, mensaje: u32) -> Result<()> {
    unsafe {
        if !LISTO.get() {
            OleInitialize(None)?;
            LISTO.set(true);
        }
        let d: IDropTarget = Destino { vigia: vigia.0 as usize, mensaje, vale: AtomicBool::new(false) }.into();
        RegisterDragDrop(v, &d)
    }
}
pub fn dejar_de_admitir(v: HWND) {
    let _ = unsafe { RevokeDragDrop(v) };
}

/// Arrastra archivos desde `v` hasta donde se suelten. No vuelve hasta entonces.
pub fn llevar(v: HWND, archivos: &[String]) -> Result<()> {
    unsafe {
        let mut ids: Vec<*mut ITEMIDLIST> = vec![];
        for a in archivos {
            let mut id = std::ptr::null_mut();
            if SHParseDisplayName(&HSTRING::from(a), None, &mut id, 0, None).is_ok() {
                ids.push(id);
            }
        }
        let r = (|| {
            let suyos: Vec<*const ITEMIDLIST> = ids.iter().map(|i| i.cast_const()).collect();
            let datos: IDataObject =
                SHCreateShellItemArrayFromIDLists(&suyos)?.BindToHandler(None, &BHID_DataObject)?;
            NUESTRO.set(true);
            // Sin «mover»: los originales se quedan donde están
            SHDoDragDrop(Some(v), &datos, None, DROPEFFECT_COPY | DROPEFFECT_LINK)
        })();
        NUESTRO.set(false);
        ids.into_iter().for_each(|i| CoTaskMemFree(Some(i.cast())));
        r.map(drop)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn recibe_rutas_y_nunca_mueve() {
        unsafe {
            OleInitialize(None).unwrap();
            let carpeta = std::env::temp_dir().join(format!("vitral-soltar-{}", std::process::id()));
            std::fs::create_dir_all(&carpeta).unwrap();
            let archivo = carpeta.join("año.txt").to_string_lossy().into_owned();
            std::fs::write(&archivo, "x").unwrap();
            let mut id = std::ptr::null_mut();
            SHParseDisplayName(&HSTRING::from(&archivo), None, &mut id, 0, None).unwrap();
            let datos: IDataObject = SHCreateShellItemArrayFromIDLists(&[id.cast_const()])
                .unwrap()
                .BindToHandler(None, &BHID_DataObject)
                .unwrap();
            let d: IDropTarget = Destino { vigia: 0, mensaje: 0, vale: AtomicBool::new(false) }.into();
            let (teclas, p) = (MODIFIERKEYS_FLAGS(0), POINTL::default());
            let mut e = DROPEFFECT_MOVE;
            d.DragEnter(&datos, teclas, p, &mut e).unwrap();
            assert_eq!(e, DROPEFFECT_NONE);
            e = DROPEFFECT_MOVE | DROPEFFECT_COPY;
            d.Drop(&datos, teclas, p, &mut e).unwrap();
            assert_eq!(e, DROPEFFECT_COPY);
            // Windows puede devolver la ruta larga de una corta (`RUNNER~1`)
            let ruta = |r: &String| std::fs::canonicalize(r).unwrap();
            assert_eq!(recoger().iter().map(ruta).collect::<Vec<_>>(), [ruta(&archivo)]);
            assert!(recoger().is_empty() && std::path::Path::new(&archivo).exists());
            CoTaskMemFree(Some(id.cast()));
            std::fs::remove_dir_all(carpeta).unwrap();
        }
    }
}
