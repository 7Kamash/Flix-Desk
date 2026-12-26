//! What it writes on its paper: good wishes, wise words, lines of poets and
//! proverbs, each with who said it. Only what is surely theirs is here; what
//! many ascribe to someone says so.
use std::sync::Mutex;

/// What the person chooses among.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Of the Quran.
    Verse,
    Hadith,
    /// Good wishes in everyday words.
    Prayer,
    /// Of poets and wise people.
    Wisdom,
    Proverb,
    /// What it was told to bring; nobody chooses that.
    Told,
}

/// `text` has the lines as they are on the paper: four at most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Saying {
    pub text: &'static str,
    pub who: &'static str,
    pub arabic: bool,
    pub kind: Kind,
}

const WISH: &str = "دعاء";
const FOLK: &str = "مثل شعبي";
const ARAB: &str = "مثل عربي";

const fn ar(kind: Kind, text: &'static str, who: &'static str) -> Saying {
    Saying { text, who, arabic: true, kind }
}

const fn en(kind: Kind, text: &'static str, who: &'static str) -> Saying {
    Saying { text, who, arabic: false, kind }
}

use Kind::{Hadith, Prayer, Proverb, Verse, Wisdom};

/// A new one goes to the end of its language: nothing else knows their order.
pub const ALL: &[Saying] = &[
    // Prayers of the Quran, and what gives hope there.
    ar(Verse, "﴿رَبَّنَا آتِنَا فِي\nالدُّنْيَا حَسَنَةً\nوَفِي الْآخِرَةِ حَسَنَةً\nوَقِنَا عَذَابَ النَّارِ﴾", "سورة البقرة، ٢٠١"),
    ar(Verse, "﴿رَبِّ زِدْنِي\nعِلْمًا﴾", "سورة طه، ١١٤"),
    ar(Verse, "﴿رَبِّ اشْرَحْ لِي\nصَدْرِي وَيَسِّرْ\nلِي أَمْرِي﴾", "سورة طه، ٢٥–٢٦"),
    ar(Verse, "﴿رَبَّنَا لَا تُزِغْ\nقُلُوبَنَا بَعْدَ\nإِذْ هَدَيْتَنَا﴾", "سورة آل عمران، ٨"),
    ar(Verse, "﴿رَبِّ ارْحَمْهُمَا\nكَمَا رَبَّيَانِي\nصَغِيرًا﴾", "سورة الإسراء، ٢٤"),
    ar(Verse, "﴿رَبِّ إِنِّي لِمَا\nأَنْزَلْتَ إِلَيَّ\nمِنْ خَيْرٍ فَقِيرٌ﴾", "سورة القصص، ٢٤"),
    ar(Verse, "﴿رَبَّنَا اغْفِرْ لِي\nوَلِوَالِدَيَّ وَلِلْمُؤْمِنِينَ\nيَوْمَ يَقُومُ الْحِسَابُ﴾", "سورة إبراهيم، ٤١"),
    ar(Verse, "﴿لَا إِلَٰهَ إِلَّا أَنْتَ\nسُبْحَانَكَ إِنِّي كُنْتُ\nمِنَ الظَّالِمِينَ﴾", "سورة الأنبياء، ٨٧"),
    ar(Verse, "﴿فَإِنَّ مَعَ\nالْعُسْرِ يُسْرًا﴾", "سورة الشرح، ٥"),
    // Those of the Prophet, and what he said.
    ar(Hadith, "اللهم إني أسألك\nالهدى والتقى\nوالعفاف والغنى", "النبي ﷺ، رواه مسلم"),
    ar(Hadith, "اللهم إنك عفوٌّ\nتحب العفو\nفاعفُ عني", "النبي ﷺ، رواه الترمذي"),
    ar(Hadith, "يا مقلّب القلوب\nثبّت قلبي\nعلى دينك", "النبي ﷺ، رواه الترمذي"),
    ar(Hadith, "اللهم أعنّي على\nذكرك وشكرك\nوحسن عبادتك", "النبي ﷺ، رواه أبو داود"),
    ar(Hadith, "اللهم إني أسألك\nعلمًا نافعًا\nورزقًا طيبًا\nوعملًا متقبلًا", "النبي ﷺ، رواه ابن ماجه"),
    ar(Hadith, "اللهم إني أعوذ بك\nمن الهم والحزن\nوالعجز والكسل", "النبي ﷺ، رواه البخاري"),
    ar(Hadith, "اللهم اهدني\nوسددني", "النبي ﷺ، رواه مسلم"),
    ar(Hadith, "الكلمة الطيبة\nصدقة", "النبي ﷺ، متفق عليه"),
    ar(Hadith, "تبسّمك في وجه\nأخيك لك صدقة", "النبي ﷺ، رواه الترمذي"),
    ar(Hadith, "خيركم من تعلّم\nالقرآن وعلّمه", "النبي ﷺ، رواه البخاري"),
    ar(Hadith, "أحب الأعمال\nإلى الله أدومها\nوإن قلّ", "النبي ﷺ، متفق عليه"),
    ar(Hadith, "من لا يَرحم\nلا يُرحم", "النبي ﷺ، متفق عليه"),
    // Good wishes, in everyday words.
    ar(Prayer, "الله يسعد أيامك\nويفرّح قلبك", WISH),
    ar(Prayer, "الله يوفّقك\nوييسّر أمرك", WISH),
    ar(Prayer, "الله يعطيك\nالعافية", WISH),
    ar(Prayer, "الله يفتحها\nبوجهك", WISH),
    ar(Prayer, "يا رب فرّج همّ\nكل مهموم", WISH),
    ar(Prayer, "الله يحفظك\nويحفظ أحبابك", WISH),
    ar(Prayer, "يا رب صحة\nوراحة بال", WISH),
    ar(Prayer, "الله يجبر\nبخاطرك", WISH),
    ar(Prayer, "يا رب اشفِ\nكل مريض", WISH),
    ar(Prayer, "يا رب اجعل يومنا\nأجمل من أمسنا", WISH),
    ar(Prayer, "الله يبارك\nبوقتك ورزقك", WISH),
    ar(Prayer, "الله يخلّيلك أهلك\nويخلّيك إلهم", WISH),
    // Poets and wise people.
    ar(Wisdom, "على قدر أهل العزم\nتأتي العزائم", "المتنبي"),
    ar(Wisdom, "وخير جليسٍ\nفي الزمان كتابُ", "المتنبي"),
    ar(Wisdom, "ما كل ما يتمنى المرء\nيدركه تجري الرياح\nبما لا تشتهي السفنُ", "المتنبي"),
    ar(Wisdom, "إذا غامرتَ في شرفٍ\nمرومِ فلا تقنع\nبما دون النجومِ", "المتنبي"),
    ar(Wisdom, "ومن لا يحب\nصعود الجبال يعش\nأبد الدهر بين الحفر", "أبو القاسم الشابي"),
    ar(Wisdom, "وما نيل المطالب\nبالتمني ولكن\nتؤخذ الدنيا غلابا", "أحمد شوقي"),
    ar(Wisdom, "دقات قلب المرء\nقائلةٌ له إن الحياة\nدقائقٌ وثوانِ", "أحمد شوقي"),
    ar(Wisdom, "قم للمعلم وفّه\nالتبجيلا كاد المعلم\nأن يكون رسولا", "أحمد شوقي"),
    ar(Wisdom, "كن جميلًا\nترَ الوجود جميلا", "إيليا أبو ماضي"),
    ar(Wisdom, "ستبدي لك الأيام\nما كنت جاهلًا\nويأتيك بالأخبار\nمن لم تزوّدِ", "طرفة بن العبد"),
    ar(Wisdom, "ما أضيق العيش\nلولا فسحة الأملِ", "الطغرائي"),
    ar(Wisdom, "أحسن إلى الناس\nتستعبد قلوبهمُ", "أبو الفتح البستي"),
    ar(Wisdom, "إذا كنت في كل\nالأمور معاتبًا\nصديقك لم تلقَ\nالذي لا تعاتبه", "بشار بن برد"),
    ar(Wisdom, "على هذه الأرض\nما يستحق الحياة", "محمود درويش"),
    ar(Wisdom, "ما حكّ جلدك\nمثل ظفرك\nفتولّ أنت\nجميع أمرك", "يُنسب إلى الإمام الشافعي"),
    ar(Wisdom, "قيمة كل امرئٍ\nما يحسنه", "علي بن أبي طالب"),
    ar(Wisdom, "حاسبوا أنفسكم\nقبل أن تحاسبوا", "عمر بن الخطاب"),
    // Proverbs.
    ar(Proverb, "من جدّ وجد\nومن زرع حصد", ARAB),
    ar(Proverb, "في التأني السلامة\nوفي العجلة الندامة", ARAB),
    ar(Proverb, "خير الكلام\nما قلّ ودلّ", ARAB),
    ar(Proverb, "الصديق\nوقت الضيق", ARAB),
    ar(Proverb, "درهم وقاية\nخير من قنطار علاج", ARAB),
    ar(Proverb, "رُبّ أخٍ لك\nلم تلده أمك", ARAB),
    ar(Proverb, "لا تؤجل عمل اليوم\nإلى الغد", ARAB),
    ar(Proverb, "القرش الأبيض\nينفع في اليوم الأسود", FOLK),
    ar(Proverb, "على قدّ لحافك\nمدّ رجليك", FOLK),
    ar(Proverb, "يا جبل\nما يهزّك ريح", FOLK),
    ar(Proverb, "العين بصيرة\nوالإيد قصيرة", FOLK),
    ar(Proverb, "إيد لحالها\nما بتصفّق", FOLK),
    ar(Proverb, "الحركة بركة", FOLK),
    ar(Proverb, "كل تأخيرة\nوفيها خيرة", FOLK),
    ar(Proverb, "القرد بعين\nأمه غزال", FOLK),
    ar(Proverb, "اسأل مجرّب\nولا تسأل حكيم", FOLK),
    ar(Proverb, "لاقيني\nولا تطعميني", FOLK),
    ar(Proverb, "نام بكّير\nوقوم بكّير\nوشوف الصحة\nكيف بتصير", FOLK),
    ar(Proverb, "الجار\nقبل الدار", FOLK),
    ar(Proverb, "بكرا بالمشمش!", FOLK),
    // The same kinds in English.
    en(Verse, "My Lord, increase\nme in knowledge.", "Quran 20:114 (meaning)"),
    en(Verse, "Our Lord, give us\ngood in this world\nand good in\nthe Hereafter.", "Quran 2:201 (meaning)"),
    en(Verse, "For indeed,\nwith hardship\ncomes ease.", "Quran 94:5 (meaning)"),
    en(Hadith, "A good word\nis charity.", "The Prophet, Bukhari, Muslim"),
    en(Prayer, "May your day be\nas kind as you are.", "A wish"),
    en(Prayer, "Health to your body,\npeace to your mind.", "A wish"),
    en(Prayer, "May what you hope for\nfind its way to you.", "A wish"),
    en(Wisdom, "The journey of\na thousand miles\nbegins with\na single step.", "Laozi, Tao Te Ching"),
    en(Wisdom, "Hope is the thing\nwith feathers.", "Emily Dickinson"),
    en(Wisdom, "I took the one\nless traveled by,\nand that has made\nall the difference.", "Robert Frost"),
    en(Wisdom, "To thine own\nself be true.", "Shakespeare, Hamlet"),
    en(Wisdom, "A thing of beauty\nis a joy for ever.", "John Keats"),
    en(Wisdom, "If I have seen\nfurther, it is by\nstanding on the\nshoulders of giants.", "Isaac Newton"),
    en(Wisdom, "Nothing great\nwas ever achieved\nwithout enthusiasm.", "Ralph Waldo Emerson"),
    en(Wisdom, "Chance favours only\nthe prepared mind.", "Louis Pasteur"),
    en(Wisdom, "The only thing\nwe have to fear\nis fear itself.", "Franklin D. Roosevelt"),
    en(Proverb, "Slow but steady\nwins the race.", "Aesop's fables"),
    en(Proverb, "Actions speak louder\nthan words.", "Proverb"),
    en(Proverb, "A stitch in time\nsaves nine.", "Proverb"),
    en(Proverb, "Many hands\nmake light work.", "Proverb"),
    en(Proverb, "Where there is\na will, there is\na way.", "Proverb"),
    en(Proverb, "Rome was not built\nin a day.", "Proverb"),
    en(Proverb, "Every cloud\nhas a silver lining.", "Proverb"),
    en(Proverb, "A friend in need\nis a friend indeed.", "Proverb"),
    en(Proverb, "Better late\nthan never.", "Proverb"),
    en(Proverb, "Well begun\nis half done.", "Proverb"),
];

