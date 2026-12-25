pub(crate) const DIAS: [&str; 7] = ["domingo", "lunes", "martes", "miércoles", "jueves", "viernes", "sábado"];
pub(crate) const MESES: [&str; 12] = [
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
];

/// Hora y fecha locales. `dia_semana` empieza en domingo (0) y `mes` en 1, como en Windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Momento {
    pub hora: u8,
    pub minuto: u8,
    pub dia_semana: u8,
    pub dia: u8,
    pub mes: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Actividad {
    Duerme,
    Cafe,
    Trabaja,
    Come,
    Musica,
}

fn corto(s: &str) -> String {
    s.chars().take(3).collect()
}

impl Momento {
    pub fn hora_texto(&self, h24: bool) -> String {
        let h = match self.hora % 12 {
            _ if h24 => self.hora,
            0 => 12,
            h => h,
        };
        format!("{h}:{:02}", self.minuto)
    }
    fn nombres(&self) -> (&'static str, &'static str) {
        (DIAS[self.dia_semana as usize % 7], MESES[(self.mes as usize + 11) % 12])
    }
    pub fn fecha_larga(&self) -> String {
        let (d, m) = self.nombres();
        format!("{d}, {} de {m}", self.dia)
    }
    pub fn fecha_corta(&self) -> String {
        let (d, m) = self.nombres();
        format!("{}, {} {}", corto(d), self.dia, corto(m))
    }
    pub fn actividad(&self) -> Actividad {
        match self.hora {
            7..9 => Actividad::Cafe,
            13 => Actividad::Come,
            9..18 => Actividad::Trabaja,
            18..23 => Actividad::Musica,
            _ => Actividad::Duerme,
        }
    }
}
