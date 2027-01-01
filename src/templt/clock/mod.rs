#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ClockTemplate {
    Digital,
    Analog,
    Flip,
    Minimal,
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