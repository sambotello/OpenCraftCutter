//! Paleta y estilo visual: grises neutros con acento cian, en claro y en oscuro según el
//! tema del sistema.

use std::cell::Cell;

use egui::{Color32, CornerRadius, Stroke, Theme, Visuals, style::WidgetVisuals};

thread_local! {
    /// Tema del fotograma en curso. La interfaz se dibuja en un solo hilo, así que basta con
    /// fijarlo al empezar cada fotograma ([`sync`]) para que toda la paleta lo siga.
    static LIGHT: Cell<bool> = const { Cell::new(false) };
}

fn set_current(theme: Theme) {
    LIGHT.with(|l| l.set(theme == Theme::Light));
}

/// Toma el tema activo de egui (el del sistema). Se llama al empezar cada fotograma.
pub fn sync(ctx: &egui::Context) {
    set_current(ctx.theme());
}

/// Elige según el tema activo.
pub fn pick<T>(dark: T, light: T) -> T {
    if LIGHT.with(Cell::get) { light } else { dark }
}

const fn gray(v: u8) -> Color32 {
    Color32::from_gray(v)
}

// Escala de grises por función, no por luminosidad: 950–700 son fondos, 600–500 bordes y 400–100
// textos (de más tenue a más marcado). En claro los fondos son claros y los textos oscuros.
/// Fondo de los campos de texto.
pub fn chrome_950() -> Color32 {
    pick(gray(0x1f), gray(0xff))
}
/// Barras y rieles.
pub fn chrome_900() -> Color32 {
    pick(gray(0x26), gray(0xec))
}
/// Paneles y ventanas.
pub fn chrome_800() -> Color32 {
    pick(gray(0x2e), gray(0xf7))
}
/// Controles en reposo.
pub fn chrome_700() -> Color32 {
    pick(gray(0x38), gray(0xe2))
}
/// Bordes y controles bajo el puntero.
pub fn chrome_600() -> Color32 {
    pick(gray(0x44), gray(0xce))
}
/// Bordes marcados y dibujos desactivados.
pub fn chrome_500() -> Color32 {
    pick(gray(0x5a), gray(0xa8))
}
/// Notas.
pub fn chrome_400() -> Color32 {
    pick(gray(0x7a), gray(0x6e))
}
/// Texto secundario.
pub fn chrome_300() -> Color32 {
    pick(gray(0xa0), gray(0x5a))
}
/// Etiquetas e iconos.
pub fn chrome_200() -> Color32 {
    pick(gray(0xc8), gray(0x3a))
}
/// Texto principal.
pub fn chrome_100() -> Color32 {
    pick(gray(0xe8), gray(0x1c))
}
/// Máximo contraste con el fondo: textos e iconos bajo el puntero.
pub fn strong() -> Color32 {
    pick(Color32::WHITE, Color32::BLACK)
}
/// Zona de trabajo alrededor del tapete.
pub fn stage() -> Color32 {
    pick(gray(0x38), gray(0xf2))
}

pub const ACCENT: Color32 = Color32::from_rgb(0x22, 0xb8, 0xd8);
pub const ACCENT_STRONG: Color32 = Color32::from_rgb(0x12, 0xa2, 0xc2);
pub const ACCENT_SOFT: Color32 =
    Color32::from_rgba_premultiplied(0x22 / 5, 0xb8 / 5, 0xd8 / 5, 0x33);
/// Texto e iconos sobre [`ACCENT`].
pub const ON_ACCENT: Color32 = gray(0x1f);
/// Acento para textos e iconos sueltos: el cian no se lee sobre fondo claro.
pub fn accent_text() -> Color32 {
    pick(ACCENT, Color32::from_rgb(0x0b, 0x72, 0x85))
}

const DARK_AMBER: Color32 = Color32::from_rgb(0x8f, 0x53, 0x00);
/// Avisos.
pub fn warn() -> Color32 {
    pick(Color32::from_rgb(0xff, 0xc1, 0x5e), DARK_AMBER)
}
/// Avisos que piden atención.
pub fn warn_strong() -> Color32 {
    pick(Color32::from_rgb(0xfb, 0xbf, 0x24), DARK_AMBER)
}
/// Herramienta sin detectar o que no corresponde.
pub fn warn_tool() -> Color32 {
    pick(Color32::from_rgb(0xff, 0xa0, 0x3c), DARK_AMBER)
}
/// Correcto, conectado.
pub fn ok() -> Color32 {
    pick(
        Color32::from_rgb(0x5c, 0xd6, 0x7a),
        Color32::from_rgb(0x1b, 0x75, 0x38),
    )
}
/// Sin conexión.
pub fn error() -> Color32 {
    pick(
        Color32::from_rgb(0xff, 0x6b, 0x6b),
        Color32::from_rgb(0xc0, 0x26, 0x26),
    )
}
/// Fondo de los recuadros informativos.
pub fn info_bg() -> Color32 {
    pick(
        Color32::from_rgb(0x1c, 0x3d, 0x4a),
        Color32::from_rgb(0xd6, 0xef, 0xf5),
    )
}
/// Fondo de los recuadros de aviso.
pub fn warn_bg() -> Color32 {
    pick(
        Color32::from_rgb(0x4a, 0x3a, 0x12),
        Color32::from_rgb(0xff, 0xee, 0xc2),
    )
}

