use vitral_nucleo::{Rect, colocar};

const AREA: Rect = Rect { x: 0.0, y: 0.0, w: 1917.0, h: 1022.0 };
fn reloj(x: f32, y: f32) -> Rect {
    Rect { x, y, w: 480.0, h: 200.0 }
}
const ICONO: Rect = Rect { x: 200.0, y: 0.0, w: 95.0, h: 110.0 };

#[test]
fn libre_no_se_mueve() {
    assert_eq!(colocar(reloj(900.0, 50.0), AREA, &[ICONO]), (900.0, 50.0));
}
#[test]
fn sale_por_el_lado_mas_cercano() {
    assert_eq!(colocar(reloj(250.0, 50.0), AREA, &[ICONO]), (295.0, 50.0));
}
#[test]
fn fuera_de_pantalla_vuelve() {
    assert_eq!(colocar(reloj(5000.0, -300.0), AREA, &[]), (1437.0, 0.0));
}
#[test]
fn sin_hueco_queda_dentro() {
    assert_eq!(colocar(reloj(1800.0, 50.0), AREA, &[AREA]), (1437.0, 50.0));
}
#[test]
fn area_menor_que_el_reloj() {
    assert_eq!(colocar(reloj(50.0, 50.0), Rect { w: 300.0, h: 100.0, ..AREA }, &[]), (0.0, 0.0));
}
#[test]
fn respeta_el_origen_del_area() {
    assert_eq!(colocar(reloj(0.0, 0.0), Rect { x: 60.0, y: 40.0, w: 1800.0, h: 900.0 }, &[]), (60.0, 40.0));
}
