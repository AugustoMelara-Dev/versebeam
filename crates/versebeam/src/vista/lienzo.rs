//! El dibujo de la proyección: el mismo en el proyector y en los monitores.

use super::*;

/// La ventana de proyección: el cuadro a pantalla completa, sin cursor.
pub fn proyeccion(app: &App) -> Element<'_, Msj> {
    let e = &app.estado;
    let (cuadro, anterior) = e.proyeccion();
    let lienzo = Lienzo {
        cuadro,
        anterior,
        fondo: e.fondo,
        logo: app.logo_vivo.as_ref(),
        laminas: &app.laminas,
        fotos: &app.fotos,
        portadas: &app.portadas,
        ventana: true,
        esquina: app.esquina_vivo,
        logo_anterior: app.logo_antes.as_ref(),
        esquina_anterior: app.esquina_antes,
        atenuado: false,
        tocable: false,
    };
    mouse_area(canvas::Canvas::new(lienzo).width(Fill).height(Fill)).interaction(mouse::Interaction::Hidden).into()
}

/// Dibuja un cuadro. Durante la transición cambia solo el texto: primero se va
/// el anterior y después aparece el nuevo. Si la lámina es la misma (mismo
/// capítulo), no se vuelve a pintar: no parpadea.
pub struct Lienzo<'a> {
    pub cuadro: &'a Cuadro,
    pub anterior: Option<(&'a Cuadro, f32)>,
    pub fondo: Fondo,
    pub logo: Option<&'a Logo>,
    pub laminas: &'a Laminas,
    /// Las fotos de fondo leídas.
    pub fotos: &'a [Foto],
    /// Los nombres de iglesia medidos para la portada (el logo va encima):
    /// cada portada se dibuja con el de su nombre.
    pub portadas: &'a [(crate::app::ClavePortada, Portada)],
    /// Es la ventana de proyección (no una miniatura del panel).
    pub ventana: bool,
    /// El logo chico en la esquina de cada versículo.
    pub esquina: bool,
    /// El logo y la esquina del cuadro anterior (el que se va en el fundido).
    pub logo_anterior: Option<&'a Logo>,
    pub esquina_anterior: bool,
    /// En negro, el monitor muestra tenue lo que vuelve con «Mostrar».
    pub atenuado: bool,
    /// El monitor de lo que está al aire: un clic marca palabras.
    pub tocable: bool,
}

