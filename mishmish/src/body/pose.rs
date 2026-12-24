//! How it holds itself at one moment. Angles are in radians, and 0 is at
//! rest. The first of two is the one on the left of the screen when it looks
//! at you.
use crate::geom::{mix, v, V2};

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Mouth {
    /// 1 is a smile, -1 the opposite.
    pub smile: f32,
    /// 0 is closed, 1 as wide as it goes.
    pub open: f32,
    pub wide: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Face {
    /// 1 is open, 0 closed, 1.15 surprised.
    pub open: [f32; 2],
    /// How the closed eye lies: 1 is a happy arch, -1 hangs down in sleep.
    pub arch: f32,
    /// How far the lower lid comes up, as it does with a laugh.
    pub squint: f32,
    /// Where the eyes look, each from -1 to 1.
    pub gaze: V2,
    /// 1 is as usual; less is a fright, more is love.
    pub pupil: f32,
    /// Up, and how much their inner ends are higher.
    pub brows: V2,
    pub mouth: Mouth,
    /// 1 is as usual.
    pub blush: f32,
    /// Above a half its eyes are spirals.
    pub dizzy: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Arm {
    /// 0 hangs down, 1.1 is out to the side, 2.4 is up.
    pub up: f32,
    /// To where it looks, as in walking.
    pub forward: f32,
    /// The elbow: the hand goes up with it.
    pub bend: f32,
    /// How much longer it is than usual, while nobody can see that: 0 is not
    /// at all, 1 twice as long.
    pub more: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Foot {
    /// To where it looks, in units.
    pub forward: f32,
    /// Above the ground. Below 0 it hangs over an edge.
    pub up: f32,
    /// How much of its sole is seen: 0 stands, 1 is stretched towards you.
    pub sole: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Pose {
    /// The whole about its middle: 0 looks at you, 1.5 to the right of the
    /// screen, 3.1 away from you.
    pub turn: f32,
    /// How much further the head is turned: right, and down.
    pub head: V2,
    /// The head to its shoulder; to the right is more.
    pub tilt: f32,
    /// How far the head is from its place on the trunk.
    pub nod: V2,
    /// The whole about its feet, as on a clock.
    pub lean: f32,
    /// How wide and how high it is.
    pub size: V2,
    /// How far the trunk is above its place.
    pub up: f32,
    /// How far the ground is below its feet when it lies on its side or on its
    /// back; 0 when it stands or flies.
    pub ground: f32,
    pub arms: [Arm; 2],
    /// How much it needs both hands: then it puts away what it has in them.
    pub busy: f32,
    pub feet: [Foot; 2],
    pub ears: [f32; 2],
    /// The hair on top, which goes after the head.
    pub curl: f32,
    pub tail: f32,
    /// How much the fur stands off; 1 is as usual.
    pub fluff: f32,
    /// Where the tips of the hairs are blown.
    pub wind: V2,
    pub face: Face,
}

impl Arm {
    pub fn to(&self, o: &Arm, t: f32) -> Arm {
        Arm { up: mix(self.up, o.up, t), forward: mix(self.forward, o.forward, t), bend: mix(self.bend, o.bend, t), more: mix(self.more, o.more, t) }
    }
}

impl Foot {
    pub fn to(&self, o: &Foot, t: f32) -> Foot {
        Foot { forward: mix(self.forward, o.forward, t), up: mix(self.up, o.up, t), sole: mix(self.sole, o.sole, t) }
    }
}

impl Face {
    pub fn to(&self, o: &Face, t: f32) -> Face {
        Pose { face: *self, ..Pose::default() }.to(&Pose { face: *o, ..Pose::default() }, t).face
    }
}

impl Default for Mouth {
    fn default() -> Self {
        Self { smile: 1.0, open: 0.0, wide: 1.0 }
    }
}

impl Default for Face {
    fn default() -> Self {
        Self { open: [1.0; 2], arch: 1.0, squint: 0.0, gaze: v(0.0, 0.0), pupil: 1.0, brows: v(0.0, 0.0), mouth: Mouth::default(), blush: 1.0, dizzy: 0.0 }
    }
}

impl Default for Pose {
    fn default() -> Self {
        Self {
            turn: 0.0,
            head: v(0.0, 0.0),
            tilt: 0.0,
            nod: v(0.0, 0.0),
            lean: 0.0,
            size: v(1.0, 1.0),
            up: 0.0,
            ground: 0.0,
            arms: [Arm::default(); 2],
            busy: 0.0,
            feet: [Foot::default(); 2],
            ears: [0.0; 2],
            curl: 0.0,
            tail: 0.0,
            fluff: 1.0,
            wind: v(0.0, 0.0),
            face: Face::default(),
        }
    }
}

const NUMBERS: usize = size_of::<Pose>() / 4;

impl Pose {
    /// All of it, one number after the other.
    fn numbers(&self) -> &[f32; NUMBERS] {
        // Every field of it, and of what is in it, is made of f32 alone and
        // laid out in order, so there is nothing between them.
        unsafe { &*(&raw const *self).cast() }
    }

    fn numbers_mut(&mut self) -> &mut [f32; NUMBERS] {
        unsafe { &mut *(&raw mut *self).cast() }
    }

    /// Part of the way to another one.
    pub fn to(&self, o: &Pose, t: f32) -> Pose {
        let mut out = *self;
        for (a, b) in out.numbers_mut().iter_mut().zip(o.numbers()) {
            *a = mix(*a, *b, t);
        }
        out
    }

    /// How much they differ where they do the most, in units or radians.
    pub fn off(&self, o: &Pose) -> f32 {
        self.numbers().iter().zip(o.numbers()).fold(0.0, |most, (a, b)| most.max((a - b).abs()))
    }

    pub fn is_sound(&self) -> bool {
        self.numbers().iter().all(|n| n.is_finite())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_one_pose_to_another() {
        let a = Pose::default();
        let b = Pose { turn: 0.4, head: v(0.2, -0.2), arms: [Arm { up: 2.0, bend: 1.0, ..Arm::default() }, Arm::default()], face: Face { open: [0.0, 0.5], ..Face::default() }, ..a };
        assert_eq!((a.to(&b, 0.0), a.to(&b, 1.0)), (a, b));
        let half = a.to(&b, 0.5);
        assert_eq!((half.arms[0].up, half.arms[0].bend, half.face.open, half.turn), (1.0, 0.5, [0.5, 0.75], 0.2));
        assert_eq!((a.off(&b), a.off(&a)), (2.0, 0.0));
    }

    #[test]
    fn every_number_of_it_is_reached() {
        let mut one = Pose::default();
        for n in one.numbers_mut() {
            *n = 7.0;
        }
        assert_eq!((one.turn, one.feet[1].sole, one.wind, one.face.open, one.face.mouth.wide, one.face.dizzy), (7.0, 7.0, v(7.0, 7.0), [7.0; 2], 7.0, 7.0));
        assert_eq!(NUMBERS, 11 + 8 + 1 + 6 + 2 + 5 + 14);
    }
}
