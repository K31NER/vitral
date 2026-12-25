//! Alarmas, temporizador y cronómetro. El tiempo llega de fuera: milisegundos desde 1970 para lo que
//! cuenta y minutos locales para las alarmas.
use crate::ajustes::{candado, guardar_toml, leer_toml};
use crate::{Ajustes, Fecha, Momento, Rect};
use serde::{Deserialize, Serialize};
use std::{io, path::Path, path::PathBuf};

pub const MAX_ALARMAS: usize = 8;
const DIA: i64 = 1440;
const MINUTO: u64 = 60_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Funcion {
    Alarma,
    Temporizador,
    Cronometro,
}
impl Funcion {
    pub const TODAS: [Funcion; 3] = [Funcion::Alarma, Funcion::Temporizador, Funcion::Cronometro];
    pub fn nombre(self) -> &'static str {
        ["Alarma", "Temporizador", "Cronómetro"][self as usize]
    }
}

/// Minutos locales desde el 1 de enero de 1970.
pub fn minuto_de(d: Fecha, hora: u8, minuto: u8) -> i64 {
    d.numero() as i64 * DIA + hora as i64 * 60 + minuto as i64
}

/// `7:05 p. m.` o `19:05`.
pub fn hora_completa(hora: u8, minuto: u8, h24: bool) -> String {
    let t = Momento { hora, minuto, dia_semana: 0, dia: 1, mes: 1 }.hora_texto(h24);
    if h24 { t } else { format!("{t} {}", mitad(hora)) }
}
pub fn mitad(hora: u8) -> &'static str {
    if hora < 12 { "a. m." } else { "p. m." }
}

pub(crate) const LETRAS: [&str; 7] = ["L", "M", "X", "J", "V", "S", "D"];

pub fn nombre_dias(d: &[bool; 7]) -> String {
    let n = d.iter().enumerate().fold(0, |n, (i, si)| n | (*si as u8) << i);
    match n {
        0 => "Una vez".into(),
        0x7f => "Todos los días".into(),
        0x1f => "De lunes a viernes".into(),
        0x60 => "Fines de semana".into(),
        _ => LETRAS.iter().zip(d).filter(|x| *x.1).map(|x| *x.0).collect::<Vec<_>>().join(", "),
    }
}