impl canvas::Program<Msj> for Lienzo<'_> {
    type State = ();

    /// Mientras dura la transición, cada cuadro pide el siguiente: iced 0.14 solo
    /// redibuja si alguien lo pide.
    fn update(&self, _: &mut (), e: &canvas::Event, b: Rectangle, c: mouse::Cursor) -> Option<canvas::Action<Msj>> {
        use mouse::{Button::Left, Event::ButtonPressed, Event::ButtonReleased};
        let aprieta = match e {
            canvas::Event::Mouse(ButtonPressed(Left)) => Some(true),
            canvas::Event::Mouse(ButtonReleased(Left)) => Some(false),
            _ => None,
        };
        if let (Some(aprieta), true, Some(en)) = (aprieta, self.tocable, c.position_in(b)) {
            return Some(canvas::Action::publish(Msj::Tocar(en.x / b.width, en.y / b.height, aprieta)));
        }
        self.anterior.is_some().then(canvas::Action::request_redraw)
    }

    fn mouse_interaction(&self, _: &(), b: Rectangle, c: mouse::Cursor) -> mouse::Interaction {
        if self.tocable && c.is_over(b) { mouse::Interaction::Text } else { mouse::Interaction::default() }
    }

    fn draw(&self, _: &(), r: &Renderer, _: &Theme, b: Rectangle, _: mouse::Cursor) -> Vec<canvas::Geometry> {
        let mut f = canvas::Frame::new(r, b.size());
        if self.atenuado {
            f.fill_rectangle(Point::ORIGIN, b.size(), Color::BLACK);
            capa(&mut f, self.cuadro, self, 0.25, 1.0, true, self.logo);
            let esq = esquina(r, b, self.cuadro, self, 0.25, self.logo, self.esquina);
            return [Some(f.into_geometry()), marcas(r, b, self.cuadro, self.fondo, 0.25), esq]
                .into_iter()
                .flatten()
                .collect();
        }
        let logo = match self.anterior {
            Some((c, a)) => {
                let o = opacidades(a);
                // El cuadro que se va lleva el logo que tenía.
                capa(&mut f, c, self, 1.0, o.texto_anterior, true, self.logo_anterior);
                let otro_fondo = !mismo_fondo(c, self.cuadro, self.fondo);
                let alfa = if otro_fondo { o.fondo_nuevo } else { 1.0 };
                capa(&mut f, self.cuadro, self, alfa, o.texto_nuevo, otro_fondo, self.logo);
                let nuevo = |a| esquina(r, b, self.cuadro, self, a, self.logo, self.esquina);
                // El logo no parpadea entre dos versículos con el mismo logo: se queda.
                let mismo = self.esquina == self.esquina_anterior
                    && self.logo.map(|l| l.imagen.id()) == self.logo_anterior.map(|l| l.imagen.id());
                match (c, self.cuadro) {
                    (Cuadro::Diapositiva(_), Cuadro::Diapositiva(_)) if mismo => nuevo(1.0),
                    _ => esquina(r, b, c, self, o.texto_anterior, self.logo_anterior, self.esquina_anterior)
                        .or_else(|| nuevo(alfa)),
                }
            }
            None => {
                capa(&mut f, self.cuadro, self, 1.0, 1.0, true, self.logo);
                esquina(r, b, self.cuadro, self, 1.0, self.logo, self.esquina)
            }
        };
        let alfa = self.anterior.map(|(_, a)| opacidades(a));
        let antes = self.anterior.and_then(|(c, _)| marcas(r, b, c, self.fondo, alfa.as_ref()?.texto_anterior));
        let ahora = marcas(r, b, self.cuadro, self.fondo, alfa.map_or(1.0, |o| o.texto_nuevo));
        [Some(f.into_geometry()), antes, ahora, logo].into_iter().flatten().collect()
    }
}

/// Dos cuadros con el mismo fondo: los dos negros, o la misma clase de cuadro
/// con la misma lámina (o ninguna).
pub fn mismo_fondo(a: &Cuadro, b: &Cuadro, fondo: Fondo) -> bool {
    std::mem::discriminant(a) == std::mem::discriminant(b)
        && lamina_de(a, fondo).map(|l| l.id) == lamina_de(b, fondo).map(|l| l.id)
}

/// Opacidades durante la transición, según cuánto queda del cuadro anterior (1 → 0).
#[derive(Debug, PartialEq)]
pub struct Opacidades {
    pub texto_anterior: f32,
    pub fondo_nuevo: f32,
    pub texto_nuevo: f32,
}

pub fn opacidades(anterior: f32) -> Opacidades {
    // Primera mitad: se va el texto anterior. Segunda mitad: aparece el nuevo.
    let a = anterior.clamp(0.0, 1.0);
    Opacidades {
        texto_anterior: ((a - 0.5) * 2.0).max(0.0),
        fondo_nuevo: 1.0 - a,
        texto_nuevo: ((0.5 - a) * 2.0).max(0.0),
    }
}

pub(super) fn con(c: Color, a: f32) -> Color {
    Color { a: c.a * a, ..c }
}

