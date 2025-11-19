use std::{ collections::HashMap, sync::Mutex };
use once_cell::sync::Lazy;
use serde::{ Deserialize, Serialize };

use crate::render::{ svg::renderer::Renderer, utils::get_document };

pub static SVG_RENDERER: Lazy<Mutex<Option<Renderer>>> = Lazy::new(|| { Mutex::new(None) });
pub static PARENT_TO_CHILDREN: Lazy<Mutex<HashMap<i32, Vec<i32>>>> = Lazy::new(|| {
    Mutex::new(HashMap::new())
});

#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct RenderConfig {
    pub node: NodeConfig,
    pub color: ColorConfig,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct NodeConfig {
    pub width: f32,
    pub height: f32,
    pub width_distance: f32,
    pub height_distance: f32,
}

impl Default for NodeConfig {
    fn default() -> Self {
        Self {
            width: 3.0,
            height: 1.5,
            width_distance: 0.3,
            height_distance: 0.4,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ColorConfig {
    pub background_color: String,
    pub female_color: String,
    pub male_color: String,
    pub neutral_color: String,
    pub edge_color: String,
    pub edge_color_fill: String,
    pub text_color: String,
}

impl Default for ColorConfig {
    fn default() -> Self {
        Self {
            background_color: "#282828".to_string(),
            female_color: "#E26D8A".to_string(),
            male_color: "#5DADE2".to_string(),
            neutral_color: "#787878".to_string(),
            edge_color: "#E0E0E0".to_string(),
            edge_color_fill: "#E0E0E0".to_string(),
            text_color: "#ffffff".to_string(),
        }
    }
}

impl ColorConfig {
    pub fn apply(&self) {
        let document = get_document().expect("Error getting document");
        let document_element = document.document_element().expect("Error getting document element");

        document_element
            .set_attribute(
                "style",
                &format!(
                    "--background-color: {}; --female-color: {}; --male-color: {}; --neutral-color: {}; --edge-color: {}; --edge-color-fill: {}; --text-color: {};",
                    self.background_color,
                    self.female_color,
                    self.male_color,
                    self.neutral_color,
                    self.edge_color,
                    self.edge_color_fill,
                    self.text_color
                )
            )
            .expect("Failed to set CSS variables");
    }
}

pub enum EdgeRelation {
    Child(i32, i32),
    Spouse(i32, i32),
    OtherSpouse(i32, i32, i32),
}

pub type RectBox = (f32, f32, i32, i32);

#[derive(Clone, Debug)]
pub struct CalculatedFamilyTree {
    pub persons_edges_coords: Vec<Edge>,
    pub persons_coords: HashMap<i32, RectBox>,
}

#[derive(Clone, Debug)]
pub enum Edge {
    Cicle((f64, f64, f64)),
    Path(Vec<(f64, f64)>),
    Polygon(Vec<(f64, f64)>),
}

#[derive(Debug)]
pub struct GraphvizResults {
    pub persons_node: HashMap<i32, RectBox>,
    pub edges: Vec<Edge>,
}
