//! Claude, la mascota por defecto. Dibujo propio a base de rectángulos.
use crate::{Actividad, Color, Rect, Trazo, escena::camino};
use std::path::{Path, PathBuf};

/// Trazos con los pies en (0, 0). `paso` levanta dos patas, para el paseo del minuto.
pub fn claude(a: Actividad, paso: bool) -> Vec<Trazo> {
    const PIEL: u32 = 0xd97757;
    const OJO: u32 = 0x1a1512;
    const CLARO: u32 = 0xf3f1ec;
    const GRIS: u32 = 0xa3a19c;
    let (l1, l2) = if paso { (-1.0, 0.0) } else { (0.0, 0.0) };
    let mut v = vec![
        (-4.0, -2.1 + l1, 1.0, 2.1, PIEL),
        (1.0, -2.1 + l1, 1.0, 2.1, PIEL),
        (-2.0, -2.1 + l2, 1.0, 2.1, PIEL),
        (3.0, -2.1 + l2, 1.0, 2.1, PIEL),
        (-5.0, -8.0, 10.0, 6.0, PIEL),
        (-7.0, -5.5, 2.1, 2.0, PIEL),
        (4.9, -5.5, 2.1, 2.0, PIEL),
    ];
    if a == Actividad::Duerme {
        v.extend([(-3.5, -5.5, 2.0, 0.5, OJO), (1.5, -5.5, 2.0, 0.5, OJO)]);
    } else {
        v.extend([(-3.0, -6.5, 1.0, 1.8, OJO), (2.0, -6.5, 1.0, 1.8, OJO)]);
    }
    v.extend(match a {
        Actividad::Duerme => vec![
            (-5.0, -9.0, 10.0, 1.0, 0x7fa6d8),
            (-3.0, -10.0, 7.0, 1.0, 0x7fa6d8),
            (0.0, -11.0, 5.0, 1.0, 0x7fa6d8),
            (5.0, -10.5, 1.5, 1.5, CLARO),
        ],
        Actividad::Cafe => vec![
            (7.0, -6.0, 3.0, 3.0, CLARO),
            (10.0, -5.5, 1.0, 1.5, CLARO),
            (7.5, -8.0, 0.5, 1.3, GRIS),
            (9.0, -8.7, 0.5, 1.6, GRIS),
        ],
        Actividad::Trabaja => vec![
            (5.5, -4.5, 5.5, 3.5, 0x8d929b),
            (6.0, -4.0, 4.5, 2.5, 0x263247),
            (6.5, -3.5, 2.0, 0.4, 0x7fd1a5),
            (6.5, -2.7, 3.0, 0.4, 0x7fd1a5),
            (4.5, -1.0, 7.5, 1.0, 0xc3c7ce),
        ],
        Actividad::Come => {
            vec![(7.0, -6.5, 3.0, 1.0, 0xe8b45c), (6.8, -5.5, 3.4, 0.6, 0x7fb069), (7.0, -4.9, 3.0, 1.0, 0xe8b45c)]
        }
        Actividad::Musica => vec![
            (-5.0, -9.2, 10.0, 0.8, 0xdedcd6),
            (-5.9, -9.2, 1.0, 2.5, 0xdedcd6),
            (4.9, -9.2, 1.0, 2.5, 0xdedcd6),
            (-6.3, -7.2, 1.5, 2.6, 0x5a5d66),
            (4.8, -7.2, 1.5, 2.6, 0x5a5d66),
            (9.0, -11.0, 0.6, 3.0, 0xdedcd6),
            (7.9, -8.6, 1.7, 1.1, 0xdedcd6),
            (9.0, -11.0, 1.7, 0.6, 0xdedcd6),
        ],
    });
    let mut t: Vec<Trazo> = v
        .into_iter()
        .map(|(x, y, w, h, c)| Trazo::Rect { r: Rect::new(x, y, w, h), radio: 0.0, color: Color::Fijo(c << 8 | 0xff) })
        .collect();
    if a == Actividad::Duerme {
        for (x, y, k) in [(8.2, -11.0, 1.7), (10.7, -13.4, 1.2)] {
            t.push(Trazo::Camino {
                pasos: camino("M0 0H1L0 1.1H1", k, x, y),
                relleno: false,
                grosor: 0.35,
                color: Color::Fijo(GRIS << 8 | 0xff),
            });
        }
    }
    t
}

/// Claude con un despertador en alto, para cuando suena una alarma o el temporizador.
pub fn claude_alarma() -> Vec<Trazo> {
    const PIEL: u32 = 0xd97757;
    const OJO: u32 = 0x1a1512;
    const LUZ: u32 = 0xf0c04e;
    [
        (-4.0, -2.1, 1.0, 2.1, PIEL),
        (1.0, -2.1, 1.0, 2.1, PIEL),
        (-2.0, -2.1, 1.0, 2.1, PIEL),
        (3.0, -2.1, 1.0, 2.1, PIEL),
        (-5.0, -8.0, 10.0, 6.0, PIEL),
        (-3.0, -6.5, 1.0, 1.8, OJO),
        (2.0, -6.5, 1.0, 1.8, OJO),
        (-6.9, -9.5, 2.0, 4.1, PIEL),
        (4.9, -9.5, 2.0, 4.1, PIEL),
        (-5.5, -15.0, 11.0, 0.8, 0xdedcd6),
        (-4.5, -14.5, 9.0, 5.0, 0xe5484d),
        (-3.5, -13.7, 7.0, 3.5, 0xf3f1ec),
        (-0.3, -13.2, 0.6, 1.7, OJO),
        (-0.3, -11.9, 1.9, 0.6, OJO),
        (-6.0, -14.8, 2.0, 1.3, LUZ),
        (4.0, -14.8, 2.0, 1.3, LUZ),
        (-1.3, -4.1, 2.6, 1.3, OJO),
        (-9.0, -12.5, 1.6, 0.6, LUZ),
        (7.4, -12.5, 1.6, 0.6, LUZ),
        (-9.4, -10.5, 1.6, 0.6, LUZ),
        (7.8, -10.5, 1.6, 0.6, LUZ),
    ]
    .map(|(x, y, w, h, c)| Trazo::Rect { r: Rect::new(x, y, w, h), radio: 0.0, color: Color::Fijo(c << 8 | 0xff) })
    .into()
}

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

/// PNG de una mascota propia; sin esa pose, la base. `None` significa usar a Claude.
pub fn imagen_mascota(id: &str, pose: Pose, datos: &Path) -> Option<PathBuf> {
    if id == "claude" || id.is_empty() || id.contains(['\\', '/', ':']) || id.starts_with('.') {
        return None;
    }
    let c = datos.join("mascotas").join(id);
    [pose, Pose::Base].into_iter().map(|p| c.join(format!("{}.png", p.archivo()))).find(|r| r.is_file())
}
