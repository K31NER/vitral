//! Las poses de la mascota y los dibujos propios del usuario.
use crate::Actividad;
use std::path::{Path, PathBuf};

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
