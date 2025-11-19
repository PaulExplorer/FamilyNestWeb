use svg::node::element;
use wasm_bindgen::UnwrapThrowExt;

use crate::render::utils::get_document;

pub const DEFAULT_VIEWBOX: [i32; 4] = [0, 0, 100, 100];

#[derive(Debug, Clone)]
pub enum DomError {
    NoWindow,
    NoDocument,
    UnappendableElement,
    EmptyContainer,
    UnfindableId,
    UnfindableTag,
}

pub struct Renderer {
    dom_root_id: String,
    elements: Vec<Box<dyn svg::Node>>,
}

impl Renderer {
    fn get_root(&self) -> Result<web_sys::Element, DomError> {
        let document = get_document()?;

        document.get_element_by_id(&self.dom_root_id[..]).ok_or(DomError::UnfindableId)
    }

    /// Will return the svg root
    fn get_svg_root(&self) -> Result<web_sys::Element, DomError> {
        let root = self.get_root()?.first_element_child().ok_or(DomError::EmptyContainer)?;

        if root.tag_name() != "svg" {
            return Err(DomError::UnfindableTag);
        }

        Ok(root)
    }

    pub fn new(dom_root_id: &str) -> Result<Self, DomError> {
        let document = get_document()?;

        let root = document.get_element_by_id(dom_root_id).ok_or(DomError::UnfindableId)?;

        root.set_inner_html(""); // Remove loader

        let svg_element = element::SVG
            ::new()
            .set(
                "viewBox",
                format!(
                    "{} {} {} {}",
                    DEFAULT_VIEWBOX[0],
                    DEFAULT_VIEWBOX[1],
                    DEFAULT_VIEWBOX[2],
                    DEFAULT_VIEWBOX[3]
                )
            );

        root
            .insert_adjacent_html("beforeend", &svg_element.to_string())
            .map_err(|_| DomError::UnappendableElement)?;

        Ok(Self {
            dom_root_id: String::from(dom_root_id),
            elements: Vec::new(),
        })
    }

    pub fn add_element<T>(&mut self, element: T) where T: Into<Box<dyn svg::Node>> {
        self.elements.push(element.into());
    }

    pub fn render(&self) -> Result<(), DomError> {
        let root = self.get_svg_root()?;

        for element in self.elements.iter() {
            root
                .insert_adjacent_html("beforeend", &element.to_string())
                .map_err(|_| DomError::UnappendableElement)?;
        }

        Ok(())
    }

    pub fn clear(&mut self) -> Result<(), DomError> {
        let root = self.get_svg_root()?;
        root.set_inner_html(""); // Clear in dom

        self.elements.clear();

        Ok(())
    }

    pub fn adjust_viewbox(&self, x: i32, y: i32, width: i32, height: i32) {
        let root = self.get_svg_root().expect("Can't find SVG Root");

        let value = &format!("{} {} {} {}", x, y, width, height)[..];
        root.set_attribute("viewBox", value).expect("Failed to set viewBox!");
    }

    pub fn adjust_viewbox_to_window(&self) {
        let window = web_sys::window().unwrap_throw();
        self.adjust_viewbox(
            0,
            0,
            window.inner_width().expect("Failed to get window width").as_f64().unwrap() as i32,
            window.inner_height().expect("Failed to get window height").as_f64().unwrap() as i32
        );
    }
}
