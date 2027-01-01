use crate::{Estilo, Lado, Movimiento};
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
    /// El color de todos sigue al que se elija en Windows.
    pub color_windows: bool,
    /// Porcentaje, de 60 a 130.
    pub tamano: u8,
    pub h24: bool,
    pub visible: bool,
    pub fecha: bool,
    pub mascota_visible: bool,
    pub mascota: String,
    pub bloqueado: bool,
    /// Al abrir y cerrar grupos y widgets.
    pub animaciones: bool,
    pub movimiento: Movimiento,
    /// Esquinas de lo compacto: de 0, un cuadrado, a `REDONDO`, un círculo.
    pub bordes: u8,
    /// Para el clima; vacía no se pregunta nada.
    pub ciudad: String,
    /// Donde buscan Proyectos y Limpieza; vacía es el escritorio.
    pub carpeta_proyectos: String,
    /// Alarma, temporizador y cronómetro al tocar el reloj.
    pub funciones: bool,
    pub lado: Lado,
    /// En `Lado::Libre`: si van en pila y cuánto se apartan del reloj.
    pub pila: bool,
    pub libre: Option<(f32, f32)>,
    /// `no`, `propio` o un archivo de la carpeta de sonidos de Windows, sin extensión.
    pub sonido_alarma: String,
    pub sonido_temporizador: String,
    /// Ruta del archivo de audio elegido por el usuario.
    pub sonido_propio: String,
    pub volumen: u8,
    /// Minutos.
    pub posponer: u8,
    pub ultima: Option<(f32, f32)>,
    /// Una posición por fondo de pantalla.
    pub posiciones: BTreeMap<String, (f32, f32)>,
}

/// El radio con el que lo compacto es un círculo.
pub const REDONDO: u8 = 32;

impl Default for Ajustes {
    fn default() -> Self {
        Ajustes {
            estilo: Estilo::Pixel,
            detalle: 0xe07a55,
            color_windows: false,
            tamano: 100,
            h24: false,
            visible: true,
            fecha: true,
            mascota_visible: true,
            mascota: crate::CUCO.into(),
            bloqueado: false,
            animaciones: true,
            movimiento: Movimiento::Rebote,
            bordes: REDONDO,
            ciudad: String::new(),
            carpeta_proyectos: String::new(),
            funciones: false,
            lado: Lado::Abajo,
            pila: false,
            libre: None,
            sonido_alarma: "Alarm01".into(),
            sonido_temporizador: "Ring05".into(),
            sonido_propio: String::new(),
            volumen: 70,
            posponer: 5,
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
        a.volumen = a.volumen.min(100);
        a.bordes = a.bordes.min(REDONDO);
        a.posponer = a.posponer.clamp(1, 60);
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
    /// La cápsula va en pila a los lados y, suelta, como se elija.
    pub fn en_pila(&self) -> bool {
        self.lado.lateral() || self.lado == Lado::Libre && self.pila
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

/// 0xRRGGBB a partir del color de énfasis como lo guarda Windows, 0xAABBGGRR.
pub fn acento(abgr: u32) -> u32 {
    abgr.swap_bytes() >> 8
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
