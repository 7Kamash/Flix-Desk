//! What the mind wants, and what the body tells it. The mind never says how
//! something looks, and the body never decides anything.
use crate::world::Place;
use serde::{Deserialize, Serialize};

/// `Some` of these ends what it is doing just now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wish {
    /// Stays where it is, for so many seconds.
    Stand { secs: f32 },
    Sit { secs: f32 },
    /// To a place on a floor or on the edge of a window, in pixels of the
    /// desktop. The body finds the way: it walks, leaps and climbs.
    Go { place: Place, x: f32, fast: bool },
    Show(Show),
    /// Up to the end of the screen with its balloon, and down again with
    /// whatever it takes out on the way.
    Dive,
    /// Until the next wish, `tempo` being the beats of a minute.
    Dance { tempo: f32 },
    /// Until the next wish.
    Sleep,
    /// Out of sight, below the screen.
    Leave,
    /// Back up from there, onto the floor.
    Come { screen: usize, x: f32 },
    /// Up with its balloon and into its bed, of which this is the middle of the
    /// lower edge. From another screen it goes there out of sight.
    Bed { x: f32, y: f32 },
    /// Out of there again: it drops down below it.
    Out { x: f32, y: f32 },
    /// Only its head comes out at that side, looks at you, and is gone again.
    Peek { screen: usize, side: f32 },
}

/// Something it does on the spot.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum Show {
    Wave,
    /// Around itself.
    Look,
    Stretch,
    Yawn,
    Scratch,
    /// For joy.
    Hop,
    Laugh,
    /// As a wet dog does.
    Shake,
    Think,
    Sulk,
    Love,
    /// On the glass of the screen.
    Knock,
    Eat(Food),
    Wash,
    /// Plays with a ball.
    Ball,
    /// Looks for paper.
    Rummage(Bin),
    /// Folds something out of a sheet of it, and plays with that.
    Fold(Paper),
    // What it learns as it grows.
    Bow,
    Clap,
    Spin,
    Flip,
    Kiss,
    /// Something bold, and how that ends.
    Stunt(Stunt, Lands),
    /// A foot slides away below it on its way; whether it falls.
    Slip(bool),
    // Small things it shows off with.
    /// Jumps for joy, this way and that.
    Joy,
    /// Around on one foot, until everything turns.
    Whirl,
    PushUps,
    Moonwalk,
    /// So hard that it is thrown back.
    Sneeze,
    /// On one leg.
    Balance,
    /// Throws three apricots around.
    Juggle,
    // What it does with its fur.
    /// Combs it and cuts it.
    Trim,
    /// Blows the hair out of its eyes.
    Blow,
    /// Washes its face as a cat does.
    Groom,
    /// Beats the dust out.
    Dust,
    // And just so.
    /// Hides behind its hands.
    Peekaboo,
    /// On its belly.
    Drum,
    /// One comes and sits on its nose.
    Butterfly,
    /// Of soap.
    Bubbles,
    /// Its back hurts: it is old.
    Ache,
    // When snow lies.
    /// Makes balls of it and throws them.
    Snow,
    Shiver,
    /// Lights some wood and warms its hands.
    Fire,
    /// Writes one of the sayings on a yellow sheet, holds it up, and pins it
    /// to the glass.
    Note(u16),
}

/// What it tries with its whole body.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum Stunt {
    /// A somersault in the air, forwards or backwards.
    Front,
    Back,
    /// A wheel along the ledge, over its hands.
    Wheel,
    /// Head over heels on the ground.
    Roll,
}

impl Stunt {
    pub const ALL: [Stunt; 4] = [Stunt::Front, Stunt::Back, Stunt::Wheel, Stunt::Roll];

    /// How much of its ledge it takes, to one side of where it is, and how much
    /// room above that, both in units.
    pub fn room(self) -> (f32, f32) {
        match self {
            Stunt::Front | Stunt::Back => (130.0, 175.0),
            Stunt::Wheel | Stunt::Roll => (260.0, 110.0),
        }
    }
}

/// What it comes down on.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum Lands {
    Feet,
    /// Its behind.
    Seat,
    Belly,
    /// Its legs are in the air, for a moment.
    Head,
}

impl Lands {
    pub const ALL: [Lands; 4] = [Lands::Feet, Lands::Seat, Lands::Belly, Lands::Head];
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum Bin {
    /// In the one on the desktop, which it stands beside. Only for show: what
    /// is really in there it neither sees nor touches.
    There,
    /// In the folder on the desktop with this number, and that too only for
    /// show.
    Folder(u8),
    /// In a small basket of its own.
    Own,
}

impl Bin {
    /// How high above the floor one can be for it to leap up there, in units.
    /// To a higher one it takes a balloon.
    pub const LEAPS: f32 = 130.0;
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum Paper {
    Plane,
    Flower,
    Boat,
    Hat,
    Bird,
    Heart,
}

impl Paper {
    pub const ALL: [Paper; 6] = [Paper::Plane, Paper::Flower, Paper::Boat, Paper::Hat, Paper::Bird, Paper::Heart];
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum Food {
    #[default]
    Apricot,
    Cookie,
    Milk,
    Candy,
}

/// What happens to its body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Felt {
    /// The pointer goes over its fur, for so long by now.
    Stroked { secs: f32 },
    /// One click.
    Poked,
    Lifted,
    /// Let go while the hand was moving.
    Thrown,
    Landed { hard: bool },
    /// What it stood on is gone.
    Fell,
    /// What it sits on is shaken, and it can hardly hold on.
    Shaken,
    /// The wish has come true.
    Done,
    /// There is no way to do that, or something came between.
    Failed,
}