fn capa(
    f: &mut canvas::Frame,
    c: &Cuadro,
    l: &Lienzo,
    alfa: f32,
    alfa_texto: f32,
    fondo_tambien: bool,
    logo: Option<&Logo>,
) {
    let (fondo, tinta) = colores(l.fondo);
    let tam = f.size();
    let (w, h) = (tam.width, tam.height);
    if let Cuadro::Negro = c {
        return f.fill_rectangle(Point::ORIGIN, tam, con(Color::BLACK, alfa));
    }
    if fondo_tambien {
        f.fill_rectangle(Point::ORIGIN, tam, con(fondo, alfa));
        let foto = l.fotos.iter().find(|f| l.fondo == Fondo::Propio(Propio::Foto(f.huella)));
        if let Some(img) = foto.and_then(|f| f.imagen(!l.ventana)) {
            f.draw_image(Rectangle::new(Point::ORIGIN, tam), canvas::Image::new(img.clone()).opacity(alfa));
        }
        // En una pantalla más angosta que 5:4 no hay lugar para la lámina.
        let lamina =
            if versebeam_core::maqueta::lamina_cabe(w, h) { l.laminas.de(c, l.fondo, !l.ventana) } else { None };
        if let Some((img, aspecto)) = lamina {
            // A la altura de la pantalla, pegada a la derecha: el fundido ya viene en la imagen.
            let ancho = aspecto * h;
            let caja = Rectangle::new(Point::new(w - ancho, 0.0), Size::new(ancho, h));
            f.draw_image(caja, canvas::Image::new(img.clone()).opacity(alfa));
        } else if let Some(liso) = l.laminas.liso(l.fondo, !l.ventana) {
            f.draw_image(Rectangle::new(Point::ORIGIN, tam), canvas::Image::new(liso.clone()).opacity(alfa));
        }
    }
    let a = alfa * alfa_texto;
    match c {
        Cuadro::Negro => {}
        Cuadro::Diapositiva(d) => {
            let s = w / d.ancho as f32;
            for d in [Some(d), d.otra.as_deref()].into_iter().flatten() {
                let letra = letra_de(d);
                for (i, x) in d.lineas.iter().enumerate() {
                    // En un renglón con marcas, lo marcado va en su propia capa.
                    let pedazos = match d.marcas.iter().find(|m| m.renglon == i) {
                        Some(m) => [Some(&m.antes), Some(&m.despues)],
                        None => [Some(x), None],
                    };
                    for x in pedazos.into_iter().flatten().filter(|x| !x.texto.is_empty()) {
                        f.fill_text(texto(x, d.tam, d.alto_linea, letra, s, con(tinta, a)));
                    }
                }
                f.fill_text(texto(&d.cita, d.cita_tam, d.cita_alto_linea, SANS_SEMI, s, con(tinta, a)));
                for b in &d.biblia {
                    f.fill_text(texto(b, d.biblia_tam, d.cita_alto_linea, SANS, s, con(tinta, a)));
                }
            }
        }
        Cuadro::Portada(i) => {
            let (izq, der, _, _) = Estilo::default().caja(w, h, l.fondo.lamina());
            let ancho = der - izq;
            let tam_ciudad = versebeam_core::maqueta::tam_ciudad(w, h);
            let base = h * 0.9;
            f.fill_text(canvas::Text {
                content: i.ciudad.clone(),
                position: Point::new(izq, base),
                size: Pixels(tam_ciudad),
                line_height: LineHeight::Relative(1.25),
                font: SANS,
                color: con(tinta, a * 0.8),
                align_y: Vertical::Bottom,
                shaping: Shaping::Advanced,
                ..canvas::Text::default()
            });
            // El nombre ya viene medido para el proyector; acá se escala.
            let Some((_, p)) = l.portadas.iter().find(|(c, _)| c.0 == i.nombre) else { return };
            let s = w / p.ancho as f32;
            for x in &p.nombre {
                f.fill_text(texto(x, p.tam_nombre, p.alto_nombre, SERIF_SEMI, s, con(tinta, a)));
            }
            if let Some(logo) = logo {
                let alto = h * versebeam_core::maqueta::LOGO_PORTADA;
                let ancho_logo = (alto * logo.ancho as f32 / logo.alto.max(1) as f32).min(ancho * 0.6);
                let alto = ancho_logo * logo.alto as f32 / logo.ancho.max(1) as f32;
                let pie = p.pie_logo * s;
                let caja = Rectangle::new(Point::new(izq, pie - alto), Size::new(ancho_logo, alto));
                dibujar_logo(f, logo, caja, l.fondo, a);
            }
        }
    }
}

/// La letra que eligió la iglesia.
fn letra_de(d: &versebeam_core::maqueta::Diapositiva) -> Font {
    if d.sans { SANS_SEMI } else { SERIF }
}

/// El amarillo del resaltador, como imagen: iced pinta las imágenes encima de
/// las formas, y un degradado o una foto taparía un rectángulo.
/// Del tamaño de un renglón: si se estira mucho, tiny-skia la corre de lugar.
static AMARILLOS: std::sync::LazyLock<[iced::widget::image::Handle; 2]> = std::sync::LazyLock::new(|| {
    [p::MARCA, p::MARCA_DIA]
        .map(|c| iced::widget::image::Handle::from_rgba(1024, 128, c.into_rgba8().repeat(1024 * 128)))
});

