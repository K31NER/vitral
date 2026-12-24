//! Qué se dibuja y dónde. No sabe nada de ventanas.
mod ajustes;
mod escena;
mod estilos;
mod fondo;
mod mascota;
mod momento;
mod zonas;

pub use ajustes::Ajustes;
pub use escena::*;
pub use estilos::{Estilo, Opciones, componer};
pub use fondo::fondo_activo;
pub use mascota::claude;
pub use momento::{Actividad, Momento};
pub use zonas::colocar;
