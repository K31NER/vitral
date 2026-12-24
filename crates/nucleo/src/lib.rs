//! Qué se dibuja y dónde. No sabe nada de ventanas.
mod ajustes;
mod escena;
mod estilos;
mod fondo;
mod grupos;
mod mascota;
mod momento;
mod widgets;
mod zonas;

pub use ajustes::{Ajustes, guardar_toml, leer_toml};
pub use escena::*;
pub use estilos::grupo::{componer_abierto, componer_grupo, junto_a};
pub use estilos::widget::{Accion, componer_widget, se_despliega};
pub use estilos::{Estilo, Opciones, componer};
pub use fondo::fondo_activo;
pub use grupos::{EstiloGrupo, Grupo, Grupos, MAX_CARPETAS};
pub use mascota::{Pose, claude, imagen_mascota};
pub use momento::{Actividad, Momento};
pub use widgets::*;
pub use zonas::colocar;
