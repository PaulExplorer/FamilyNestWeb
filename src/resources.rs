use std::{ collections::HashMap, sync::Mutex, vec };

use once_cell::sync::Lazy;
use serde::{ Deserialize, Serialize };

use crate::{
    date::{ DatePrecision, FlexibleDate },
    render::{ resources::RenderConfig, utils::get_document },
    utils::{ disableEdition, initTranslations },
};
use web_sys::window;

pub static PERSON_MAP: Lazy<Mutex<HashMap<i32, Person>>> = Lazy::new(|| {
    Mutex::new(HashMap::new())
});
pub static PATH: Lazy<Mutex<(i32, i32, Vec<i32>)>> = Lazy::new(|| {
    Mutex::new((-1, -1, Vec::new()))
});

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Person {
    pub id: i32,
    pub firstname: String,
    pub lastname: String,
    #[serde(default)]
    pub nickname: String,
    pub gender: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub sources: Vec<String>,
    #[serde(default)]
    pub events: HashMap<String, Vec<LifeEvent>>,
    pub parents: Vec<i32>,
    pub spouses: Vec<i32>,
    #[serde(default)]
    pub country: String,
    #[serde(default)]
    pub job: String,
    #[serde(default)]
    pub photo: Option<String>,
    #[serde(default)]
    pub documents: Vec<Document>,
    #[serde(default)]
    pub version: i32,
}

impl Person {
    pub fn fullname(&self) -> String {
        let lastname: &str = if self.lastname.is_empty() { "UNKNOWN" } else { &self.lastname };
        format!(
            "{} {}{}",
            self.firstname,
            if !self.nickname.is_empty() {
                format!("({}) ", self.nickname)
            } else {
                "".to_string()
            },
            lastname
        )
    }

    pub fn life_span_str(&self) -> String {
        let birth = self.events
            .get("birth")
            .unwrap_or(&vec![LifeEvent::default()])
            .first()
            .unwrap_or(&LifeEvent::default()).date;

        let death = self.events
            .get("death")
            .unwrap_or(&vec![LifeEvent::default()])
            .first()
            .unwrap_or(&LifeEvent::default()).date;

        let birth_str = if birth.year == 0 {
            "".to_string()
        } else {
            format!(
                "{}{} ",
                match birth.precision {
                    DatePrecision::About => "ca ".to_string(),
                    DatePrecision::After => "> ".to_string(),
                    DatePrecision::Before => "< ".to_string(),
                    DatePrecision::Exact => "".to_string(),
                },
                birth.year
            )
        };

        let death_str = if death.year == 0 {
            "".to_string()
        } else {
            format!(
                " {}{}",
                match death.precision {
                    DatePrecision::About => "ca ".to_string(),
                    DatePrecision::After => "> ".to_string(),
                    DatePrecision::Before => "< ".to_string(),
                    DatePrecision::Exact => "".to_string(),
                },
                death.year
            )
        };

        if death_str.is_empty() && birth_str.is_empty() {
            "".to_string()
        } else {
            format!("{}-{}", birth_str, death_str)
        }
    }

    pub fn with_id(id: i32) -> Self {
        Self {
            id,
            ..Default::default()
        }
    }
}

impl Default for Person {
    fn default() -> Self {
        let mut events: HashMap<String, Vec<LifeEvent>> = HashMap::new();
        events.insert("birth".to_string(), vec![LifeEvent::default()]);
        events.insert("death".to_string(), vec![LifeEvent::default()]);

        Self {
            id: -1,
            firstname: "".to_string(),
            lastname: "".to_string(),
            nickname: "".to_string(),
            gender: "M".to_string(),
            notes: "".to_string(),
            sources: Vec::new(),
            events,
            parents: vec![],
            spouses: vec![],
            country: "".to_string(),
            job: "".to_string(),
            photo: None,
            documents: vec![],
            version: 0,
        }
    }
}

/// Use a lighter structure to avoid unnecessary cloning
#[derive(Debug, Clone, PartialEq)]
pub struct PersonForRender {
    pub id: i32,
    pub gender: String,
    pub parents: Vec<i32>,
    pub spouses: Vec<i32>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, Default)]
pub struct LifeEvent {
    pub date: FlexibleDate,
    pub place: Place,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, Default)]
pub struct Place {
    pub name: Option<String>,
    pub display_name: String,
    pub coord: Option<Coord>,
}

impl From<String> for Place {
    fn from(value: String) -> Self {
        Place {
            name: None,
            display_name: value,
            coord: None,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Coord {
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Document {
    pub name: String,
    pub url: String,
}

const AVAILABLE_LANGUAGES: [&str; 6] = ["en", "fr", "de", "es", "it", "pl"];
const DEFAULT_LANGUAGE: &str = "en";

fn get_best_language() -> String {
    let navigator = window().expect("Missing Window").navigator();

    let browser_lang = navigator.languages();

    for lang in browser_lang {
        if let Some(lang) = lang.as_string() {
            if AVAILABLE_LANGUAGES.contains(&lang.as_str()) {
                return lang;
            }

            let lang_split = lang.split("-").collect::<Vec<&str>>();
            let base_lang = lang_split.first().unwrap();
            if AVAILABLE_LANGUAGES.contains(base_lang) {
                return base_lang.to_string();
            }
        }
    }

    DEFAULT_LANGUAGE.to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalConfig {
    pub render: RenderConfig,
    pub lang: String,
}

impl Default for GlobalConfig {
    fn default() -> Self {
        Self { render: RenderConfig::default(), lang: get_best_language() }
    }
}

impl GlobalConfig {
    const STORAGE_KEY: &'static str = "global_config";

    /// Saves the current configuration to the browser's localStorage.
    pub fn save_to_local_storage(&self) {
        if
            let Some(window) = window() &&
            let Ok(Some(storage)) = window.local_storage() &&
            let Ok(json_str) = serde_json::to_string(self)
        {
            let _ = storage.set_item(Self::STORAGE_KEY, &json_str);
        }
    }

    /// Loads the configuration from the browser's localStorage.
    /// Returns `None` if no configuration is found or if an error occurs.
    pub fn load_from_local_storage() -> Option<Self> {
        window()
            .and_then(|win| win.local_storage().ok().flatten())
            .and_then(|storage| storage.get_item(Self::STORAGE_KEY).ok().flatten())
            .and_then(|json_str| serde_json::from_str(&json_str).ok())
    }

    pub fn apply(&self) {
        initTranslations(&self.lang);

        self.render.color.apply();
    }
}

pub static GLOBAL_CONFIG: Lazy<Mutex<GlobalConfig>> = Lazy::new(|| {
    Mutex::new(GlobalConfig::default())
});

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ServerConnection {
    pub editable: bool,
    #[serde(default)]
    pub error: String,
    pub exist: bool,
    pub file: bool,
    pub demo: bool,
    pub success: bool,
}

impl ServerConnection {
    pub fn apply(&self) {
        if !self.file {
            let document = get_document().expect("Failed to get document");
            document.body().unwrap().set_class_name("no-file"); // hide upload buttons
        }

        if !self.editable && !self.demo {
            // Disable all fields and editing functionality
            let document = get_document().expect("Failed to get document");
            document.body().unwrap().set_class_name("no-edit");

            disableEdition();
        }
    }
}

pub static SERVER_CONNECTION: Lazy<Mutex<ServerConnection>> = Lazy::new(|| {
    Mutex::new(ServerConnection::default())
});
