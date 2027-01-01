//! Qué guardan y qué enseñan los widgets.
use crate::ajustes::{candado, guardar_toml, leer_toml};
use crate::{Borra, Clima, Fecha, Fechas, Proyecto, Resto, Sonido, tamano_corto};
use serde::{Deserialize, Serialize};
use std::{io, path::Path, path::PathBuf};

pub const NARANJA: u32 = 0xe07a55;
const LARGO_TAREA: usize = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cual {
    Pendientes,
    Puertos,
    Equipo,
    Calendario,
    Musica,
    Clima,
    Cuenta,
    Limpieza,
    Proyectos,
    Sonido,
    Bandeja,
}

impl Cual {
    pub const TODOS: [Cual; 11] = [
        Cual::Pendientes,
        Cual::Puertos,
        Cual::Equipo,
        Cual::Calendario,
        Cual::Musica,
        Cual::Clima,
        Cual::Cuenta,
        Cual::Limpieza,
        Cual::Proyectos,
        Cual::Sonido,
        Cual::Bandeja,
    ];
    /// Para los archivos y las órdenes entre programas.
    pub fn clave(self) -> &'static str {
        [
            "pendientes",
            "puertos",
            "equipo",
            "calendario",
            "musica",
            "clima",
            "cuenta",
            "limpieza",
            "proyectos",
            "sonido",
            "bandeja",
        ][self as usize]
    }
    pub fn nombre(self) -> &'static str {
        [
            "Pendientes",
            "Puertos",
            "Equipo",
            "Calendario",
            "Música",
            "Clima",
            "Cuenta atrás",
            "Limpieza",
            "Proyectos",
            "Sonido",
            "Bandeja",
        ][self as usize]
    }
    /// Nombre y descripción de cada estilo.
    pub fn estilos(self) -> [(&'static str, &'static str); 4] {
        match self {
            Cual::Pendientes => [
                ("Lista", "La de siempre, con todo a la vista."),
                ("Nota", "Un papel pegado en el escritorio."),
                ("Siguiente", "Solo lo próximo, y luego lo que sigue."),
                ("Cápsula", "Ocupa lo mínimo. Se abre con un clic."),
            ],
            Cual::Puertos => [
                ("Lista", "Puerto, proyecto y programa."),
                ("Fichas", "El número en grande."),
                ("Terminal", "Como la salida de un comando."),
                ("Cápsula", "Cuántos hay. Se abre con un clic."),
            ],
            Cual::Equipo => [
                ("Barras", "Clásico y fácil de leer."),
                ("Anillos", "Tres medidores redondos."),
                ("Píxel", "La cuadrícula del reloj Píxel."),
                ("Línea", "Una sola línea, para un borde."),
            ],
            Cual::Calendario => [
                ("Mes", "El mes completo, con flechas."),
                ("Semana", "Los siete días de esta semana."),
                ("Hoja", "El día en grande, de taco."),
                ("Cápsula", "La fecha de hoy. Se abre el mes."),
            ],
            Cual::Musica => [
                ("Ficha", "Carátula, título y botones."),
                ("Portada", "La carátula en grande."),
                ("Vinilo", "La carátula en un disco."),
                ("Cápsula", "Solo el título. Se abre con un clic."),
            ],
            Cual::Clima => [
                ("Hoy", "Ahora y los próximos días."),
                ("Cielo", "El fondo cambia con el tiempo."),
                ("Horas", "Cómo sube y baja en las próximas."),
                ("Cápsula", "La temperatura. Se abren los días."),
            ],
            Cual::Cuenta => [
                ("Días", "La más cercana y las demás."),
                ("Anillo", "Se cierra durante el último mes."),
                ("Píxel", "Los números del reloj Píxel."),
                ("Cápsula", "La más cercana. Se abren todas."),
            ],
            Cual::Limpieza => [
                ("Lista", "Cada proyecto y su escoba."),
                ("Total", "Cuánto puedes recuperar, en grande."),
                ("Barras", "Quién ocupa más, de un vistazo."),
                ("Cápsula", "Cuánto sobra. Se abre la lista."),
            ],
            Cual::Proyectos => [
                ("Lista", "Todos. Al tocar uno salen sus botones."),
                ("Retomar", "Solo el último, en grande."),
                ("Terminal", "Como la salida de un comando."),
                ("Cápsula", "Cuántos quedan a medias."),
            ],
            Cual::Sonido => [
                ("Deslizadores", "Una fila por programa."),
                ("Mezclador", "Columnas, como una mesa de sonido."),
                ("Rueda", "El volumen general. Gira la rueda."),
                ("Cápsula", "El general a mano. Se abre el resto."),
            ],
            Cual::Bandeja => [
                ("Lista", "Nombres completos y dónde soltar."),
                ("Cajón", "Fichas en cuadrícula."),
                ("Pila", "Papeles que arrastras de una vez."),
                ("Cápsula", "Ocupa lo mínimo. También admite soltar."),
            ],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AjusteWidget {
    pub visible: bool,
    /// De 0 a 3, en el orden de `Cual::estilos`.
    pub estilo: u8,
    /// 0xRRGGBB
    pub detalle: u32,
    pub compacto: bool,
    /// En compacto, enseñar la carátula en vez del icono. Solo lo usa Música.
    #[serde(skip_serializing_if = "Clone::clone")]
    pub caratula: bool,
    /// En compacto, que el botón pequeño pause y reanude. Solo lo usa Música.
    #[serde(skip_serializing_if = "Clone::clone")]
    pub pausa: bool,
    pub posicion: Option<(f32, f32)>,
}

impl Default for AjusteWidget {
    fn default() -> Self {
        AjusteWidget {
            visible: false,
            estilo: 0,
            detalle: NARANJA,
            compacto: false,
            caratula: true,
            pausa: true,
            posicion: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Widgets {
    pendientes: AjusteWidget,
    puertos: AjusteWidget,
    equipo: AjusteWidget,
    calendario: AjusteWidget,
    musica: AjusteWidget,
    clima: AjusteWidget,
    cuenta: AjusteWidget,
    limpieza: AjusteWidget,
    proyectos: AjusteWidget,
    sonido: AjusteWidget,
    bandeja: AjusteWidget,
}

impl Widgets {
    pub fn leer(carpeta: &Path) -> io::Result<(Widgets, Option<PathBuf>)> {
        let (mut w, roto): (Widgets, _) = leer_toml(carpeta, "widgets")?;
        for c in Cual::TODOS {
            let a = w.de_mut(c);
            a.estilo = a.estilo.min(3);
            a.detalle &= 0xffffff;
        }
        Ok((w, roto))
    }
    /// Como `Ajustes::cambiar`.
    pub fn cambiar(carpeta: &Path, f: impl FnOnce(&mut Widgets)) -> io::Result<(Widgets, Option<PathBuf>)> {
        let _candado = candado(carpeta)?;
        let (mut w, roto) = Widgets::leer(carpeta)?;
        f(&mut w);
        guardar_toml(carpeta, "widgets", &w)?;
        Ok((w, roto))
    }
    pub fn de(&self, c: Cual) -> &AjusteWidget {
        match c {
            Cual::Pendientes => &self.pendientes,
            Cual::Puertos => &self.puertos,
            Cual::Equipo => &self.equipo,
            Cual::Calendario => &self.calendario,
            Cual::Musica => &self.musica,
            Cual::Clima => &self.clima,
            Cual::Cuenta => &self.cuenta,
            Cual::Limpieza => &self.limpieza,
            Cual::Proyectos => &self.proyectos,
            Cual::Sonido => &self.sonido,
            Cual::Bandeja => &self.bandeja,
        }
    }
    pub fn de_mut(&mut self, c: Cual) -> &mut AjusteWidget {
        match c {
            Cual::Pendientes => &mut self.pendientes,
            Cual::Puertos => &mut self.puertos,
            Cual::Equipo => &mut self.equipo,
            Cual::Calendario => &mut self.calendario,
            Cual::Musica => &mut self.musica,
            Cual::Clima => &mut self.clima,
            Cual::Cuenta => &mut self.cuenta,
            Cual::Limpieza => &mut self.limpieza,
            Cual::Proyectos => &mut self.proyectos,
            Cual::Sonido => &mut self.sonido,
            Cual::Bandeja => &mut self.bandeja,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Tarea {
    pub texto: String,
    pub hecha: bool,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Pendientes {
    pub tareas: Vec<Tarea>,
}

impl Pendientes {
    pub fn leer(carpeta: &Path) -> io::Result<(Pendientes, Option<PathBuf>)> {
        leer_toml(carpeta, "pendientes")
    }
    /// Como `Ajustes::cambiar`.
    pub fn cambiar(carpeta: &Path, f: impl FnOnce(&mut Pendientes)) -> io::Result<(Pendientes, Option<PathBuf>)> {
        let _candado = candado(carpeta)?;
        let (mut p, roto) = Pendientes::leer(carpeta)?;
        f(&mut p);
        guardar_toml(carpeta, "pendientes", &p)?;
        Ok((p, roto))
    }
    pub fn anadir(&mut self, texto: &str) -> bool {
        let limpio = texto.split_whitespace().collect::<Vec<_>>().join(" ");
        let texto: String = limpio.chars().take(LARGO_TAREA).collect();
        if texto.is_empty() {
            return false;
        }
        self.tareas.push(Tarea { texto, hecha: false });
        true
    }
    pub fn alternar(&mut self, i: usize) {
        if let Some(t) = self.tareas.get_mut(i) {
            t.hecha = !t.hecha;
        }
    }
    pub fn limpiar(&mut self) {
        self.tareas.retain(|t| !t.hecha);
    }
    pub fn faltan(&self) -> usize {
        self.tareas.iter().filter(|t| !t.hecha).count()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Puerto {
    pub puerto: u16,
    pub pid: u32,
    pub programa: String,
    /// Carpeta de trabajo del programa; vacío si no dice nada.
    pub proyecto: String,
    /// Si tiene sentido abrirlo en el navegador.
    pub web: bool,
    pub cerrable: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Equipo {
    /// Sin batería no se enseña.
    pub bateria: Option<u8>,
    pub memoria: u8,
    pub disco: u8,
}

impl Equipo {
    pub fn medidas(&self) -> Vec<(&'static str, u8)> {
        let bateria = self.bateria.map(|b| ("Batería", b));
        bateria.into_iter().chain([("Memoria", self.memoria), ("Disco", self.disco)]).collect()
    }
}

/// Lo que suena; sin título no suena nada.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Musica {
    pub titulo: String,
    pub artista: String,
    pub suena: bool,
    /// Si la imagen 0 de la ventana es su carátula.
    pub caratula: bool,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Datos {
    pub tareas: Vec<Tarea>,
    pub puertos: Vec<Puerto>,
    pub equipo: Equipo,
    pub hoy: Fecha,
    /// Meses de más o de menos que enseña el calendario.
    pub mes: i32,
    pub fechas: Fechas,
    pub musica: Musica,
    /// El ratón está sobre el botón de pausa del círculo.
    pub sobre_pausa: bool,
    pub ciudad: String,
    pub clima: Option<Clima>,
    /// Del más reciente al más antiguo.
    pub proyectos: Vec<Proyecto>,
    /// El que enseña sus botones.
    pub proyecto: Option<usize>,
    /// Cuál enseña Retomar; da la vuelta al acabar.
    pub retomar: usize,
    /// Del que más ocupa al que menos.
    pub restos: Vec<Resto>,
    /// Lo que se está preguntando si se borra.
    pub borra: Option<Borra>,
    /// Qué está haciendo Limpieza, si está ocupada.
    pub limpiando: Option<&'static str>,
    pub sonido: Sonido,
    /// Rutas completas.
    pub bandeja: Vec<String>,
    /// Ficha de la Bandeja bajo el ratón.
    pub sobre_ficha: Option<usize>,
    /// Se está arrastrando algo por encima de la Bandeja.
    pub soltando: bool,
}

/// El número del círculo compacto; nada si no hay nada que contar.
pub fn insignia(c: Cual, d: &Datos) -> Option<String> {
    let n = match c {
        Cual::Pendientes => d.tareas.iter().filter(|t| !t.hecha).count(),
        Cual::Puertos => d.puertos.len(),
        Cual::Equipo => return d.equipo.medidas().first().map(|m| format!("{}%", m.1)),
        Cual::Limpieza => {
            let b: u64 = d.restos.iter().map(|r| r.bytes).sum();
            return (b > 0).then(|| tamano_corto(b));
        }
        Cual::Proyectos => d.proyectos.iter().filter(|p| p.cambios > 0).count(),
        Cual::Sonido => return d.sonido.canales.first().filter(|c| !c.mudo).map(|c| c.volumen.to_string()),
        Cual::Bandeja => d.bandeja.len(),
        // Estos no llevan número encima
        _ => 0,
    };
    match n {
        0 => None,
        1..100 => Some(n.to_string()),
        _ => Some("99+".into()),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Servidor {
    pub web: bool,
    /// Se puede cerrar sin llevarse por delante otras cosas.
    pub propio: bool,
}

const BASES: [&str; 9] =
    ["postgres", "mysqld", "mariadbd", "mongod", "redis-server", "valkey-server", "sqlservr", "memcached", "tnslsnr"];
const PUERTOS_BASES: [u16; 6] = [1433, 3306, 5432, 6379, 11211, 27017];
/// Publican los puertos de muchos contenedores o distribuciones a la vez.
const PUENTES: [&str; 4] = ["com.docker.backend", "docker-proxy", "wslrelay", "vpnkit"];
const DESARROLLO: [&str; 21] = [
    "node",
    "deno",
    "bun",
    "python",
    "pythonw",
    "py",
    "uvicorn",
    "java",
    "javaw",
    "ruby",
    "php",
    "php-cgi",
    "dotnet",
    "go",
    "nginx",
    "httpd",
    "caddy",
    "ollama",
    "hugo",
    "iisexpress",
    "erl",
];

/// Decide si un programa que escucha en un puerto es un servidor de desarrollo o parte del sistema.
pub fn servidor(programa: &str, ruta: Option<&str>, puerto: u16) -> Option<Servidor> {
    // Desde aquí los reparte Windows a quien no pide uno concreto: son de herramientas, no de proyectos
    if puerto >= 49152 {
        return None;
    }
    let n = programa.to_lowercase();
    let n = n.strip_suffix(".exe").unwrap_or(&n);
    let base = BASES.contains(&n);
    let puente = PUENTES.contains(&n);
    let suyo = || {
        let r = ruta?.to_lowercase();
        let ajeno = [r"\windows\", r"\program files\", r"\program files (x86)\", r"\programdata\", r"\appdata\"];
        (!ajeno.iter().any(|c| r.contains(c))).then_some(())
    };
    if !(base || puente || DESARROLLO.contains(&n)) {
        suyo()?;
    }
    Some(Servidor { web: !base && !PUERTOS_BASES.contains(&puerto), propio: !puente })
}