// El tapete y la página representan objetos reales: iguales en los dos temas.
pub const MAT: Color32 = Color32::from_rgb(0xd6, 0xd6, 0xd6);
pub const MAT_BORDER: Color32 = Color32::from_rgb(0xc2, 0xc2, 0xc2);
pub const MAT_GRID: Color32 = Color32::from_rgb(0xb4, 0xb4, 0xb4);
pub const MAT_LABEL: Color32 = Color32::from_rgb(0x8a, 0x8a, 0x8a);
pub const CUT_AREA: Color32 = Color32::from_rgb(0xe3, 0x34, 0x3f);
pub const SELECTION: Color32 = ACCENT;

/// Estilo de los controles de egui en un tema.
fn visuals(theme: Theme) -> Visuals {
    set_current(theme);
    let mut v = theme.default_visuals();
    v.panel_fill = chrome_900();
    v.window_fill = chrome_800();
    v.extreme_bg_color = chrome_950();
    v.faint_bg_color = chrome_800();
    v.code_bg_color = chrome_950();
    v.override_text_color = Some(chrome_100());
    v.weak_text_color = Some(chrome_300());
    v.weak_text_alpha = 1.0;
    v.selection.bg_fill = ACCENT_STRONG;
    v.selection.stroke = Stroke::new(1.0, accent_text());
    v.hyperlink_color = accent_text();
    v.window_corner_radius = CornerRadius::same(8);
    v.window_stroke = Stroke::new(1.0, chrome_600());
    v.window_shadow.color = Color32::from_black_alpha(pick(120, 50));

    let radius = CornerRadius::same(5);
    let w = |bg: Color32, border: Color32, fg: Color32| WidgetVisuals {
        bg_fill: bg,
        weak_bg_fill: bg,
        bg_stroke: Stroke::new(1.0, border),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.0, fg),
        expansion: 0.0,
    };
    v.widgets.noninteractive = w(chrome_800(), chrome_600(), chrome_200());
    v.widgets.inactive = w(chrome_700(), chrome_600(), chrome_200());
    v.widgets.hovered = w(chrome_600(), chrome_500(), strong());
    v.widgets.active = w(ACCENT, ACCENT_STRONG, ON_ACCENT);
    v.widgets.open = w(chrome_600(), chrome_500(), strong());
    v
}

/// Configura los dos temas y sigue el del sistema, también si cambia con la app abierta.
pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::ThemePreference::System);
    for theme in [Theme::Dark, Theme::Light] {
        ctx.set_visuals_of(theme, visuals(theme));
    }
    sync(ctx);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(6.0, 6.0);
        s.spacing.button_padding = egui::vec2(8.0, 4.0);
        s.spacing.interact_size.y = 24.0;
        s.spacing.slider_width = 140.0;
        s.interaction.selectable_labels = false;
        for (style, font) in s.text_styles.iter_mut() {
            match style {
                egui::TextStyle::Body => font.size = 12.5,
                egui::TextStyle::Button => font.size = 12.5,
                egui::TextStyle::Small => font.size = 10.5,
                egui::TextStyle::Heading => font.size = 15.0,
                _ => {}
            }
        }
    });
}

/// Nombre accesible de un botón de solo icono (lo leen VoiceOver y las pruebas de interfaz).
pub fn name_widget(r: &egui::Response, name: &str) {
    let enabled = r.enabled();
    r.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Button, enabled, name));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Contraste WCAG entre dos colores opacos.
    fn contrast(a: Color32, b: Color32) -> f32 {
        let lum = |c: Color32| {
            let c = egui::Rgba::from(c);
            0.2126 * c.r() + 0.7152 * c.g() + 0.0722 * c.b() + 0.05
        };
        let (a, b) = (lum(a), lum(b));
        a.max(b) / a.min(b)
    }

    #[test]
    fn la_paleta_sigue_el_tema_del_sistema() {
        let ctx = egui::Context::default();
        apply(&ctx);
        for system in [Theme::Light, Theme::Dark, Theme::Light] {
            let input = egui::RawInput {
                system_theme: Some(system),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                sync(ui.ctx());
                let v = ui.visuals();
                assert_eq!(v.dark_mode, system == Theme::Dark);
                // Los controles de egui y los colores propios van siempre a la par.
                assert_eq!(v.panel_fill, chrome_900());
                assert_eq!(v.widgets.inactive.bg_fill, chrome_700());
                assert_eq!(chrome_900().r() < 0x80, system == Theme::Dark);
            });
            // Sin renderizador: egui exige consumir las texturas pendientes.
            output.textures_delta.clear();
        }
    }

    #[test]
    fn los_textos_se_leen_en_los_dos_temas() {
        for theme in [Theme::Dark, Theme::Light] {
            set_current(theme);
            for bg in [chrome_900(), chrome_800()] {
                for (name, fg) in [
                    ("100", chrome_100()),
                    ("200", chrome_200()),
                    ("300", chrome_300()),
                    ("acento", accent_text()),
                    ("aviso", warn()),
                    ("aviso fuerte", warn_strong()),
                    ("herramienta", warn_tool()),
                    ("correcto", ok()),
                    ("error", error()),
                ] {
                    let c = contrast(fg, bg);
                    assert!(c >= 4.5, "{theme:?}: {name} sobre {bg:?} = {c:.2}");
                }
            }
            assert!(contrast(chrome_100(), info_bg()) >= 4.5);
            assert!(contrast(warn_strong(), warn_bg()) >= 4.5);
        }
        set_current(Theme::Dark);
    }
}
