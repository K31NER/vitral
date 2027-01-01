//! Qué trae cada menú del clic derecho y qué hace cada opción. La ventana es de `avisos`.
use super::*;

/// De quién es el menú.
#[derive(Clone, Copy, PartialEq)]
pub enum De {
    Barra,
    Widget(Que),
}

#[derive(Clone, Copy, PartialEq)]
pub enum Orden {
    Estilo,
    Compacto,
    Bloquear,
    Configurar,
    Fecha,
    Mostrar,
    Ocultar,
    Deshacer,
    Salir,
}

fn op(icono: IconoMenu, texto: &str, nota: &'static str, marcado: Option<bool>) -> Option<Opcion> {
    Some(Opcion { icono, texto: texto.into(), nota, marcado })
}

/// El menú tal como está todo ahora, lo que hace cada opción y su color.
pub fn armar(de: De) -> Option<(Menu, Vec<Orden>, u32)> {
    const ATRAVIESAN: &str = "Los clics lo atraviesan";
    let estilo = || op(IconoMenu::Estilo, "Siguiente estilo", "", None);
    let configurar = |t: &str| op(IconoMenu::Ajustes, &format!("Configurar {t}"), "", None);
    con(|a| {
        let (cabecera, titulo, nota, opciones, ordenes) = match de {
            De::Barra => {
                let n = a.widgets.iter().filter(|w| w.que != Que::Capsula).count();
                let ops = vec![
                    configurar("Vitral"),
                    op(IconoMenu::Ver, "Mostrar reloj", "", Some(a.ajustes.visible)),
                    op(IconoMenu::Candado, "Bloquear reloj", ATRAVIESAN, Some(a.ajustes.bloqueado)),
                    None,
                    op(IconoMenu::Salir, "Salir", "", None),
                ];
                let nota = format!("{n} {} a la vista", if n == 1 { "widget" } else { "widgets" });
                let ordenes = vec![Orden::Configurar, Orden::Mostrar, Orden::Bloquear, Orden::Salir];
                (Cabecera::Vitral, "Vitral".into(), nota, ops, ordenes)
            }
            De::Widget(Que::Reloj | Que::Capsula) => {
                let ops = vec![
                    estilo(),
                    op(IconoMenu::Candado, "Bloquear posición", ATRAVIESAN, Some(a.ajustes.bloqueado)),
                    configurar("reloj"),
                    None,
                    op(IconoMenu::Ocultar, "Ocultar reloj", "", None),
                ];
                let ordenes = vec![Orden::Estilo, Orden::Bloquear, Orden::Configurar, Orden::Ocultar];
                (Cabecera::Reloj, "Reloj".into(), format!("Estilo {}", a.ajustes.estilo.nombre()), ops, ordenes)
            }
            De::Widget(Que::Grupo(id)) => {
                let g = a.grupos.de(id)?;
                let dentro = a.existentes(g);
                let (n, mezcla) = (dentro.len(), dentro.iter().any(|c| es_acceso(c)));
                let vuelve = if mezcla { "Todo vuelve al escritorio" } else { "Las carpetas vuelven al escritorio" };
                let ops = vec![
                    estilo(),
                    op(IconoMenu::Compacto, "Modo compacto", "", Some(g.compacto)),
                    op(IconoMenu::Candado, "Bloquear posición", "", Some(g.bloqueado)),
                    configurar("grupos"),
                    None,
                    op(IconoMenu::Deshacer, "Deshacer grupo", vuelve, None),
                ];
                let carpetas = match (mezcla, n) {
                    (true, 1) => "acceso directo",
                    (true, _) => "elementos",
                    (_, 1) => "carpeta",
                    _ => "carpetas",
                };
                let nota = format!("Estilo {} · {n} {carpetas}", g.estilo.nombre());
                let ordenes = vec![Orden::Estilo, Orden::Compacto, Orden::Bloquear, Orden::Configurar, Orden::Deshacer];
                (Cabecera::Grupo, g.nombre.clone(), nota, ops, ordenes)
            }
            De::Widget(Que::Otro(c)) => {
                let w = a.otros.de(c);
                let mut ops = vec![
                    estilo(),
                    op(IconoMenu::Compacto, "Modo compacto", "", Some(w.compacto)),
                    configurar(&c.nombre().to_lowercase()),
                ];
                let mut ordenes = vec![Orden::Estilo, Orden::Compacto, Orden::Configurar];
                if c == Cual::Cuenta {
                    ops.push(op(IconoMenu::Mas, "Añadir fecha", "", None));
                    ordenes.push(Orden::Fecha);
                }
                ops.extend([None, op(IconoMenu::Ocultar, "Ocultar", "", None)]);
                ordenes.push(Orden::Ocultar);
                let nota = format!("Estilo {}", c.estilos()[w.estilo as usize].0);
                (Cabecera::Otro(c), c.nombre().into(), nota, ops, ordenes)
            }
        };
        let detalle = match de {
            De::Widget(q @ Que::Otro(_)) => a.detalle(q),
            _ => a.ajustes.detalle,
        };
        Some((Menu { cabecera, titulo, nota, opciones }, ordenes, detalle))
    })?
}

/// Las que dejan el menú abierto, para poder repetirlas o deshacerlas.
pub fn sigue_abierto(o: Orden) -> bool {
    matches!(o, Orden::Estilo | Orden::Compacto | Orden::Bloquear | Orden::Mostrar)
}

pub fn hacer(de: De, o: Orden) {
    match (de, o) {
        (_, Orden::Salir) => return salir(),
        (De::Barra, Orden::Configurar) => return abrir_panel("--inicio"),
        (De::Widget(Que::Reloj), Orden::Configurar) => return abrir_panel("--reloj"),
        (De::Widget(Que::Grupo(_)), Orden::Configurar) => return abrir_panel("--grupos"),
        (De::Widget(Que::Otro(c)), Orden::Configurar) => return abrir_panel(&format!("--{}", c.clave())),
        (De::Widget(Que::Otro(c)), Orden::Fecha) => {
            if let Some(v) = ventana_de(c) {
                abrir_nueva(v, true);
            }
            return;
        }
        (De::Widget(Que::Otro(c)), _) => {
            con(|a| {
                a.guardar_otros(|w| {
                    let w = w.de_mut(c);
                    match o {
                        Orden::Estilo => w.estilo = (w.estilo + 1) % 4,
                        Orden::Compacto => w.compacto = !w.compacto,
                        _ => w.visible = false,
                    }
                });
                a.desplegado[c as usize] = false;
            });
            if let Some(v) = ventana_de(c) {
                con(|a| a.aterrizar(v));
            }
        }
        (De::Widget(Que::Grupo(id)), Orden::Deshacer) => {
            con(|a| a.guardar_grupos(|g| g.quitar(id)));
            poner_carpetas(true);
        }
        (De::Widget(Que::Grupo(id)), _) => {
            con(|a| {
                a.guardar_grupos(|g| {
                    if let Some(g) = g.de_mut(id) {
                        match o {
                            Orden::Estilo => g.estilo = g.estilo.siguiente(),
                            Orden::Compacto => g.compacto = !g.compacto,
                            _ => g.bloqueado = !g.bloqueado,
                        }
                    }
                })
            });
        }
        _ => {
            con(|a| {
                a.guardar_ajustes(|x| match o {
                    Orden::Estilo => x.estilo = x.estilo.siguiente(),
                    Orden::Bloquear => x.bloqueado = !x.bloqueado,
                    _ => x.visible = !x.visible,
                })
            });
        }
    }
    refrescar(false);
}
