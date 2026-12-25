//! El sonido de las alarmas, en un proceso aparte que solo vive mientras suena.
use std::{path::PathBuf, sync::mpsc};
use windows::Foundation::TypedEventHandler;
use windows::Media::Core::MediaSource;
use windows::Media::Playback::{MediaPlayer, MediaPlayerAudioCategory};
use windows::Storage::StorageFile;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};
use windows::Win32::UI::Shell::FOLDERID_Windows;
use windows::core::{HSTRING, Result};

/// Si no hay nadie para pararlo, se calla solo.
const TOPE_MS: u32 = 10 * 60_000;

pub fn carpeta_de_windows() -> PathBuf {
    crate::carpeta(&FOLDERID_Windows).unwrap_or_else(|_| "C:\\Windows".into()).join("Media")
}

fn poner(r: &MediaPlayer, ruta: &HSTRING) -> Result<()> {
    r.SetSource(&MediaSource::CreateFromStorageFile(&StorageFile::GetFileFromPathAsync(ruta)?.join()?)?)
}

/// `ruta volumen proceso [una]`: suena hasta que lo cierren, termine `proceso` o pase el tope.
pub fn sonar(args: &[HSTRING]) -> Result<()> {
    let [ruta, volumen, proceso, resto @ ..] = args else { return Ok(()) };
    let numero = |t: &HSTRING| t.to_string_lossy().parse::<u32>().unwrap_or(0);
    let r = MediaPlayer::new()?;
    // Que no salga en los controles de música, ni en los de Windows ni en los de Vitral
    r.CommandManager()?.SetIsEnabled(false)?;
    r.SetAudioCategory(MediaPlayerAudioCategory::Alerts)?;
    r.SetIsLoopingEnabled(resto.is_empty())?;
    r.SetVolume(numero(volumen).min(100) as f64 / 100.0)?;
    r.MediaEnded(&TypedEventHandler::new(|_, _| std::process::exit(0)))?;
    let (tx, rx) = mpsc::channel();
    r.MediaFailed(&TypedEventHandler::new(move |_, _| {
        let _ = tx.send(());
        Ok(())
    }))?;
    let reserva = HSTRING::from(carpeta_de_windows().join("Alarm01.wav").as_path());
    if poner(&r, ruta).is_err() {
        poner(&r, &reserva)?;
    }
    r.Play()?;
    let otro = r.clone();
    std::thread::spawn(move || {
        // Un archivo que no se puede leer no deja muda la alarma
        if rx.recv().is_ok() {
            let _ = poner(&otro, &reserva).and_then(|_| otro.Play());
        }
    });
    unsafe {
        let p = OpenProcess(PROCESS_SYNCHRONIZE, false, numero(proceso))?;
        WaitForSingleObject(p, TOPE_MS);
        let _ = CloseHandle(p);
    }
    Ok(())
}
