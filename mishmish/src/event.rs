//! What it is told from outside. Whoever starts it sends these, so where they
//! come from can be changed; as JSON, `{ "kind": "feed", "food": "milk" }`.
use crate::wish::Food;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Event {
    /// One has come. What it says stays between the person and Windows.
    Notification,
    /// A song has begun, or nothing plays anymore.
    Music {
        playing: bool,
        /// The beats of a minute, if that is known.
        #[serde(default)]
        tempo: Option<f32>,
    },
    /// One beat of the song, for those who can hear it: 0 to 1.
    Beat { strength: f32 },
    /// A game or a film has all of this screen; none when that is over.
    FullScreen {
        #[serde(default)]
        screen: Option<String>,
        #[serde(default)]
        game: bool,
    },
    Battery { percent: u32, charging: bool },
    /// It is time to pray.
    Prayer {
        #[serde(default)]
        name: String,
    },
    /// Something the person wanted to be reminded of, in their own words.
    Remind { text: String },
    /// Snow lies on the desktop: where most of it is that can be reached, in
    /// pixels, and how much there is in all, from 0 to 1. Nowhere: it is gone.
    Snow {
        #[serde(default)]
        at: Option<[i32; 2]>,
        #[serde(default)]
        much: f32,
    },
    // What the person does.
    Feed {
        #[serde(default)]
        food: Food,
    },
    Wash,
    /// Its fur is cut, back to the length that was chosen.
    Cut,
    Play,
    /// It should come to this point of the desktop, in pixels, or without one
    /// to where the pointer is.
    Call {
        #[serde(default)]
        at: Option<[i32; 2]>,
    },
    /// It should fold something out of paper.
    Papers,
    /// It should write something for you, and pin that to the screen.
    Note,
    /// The person wants a sheet to write on, and pins that up themselves.
    Write,
    /// It should go up with its balloon and jump down, to see what it takes
    /// out when it falls.
    Dive,
    /// It should look in from the side of the screen, as it does in a game.
    Peek,
    Sleep,
    Wake,
    /// It begins its life anew, on its first day. What it has learnt is gone.
    Anew,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_are_read_from_json() {
        let read = |text: &str| serde_json::from_str::<Event>(text).unwrap();
        assert_eq!((read(r#"{ "kind": "note" }"#), read(r#"{ "kind": "write" }"#), read(r#"{ "kind": "papers" }"#)), (Event::Note, Event::Write, Event::Papers));
        assert_eq!(read(r#"{ "kind": "feed", "food": "milk" }"#), Event::Feed { food: Food::Milk });
        assert_eq!(read(r#"{ "kind": "feed" }"#), Event::Feed { food: Food::Apricot });
        assert_eq!(read(r#"{ "kind": "music", "playing": true }"#), Event::Music { playing: true, tempo: None });
        assert_eq!(read(r#"{ "kind": "fullScreen", "screen": "\\\\.\\DISPLAY1", "game": true }"#), Event::FullScreen { screen: Some(r"\\.\DISPLAY1".into()), game: true });
        assert_eq!(read(r#"{ "kind": "snow", "at": [300, 1392], "much": 0.5 }"#), Event::Snow { at: Some([300, 1392]), much: 0.5 });
        assert_eq!(read(r#"{ "kind": "remind", "text": "tea" }"#), Event::Remind { text: "tea".into() });
        assert_eq!(read(r#"{ "kind": "snow" }"#), Event::Snow { at: None, much: 0.0 });
        assert_eq!(read(r#"{ "kind": "fullScreen" }"#), Event::FullScreen { screen: None, game: false });
    }
}
