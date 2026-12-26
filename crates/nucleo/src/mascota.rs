//! Las poses de la mascota y los dibujos propios del usuario.
use crate::{Actividad, Rect};
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

/// Cada dibujo de un set de mascota propio.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    Base,
    Duerme,
    Cafe,
    Trabaja,
    Come,
    Musica,
    Camina,
    /// Mientras suena una alarma o el temporizador.
    Alarma,
}

impl Pose {
    pub const TODAS: [Pose; 8] =
        [Pose::Base, Pose::Duerme, Pose::Cafe, Pose::Trabaja, Pose::Come, Pose::Musica, Pose::Camina, Pose::Alarma];
    pub fn archivo(self) -> &'static str {
        ["base", "duerme", "cafe", "trabaja", "come", "musica", "camina", "alarma"][self as usize]
    }
}

impl From<Actividad> for Pose {
    fn from(a: Actividad) -> Self {
        [Pose::Duerme, Pose::Cafe, Pose::Trabaja, Pose::Come, Pose::Musica][a as usize]
    }
}

/// Id de la mascota que viene con Vitral.
pub const CUCO: &str = "cuco";

/// PNG de una mascota propia; sin esa pose, la base. `None` significa usar a Cuco.
pub fn imagen_mascota(id: &str, pose: Pose, datos: &Path) -> Option<PathBuf> {
    if id == CUCO || id.is_empty() || id.contains(['\\', '/', ':']) || id.starts_with('.') {
        return None;
    }
    let c = datos.join("mascotas").join(id);
    [pose, Pose::Base].into_iter().map(|p| c.join(format!("{}.png", p.archivo()))).find(|r| r.is_file())
}

/// PNG mientras da el paso del minuto: `camina` o, si no lo tiene, lo que esté haciendo. Con `paso` se usa
/// `<pose>-paso.png` si existe, para mover las patas.
pub fn imagen_paseo(id: &str, a: Actividad, paso: bool, datos: &Path) -> Option<PathBuf> {
    let base = imagen_mascota(id, Pose::Base, datos)?;
    let tiene = |n: String| Some(base.with_file_name(n)).filter(|r| r.is_file());
    let p = if tiene("camina.png".into()).is_some() { Pose::Camina } else { a.into() };
    let otro = if paso { tiene(format!("{}-paso.png", p.archivo())) } else { None };
    otro.or_else(|| imagen_mascota(id, p, datos))
}

/// Píxeles de un PNG de mascota por cada unidad del dibujo.
pub const PUNTOS: f32 = 32.0;

/// Lo que ocupa el PNG de una mascota propia, con los pies en (0, 0).
pub fn caja_mascota(png: &Path) -> Rect {
    let mut b = [0u8; 24];
    let leido = File::open(png).and_then(|mut f| f.read_exact(&mut b)).is_ok();
    let lado = |i: usize| u32::from_be_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as f32 / PUNTOS;
    let (w, h) = if leido { (lado(16), lado(20)) } else { (18.0, 14.0) };
    Rect::new(-w / 2.0, -h, w, h)
}
