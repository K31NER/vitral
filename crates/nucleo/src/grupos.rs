use crate::ajustes::{candado, guardar_toml, leer_toml};
use serde::{Deserialize, Serialize};
use std::{io, path::Path, path::PathBuf};

pub const MAX_CARPETAS: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EstiloGrupo {
    #[default]
    Cuadricula,
    Pila,
    Capsula,
    Repisa,
}

impl EstiloGrupo {
    pub const TODOS: [EstiloGrupo; 4] = [Self::Cuadricula, Self::Pila, Self::Capsula, Self::Repisa];
    pub fn nombre(self) -> &'static str {
        ["Cuadrícula", "Pila", "Cápsula", "Repisa"][self as usize]
    }
    pub fn siguiente(self) -> Self {
        Self::TODOS[(self as usize + 1) % 4]
    }
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Grupo {
    pub id: u32,
    pub nombre: String,
    pub estilo: EstiloGrupo,
    pub bloqueado: bool,
    pub posicion: Option<(f32, f32)>,
    /// Nombres de carpetas que están directamente en el escritorio. Nunca rutas.
    pub carpetas: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Grupos {
    pub grupos: Vec<Grupo>,
}

fn igual(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// Quita rutas, repetidas y las que pasen del máximo.
fn limpiar(nombres: &[String]) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for n in nombres {
        let nombre = !n.is_empty() && n != "." && n != ".." && !n.contains(['\\', '/', ':']);
        if nombre && v.len() < MAX_CARPETAS && !v.iter().any(|o| igual(o, n)) {
            v.push(n.clone());
        }
    }
    v
}

impl Grupos {
    pub fn leer(carpeta: &Path) -> io::Result<(Grupos, Option<PathBuf>)> {
        let (mut g, roto): (Grupos, _) = leer_toml(carpeta, "grupos")?;
        for x in &mut g.grupos {
            x.carpetas = limpiar(&x.carpetas);
        }
        Ok((g, roto))
    }
    pub fn guardar(&self, carpeta: &Path) -> io::Result<()> {
        guardar_toml(carpeta, "grupos", self)
    }
    /// Como `Ajustes::cambiar`.
    pub fn cambiar(carpeta: &Path, f: impl FnOnce(&mut Grupos)) -> io::Result<(Grupos, Option<PathBuf>)> {
        let _candado = candado(carpeta)?;
        let (mut g, roto) = Grupos::leer(carpeta)?;
        f(&mut g);
        g.guardar(carpeta)?;
        Ok((g, roto))
    }
    pub fn de(&self, id: u32) -> Option<&Grupo> {
        self.grupos.iter().find(|g| g.id == id)
    }
    pub fn de_mut(&mut self, id: u32) -> Option<&mut Grupo> {
        self.grupos.iter_mut().find(|g| g.id == id)
    }
    pub fn crear(&mut self, nombre: &str, carpetas: &[String]) -> u32 {
        let id = self.grupos.iter().map(|g| g.id).max().unwrap_or(0) + 1;
        self.grupos.push(Grupo { id, nombre: nombre.into(), ..Default::default() });
        self.poner(id, carpetas);
        id
    }
    /// Cambia las carpetas de un grupo; las que estuvieran en otro salen de él.
    pub fn poner(&mut self, id: u32, carpetas: &[String]) {
        let nuevas = limpiar(carpetas);
        for g in &mut self.grupos {
            if g.id == id {
                g.carpetas = nuevas.clone();
            } else {
                g.carpetas.retain(|c| !nuevas.iter().any(|n| igual(n, c)));
            }
        }
    }
    pub fn quitar(&mut self, id: u32) {
        self.grupos.retain(|g| g.id != id);
    }
}