/// What it was told to write, after all of those. The same words are there only
/// once, so that a reminder that comes every day doesn't fill the memory.
static TOLD: Mutex<Vec<Saying>> = Mutex::new(Vec::new());
const MOST: usize = 1000;

/// The one with this number, if there is one.
pub fn get(n: u16) -> Saying {
    let n = n as usize;
    let told = || TOLD.lock().unwrap_or_else(|e| e.into_inner()).get(n - ALL.len()).copied();
    if n < ALL.len() { ALL[n] } else { told().unwrap_or(ALL[ALL.len() - 1]) }
}

pub fn is_told(n: u16) -> bool {
    n as usize >= ALL.len()
}

/// The number of a sheet with these words; none if there are no words.
pub fn tell(text: &str) -> Option<u16> {
    let text = on_lines(text);
    let first = text.chars().find(|c| c.is_alphanumeric())?;
    let arabic = matches!(text.chars().find(|c| c.is_alphabetic()).unwrap_or(first), '\u{600}'..='\u{6FF}' | '\u{750}'..='\u{77F}' | '\u{FB50}'..='\u{FEFC}');
    let mut all = TOLD.lock().unwrap_or_else(|e| e.into_inner());
    let n = all.iter().position(|s| s.text == text).or_else(|| {
        (all.len() < MOST).then(|| all.push(Saying { text: text.leak(), who: if arabic { "تذكير" } else { "Reminder" }, arabic, kind: Kind::Told }))?;
        Some(all.len() - 1)
    })?;
    Some((ALL.len() + n) as u16)
}

