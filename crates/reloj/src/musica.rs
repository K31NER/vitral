//! Lo que suena según Windows. Un hilo que duerme hasta que cambia algo.
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use vitral_nucleo::{Musica, Orden};
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Sesion, GlobalSystemMediaTransportControlsSessionManager as Gestor,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Estado,
};
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize, IStream};
use windows::Win32::System::WinRT::CreateStreamOverRandomAccessStream;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::core::Result;

/// Una carátula mayor que esto no se lee.
const TOPE: usize = 4 << 20;

enum Aviso {
    OtraSesion,
    Cambio,
    Orden(Orden),
    Fin,
}

/// Lo último que se sabe y la carátula tal como la da el reproductor.
pub type Suena = (Musica, Option<Arc<Vec<u8>>>);

/// Al soltarla deja de escuchar.
pub struct Escucha {
    avisos: Sender<Aviso>,
    ultimo: Arc<Mutex<Suena>>,
}

impl Escucha {
    /// Manda `mensaje` a `v` cada vez que cambia lo que suena.
    pub fn nueva(v: HWND, mensaje: u32) -> Self {
        let (avisos, llegan) = channel();
        let ultimo = Arc::new(Mutex::new(Suena::default()));
        let (suyo, tx, v) = (ultimo.clone(), avisos.clone(), v.0 as usize);
        std::thread::spawn(move || unsafe {
            if CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() {
                let _ = escuchar(&tx, &llegan, |s| {
                    if let Ok(mut u) = suyo.lock()
                        && *u != s
                    {
                        *u = s;
                        let _ = PostMessageW(Some(HWND(v as *mut _)), mensaje, WPARAM(0), LPARAM(0));
                    }
                });
                CoUninitialize();
            }
        });
        Escucha { avisos, ultimo }
    }
    pub fn ultimo(&self) -> Suena {
        self.ultimo.lock().map(|u| u.clone()).unwrap_or_default()
    }
    pub fn mandar(&self, o: Orden) {
        let _ = self.avisos.send(Aviso::Orden(o));
    }
}
impl Drop for Escucha {
    fn drop(&mut self) {
        let _ = self.avisos.send(Aviso::Fin);
    }
}

fn escuchar(tx: &Sender<Aviso>, llegan: &Receiver<Aviso>, contar: impl Fn(Suena)) -> Result<()> {
    let gestor = Gestor::RequestAsync()?.join()?;
    let t = tx.clone();
    let ficha = gestor.CurrentSessionChanged(&TypedEventHandler::new(move |_, _| {
        let _ = t.send(Aviso::OtraSesion);
        Ok(())
    }))?;
    'fin: loop {
        let sesion = gestor.GetCurrentSession().ok();
        let fichas = sesion.as_ref().map(|s| atender(s, tx));
        loop {
            contar(sesion.as_ref().map(leer).unwrap_or_default());
            let Ok(mut a) = llegan.recv() else { break 'fin };
            let mut otra = false;
            loop {
                match a {
                    Aviso::Fin => {
                        soltar(&sesion, fichas);
                        break 'fin;
                    }
                    Aviso::OtraSesion => otra = true,
                    Aviso::Cambio => {}
                    Aviso::Orden(o) => {
                        if let Some(s) = &sesion {
                            let _ = mandar(s, o);
                        }
                    }
                }
                // Cada canción da varios avisos seguidos
                match llegan.recv_timeout(Duration::from_millis(60)) {
                    Ok(b) => a = b,
                    Err(_) => break,
                }
            }
            if otra {
                break;
            }
        }
        soltar(&sesion, fichas);
    }
    gestor.RemoveCurrentSessionChanged(ficha)
}

type Fichas = (Option<i64>, Option<i64>);

fn atender(s: &Sesion, tx: &Sender<Aviso>) -> Fichas {
    let (a, b) = (tx.clone(), tx.clone());
    let datos = s.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| {
        let _ = a.send(Aviso::Cambio);
        Ok(())
    }));
    let marcha = s.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| {
        let _ = b.send(Aviso::Cambio);
        Ok(())
    }));
    (datos.ok(), marcha.ok())
}
fn soltar(s: &Option<Sesion>, fichas: Option<Fichas>) {
    if let (Some(s), Some((a, b))) = (s, fichas) {
        let _ = a.map(|a| s.RemoveMediaPropertiesChanged(a));
        let _ = b.map(|b| s.RemovePlaybackInfoChanged(b));
    }
}

fn mandar(s: &Sesion, o: Orden) -> Result<bool> {
    match o {
        Orden::Anterior => s.TrySkipPreviousAsync()?.join(),
        Orden::Alternar => s.TryTogglePlayPauseAsync()?.join(),
        Orden::Siguiente => s.TrySkipNextAsync()?.join(),
    }
}

fn leer(s: &Sesion) -> Suena {
    let Ok(p) = s.TryGetMediaPropertiesAsync().and_then(|p| p.join()) else { return Suena::default() };
    let texto =
        |t: Result<windows::core::HSTRING>| t.map(|t| t.to_string_lossy().trim().to_string()).unwrap_or_default();
    let (titulo, artista) = (texto(p.Title()), texto(p.Artist()));
    if titulo.is_empty() {
        return Suena::default();
    }
    let suena = s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).is_ok_and(|e| e == Estado::Playing);
    let imagen = (|| {
        let r = p.Thumbnail().ok()?.OpenReadAsync().ok()?.join().ok()?;
        let s: IStream = unsafe { CreateStreamOverRandomAccessStream(&r) }.ok()?;
        let mut v = Vec::new();
        let mut trozo = [0u8; 16384];
        loop {
            let mut n = 0;
            unsafe { s.Read(trozo.as_mut_ptr().cast(), trozo.len() as u32, Some(&mut n)) }.ok().ok()?;
            if n == 0 {
                return (!v.is_empty()).then(|| Arc::new(v));
            }
            v.extend_from_slice(&trozo[..n as usize]);
            if v.len() > TOPE {
                return None;
            }
        }
    })();
    (Musica { titulo, artista, suena, caratula: imagen.is_some() }, imagen)
}