/// Lo escrito seguido: `7`, `745` o `2130`.
pub fn hora_tecleada(t: &str) -> Option<(u8, u8)> {
    let n: u16 = t.parse().ok()?;
    let (h, m) = if t.len() <= 2 { (n, 0) } else { (n / 100, n % 100) };
    (h < 24 && m < 60).then_some((h as u8, m as u8))
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Alarma {
    pub hora: u8,
    pub minuto: u8,
    /// Desde el lunes. Ninguno es una sola vez.
    pub dias: [bool; 7],
    pub activa: bool,
}
impl Alarma {
    fn toca(&self, m: i64) -> bool {
        // El 1 de enero de 1970 fue jueves
        let dia = (m.div_euclid(DIA) + 3).rem_euclid(7) as usize;
        let hora = self.hora as i64 * 60 + self.minuto as i64;
        self.activa && m.rem_euclid(DIA) == hora && (self.dias[dia] || self.dias == [false; 7])
    }
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Temporizador {
    pub total: u64,
    pub fin: u64,
    /// Lo que quedaba al pausarlo.
    pub pausa: Option<u64>,
}
impl Temporizador {
    pub fn nuevo(total: u64, t: u64) -> Self {
        Temporizador { total, fin: t + total, pausa: None }
    }
    pub fn queda(&self, t: u64) -> u64 {
        // Con la hora del equipo atrasada, nunca más que el total
        self.pausa.unwrap_or(self.fin.saturating_sub(t)).min(self.total)
    }
    pub fn alternar(&mut self, t: u64) {
        match self.pausa.take() {
            Some(q) => self.fin = t + q,
            None => self.pausa = Some(self.queda(t)),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Cronometro {
    pub desde: Option<u64>,
    pub acumulado: u64,
    pub vueltas: Vec<u64>,
}
impl Cronometro {
    pub fn va(&self, t: u64) -> u64 {
        self.acumulado + self.desde.map_or(0, |d| t.saturating_sub(d))
    }
    pub fn empezado(&self) -> bool {
        self.desde.is_some() || self.acumulado > 0
    }
    pub fn alternar(&mut self, t: u64) {
        self.acumulado = self.va(t);
        self.desde = if self.desde.is_some() { None } else { Some(t) };
    }
    pub fn vuelta(&mut self, t: u64) {
        self.vueltas.push(self.va(t));
    }
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Funciones {
    /// Cuándo vuelve a sonar una alarma pospuesta.
    pub pospuesta: Option<u64>,
    pub temporizador: Option<Temporizador>,
    pub cronometro: Cronometro,
    pub alarmas: Vec<Alarma>,
}

fn en_minutos(ms: u64) -> String {
    let m = ms / MINUTO;
    if m < 60 { format!("{m} min") } else { format!("{} h {} min", m / 60, m % 60) }
}

/// Cuánto duró un temporizador.
pub fn duracion(ms: u64) -> String {
    if ms < MINUTO { format!("{} s", ms / 1000) } else { en_minutos(ms) }
}

impl Funciones {
    pub fn leer(carpeta: &Path) -> io::Result<(Funciones, Option<PathBuf>)> {
        let (mut f, roto): (Funciones, _) = leer_toml(carpeta, "funciones")?;
        f.alarmas.truncate(MAX_ALARMAS);
        for a in &mut f.alarmas {
            (a.hora, a.minuto) = (a.hora.min(23), a.minuto.min(59));
        }
        Ok((f, roto))
    }
    pub fn guardar(&self, carpeta: &Path) -> io::Result<()> {
        guardar_toml(carpeta, "funciones", self)
    }
    /// Como `Ajustes::cambiar`.
    pub fn cambiar(carpeta: &Path, f: impl FnOnce(&mut Funciones)) -> io::Result<(Funciones, Option<PathBuf>)> {
        let _candado = candado(carpeta)?;
        let (mut x, roto) = Funciones::leer(carpeta)?;
        f(&mut x);
        x.guardar(carpeta)?;
        Ok((x, roto))
    }

    /// Falso si ya no caben más.
    pub fn anadir(&mut self, a: Alarma) -> bool {
        let cabe = self.alarmas.len() < MAX_ALARMAS;
        if cabe {
            self.alarmas.push(a);
            self.alarmas.sort_by_key(|a| (a.hora, a.minuto));
        }
        cabe
    }
    pub fn quitar(&mut self, i: usize) {
        if i < self.alarmas.len() {
            self.alarmas.remove(i);
        }
    }
    /// La última que tocaba después de `desde` y hasta `hasta`, con su minuto. Mira como mucho un día atrás.
    pub fn tocan(&self, desde: i64, hasta: i64) -> Option<(usize, i64)> {
        let minutos = (desde.max(hasta - DIA) + 1..=hasta).rev();
        minutos.into_iter().find_map(|m| Some((self.alarmas.iter().position(|a| a.toca(m))?, m)))
    }
    fn ya_sono(&mut self, i: usize) {
        if let Some(a) = self.alarmas.get_mut(i) {
            a.activa = a.dias != [false; 7];
        }
    }
    /// Apaga todas las de una sola vez que tocaban en ese rato, hayan sonado o no.
    pub fn apagar_pasadas(&mut self, desde: i64, hasta: i64) {
        for m in desde.max(hasta - DIA) + 1..=hasta {
            for i in 0..self.alarmas.len() {
                if self.alarmas[i].toca(m) {
                    self.ya_sono(i);
                }
            }
        }
    }
    /// La siguiente alarma y los minutos que faltan.
    pub fn proxima(&self, ahora: i64) -> Option<(usize, i64)> {
        let falta = |a: &Alarma| {
            let hoy = ahora.div_euclid(DIA) * DIA + a.hora as i64 * 60 + a.minuto as i64;
            (0..=7).map(|d| hoy + d * DIA).find(|m| *m > ahora && a.toca(*m)).map(|m| m - ahora)
        };
        self.alarmas.iter().enumerate().filter_map(|(i, a)| Some((i, falta(a)?))).min_by_key(|x| x.1)
    }

    fn corto(&self, f: Funcion, t: u64) -> String {
        match f {
            Funcion::Alarma => String::new(),
            Funcion::Temporizador => match &self.temporizador {
                None => String::new(),
                Some(x) if x.pausa.is_some() => "En pausa".into(),
                Some(x) => match x.queda(t) {
                    q if q < MINUTO => format!("{} s", q.div_ceil(1000)),
                    q => en_minutos(q + MINUTO - 1),
                },
            },
            Funcion::Cronometro => match &self.cronometro {
                c if c.desde.is_some() => en_minutos(c.va(t)),
                c if c.empezado() => "En pausa".into(),
                _ => String::new(),
            },
        }
    }
    /// Las tres, con lo que enseñan en pequeño. La alarma solo dice su hora si suena en un día.
    pub fn todas(&self, t: u64, ahora: i64, h24: bool) -> Vec<(Funcion, String)> {
        let alarma = self.proxima(ahora).filter(|x| x.1 < DIA).map(|(i, _)| {
            let a = &self.alarmas[i];
            hora_completa(a.hora, a.minuto, h24)
        });
        let ve = |f| if f == Funcion::Alarma { alarma.clone().unwrap_or_default() } else { self.corto(f, t) };
        Funcion::TODAS.into_iter().map(|f| (f, ve(f))).collect()
    }
    pub fn en_marcha(&self, t: u64) -> Vec<(Funcion, String)> {
        Funcion::TODAS.into_iter().map(|f| (f, self.corto(f, t))).filter(|x| !x.1.is_empty()).collect()
    }
    /// Milisegundos hasta que `en_marcha` diga otra cosa.
    pub fn cambia_en(&self, t: u64) -> Option<u64> {
        let baja = self.temporizador.as_ref().filter(|x| x.pausa.is_none()).map(|x| match x.queda(t) {
            q if q <= MINUTO => q.saturating_sub(1) % 1000 + 1,
            q => (q - 1) % MINUTO + 1,
        });
        let sube = self.cronometro.desde.map(|_| MINUTO - self.cronometro.va(t) % MINUTO);
        baja.into_iter().chain(sube).min()
    }
}

/// Dónde sale la cápsula respecto al reloj.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lado {
    Arriba,
    #[default]
    Abajo,
    Izquierda,
    Derecha,
    /// Donde la suelte el usuario.
    Libre,
}
impl Lado {
    pub const TODOS: [Lado; 5] = [Lado::Arriba, Lado::Abajo, Lado::Izquierda, Lado::Derecha, Lado::Libre];
    pub fn lateral(self) -> bool {
        matches!(self, Lado::Izquierda | Lado::Derecha)
    }
}

fn cabe(r: &Rect, area: &Rect) -> bool {
    r.x >= area.x && r.y >= area.y && r.x + r.w <= area.x + area.w && r.y + r.h <= area.y + area.h
}
fn dentro(r: Rect, area: &Rect) -> Rect {
    let encaja = |p: f32, largo: f32, desde: f32, total: f32| p.min(desde + total - largo).max(desde);
    Rect { x: encaja(r.x, r.w, area.x, area.w), y: encaja(r.y, r.h, area.y, area.h), ..r }
}

/// Sitio de la cápsula: donde se pidió o, si no cabe, al lado contrario.
pub fn sitio_capsula(reloj: Rect, (w, h): (f32, f32), lado: Lado, area: Rect) -> Rect {
    let (derecha, abajo) = (reloj.x + reloj.w, reloj.y + reloj.h);
    let medio = reloj.y + (reloj.h - h) / 2.0;
    let en = |l| match l {
        // Libre sin sitio todavía empieza arriba
        Lado::Arriba | Lado::Libre => Rect::new(derecha - w, reloj.y - h, w, h),
        Lado::Abajo => Rect::new(derecha - w, abajo, w, h),
        Lado::Izquierda => Rect::new(reloj.x - w, medio, w, h),
        Lado::Derecha => Rect::new(derecha, medio, w, h),
    };
    let otro = match lado {
        Lado::Arriba | Lado::Libre => Lado::Abajo,
        Lado::Abajo => Lado::Arriba,
        Lado::Izquierda => Lado::Derecha,
        Lado::Derecha => Lado::Izquierda,
    };
    let a = [lado, otro].map(en);
    dentro(a.into_iter().find(|r| cabe(r, &area)).unwrap_or(a[0]), &area)
}

/// Cuánto se aparta de la esquina superior derecha del reloj, sin contar la escala.
pub fn desfase(reloj: Rect, capsula: Rect, escala: f32) -> (f32, f32) {
    ((capsula.x - reloj.x - reloj.w) / escala, (capsula.y - reloj.y) / escala)
}
/// Sitio de la cápsula suelta: va con el reloj.
pub fn sitio_libre(reloj: Rect, (w, h): (f32, f32), (dx, dy): (f32, f32), escala: f32, area: Rect) -> Rect {
    dentro(Rect::new(reloj.x + reloj.w + dx * escala, reloj.y + dy * escala, w, h), &area)
}

/// Sitio de la ventana: junto a la cápsula y, si se puede, sin tapar el reloj. Si va en pila, mejor a un lado.
pub fn sitio_funciones(capsula: Rect, reloj: Rect, (w, h): (f32, f32), aire: f32, area: Rect, pila: bool) -> Rect {
    let c = capsula;
    let base = dentro(Rect::new(c.x + c.w - w, c.y, w, h), &area);
    let mut sitios = [
        Rect { y: c.y + c.h + aire, ..base },
        Rect { y: c.y - h - aire, ..base },
        Rect { x: c.x - w - aire, ..base },
        Rect { x: c.x + c.w + aire, ..base },
        // Junto a la cápsula no hay sitio: al otro lado del reloj
        Rect { y: reloj.y + reloj.h + aire, ..base },
        Rect { y: reloj.y - h - aire, ..base },
        Rect { x: reloj.x - w - aire, ..base },
        Rect { x: reloj.x + reloj.w + aire, ..base },
    ];
    if pila {
        sitios[..4].rotate_left(2);
    }
    let mut caben = sitios.into_iter().filter(|r| cabe(r, &area));
    let primero = caben.clone().next();
    caben.find(|r| !r.toca(&reloj) && !r.toca(&c)).or(primero).unwrap_or(base)
}

/// Los sonidos de Windows que se ofrecen, por grupos: archivo sin extensión y nombre.
pub const SONIDOS: [(&str, &[(&str, &str)]); 3] = [
    (
        "Alarmas de Windows",
        &[
            ("Alarm01", "Alarma 1"),
            ("Alarm02", "Alarma 2"),
            ("Alarm03", "Alarma 3"),
            ("Alarm04", "Alarma 4"),
            ("Alarm05", "Alarma 5"),
            ("Alarm06", "Alarma 6"),
            ("Alarm07", "Alarma 7"),
            ("Alarm08", "Alarma 8"),
            ("Alarm09", "Alarma 9"),
            ("Alarm10", "Alarma 10"),
        ],
    ),
    (
        "Tonos de Windows",
        &[
            ("Ring01", "Tono 1"),
            ("Ring02", "Tono 2"),
            ("Ring03", "Tono 3"),
            ("Ring04", "Tono 4"),
            ("Ring05", "Tono 5"),
            ("Ring06", "Tono 6"),
            ("Ring07", "Tono 7"),
            ("Ring08", "Tono 8"),
            ("Ring09", "Tono 9"),
            ("Ring10", "Tono 10"),
        ],
    ),
    (
        "Avisos de Windows",
        &[
            ("Windows Notify Calendar", "Calendario"),
            ("chimes", "Campanas"),
            ("chord", "Acorde"),
            ("ding", "Ding"),
            ("tada", "Tachán"),
        ],
    ),
];

impl Ajustes {
    /// `no`, `propio` o el archivo de Windows.
    pub fn sonido(&self, f: Funcion) -> &str {
        if f == Funcion::Temporizador { &self.sonido_temporizador } else { &self.sonido_alarma }
    }
    pub fn nombre_propio(&self) -> String {
        Path::new(&self.sonido_propio).file_name().unwrap_or_default().to_string_lossy().into_owned()
    }
    pub fn nombre_sonido(&self, f: Funcion) -> String {
        match self.sonido(f) {
            "no" => "Sin sonido".into(),
            "propio" => self.nombre_propio(),
            s => SONIDOS.iter().flat_map(|g| g.1).find(|x| x.0 == s).map_or(s, |x| x.1).into(),
        }
    }
    /// Una alarma no puede quedarse muda porque falte su archivo: entonces suena la primera de Windows.
    pub fn ruta_sonido(&self, f: Funcion, media: &Path) -> Option<PathBuf> {
        ruta_sonido(self.sonido(f), &self.sonido_propio, media)
    }
}
pub fn ruta_sonido(sonido: &str, propio: &str, media: &Path) -> Option<PathBuf> {
    let r = match sonido {
        "no" => return None,
        "propio" => PathBuf::from(propio),
        s if s.contains(['\\', '/', ':']) => PathBuf::new(),
        s => media.join(format!("{s}.wav")),
    };
    Some(if r.is_file() { r } else { media.join("Alarm01.wav") })
}
