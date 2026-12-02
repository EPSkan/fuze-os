pub mod brand;
pub mod controls;
pub mod glyph;
pub use ::fuze::i18n;
pub mod fuze;
pub mod rows;

/// Lay the app out right to left when its language reads that way.
pub fn set_direction() {
    gtk::Widget::set_default_direction(if i18n::export()["metadata"]["direction"] == "rtl" {
        gtk::TextDirection::Rtl
    } else {
        gtk::TextDirection::Ltr
    });
}
