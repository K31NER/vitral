//! Lo que enseñan Limpieza, Proyectos, Sonido y Bandeja.
use crate::Rect;
use crate::ajustes::{candado, guardar_toml, leer_toml};
use serde::{Deserialize, Serialize};
use std::{io, path::Path, path::PathBuf};

pub const MAX_BANDEJA: usize = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Lenguaje {
    #[default]
    Rust,
    JavaScript,
    Python,
}

impl Lenguaje {
    /// De quién es una carpeta que se puede borrar sin perder nada. `hay` dice si existe un archivo a su lado:
    /// sin la lista de lo que lleva dentro no se podría volver a crear.
    pub fn de_resto(carpeta: &str, hay: impl Fn(&str) -> bool) -> Option<Lenguaje> {
        let (l, listas): (_, &[&str]) = match carpeta {
            "target" => (Lenguaje::Rust, &["Cargo.toml"]),
            "node_modules" => (Lenguaje::JavaScript, &["package.json"]),
            ".venv" | "venv" => (Lenguaje::Python, &["requirements.txt", "pyproject.toml", "Pipfile"]),
            _ => return None,
        };
        listas.iter().any(|f| hay(f)).then_some(l)
    }
}

/// Una carpeta que se vuelve a crear al compilar.
#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Resto {
    pub nombre: String,
    /// La carpeta que se borra, no la del proyecto.
    pub ruta: String,
    pub lenguaje: Lenguaje,
    /// 0 cuando ya está limpia.
    pub bytes: u64,
}

/// La última medida, para no tener que medir cada vez que arranca.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Medida {
    /// La carpeta que se miró.
    pub de: String,
    pub restos: Vec<Resto>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Borra {
    Uno(usize),
    Todo,
}

/// «6,2 GB» o «740 MB».
pub fn tamano(bytes: u64) -> String {
    let mb = (bytes as f64 / (1u64 << 20) as f64).round().max(1.0);
    let gb = bytes as f64 / (1u64 << 30) as f64;
    match () {
        _ if mb < 1024.0 => format!("{mb} MB"),
        _ if gb < 9.95 => format!("{gb:.1} GB").replace('.', ","),
        _ => format!("{gb:.0} GB"),
    }
}
/// Para el círculo compacto.
pub fn tamano_corto(bytes: u64) -> String {
    let (unidad, parte) = if bytes >= 1 << 30 { ("GB", 1u64 << 30) } else { ("MB", 1 << 20) };
    format!("{:.0} {unidad}", (bytes as f64 / parte as f64).clamp(1.0, 999.0))
}

/// Un repositorio de git.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Proyecto {
    pub nombre: String,
    pub ruta: String,
    pub rama: String,
    /// Archivos sin guardar en un commit.
    pub cambios: usize,
    /// Desde la última vez que se tocó.
    pub minutos: u64,
}

pub fn hace(minutos: u64) -> String {
    match (minutos, minutos / 60, minutos / 1440) {
        (0, ..) => "ahora".into(),
        (m, 0, _) => format!("hace {m} min"),
        (_, h, 0) => format!("hace {h} h"),
        (.., 1) => "ayer".into(),
        (.., d) => format!("hace {d} días"),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Canal {
    pub nombre: String,
    /// De 0 a 100.
    pub volumen: u8,
    pub mudo: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Sonido {
    /// El primero es el general; sin salida de audio no hay ninguno.
    pub canales: Vec<Canal>,
    pub salidas: Vec<String>,
    /// La que está en uso.
    pub salida: usize,
}

/// Referencias a archivos: nunca se mueven de su sitio.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Bandeja {
    pub archivos: Vec<String>,
}

impl Bandeja {
    pub fn leer(carpeta: &Path) -> io::Result<(Bandeja, Option<PathBuf>)> {
        leer_toml(carpeta, "bandeja")
    }
    /// Como `Ajustes::cambiar`.
    pub fn cambiar(carpeta: &Path, f: impl FnOnce(&mut Bandeja)) -> io::Result<(Bandeja, Option<PathBuf>)> {
        let _candado = candado(carpeta)?;
        let (mut b, roto) = Bandeja::leer(carpeta)?;
        f(&mut b);
        guardar_toml(carpeta, "bandeja", &b)?;
        Ok((b, roto))
    }
    pub fn anadir(&mut self, rutas: impl IntoIterator<Item = String>) {
        for r in rutas {
            let esta = self.archivos.iter().any(|a| a.to_lowercase() == r.to_lowercase());
            if !esta && self.archivos.len() < MAX_BANDEJA {
                self.archivos.push(r);
            }
        }
    }
}

/// Radio del tirador de un deslizador.
pub(crate) const TIRADOR: f32 = 9.0;

/// El volumen que toca al pulsar en (x, y) un deslizador que ocupa `r`.
pub fn volumen_en(r: &Rect, x: f32, y: f32, de_pie: bool) -> u8 {
    let parte = if de_pie {
        (r.y + r.h - TIRADOR - y) / (r.h - 2.0 * TIRADOR)
    } else {
        (x - r.x - TIRADOR) / (r.w - 2.0 * TIRADOR)
    };
    (parte.clamp(0.0, 1.0) * 100.0).round() as u8
}
