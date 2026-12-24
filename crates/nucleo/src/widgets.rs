//! Pendientes, Puertos y Equipo: qué guardan y qué enseñan.
use crate::ajustes::{candado, guardar_toml, leer_toml};
use serde::{Deserialize, Serialize};
use std::{io, path::Path, path::PathBuf};

pub const NARANJA: u32 = 0xe07a55;
const LARGO_TAREA: usize = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cual {
    Pendientes,
    Puertos,
    Equipo,
}

impl Cual {
    pub const TODOS: [Cual; 3] = [Cual::Pendientes, Cual::Puertos, Cual::Equipo];
    pub fn nombre(self) -> &'static str {
        ["Pendientes", "Puertos", "Equipo"][self as usize]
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
    pub posicion: Option<(f32, f32)>,
}

impl Default for AjusteWidget {
    fn default() -> Self {
        AjusteWidget { visible: false, estilo: 0, detalle: NARANJA, compacto: false, posicion: None }
    }
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Widgets {
    pendientes: AjusteWidget,
    puertos: AjusteWidget,
    equipo: AjusteWidget,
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
        }
    }
    pub fn de_mut(&mut self, c: Cual) -> &mut AjusteWidget {
        match c {
            Cual::Pendientes => &mut self.pendientes,
            Cual::Puertos => &mut self.puertos,
            Cual::Equipo => &mut self.equipo,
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

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Datos {
    pub tareas: Vec<Tarea>,
    pub puertos: Vec<Puerto>,
    pub equipo: Equipo,
}

/// Lo que va en el círculo compacto; nada si no hay nada que contar.
pub fn insignia(c: Cual, d: &Datos) -> Option<String> {
    let n = match c {
        Cual::Pendientes => d.tareas.iter().filter(|t| !t.hecha).count(),
        Cual::Puertos => d.puertos.len(),
        Cual::Equipo => return d.equipo.medidas().first().map(|m| format!("{}%", m.1)),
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
