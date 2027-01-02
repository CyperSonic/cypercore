#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ClockTemplate {
    // The aliases let files that use a removed style still load.
    #[serde(alias = "Minimal", alias = "Stacked", alias = "Binary")]
    Digital,
    Analog,
    Flip,
}

impl ClockTemplate {
    /// Every style, in the order the settings window lists them.
    pub const ALL: [Self; 3] = [Self::Digital, Self::Analog, Self::Flip];

    pub fn name(self) -> &'static str {
        match self {
            Self::Digital => "Digital",
            Self::Analog => "Analog",
            Self::Flip => "Flip",
        }
    }

    /// Does the 12-hour setting change this style?
    pub fn uses_hour12(self) -> bool {
        self != Self::Analog
    }

    /// Does this style show a date line?
    pub fn uses_date(self) -> bool {
        self == Self::Digital
    }
}

#[derive(Debug)]
pub struct ClockInstance {
    pub id: u32,
    pub template: ClockTemplate,
}

impl ClockInstance {
    pub fn new(id: u32, template: ClockTemplate) -> Self {
        Self {
            id,
            template,
        }
    }

    pub fn set_template(&mut self, template: ClockTemplate) {
        self.template = template;
    }
}

pub mod view;