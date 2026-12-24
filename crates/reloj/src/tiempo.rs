/// Milisegundos que faltan para el siguiente minuto.
pub fn ms_hasta_minuto(segundo: u16, ms: u16) -> u32 {
    60_000 - (segundo.min(59) as u32 * 1000 + ms.min(999) as u32)
}

#[test]
fn hasta_el_minuto() {
    assert_eq!(ms_hasta_minuto(59, 990), 10);
    assert_eq!(ms_hasta_minuto(0, 0), 60_000);
    assert_eq!(ms_hasta_minuto(60, 0), 1000); // segundo intercalar
}
