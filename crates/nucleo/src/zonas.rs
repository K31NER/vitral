use crate::Rect;

/// Esquina del hueco libre más cercano a donde se quiere poner. Si no hay ninguno, lo deseado recortado al área.
pub fn colocar(deseado: Rect, area: Rect, ocupados: &[Rect]) -> (f32, f32) {
    let Rect { w, h, .. } = deseado;
    let (x1, y1) = ((area.x + area.w - w).max(area.x), (area.y + area.h - h).max(area.y));
    let base = (deseado.x.clamp(area.x, x1), deseado.y.clamp(area.y, y1));
    let mut xs = vec![base.0, area.x, x1];
    let mut ys = vec![base.1, area.y, y1];
    for o in ocupados {
        xs.extend([o.x - w, o.x + o.w].into_iter().filter(|x| (area.x..=x1).contains(x)));
        ys.extend([o.y - h, o.y + o.h].into_iter().filter(|y| (area.y..=y1).contains(y)));
    }
    let lejos = |(x, y): (f32, f32)| (x - deseado.x).powi(2) + (y - deseado.y).powi(2);
    xs.iter()
        .flat_map(|x| ys.iter().map(move |y| (*x, *y)))
        .filter(|(x, y)| !ocupados.iter().any(|o| o.toca(&Rect::new(*x, *y, w, h))))
        .min_by(|a, b| lejos(*a).total_cmp(&lejos(*b)))
        .unwrap_or(base)
}
