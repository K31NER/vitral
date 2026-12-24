use crate::Estilo;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ajustes {
    pub estilo: Estilo,
    /// 0xRRGGBB
    pub detalle: u32,
    /// Porcentaje, de 60 a 130.
    pub tamano: u8,
    pub h24: bool,
    pub visible: bool,
    pub fecha: bool,
    pub mascota_visible: bool,
    pub mascota: String,
    pub bloqueado: bool,
    pub ultima: Option<(f32, f32)>,
    /// Una posición por fondo de pantalla.
    pub posiciones: BTreeMap<String, (f32, f32)>,
}

impl Default for Ajustes {
    fn default() -> Self {
        Ajustes {
            estilo: Estilo::Pixel,
            detalle: 0xe07a55,
            tamano: 100,
            h24: false,
            visible: true,
            fecha: true,
            mascota_visible: true,
            mascota: "claude".into(),
            bloqueado: false,
            ultima: None,
            posiciones: BTreeMap::new(),
        }
    }
}

impl Ajustes {
    /// Con un archivo dañado, lo aparta, devuelve dónde quedó y sigue con los valores iniciales.
    pub fn leer(carpeta: &Path) -> (Ajustes, Option<PathBuf>) {
        let (mut a, roto): (Ajustes, _) = leer_toml(carpeta, "ajustes");
        a.tamano = a.tamano.clamp(60, 130);
        a.detalle &= 0xffffff;
        (a, roto)
    }
    pub fn guardar(&self, carpeta: &Path) -> io::Result<()> {
        guardar_toml(carpeta, "ajustes", self)
    }
    pub fn posicion(&self, fondo: Option<&str>) -> Option<(f32, f32)> {
        fondo.and_then(|f| self.posiciones.get(f).copied()).or(self.ultima)
    }
    pub fn recordar(&mut self, fondo: Option<&str>, sitio: (f32, f32)) {
        self.ultima = Some(sitio);
        if let Some(f) = fondo {
            self.posiciones.insert(f.into(), sitio);
        }
    }
}

pub(crate) fn leer_toml<T: DeserializeOwned + Default>(carpeta: &Path, nombre: &str) -> (T, Option<PathBuf>) {
    let ruta = carpeta.join(format!("{nombre}.toml"));
    let Ok(bytes) = fs::read(&ruta) else { return Default::default() };
    match std::str::from_utf8(&bytes).ok().and_then(|t| toml::from_str(t).ok()) {
        Some(v) => (v, None),
        None => {
            let roto = carpeta.join(format!("{nombre}.roto.toml"));
            let _ = fs::rename(&ruta, &roto);
            (T::default(), Some(roto))
        }
    }
}

/// Escribe aparte y renombra, para no dejar nunca un archivo a medias.
pub(crate) fn guardar_toml<T: Serialize>(carpeta: &Path, nombre: &str, valor: &T) -> io::Result<()> {
    fs::create_dir_all(carpeta)?;
    let texto = toml::to_string(valor).map_err(io::Error::other)?;
    let nuevo = carpeta.join(format!("{nombre}.{}.nuevo", std::process::id()));
    fs::write(&nuevo, texto)?;
    fs::rename(&nuevo, carpeta.join(format!("{nombre}.toml")))
}
