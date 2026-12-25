//! El tiempo que hace, tal como lo cuenta Open-Meteo.
use crate::Fecha;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Segundos entre consultas, y entre intentos si algo falla.
const CADA: u64 = 1800;
const REINTENTO: u64 = 300;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cielo {
    Despejado,
    Claros,
    Nublado,
    Niebla,
    Lluvia,
    Nieve,
    Tormenta,
}

impl Cielo {
    /// Código de la Organización Meteorológica Mundial.
    pub fn de(codigo: u8) -> Self {
        match codigo {
            0 | 1 => Cielo::Despejado,
            2 => Cielo::Claros,
            45 | 48 => Cielo::Niebla,
            51..=67 | 80..=82 => Cielo::Lluvia,
            71..=77 | 85 | 86 => Cielo::Nieve,
            95..=99 => Cielo::Tormenta,
            _ => Cielo::Nublado,
        }
    }
    pub fn nombre(self) -> &'static str {
        ["Despejado", "Nubes y claros", "Nublado", "Niebla", "Lluvia", "Nieve", "Tormenta"][self as usize]
    }
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Clima {
    /// La que escribió el usuario.
    pub ciudad: String,
    /// La ciudad no existe para Open-Meteo.
    pub desconocida: bool,
    pub ahora: i32,
    pub codigo: u8,
    pub de_dia: bool,
    /// Segundos desde 1970.
    pub cuando: u64,
    /// Hora y temperatura, desde ahora y cada dos horas.
    pub horas: Vec<(u8, i32)>,
    /// Día de la semana (lunes es 0) y máxima, desde mañana.
    pub dias: Vec<(u8, i32)>,
}

impl Clima {
    pub fn de_json(ciudad: &str, json: &str, cuando: u64) -> Option<Self> {
        let j: Value = serde_json::from_str(json).ok()?;
        let grados = |v: &Value| v.as_f64().map(|g| g.round() as i32);
        let a = &j["current"];
        let (ahora, codigo) = (grados(&a["temperature_2m"])?, a["weather_code"].as_u64()?);
        let pares = |que: &str, dato: &str| -> Vec<(String, i32)> {
            let lista = |n: &str| j[que][n].as_array().cloned().unwrap_or_default();
            let v = lista("time").into_iter().zip(lista(dato));
            v.filter_map(|(t, g)| Some((t.as_str()?.to_string(), grados(&g)?))).collect()
        };
        // Las horas vienen en punto: «2026-12-25T15»
        let esta = a["time"].as_str()?.get(..13)?.to_string();
        let horas = (pares("hourly", "temperature_2m").into_iter())
            .skip_while(|(t, _)| t.get(..13) != Some(&esta))
            .step_by(2)
            .take(6)
            .filter_map(|(t, g)| Some((t.get(11..13)?.parse().ok()?, g)))
            .collect();
        let dias = (pares("daily", "temperature_2m_max").into_iter())
            .skip(1)
            .take(4)
            .filter_map(|(t, g)| Some((Fecha::leer(&t, Fecha::default())?.dia_semana(), g)))
            .collect();
        Some(Clima {
            ciudad: ciudad.into(),
            desconocida: false,
            ahora,
            codigo: codigo.min(255) as u8,
            de_dia: a["is_day"].as_u64() != Some(0),
            cuando,
            horas,
            dias,
        })
    }
}

/// Latitud y longitud de la respuesta del buscador. El error dice si contestó que no existe.
pub fn lugar(json: &str) -> Result<(f64, f64), bool> {
    let j: Value = serde_json::from_str(json).map_err(|_| false)?;
    let l = &j["results"][0];
    match (l["latitude"].as_f64(), l["longitude"].as_f64()) {
        (Some(a), Some(b)) => Ok((a, b)),
        _ => Err(j.is_object()),
    }
}

/// Texto que se puede poner como valor en una dirección web.
pub fn en_direccion(t: &str) -> String {
    let b = |b: u8| match b {
        b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' => (b as char).to_string(),
        _ => format!("%{b:02X}"),
    };
    t.bytes().map(b).collect()
}

/// Si toca volver a preguntar. Todo en segundos desde 1970.
pub fn toca_clima(ahora: u64, dato: Option<u64>, intento: Option<u64>) -> bool {
    let hace = |t: Option<u64>, n| t.is_none_or(|t| t > ahora || ahora - t >= n);
    hace(dato, CADA) && hace(intento, REINTENTO)
}
