use vitral_nucleo::*;

const JSON: &str = r#"{"current":{"time":"2026-12-25T15:15","temperature_2m":20.6,"weather_code":2,"is_day":1},
"hourly":{"time":["2026-12-25T14:00","2026-12-25T15:00","2026-12-25T16:00","2026-12-25T17:00","2026-12-25T18:00","2026-12-25T19:00","2026-12-25T20:00","2026-12-25T21:00","2026-12-25T22:00","2026-12-25T23:00","2026-12-26T00:00","2026-12-26T01:00"],
"temperature_2m":[20,21,22,23,24,23,22,20.5,19,18,17,16]},
"daily":{"time":["2026-12-25","2026-12-26","2026-12-27","2026-12-28","2026-12-29"],"temperature_2m_max":[24,23.4,20,-0.4,22]}}"#;

#[test]
fn entiende_la_respuesta() {
    let c = Clima::de_json("Bogotá", JSON, 1000).unwrap();
    assert_eq!((c.ciudad.as_str(), c.ahora, c.codigo, c.de_dia, c.cuando), ("Bogotá", 21, 2, true, 1000));
    // Ahora y cada dos horas
    assert_eq!(c.horas, [(15, 21), (17, 23), (19, 23), (21, 21), (23, 18), (1, 16)]);
    // Desde mañana; lunes es 0
    assert_eq!(c.dias, [(5, 23), (6, 20), (0, 0), (1, 22)]);
    for mal in ["", "{}", "[1]", r#"{"current":{}}"#, "<html>"] {
        assert!(Clima::de_json("x", mal, 0).is_none(), "{mal}");
    }
}

#[test]
fn encuentra_la_ciudad() {
    let j = r#"{"results":[{"name":"Bogotá","latitude":4.60971,"longitude":-74.08175}]}"#;
    assert_eq!(lugar(j), Ok((4.60971, -74.08175)));
    assert_eq!(lugar(r#"{"generationtime_ms":0.5}"#), Err(true)); // Contestó, pero no existe
    assert_eq!(lugar("<html>"), Err(false));
}

#[test]
fn la_ciudad_va_bien_escrita_en_la_direccion() {
    assert_eq!(en_direccion("San José&x=1/ñ"), "San%20Jos%C3%A9%26x%3D1%2F%C3%B1");
}

#[test]
fn cada_codigo_tiene_su_cielo() {
    use Cielo::*;
    let casos = [
        (0, Despejado),
        (1, Despejado),
        (2, Claros),
        (3, Nublado),
        (48, Niebla),
        (55, Lluvia),
        (65, Lluvia),
        (75, Nieve),
        (81, Lluvia),
        (86, Nieve),
        (95, Tormenta),
        (99, Tormenta),
        (250, Nublado),
    ];
    for (c, k) in casos {
        assert_eq!(Cielo::de(c), k, "{c}");
    }
}

#[test]
fn cuando_volver_a_preguntar() {
    // (ahora, último dato, último intento)
    assert!(toca_clima(10_000, None, None));
    assert!(!toca_clima(10_000, None, Some(9_800)));
    assert!(toca_clima(10_000, None, Some(9_700)));
    assert!(!toca_clima(10_000, Some(8_201), Some(8_201)));
    assert!(toca_clima(10_000, Some(8_200), Some(8_200)));
    assert!(!toca_clima(10_000, Some(1_000), Some(9_900)));
    // El reloj del equipo se atrasó
    assert!(toca_clima(10_000, Some(99_000), Some(99_000)));
}
