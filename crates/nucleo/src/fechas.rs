//! Fechas del calendario y cuentas atrás.
use crate::ajustes::{candado, guardar_toml, leer_toml};
use crate::momento::{DIAS, MESES};
use serde::{Deserialize, Serialize};
use std::{io, path::Path, path::PathBuf};

const LARGO_NOMBRE: usize = 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fecha {
    pub ano: i32,
    pub mes: u8,
    pub dia: u8,
}

impl Default for Fecha {
    fn default() -> Self {
        Fecha::new(1970, 1, 1)
    }
}

impl Fecha {
    pub const fn new(ano: i32, mes: u8, dia: u8) -> Self {
        Fecha { ano, mes, dia }
    }
    /// Días desde el 1 de enero de 1970, contando los años de marzo a febrero.
    pub(crate) fn numero(self) -> i32 {
        let (m, d) = (self.mes as i32, self.dia as i32);
        let a = self.ano - (m <= 2) as i32;
        let (era, m) = (a.div_euclid(400), (m + 9) % 12);
        let ano = a.rem_euclid(400);
        era * 146_097 + ano * 365 + ano / 4 - ano / 100 + (153 * m + 2) / 5 + d - 1 - 719_468
    }
    fn de_numero(n: i32) -> Self {
        let n = n + 719_468;
        let d = n.rem_euclid(146_097);
        let ano = (d - d / 1460 + d / 36_524 - d / 146_096) / 365;
        let d = d - (365 * ano + ano / 4 - ano / 100);
        let m = (5 * d + 2) / 153;
        let mes = (m + 2) % 12 + 1;
        Fecha::new(n.div_euclid(146_097) * 400 + ano + (mes <= 2) as i32, mes as u8, (d - (153 * m + 2) / 5 + 1) as u8)
    }
    pub fn hasta(self, o: Fecha) -> i32 {
        o.numero() - self.numero()
    }
    pub fn sumar(self, dias: i32) -> Self {
        Self::de_numero(self.numero() + dias)
    }
    /// Lunes es 0.
    pub fn dia_semana(self) -> u8 {
        (self.numero() + 3).rem_euclid(7) as u8
    }
    /// El día 1 del mes que está `n` meses después.
    pub fn mes_a(self, n: i32) -> Self {
        let m = self.ano * 12 + self.mes as i32 - 1 + n;
        Fecha::new(m.div_euclid(12), m.rem_euclid(12) as u8 + 1, 1)
    }
    pub fn dias_del_mes(self) -> u8 {
        self.mes_a(0).hasta(self.mes_a(1)) as u8
    }
    pub fn nombre_mes(self) -> &'static str {
        MESES[(self.mes as usize + 11) % 12]
    }
    pub fn nombre_dia(self) -> &'static str {
        DIAS[(self.dia_semana() as usize + 1) % 7]
    }
    pub fn texto(self) -> String {
        format!("{:04}-{:02}-{:02}", self.ano, self.mes, self.dia)
    }
    /// `día/mes/año`, `día/mes` o `año-mes-día`. Sin año es la próxima que llegue.
    pub fn leer(t: &str, hoy: Fecha) -> Option<Self> {
        let n = t.trim().split(['/', '-', '.']).map(|p| p.trim().parse::<u16>().ok()).collect::<Option<Vec<_>>>()?;
        let (a, m, d) = match n[..] {
            [a, m, d] if a > 31 => (a as i32, m, d),
            [d, m, a] => (if a < 100 { 2000 + a as i32 } else { a as i32 }, m, d),
            [d, m] => (hoy.ano, m, d),
            _ => return None,
        };
        if !(1..=12).contains(&m) || !(1970..=9999).contains(&a) {
            return None;
        }
        let vale = |a| {
            let f = Fecha::new(a, m as u8, d.min(99) as u8);
            (1..=f.mes_a(0).dias_del_mes()).contains(&f.dia).then_some(f)
        };
        if n.len() == 2 {
            // Un 29 de febrero puede tardar hasta ocho años
            return (a..a + 9).filter_map(vale).find(|f| *f >= hoy);
        }
        vale(a)
    }
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Cuenta {
    pub nombre: String,
    /// `año-mes-día`
    pub fecha: String,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Fechas {
    pub fechas: Vec<Cuenta>,
}

impl Fechas {
    pub fn leer(carpeta: &Path, hoy: Fecha) -> io::Result<(Fechas, Option<PathBuf>)> {
        if !carpeta.join("fechas.toml").exists() {
            let mut f = Fechas::default();
            f.anadir("Año nuevo", Fecha::new(hoy.ano + 1, 1, 1));
            return Ok((f, None));
        }
        leer_toml(carpeta, "fechas")
    }
    /// Como `Ajustes::cambiar`.
    pub fn cambiar(carpeta: &Path, hoy: Fecha, f: impl FnOnce(&mut Fechas)) -> io::Result<(Fechas, Option<PathBuf>)> {
        let _candado = candado(carpeta)?;
        let (mut p, roto) = Fechas::leer(carpeta, hoy)?;
        f(&mut p);
        guardar_toml(carpeta, "fechas", &p)?;
        Ok((p, roto))
    }
    pub fn anadir(&mut self, nombre: &str, f: Fecha) -> bool {
        let limpio = nombre.split_whitespace().collect::<Vec<_>>().join(" ");
        let nombre: String = limpio.chars().take(LARGO_NOMBRE).collect();
        if nombre.is_empty() {
            return false;
        }
        self.fechas.push(Cuenta { nombre, fecha: f.texto() });
        true
    }
    pub fn quitar(&mut self, i: usize) {
        if i < self.fechas.len() {
            self.fechas.remove(i);
        }
    }
    /// Las que no han pasado: sitio en la lista, nombre y días que faltan, de la más cercana a la más lejana.
    pub fn proximas(&self, hoy: Fecha) -> Vec<(usize, String, i32)> {
        let mut v: Vec<_> = (self.fechas.iter().enumerate())
            .filter_map(|(i, c)| Some((i, c.nombre.clone(), hoy.hasta(Fecha::leer(&c.fecha, hoy)?))))
            .filter(|x| x.2 >= 0)
            .collect();
        v.sort_by_key(|x| x.2);
        v
    }
}
