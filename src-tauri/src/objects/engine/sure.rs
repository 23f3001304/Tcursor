use crate::objects::eyes::{Eyes, Told};

type Begin = Box<dyn Fn(bool) -> Result<Box<dyn Eyes>, String>>;

// The same model on the graphics card, or on the processor when the card cannot do it.
pub struct Sure {
    // Loads the model, on the card or not.
    begin: Begin,
    eyes: Result<Box<dyn Eyes>, String>,
    on_card: bool,
}

impl Sure {
    pub fn begin(on_card: bool, begin: Begin) -> Result<Sure, String> {
        let mut own = Sure {
            eyes: begin(on_card),
            begin,
            on_card,
        };
        if own.eyes.is_err() && on_card {
            own.leave_card();
        }
        match own.eyes {
            Err(why) => Err(why),
            Ok(_) => Ok(own),
        }
    }

    fn leave_card(&mut self) {
        // The one on the card is freed before the other one is loaded.
        self.eyes = Err(String::new());
        self.eyes = (self.begin)(false);
        self.on_card = false;
    }

    fn once(&mut self, rgb: &[u8], first: bool) -> Result<Told, String> {
        self.eyes
            .as_mut()
            .map_err(|why| why.clone())?
            .look(rgb, first)
    }
}

impl Eyes for Sure {
    fn look(&mut self, rgb: &[u8], first: bool) -> Result<Told, String> {
        let told = self.once(rgb, first);
        // Later pictures build on what the one before left behind, so only a first one can begin again.
        if told.is_ok() || !first || !self.on_card {
            return told;
        }
        self.leave_card();
        self.once(rgb, first)
    }
}

#[cfg(test)]
#[path = "sure_tests.rs"]
mod tests;
