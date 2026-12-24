//! What it looks like, as the person chose it. Whatever a file leaves out has
//! a value here. Colors are `#RRGGBB`; an empty one follows from the fur.
use crate::clothes::Clothes;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Fur {
    pub color: String,
    /// The second color: the belly, the inside of the ears, the tip of the tail.
    pub second: String,
    /// Whether the belly has it.
    pub belly: bool,
    /// 0 is like velvet, 100 as long as it gets.
    pub length: u32,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum HairStyle {
    /// One small curl on the forehead.
    #[default]
    Curl,
    /// One that stands on top.
    Wave,
    /// Straight, over the forehead.
    Fringe,
    /// A few hairs that stand up.
    Tuft,
    /// A stem with one leaf, as an apricot has it. `color` is the leaf's.
    Leaf,
    None,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Hair {
    pub style: HairStyle,
    pub color: String,
    /// In percent.
    pub size: u32,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum EyeShape {
    /// Dark and round, with a light in it.
    #[default]
    Bead,
    /// Dark, and higher than wide.
    Oval,
    /// With a white and a colored ring, which shows best where it looks.
    Bright,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Eyes {
    pub shape: EyeShape,
    pub color: String,
    /// In percent.
    pub size: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Nose {
    pub on: bool,
    pub color: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Cheeks {
    pub on: bool,
    pub color: String,
    /// In percent.
    pub strength: u32,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum EarShape {
    /// They are somewhere below the fur.
    #[default]
    None,
    Round,
    /// Pointed, as a cat has them.
    Pointed,
    /// Long and upright, as a rabbit has them.
    Long,
    /// Long, hanging down at the sides.
    Floppy,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Ears {
    pub shape: EarShape,
    /// In percent.
    pub size: u32,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Tail {
    #[default]
    None,
    /// Small and round.
    Puff,
    /// Nearly as large as itself.
    Bushy,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Look {
    pub fur: Fur,
    /// The color of the face; and of the hands and the feet, unless they have
    /// their own.
    pub skin: String,
    pub hands: String,
    pub feet: String,
    pub hair: Hair,
    pub eyes: Eyes,
    pub nose: Nose,
    pub cheeks: Cheeks,
    pub ears: Ears,
    pub tail: Tail,
    pub clothes: Clothes,
    /// What its days have done to it. Nobody chooses that, and no file has it.
    #[serde(skip)]
    pub lived: Lived,
}

/// Each in so many steps, for with every one of them its fur grows anew.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lived {
    /// How much longer its fur is than it should be.
    pub hair: u8,
    pub dirt: u8,
    /// How old it is: its fur gets lighter.
    pub old: u8,
}

impl Lived {
    pub const STEPS: f32 = 12.0;

    /// Each from 0 to 1.
    pub fn of(hair: f32, dirt: f32, old: f32) -> Lived {
        let step = |much: f32| (much.clamp(0.0, 1.0) * Lived::STEPS).round() as u8;
        Lived { hair: step(hair), dirt: step(dirt), old: step(old) }
    }

    /// The same, as numbers from 0 to 1.
    pub fn much(self) -> (f32, f32, f32) {
        let much = |step: u8| (step as f32 / Lived::STEPS).min(1.0);
        (much(self.hair), much(self.dirt), much(self.old))
    }
}

impl Default for Fur {
    fn default() -> Self {
        Self { color: "#EDAA7C".into(), second: "#FFF8EE".into(), belly: true, length: 50 }
    }
}

impl Default for Hair {
    fn default() -> Self {
        Self { style: HairStyle::default(), color: String::new(), size: 100 }
    }
}

impl Default for Eyes {
    fn default() -> Self {
        Self { shape: EyeShape::Bead, color: "#6B4030".into(), size: 100 }
    }
}

impl Default for Nose {
    fn default() -> Self {
        Self { on: true, color: "#C67F62".into() }
    }
}

impl Default for Cheeks {
    fn default() -> Self {
        Self { on: true, color: "#F58F7C".into(), strength: 60 }
    }
}

impl Default for Ears {
    fn default() -> Self {
        Self { shape: EarShape::None, size: 100 }
    }
}

impl Default for Look {
    fn default() -> Self {
        Self {
            fur: Fur::default(),
            skin: "#F4CFA8".into(),
            hands: String::new(),
            feet: String::new(),
            hair: Hair::default(),
            eyes: Eyes::default(),
            nose: Nose::default(),
            cheeks: Cheeks::default(),
            ears: Ears::default(),
            tail: Tail::None,
            clothes: Clothes::default(),
            lived: Lived::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clothes::Outfit;

    #[test]
    fn what_is_left_out_has_a_value() {
        assert_eq!(serde_json::from_str::<Look>("{}").unwrap(), Look::default());
        let some: Look = serde_json::from_str(r##"{ "fur": { "length": 90 }, "eyes": { "shape": "bright" } }"##).unwrap();
        assert_eq!((some.fur.length, some.eyes.shape), (90, EyeShape::Bright));
        assert_eq!((some.fur.color, some.ears), (Fur::default().color, Ears::default()));
    }

    #[test]
    fn a_look_comes_back_from_a_file_as_it_was() {
        let clothes = Outfit::Casual.clothes();
        let look = Look { tail: Tail::Bushy, hair: Hair { style: HairStyle::Leaf, color: "#00FF00".into(), size: 80 }, clothes, ..Look::default() };
        assert_eq!(serde_json::from_str::<Look>(&serde_json::to_string(&look).unwrap()).unwrap(), look);
    }
}