/// On four lines at most, as short as they can be; what is too much ends in
/// three dots.
fn on_lines(text: &str) -> String {
    let lay = |most: usize| {
        let mut lines: Vec<String> = Vec::new();
        for word in text.split_whitespace() {
            // One without an end is cut.
            for part in word.chars().collect::<Vec<_>>().chunks(most).map(String::from_iter) {
                match lines.last_mut() {
                    Some(line) if letters(line) + 1 + letters(&part) <= most => *line = format!("{line} {part}"),
                    _ => lines.push(part),
                }
            }
        }
        lines
    };
    let mut lines = [14, 18, 22, 26, 30].into_iter().map(lay).find(|l| l.len() <= 4).unwrap_or_else(|| lay(30));
    if lines.len() > 4 {
        lines.truncate(4);
        lines[3] = lines[3].chars().take(28).collect::<String>().trim_end().to_owned() + "…";
    }
    lines.join("\n")
}

/// How wide a line is about, before anybody has written it: its letters
/// without the marks above and below them.
pub fn letters(line: &str) -> usize {
    line.chars().filter(|c| !('\u{64B}'..='\u{65F}').contains(c) && *c != '\u{670}').count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_it_is_told_is_laid_out_on_the_paper() {
        let (tea, again) = (tell("اشرب  الدواء\n").unwrap(), tell("اشرب الدواء").unwrap());
        assert!(tea == again && is_told(tea) && !is_told(0));
        assert_eq!((get(tea).text, get(tea).who, get(tea).arabic), ("اشرب الدواء", "تذكير", true));
        let call = get(tell("5 pm: call the bank about the new card").unwrap());
        assert_eq!((call.text, call.arabic), ("5 pm: call the\nbank about the\nnew card", false));
        for long in ["word ".repeat(80), "x".repeat(300), "كلمة ".repeat(80)] {
            let text = get(tell(&long).unwrap()).text;
            assert!(text.lines().count() == 4 && text.ends_with('…') && text.lines().all(|l| letters(l) <= 30), "{text}");
        }
        assert_eq!((tell("  \n"), tell("…")), (None, None));
    }

    #[test]
    fn each_fits_on_the_paper_and_says_who_said_it() {
        for (n, one) in ALL.iter().enumerate() {
            assert!((1..=4).contains(&one.text.lines().count()), "{one:?}");
            assert!(one.text.lines().all(|l| l == l.trim() && (3..=30).contains(&letters(l))), "{one:?}");
            assert!((3..=30).contains(&letters(one.who)), "{one:?}");
            assert!(!ALL[..n].iter().any(|o| o.text == one.text), "twice: {one:?}");
        }
        // Whatever is chosen, there is some of it in each language.
        for arabic in [true, false] {
            for kind in [Verse, Hadith, Prayer, Wisdom, Proverb] {
                assert!(ALL.iter().any(|s| s.arabic == arabic && s.kind == kind), "{kind:?}");
            }
        }
    }
}
