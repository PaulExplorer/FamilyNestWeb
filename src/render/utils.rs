use crate::render::svg::renderer::DomError;

pub fn get_document() -> Result<web_sys::Document, DomError> {
    let window = web_sys::window().ok_or(DomError::NoWindow)?;

    window.document().ok_or(DomError::NoDocument)
}