/// Dónde empieza y cuánto mide de alto el resaltador, desde el comienzo del
/// renglón. Va un poco corrido hacia abajo: las letras que bajan (la «p»)
/// quedaban afuera.
pub fn franja(tam: f32, alto_linea: f32) -> (f32, f32) {
    let alto = tam * 1.24;
    ((alto_linea - alto) / 2.0 + tam * 0.06, alto)
}

/// Las palabras marcadas, sobre el resaltador. Van en su propia capa: sus
/// letras son de otro color y no se dibujan con el resto del renglón.
fn marcas(r: &Renderer, b: Rectangle, c: &Cuadro, fondo: Fondo, alfa: f32) -> Option<canvas::Geometry> {
    let Cuadro::Diapositiva(d) = c else { return None };
    let amarillo = &AMARILLOS[usize::from(colores(fondo).1 == p::LETRA_DIA)];
    if d.marcas.is_empty() {
        return None;
    }
    let mut f = canvas::Frame::new(r, b.size());
    let s = b.width / d.ancho as f32;
    for m in &d.marcas {
        let x = &m.marcado;
        let aire = d.tam * 0.12;
        let (arriba, alto) = franja(d.tam, d.alto_linea);
        let caja = Rectangle::new(
            Point::new((x.x - aire) * s, (x.y + arriba) * s),
            Size::new((x.ancho + 2.0 * aire) * s, alto * s),
        );
        f.draw_image(caja, canvas::Image::new(amarillo.clone()).opacity(alfa));
        f.fill_text(texto(x, d.tam, d.alto_linea, letra_de(d), s, con(p::SOBRE_CLARO, alfa)));
    }
    Some(f.into_geometry())
}

/// El logo chico arriba a la derecha, donde el texto nunca llega. Va en su
/// propia capa: en un mismo cuadro las imágenes se pintan después de los
/// trazos y la lámina taparía la placa.
fn esquina(
    r: &Renderer,
    b: Rectangle,
    c: &Cuadro,
    l: &Lienzo,
    alfa: f32,
    logo: Option<&Logo>,
    esquina: bool,
) -> Option<canvas::Geometry> {
    let (Cuadro::Diapositiva(d), true, Some(logo)) = (c, esquina, logo) else { return None };
    // Con dos versiones el texto llega hasta esa esquina.
    if d.otra.is_some() {
        return None;
    }
    let mut f = canvas::Frame::new(r, b.size());
    let (w, h) = (b.width, b.height);
    let alto = h * 0.065;
    let ancho = (alto * logo.ancho as f32 / logo.alto.max(1) as f32).min(w * 0.12);
    let alto = ancho * logo.alto as f32 / logo.ancho.max(1) as f32;
    let caja = Rectangle::new(Point::new(w - w * 0.03 - ancho, h * 0.045), Size::new(ancho, alto));
    dibujar_logo(&mut f, logo, caja, l.fondo, alfa);
    Some(f.into_geometry())
}

/// El logo tal cual, sin recolorear ni recortar. Si no se vería sobre el
/// fondo (oscuro sobre oscuro o claro sobre claro), lleva una placa detrás.
fn dibujar_logo(f: &mut canvas::Frame, logo: &Logo, caja: Rectangle, fondo: Fondo, a: f32) {
    if let Some(placa) = logo.placa(extremos(fondo)) {
        let m = caja.height * crate::imagen::MARGEN_PLACA;
        let marco =
            Rectangle::new(Point::new(caja.x - m, caja.y - m), Size::new(caja.width + 2.0 * m, caja.height + 2.0 * m));
        f.draw_image(marco, canvas::Image::new(placa.clone()).opacity(a));
    }
    f.draw_image(caja, canvas::Image::new(logo.imagen.clone()).opacity(a));
}

fn texto(l: &Linea, tam: f32, alto: f32, font: Font, s: f32, color: Color) -> canvas::Text {
    canvas::Text {
        content: l.texto.clone(),
        position: Point::new(l.x * s, l.y * s),
        max_width: f32::INFINITY,
        color,
        size: Pixels(tam * s),
        line_height: LineHeight::Absolute(Pixels(alto * s)),
        font,
        align_x: Alinear::Left,
        align_y: Vertical::Top,
        shaping: Shaping::Advanced,
    }
}
