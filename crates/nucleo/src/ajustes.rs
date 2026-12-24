use crate::Estilo;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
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
    /// Si existe pero no se deja leer es un error: guardar encima borraría lo que hay.
    pub fn leer(carpeta: &Path) -> io::Result<(Ajustes, Option<PathBuf>)> {
        let (mut a, roto): (Ajustes, _) = leer_toml(carpeta, "ajustes")?;
        a.tamano = a.tamano.clamp(60, 130);
        a.detalle &= 0xffffff;
        Ok((a, roto))
    }
    pub fn guardar(&self, carpeta: &Path) -> io::Result<()> {
        guardar_toml(carpeta, "ajustes", self)
    }
    /// Relee, cambia y guarda sin que el otro programa pueda colarse en medio.
    pub fn cambiar(carpeta: &Path, f: impl FnOnce(&mut Ajustes)) -> io::Result<(Ajustes, Option<PathBuf>)> {
        let _candado = candado(carpeta)?;
        let (mut a, roto) = Ajustes::leer(carpeta)?;
        f(&mut a);
        a.guardar(carpeta)?;
        Ok((a, roto))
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

/// Reserva los archivos de ajustes hasta que se suelte. Lo respetan el reloj y el panel.
pub(crate) fn candado(carpeta: &Path) -> io::Result<fs::File> {
    fs::create_dir_all(carpeta)?;
    let f = fs::OpenOptions::new().write(true).create(true).truncate(false).open(carpeta.join("vitral.lock"))?;
    f.lock()?;
    Ok(f)
}

pub fn leer_toml<T: DeserializeOwned + Default>(carpeta: &Path, nombre: &str) -> io::Result<(T, Option<PathBuf>)> {
    let ruta = carpeta.join(format!("{nombre}.toml"));
    let bytes = match fs::read(&ruta) {
        Ok(b) => b,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Default::default()),
        Err(e) => return Err(e),
    };
    match std::str::from_utf8(&bytes).ok().and_then(|t| toml::from_str(t).ok()) {
        Some(v) => Ok((v, None)),
        None => {
            let roto = carpeta.join(format!("{nombre}.roto.toml"));
            fs::rename(&ruta, &roto)?;
            Ok((T::default(), Some(roto)))
        }
    }
}

/// Escribe aparte y renombra, para no dejar nunca un archivo a medias.
pub fn guardar_toml<T: Serialize>(carpeta: &Path, nombre: &str, valor: &T) -> io::Result<()> {
    fs::create_dir_all(carpeta)?;
    let texto = toml::to_string(valor).map_err(io::Error::other)?;
    let nuevo = carpeta.join(format!("{nombre}.{}.nuevo", std::process::id()));
    let mut f = fs::File::create(&nuevo)?;
    f.write_all(texto.as_bytes())?;
    f.sync_all()?; // que un corte de luz no deje el archivo vacío
    drop(f);
    fs::rename(&nuevo, carpeta.join(format!("{nombre}.toml")))
}
