//! What it keeps in its folder: how it is, how old it is, what it has learnt.
use crate::mind::State;
use crate::settings::read_over;
use std::path::Path;

const FILE: &str = "state.json";

/// A file that is missing or broken is no reason not to come.
pub fn read(folder: &Path) -> State {
    std::fs::read_to_string(folder.join(FILE)).map_or_else(|_| State::default(), |text| read_over(&State::default(), &text))
}

/// First beside it: if the light goes out meanwhile, the old one is still there.
pub fn write(folder: &Path, state: &State) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)?;
    let new = folder.join("state.json.new");
    std::fs::write(&new, serde_json::to_string_pretty(state)?)?;
    std::fs::rename(new, folder.join(FILE))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wish::Food;

    #[test]
    fn it_remembers_and_a_broken_file_does_no_harm() {
        let folder = std::env::temp_dir().join(format!("mishmish-test-{}", std::process::id()));
        assert_eq!(read(&folder), State::default());
        let mut state = State { born: 20_000, care: 31, ..State::default() };
        state.eat(Food::Cookie);
        write(&folder, &state).unwrap();
        write(&folder, &state).unwrap();
        assert_eq!(read(&folder), state);
        std::fs::write(folder.join(FILE), r#"{ "born": 20000, "care": "much", "needs": { "food": 0.25 } }"#).unwrap();
        let read = read(&folder);
        assert_eq!((read.born, read.care, read.needs.food), (20_000, 0, 0.25));
        std::fs::remove_dir_all(folder).unwrap();
    }
}
