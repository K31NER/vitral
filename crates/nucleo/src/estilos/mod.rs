use crate::{Alinear, Color, Escena, Letra, Momento, Trazo};
use serde::{Deserialize, Serialize};

pub mod aviso;
mod cifras;
mod cornisa;
pub mod funciones;
pub mod grupo;
pub mod menu;
mod nuevos;
mod orbita;
mod paseo;
mod pixel;
mod trabajo;
mod ventana;
pub mod widget;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Estilo {
    #[default]
    Pixel,
    Paseo,
    Orbita,
    Cornisa,
    Ventana,
}

impl Estilo {
    pub const TODOS: [Estilo; 5] = [Estilo::Pixel, Estilo::Paseo, Estilo::Orbita, Estilo::Cornisa, Estilo::Ventana];
    pub fn nombre(self) -> &'static str {
        ["Píxel", "Paseo", "Órbita", "Cornisa", "Ventana"][self as usize]
    }
    pub fn siguiente(self) -> Self {
        Self::TODOS[(self as usize + 1) % 5]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Opciones {
    pub h24: bool,
    pub fecha: bool,
    pub mascota: bool,
}

/// Las coordenadas son las de la demo: una pantalla de 1917 x 1065.
pub fn componer(e: Estilo, m: &Momento, o: &Opciones) -> Escena {
    let hora = m.hora_texto(o.h24);
    let mut x = match e {
        Estilo::Pixel => pixel::escena(m, &hora),
        Estilo::Paseo => paseo::escena(m, &hora),
        Estilo::Orbita => orbita::escena(m, &hora),
        Estilo::Cornisa => cornisa::escena(m, &hora),
        Estilo::Ventana => ventana::escena(m, &hora),
    };
    if !o.fecha {
        x.trazos.retain(|t| !matches!(t, Trazo::Texto { .. }));
    }
    if !o.mascota {
        x.mascota = None;
    }
    x
}

/// Borde derecho común de los relojes.
const DERECHA: f32 = 1770.0;

fn fecha(x: f32, y: f32, alto: f32, alinear: Alinear, texto: String) -> Trazo {
    let color = Color::Fijo(crate::TEXTO << 8 | 0xff);
    Trazo::Texto { x, y, alto, alinear, texto, ancho: 0.0, letra: Letra::Fina, color, tachado: false }
}
