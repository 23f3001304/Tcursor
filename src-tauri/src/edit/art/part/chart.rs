use crate::edit::art::usual;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Chart {
    // One number for each name.
    #[default]
    Bars,
    Columns,
    Lollipop,
    Funnel,
    // Several numbers for each name, one for every column of the table.
    Lines,
    Area,
    Race,
    Slope,
    Stacked,
    // Parts of a whole.
    Donut,
    Strip,
    Waffle,
    People,
    Gauge,
    // Two numbers for each name: across and up, and how large.
    Dots,
    Heat,
}

// A line across the chart, such as an average or a goal.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Mark {
    pub value: f32,
    pub name: String,
}

// What a chart shows. Where each mark stands is worked out from the table and never written down.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Plot {
    pub kind: Chart,
    // The table's name in `data`. Without one it takes the first.
    #[serde(skip_serializing_if = "usual")]
    pub data: String,
    // The names of the table's columns: the periods of a race or a line, or the parts of a stack.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub columns: Vec<String>,
    // The rows it is about, by their name. They wear the accent, and all others step back.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub focus: Vec<String>,
    // What stands before and after each number, and how many digits come after its point. Whole numbers have none.
    #[serde(skip_serializing_if = "usual")]
    pub before: String,
    #[serde(skip_serializing_if = "usual")]
    pub after: String,
    #[serde(skip_serializing_if = "usual")]
    pub digits: Option<u8>,
    #[serde(skip_serializing_if = "usual")]
    pub sort: bool,
    // The end of the scale. Bars always start at zero.
    #[serde(skip_serializing_if = "usual")]
    pub most: Option<f32>,
    #[serde(skip_serializing_if = "usual")]
    pub least: Option<f32>,
    pub numbers: bool,
    pub names: bool,
    #[serde(skip_serializing_if = "usual")]
    pub grid: bool,
    #[serde(skip_serializing_if = "usual")]
    pub mark: Option<Mark>,
    // How thick the bars are in their slot, how large the hole of a donut is: 0 to 1.
    #[serde(skip_serializing_if = "usual")]
    pub thick: Option<f32>,
}

impl Default for Plot {
    fn default() -> Self {
        Plot {
            kind: Chart::Bars,
            data: String::new(),
            columns: Vec::new(),
            focus: Vec::new(),
            before: String::new(),
            after: String::new(),
            digits: None,
            sort: false,
            most: None,
            least: None,
            numbers: true,
            names: true,
            grid: false,
            mark: None,
            thick: None,
        }
    }
}
