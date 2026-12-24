//! What it wears: every piece alone and in its own colors, or a whole outfit
//! at once. A file may leave out any of it. All there is has its name here, in
//! Arabic and in English, so that a page can show whatever comes.
use crate::geom::Dice;
use serde::{Deserialize, Serialize};

/// One piece of clothes. An empty color is the usual one of its kind.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default, bound(deserialize = "K: Deserialize<'de> + Default"))]
pub struct Wear<K> {
    pub kind: K,
    pub color: String,
    /// Of its stripes, hems, buttons, or whatever else is on it.
    pub second: String,
}

pub trait Kind: Copy + Default + PartialEq + Serialize + 'static {
    /// All there are, but for none.
    const ALL: &'static [Self];
    /// Its colors when none are chosen.
    fn usual(self) -> (&'static str, &'static str);
    /// In Arabic and in English. None has no name of its own.
    fn names(self) -> [&'static str; 2];
}

impl<K: Kind> Wear<K> {
    pub fn of(kind: K) -> Wear<K> {
        Wear { kind, ..Wear::default() }
    }

    pub fn in_colors(kind: K, color: &str, second: &str) -> Wear<K> {
        Wear { kind, color: color.into(), second: second.into() }
    }

    pub fn is_on(&self) -> bool {
        self.kind != K::default()
    }
}

/// The kinds of a piece, each with its usual colors and its names.
macro_rules! kinds {
    ($name:ident { $($(#[$about:meta])* $kind:ident $color:literal $second:literal $arabic:literal $english:literal,)+ }) => {
        #[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        #[serde(rename_all = "camelCase")]
        pub enum $name {
            #[default]
            None,
            $($(#[$about])* $kind,)+
        }

        impl Kind for $name {
            const ALL: &'static [$name] = &[$($name::$kind),+];

            fn usual(self) -> (&'static str, &'static str) {
                match self {
                    $name::None => ("", ""),
                    $($name::$kind => ($color, $second),)+
                }
            }

            fn names(self) -> [&'static str; 2] {
                match self {
                    $name::None => ["", ""],
                    $($name::$kind => [$arabic, $english],)+
                }
            }
        }
    };
}

kinds!(HatKind {
    /// Knitted, with a bobble on top in the second color.
    Beanie "#5B8DB8" "#FFF6E6" "صوفية" "Beanie",
    Cap "#D9534F" "#FFF6E6" "كاب" "Cap",
    BackCap "#2F6FB0" "#FFFFFF" "كاب بالمقلوب" "Cap, backwards",
    /// Only what keeps the sun from its eyes.
    Visor "#F4F5F8" "#3FA7A0" "واقية شمس" "Sun visor",
    Bucket "#7C8F5A" "#F4F1EA" "باكيت" "Bucket hat",
    /// Its color is the straw's, the second the ribbon's.
    Straw "#EBC97F" "#D9534F" "قش" "Straw hat",
    Sombrero "#E3B04B" "#C8443C" "سمبريرو" "Sombrero",
    Cowboy "#A9713F" "#4A2E20" "كاوبوي" "Cowboy hat",
    Explorer "#D9C79E" "#7B5F3A" "مستكشف" "Explorer's hat",
    /// High and round, for a feast.
    TopHat "#30323C" "#B23A48" "رسمية عالية" "Top hat",
    Fedora "#8A7462" "#3A302B" "فيدورا" "Fedora",
    Beret "#B3303A" "#7E1F28" "بيريه" "Beret",
    Graduation "#23262F" "#F0B93A" "تخرّج" "Graduation cap",
    /// The second color is the one of the pattern; its cords are black.
    Shemagh "#FFFFFF" "#C8323A" "شماغ وعقال" "Shemagh",
    /// Without a pattern; the second color is the one of its cords.
    Ghutra "#FFFFFF" "#1E1A1C" "غترة وعقال" "Ghutra",
    Fez "#A8262C" "#1E1A1C" "طربوش" "Fez",
    Kufi "#F7F3EA" "#C2A45E" "طاقية مطرّزة" "Kufi",
    Turban "#F4E9D2" "#C8443C" "عمامة" "Turban",
    Chef "#FFFFFF" "#D5DBE6" "طبّاخ" "Chef's hat",
    HardHat "#F5B82E" "#FFFFFF" "خوذة بناء" "Hard hat",
    Helmet "#4F8FC0" "#FFFFFF" "خوذة دراجة" "Bike helmet",
    /// A ball of glass around all of its head.
    Space "#F4F6FA" "#7FC4EE" "خوذة فضاء" "Space helmet",
    Captain "#FFFFFF" "#1F2A44" "قبطان" "Captain's cap",
    Pirate "#26242C" "#F4F1EA" "قرصان" "Pirate hat",
    /// The second color is the one of its horns.
    Viking "#9AA3B0" "#F3E6CC" "فايكنغ" "Viking helmet",
    Wizard "#4B3F92" "#FFD35C" "ساحر" "Wizard's hat",
    Santa "#CF2F36" "#FFFFFF" "بابا نويل" "Santa hat",
    Nightcap "#5C74B8" "#F7E9A8" "طاقية نوم" "Nightcap",
    /// Pointed, for a birthday.
    Party "#EE6A9B" "#FFF6E6" "عيد ميلاد" "Party hat",
    Propeller "#E5574F" "#4F8FC0" "بمروحة" "Propeller cap",
    Crown "#F0B93A" "#E0405A" "تاج" "Crown",
    Halo "#FFD35C" "#FFF6CF" "هالة" "Halo",
    Headphones "#2F3440" "#E5574F" "سماعات" "Headphones",
    Earmuffs "#D9534F" "#FFF6E6" "مدفئة للأذنين" "Earmuffs",
    Headband "#E5574F" "#FFFFFF" "عصابة رياضية" "Headband",
    /// Flowers in both colors.
    Flowers "#F28AA8" "#FFF3E0" "إكليل ورد" "Flower wreath",
    Bow "#EE6A9B" "#FFF3E0" "فيونكة" "Hair bow",
    Bunny "#FFFFFF" "#F7B6C6" "أذنا أرنب" "Bunny ears",
    CatEars "#3A3540" "#F7B6C6" "أذنا قطة" "Cat ears",
    Antlers "#8A5F3C" "#D9333F" "قرنا غزال" "Antlers",
});

// The second color is the one of the glass; without one that is clear.
kinds!(GlassesKind {
    Round "#4A3A34" "" "مستديرة" "Round",
    Square "#4A3A34" "" "مربعة" "Square",
    /// Small ones for reading, low on its nose.
    Half "#8A5A3C" "" "للقراءة" "Reading",
    Cat "#8E2F4A" "" "عين القطة" "Cat eye",
    /// Large and dark.
    Sun "#2E262C" "#33273C" "شمسية" "Sunglasses",
    /// As pilots have them.
    Aviator "#C9A24A" "#4A5A4A" "طيّار" "Aviator",
    Heart "#EE5A86" "#F59AB5" "قلوب" "Hearts",
    Star "#F0B93A" "#FFE08A" "نجوم" "Stars",
    Flower "#F28AA8" "#F5B83D" "ورود" "Flowers",
    /// Only one, with a chain.
    Monocle "#C9A24A" "" "عدسة واحدة" "Monocle",
    /// As in an old game.
    Pixel "#16161C" "#16161C" "بكسل" "Pixels",
    /// The second color is the one of the left glass; the other one is blue.
    ThreeD "#F4F5F8" "#E5484D" "ثلاثية الأبعاد" "3D glasses",
    Ski "#E8ECF4" "#E0763A" "تزلّج" "Ski goggles",
    Swim "#2F6FB0" "#7FC4EE" "سباحة" "Swim goggles",
    /// The second color is the one of its light.
    Visor "#2B2F3A" "#36D6E7" "قناع مستقبلي" "Cyber visor",
    /// A mask with holes for its eyes.
    Mask "#23262F" "#F0B93A" "قناع بطل" "Hero mask",
    EyePatch "#26242C" "#F4F1EA" "عصبة قرصان" "Eye patch",
});

kinds!(TieKind {
    Tie "#B23A48" "#E9C46A" "كرافة مخططة" "Striped tie",
    Dotted "#2F4A7C" "#F4F5F8" "كرافة منقّطة" "Dotted tie",
    Slim "#23262F" "#C9A24A" "كرافة رفيعة" "Slim tie",
    /// A small stiff bow.
    BowTie "#30323C" "#6A6E7E" "ببيون" "Bow tie",
    /// The second color is the one of its ribbon.
    Medal "#F0B93A" "#2F6FB0" "ميدالية" "Medal",
    Chain "#F0B93A" "#F0B93A" "سلسال ذهبي" "Gold chain",
    Pearls "#FBF6EE" "#F0B93A" "عقد لؤلؤ" "Pearls",
    Locket "#E3425C" "#F0B93A" "قلادة قلب" "Heart locket",
    /// Its band is in the second color.
    Bell "#F0B93A" "#C8323A" "جرس" "Bell",
    Badge "#F4F5F8" "#3F8FD0" "بطاقة موظف" "Name badge",
});

kinds!(ScarfKind {
    /// With stripes, and an end that hangs down.
    Knitted "#D9534F" "#FFF3E0" "صوفي طويل" "Knitted",
    /// All around, without an end.
    Snood "#6F7FA8" "#F4F1EA" "صوفي دائري" "Snood",
    /// A large soft bow with dots.
    Bow "#D9534F" "#FFF3E0" "ربطة كبيرة" "Large bow",
    Bandana "#C8323A" "#FFFFFF" "منديل" "Bandana",
    Keffiyeh "#FFFFFF" "#23222A" "كوفية" "Keffiyeh",
    /// Flowers from an island.
    Lei "#F28AA8" "#FFD35C" "قلادة ورد" "Flower garland",
});

kinds!(ShirtKind {
    /// Short sleeves and a heart.
    Plain "#6FA8A0" "#FFF3E0" "بقلب" "T-shirt, heart",
    Star "#2F4A7C" "#FFD35C" "بنجمة" "T-shirt, star",
    Smile "#F4F5F8" "#FFD35C" "بوجه ضاحك" "T-shirt, smile",
    Apricot "#FFF3E0" "#6FA8A0" "بمشمشة" "T-shirt, apricot",
    Rainbow "#8CC6E8" "#FFFFFF" "بقوس قزح" "T-shirt, rainbow",
    Striped "#6FA8A0" "#FFF3E0" "مخططة" "T-shirt, striped",
    Dots "#EE6A9B" "#FFFFFF" "منقّطة" "T-shirt, dots",
    Camo "#7C8A5C" "#4F5A3C" "مموّهة" "T-shirt, camouflage",
    /// With sleeves in the second color.
    Raglan "#F4F1EA" "#D9534F" "بأكمام ملوّنة" "Baseball shirt",
    Polo "#3F8F7B" "#FFFFFF" "بولو" "Polo shirt",
    /// For the summer, without sleeves.
    Tank "#F6C453" "#FFF8E7" "بلا أكمام" "Tank top",
    Hawaii "#3FA7A0" "#FFE3A8" "هاواي بورود" "Hawaiian shirt",
    Football "#C8323A" "#FFFFFF" "كرة قدم" "Football shirt",
    Basketball "#E0763A" "#23262F" "كرة سلة" "Basketball shirt",
    Hero "#2F62B0" "#FFD35C" "بطل خارق" "Hero",
    Sailor "#F7F9FC" "#2F4A7C" "بحّار" "Sailor shirt",
    /// With a collar and buttons.
    Formal "#F4F5F8" "#C9D2E0" "قميص رسمي" "Formal shirt",
    Checked "#C8443C" "#2B2B38" "قميص كاروهات" "Checked shirt",
    /// For the winter: knitted, up to the chin.
    Sweater "#C8553D" "#FFF3E0" "كنزة صوف" "Sweater",
    Cable "#EFE3CC" "#B98F5E" "كنزة ضفائر" "Cable-knit sweater",
    Snow "#2F5F8F" "#FFFFFF" "كنزة الثلج" "Snowflake sweater",
    Turtleneck "#3A3F4E" "#3A3F4E" "ياقة عالية" "Turtleneck",
    /// With a hood and a pocket.
    Hoodie "#8E9AAF" "#F4F1EA" "هودي" "Hoodie",
    Pajama "#7F9BD6" "#FFF6CF" "بيجاما" "Pajama top",
    /// Down to its knees.
    Dress "#EE86A8" "#FFF3E0" "فستان" "Dress",
    /// Down to its feet.
    Thobe "#FBFBF8" "#D9D6CC" "ثوب" "Thobe",
});

kinds!(JacketKind {
    /// The second color is the one of the cloth in its pocket.
    Suit "#34405C" "#F4F5F8" "بدلة رسمية" "Suit",
    /// The second color is the one of its silk collar.
    Tuxedo "#23252E" "#4B4F61" "سموكن" "Tuxedo",
    /// It has no sleeves.
    Vest "#5A4038" "#C9A24A" "صديري" "Waistcoat",
    Denim "#5B7FA6" "#E3A857" "جينز" "Denim",
    Leather "#5A4038" "#3A2A26" "جلد" "Leather",
    Bomber "#5E6B4A" "#2E352A" "بومبر" "Bomber",
    /// With sleeves in the second color.
    Varsity "#2F4A7C" "#F4E9D2" "جامعي" "Varsity",
    Track "#2B6CB0" "#FFFFFF" "رياضي" "Track jacket",
    Cardigan "#B98F5E" "#FFF3E0" "كارديغان" "Cardigan",
    /// Thick and warm.
    Puffer "#3F8F7B" "#F2C14E" "شتوي منفوخ" "Puffer",
    /// Long, with two rows of buttons.
    Coat "#B58A5A" "#3B2A25" "معطف طويل" "Long coat",
    /// For the rain, with a hood.
    Raincoat "#F5C33B" "#E08E2B" "معطف مطر" "Raincoat",
    /// Open and long, with a golden edge.
    Bisht "#2B2320" "#E0B64F" "بشت" "Bisht",
    Robe "#8FB8DE" "#FFFFFF" "روب" "Bathrobe",
    /// Its second color is the one of what it listens with.
    Doctor "#FFFFFF" "#3FA7A0" "معطف طبيب" "Doctor's coat",
    /// Only in front of it.
    Apron "#D9534F" "#FFF3E0" "مريول" "Apron",
    /// It shines in the dark; without sleeves.
    Safety "#D7F03A" "#E6E9EF" "سترة عاكسة" "Safety vest",
    Life "#F0762E" "#23262F" "سترة نجاة" "Life vest",
    Space "#F4F6FA" "#3F8FD0" "بدلة فضاء" "Space suit",
});

kinds!(TrousersKind {
    /// The second color is the one of the belt.
    Formal "#34405C" "#2B2422" "رسمي" "Formal",
    Jeans "#4A6C94" "#E3A857" "جينز" "Jeans",
    Ripped "#6F93BC" "#F4F5F8" "جينز ممزّق" "Ripped jeans",
    /// With pockets at the sides.
    Cargo "#8C7B58" "#4F4632" "كارغو" "Cargo",
    Checked "#6A5A4C" "#E3D6BC" "كاروهات" "Checked",
    Camo "#7C8A5C" "#4F5A3C" "مموّه" "Camouflage",
    /// With stripes at the sides.
    Sport "#3C4454" "#FFFFFF" "رياضي" "Sport",
    Pajama "#7F9BD6" "#FFF6CF" "بيجاما" "Pajamas",
    /// They go up over the shirt.
    Overalls "#4A6C94" "#E3A857" "أفرول" "Overalls",
    Shorts "#C9A777" "#FFF3E0" "شورت" "Shorts",
    DenimShorts "#5B86B5" "#E8EEF5" "شورت جينز" "Denim shorts",
    SportShorts "#FFFFFF" "#C8323A" "شورت رياضي" "Sport shorts",
    Swim "#F0762E" "#FFE3A8" "شورت سباحة" "Swim shorts",
    Skirt "#8C6FD6" "#FFF3E0" "تنورة" "Skirt",
    PlaidSkirt "#A83A44" "#23262F" "تنورة كاروهات" "Plaid skirt",
    /// Many thin layers.
    Tutu "#F7B6C6" "#FFFFFF" "تنورة باليه" "Tutu",
});

// They are seen above low shoes, and all of them without any.
kinds!(SocksKind {
    Plain "#F4F5F8" "#C9D2E0" "سادة" "Plain",
    Striped "#D9534F" "#FFF3E0" "مخططة" "Striped",
    Dots "#4F8FC0" "#FFFFFF" "منقّطة" "Dots",
    Hearts "#FFF3E0" "#E3425C" "قلوب" "Hearts",
    /// Diamonds, as golfers have them.
    Argyle "#3F8F7B" "#F2C14E" "معيّنات" "Argyle",
    Rainbow "#F4F5F8" "#F4F5F8" "قوس قزح" "Rainbow",
    /// Long ones with a band.
    Football "#FFFFFF" "#C8323A" "كرة قدم" "Football",
    Sport "#FFFFFF" "#2F6FB0" "رياضية" "Sport",
    /// Thick, for the winter.
    Wool "#B98F5E" "#FFF3E0" "صوف سميكة" "Thick wool",
    Snow "#C8323A" "#FFFFFF" "بندف الثلج" "Snowflakes",
    Fluffy "#F7B6C6" "#FFFFFF" "فرو ناعمة" "Fluffy",
    /// One in each color.
    Odd "#F2C14E" "#8C6FD6" "كل واحدة بلون" "Odd pair",
});

kinds!(GlovesKind {
    Knitted "#D9534F" "#FFF3E0" "صوف" "Knitted",
    Striped "#4F8FC0" "#FFF3E0" "صوف مخططة" "Striped",
    Leather "#5A4038" "#C9A24A" "جلد" "Leather",
    /// Its fingers look out.
    Fingerless "#2E2E38" "#8E9AAF" "بلا أصابع" "Fingerless",
    White "#FFFFFF" "#D5DBE6" "بيضاء رسمية" "White",
    Rubber "#F5C33B" "#E08E2B" "مطاط" "Rubber",
    Boxing "#C8323A" "#FFFFFF" "ملاكمة" "Boxing",
    /// On one wrist only.
    Watch "#2B2F3A" "#F4F5F8" "ساعة يد" "Watch",
    Bracelets "#F28AA8" "#7FC4EE" "أساور" "Bracelets",
});

kinds!(ShoesKind {
    Sneakers "#E5574F" "#FFFFFF" "رياضي" "Sneakers",
    HighTops "#23262F" "#FFFFFF" "رياضي عالي" "High tops",
    /// With a thick sole.
    Running "#36C5B0" "#F5F24A" "جري" "Running shoes",
    Football "#23262F" "#D7F03A" "كرة قدم" "Football boots",
    Skates "#4F8FC0" "#F5C33B" "زلاجات بعجلات" "Roller skates",
    IceSkates "#FFFFFF" "#4F8FC0" "زلاجات جليد" "Ice skates",
    Formal "#3B2A25" "#1E1614" "رسمي" "Formal",
    Loafers "#8A4B2F" "#C9A24A" "لوفر" "Loafers",
    Ballet "#F7B6C6" "#F28AA8" "باليه" "Ballet shoes",
    /// With a tip that is bent up.
    Babouche "#C8443C" "#E0B64F" "بابوج" "Babouches",
    /// Warm ones, with fur on top.
    Boots "#9A6B43" "#FFF3E0" "جزمة فرو" "Winter boots",
    Hiking "#A8743F" "#D9534F" "جزمة جبل" "Hiking boots",
    Cowboy "#8A5230" "#E3C08A" "جزمة كاوبوي" "Cowboy boots",
    Wellies "#F5C33B" "#FFFFFF" "جزمة مطر" "Rain boots",
    /// White, for walking on the moon.
    Moon "#F4F6FA" "#3F8FD0" "جزمة فضاء" "Moon boots",
    /// The toes look out.
    Sandals "#A8743F" "#D9B07A" "صندل" "Sandals",
    FlipFlops "#3FA7A0" "#FFE3A8" "شبشب بحر" "Flip-flops",
    Clogs "#7FBF6A" "#F4F1EA" "كلوغ مثقّب" "Clogs",
    /// With ears and a nose.
    Bunny "#FFFFFF" "#F7B6C6" "شبشب أرنب" "Bunny slippers",
    /// With claws.
    Dino "#6FB35A" "#FFF3E0" "أقدام ديناصور" "Dino feet",
    Flippers "#F0B02E" "#23262F" "زعانف" "Flippers",
});

kinds!(BackKind {
    Backpack "#D9534F" "#F2C14E" "حقيبة" "Backpack",
    Cape "#C8323A" "#FFD35C" "عباءة" "Cape",
    Wings "#FFFFFF" "#D9E4F5" "أجنحة ملاك" "Angel wings",
    Butterfly "#F28AC0" "#8C6FD6" "أجنحة فراشة" "Butterfly wings",
});

// The second color is the one of the stick, or of whatever is on it.
kinds!(UmbrellaKind {
    Plain "#D9534F" "#8A5A3C" "سادة" "Plain",
    /// Every other part of it is in the second color.
    Striped "#4F8FC0" "#FFF6E6" "بلونين" "Two colors",
    Dots "#EE6A9B" "#FFFFFF" "منقّطة" "Dots",
    Rainbow "#E5574F" "#8A5A3C" "قوس قزح" "Rainbow",
    /// Deep as a bell, and one sees through it.
    Clear "#BFE3F5" "#F4F5F8" "شفافة عميقة" "Clear dome",
    /// Flat, of paper and bamboo.
    Paper "#F2A75B" "#8A3B2A" "ورقية مسطّحة" "Paper parasol",
    /// Wide, with fringes.
    Beach "#3FA7A0" "#FFFFFF" "شاطئ كبيرة" "Beach umbrella",
    Cat "#3A3540" "#F7B6C6" "قطة" "Cat",
    Frog "#6FB35A" "#FFFFFF" "ضفدع" "Frog",
    Mushroom "#D9433F" "#FFFFFF" "فطر" "Mushroom",
    Melon "#E5484D" "#4E9A57" "بطيخ" "Watermelon",
});

// In the other hand than the umbrella.
kinds!(HandKind {
    Balloon "#E3425C" "#F4F5F8" "بالون" "Balloon",
    HeartBalloon "#F2668B" "#F4F5F8" "بالون قلب" "Heart balloon",
    Flower "#E3425C" "#5E9A4A" "وردة" "Rose",
    Bouquet "#F28AA8" "#FFF3E0" "باقة ورد" "Bouquet",
    Wand "#FFD35C" "#8C6FD6" "عصا سحرية" "Magic wand",
    /// Of wood, for playing.
    Sword "#C9A777" "#C8443C" "سيف خشبي" "Wooden sword",
    Flag "#E5574F" "#FFFFFF" "علم صغير" "Small flag",
    Lollipop "#F2668B" "#FFFFFF" "مصّاصة" "Lollipop",
    IceCream "#F7B6C6" "#E3A857" "بوظة" "Ice cream",
    Cup "#FFFFFF" "#D9534F" "كوب ساخن" "Hot cup",
    Lantern "#E0A93B" "#E5574F" "فانوس" "Lantern",
    Diploma "#FBF3DF" "#C8323A" "شهادة" "Diploma",
    Teddy "#B98555" "#F2D3A8" "دبدوب" "Teddy bear",
});

// What carries it down when it falls from high up. Without one it takes
// another one each time.
kinds!(ChuteKind {
    /// Its own shorts.
    Shorts "#FFFDFB" "#E3425C" "سرواله الداخلي" "Its underwear",
    Round "#F0762E" "#FFFFFF" "مظلة هبوط" "Parachute",
    /// A long wing.
    Glider "#3F8FD0" "#F5F24A" "مظلة شراعية" "Paraglider",
    /// A sail over it, which it holds by a bar.
    Kite "#E3425C" "#F5C33B" "طائرة ورقية" "Kite",
    Umbrella "#8C6FD6" "#F0B93A" "شمسية" "Umbrella",
    Blanket "#C8443C" "#FFF3E0" "بطانية" "Blanket",
    Leaf "#6FAE55" "#4E7F3A" "ورقة شجر كبيرة" "Large leaf",
    Balloons "#E3425C" "#4A8BE0" "حزمة بالونات" "Balloons",
    /// It sits in it.
    Bubble "#BFE3F5" "#F7B6C6" "فقاعة صابون" "Soap bubble",
    /// It holds on to its lower side.
    Cloud "#FFFFFF" "#C9DCF5" "غيمة" "Cloud",
    /// It stands on it.
    Carpet "#A3243B" "#F0B93A" "بساط طائر" "Flying carpet",
    /// On its back, with fire below.
    Jetpack "#C4C8D0" "#D9534F" "نفّاثة" "Jetpack",
    /// On its head, and it goes round.
    Propeller "#F5C33B" "#3F8FD0" "مروحة على رأسه" "Propeller",
    /// Two of them carry it.
    Birds "#4F8FC0" "#F0B93A" "عصفوران" "Two birds",
});

pub type Hat = Wear<HatKind>;
pub type Glasses = Wear<GlassesKind>;
pub type Tie = Wear<TieKind>;
pub type Scarf = Wear<ScarfKind>;
pub type Shirt = Wear<ShirtKind>;
pub type Jacket = Wear<JacketKind>;
pub type Trousers = Wear<TrousersKind>;
pub type Socks = Wear<SocksKind>;
pub type Gloves = Wear<GlovesKind>;
pub type Shoes = Wear<ShoesKind>;
pub type Back = Wear<BackKind>;
pub type Umbrella = Wear<UmbrellaKind>;
pub type Held = Wear<HandKind>;
pub type Chute = Wear<ChuteKind>;

/// Each of them alone, or all at once.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Clothes {
    pub hat: Hat,
    pub glasses: Glasses,
    /// At its neck: ties, and what hangs there.
    pub tie: Tie,
    pub scarf: Scarf,
    pub shirt: Shirt,
    /// Over the shirt.
    pub jacket: Jacket,
    pub trousers: Trousers,
    pub socks: Socks,
    pub gloves: Gloves,
    pub shoes: Shoes,
    pub back: Back,
    /// It holds one in its left hand while that has nothing else to do.
    pub umbrella: Umbrella,
    /// And this in the other one.
    pub hand: Held,
    /// This one is only seen when it falls from high up.
    pub chute: Chute,
}

/// Every piece by its name in a file, with its names in Arabic and in English.
pub const PIECES: [(&str, [&str; 2]); 14] = [
    ("hat", ["القبعة", "Hat"]),
    ("glasses", ["النظارة", "Glasses"]),
    ("tie", ["العنق", "Neck"]),
    ("scarf", ["الوشاح", "Scarf"]),
    ("shirt", ["البلوزة", "Top"]),
    ("jacket", ["الجاكيت", "Jacket"]),
    ("trousers", ["البنطال", "Trousers"]),
    ("socks", ["الجوارب", "Socks"]),
    ("gloves", ["الكفوف", "Gloves"]),
    ("shoes", ["الحذاء", "Shoes"]),
    ("back", ["على الظهر", "On its back"]),
    ("umbrella", ["الشمسية", "Umbrella"]),
    ("hand", ["في يده", "In its hand"]),
    ("chute", ["عند السقوط", "When it falls"]),
];

/// One kind of a piece, for a page that shows them.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Model {
    /// As it is in a file.
    pub key: String,
    pub names: [&'static str; 2],
    /// Its usual colors. The second one is empty if it has none.
    pub color: &'static str,
    pub second: &'static str,
}

/// A piece with all there is of it.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Shelf {
    pub key: &'static str,
    pub names: [&'static str; 2],
    /// What it is called to have none of them.
    pub none: [&'static str; 2],
    pub kinds: Vec<Model>,
}

/// Everything it can wear, with all the names.
pub fn wardrobe() -> Vec<Shelf> {
    fn of<K: Kind>() -> Vec<Model> {
        K::ALL.iter().map(|k| {
            let key = serde_json::to_value(k).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default();
            Model { key, names: k.names(), color: k.usual().0, second: k.usual().1 }
        }).collect()
    }
    let all = [of::<HatKind>(), of::<GlassesKind>(), of::<TieKind>(), of::<ScarfKind>(), of::<ShirtKind>(), of::<JacketKind>(), of::<TrousersKind>(), of::<SocksKind>(), of::<GlovesKind>(), of::<ShoesKind>(), of::<BackKind>(), of::<UmbrellaKind>(), of::<HandKind>(), of::<ChuteKind>()];
    PIECES.into_iter().zip(all).map(|((key, names), kinds)| Shelf { key, names, none: if key == "chute" { ["كل مرة شكل", "Another one each time"] } else { ["لا شيء", "None"] }, kinds }).collect()
}

impl Clothes {
    /// The two colors a piece has now, by its name in a file: the chosen ones,
    /// or the usual ones of its kind. Empty if it has none.
    pub fn colors(&self, piece: &str) -> Option<[String; 2]> {
        fn of<K: Kind>(piece: &Wear<K>) -> [String; 2] {
            let (color, second) = piece.kind.usual();
            [(&piece.color, color), (&piece.second, second)].map(|(own, usual)| if own.is_empty() { usual.into() } else { own.clone() })
        }
        Some(match piece {
            "hat" => of(&self.hat),
            "glasses" => of(&self.glasses),
            "tie" => of(&self.tie),
            "scarf" => of(&self.scarf),
            "shirt" => of(&self.shirt),
            "jacket" => of(&self.jacket),
            "trousers" => of(&self.trousers),
            "socks" => of(&self.socks),
            "gloves" => of(&self.gloves),
            "shoes" => of(&self.shoes),
            "back" => of(&self.back),
            "umbrella" => of(&self.umbrella),
            "hand" => of(&self.hand),
            "chute" => of(&self.chute),
            _ => return None,
        })
    }
}

/// The outfits, each with its names.
macro_rules! outfits {
    ($($(#[$about:meta])* $outfit:ident $arabic:literal $english:literal,)+) => {
        /// Things that go together.
        #[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[serde(rename_all = "camelCase")]
        pub enum Outfit {
            $($(#[$about])* $outfit,)+
        }

        impl Outfit {
            pub const ALL: &'static [Outfit] = &[$(Outfit::$outfit),+];

            /// In Arabic and in English.
            pub fn names(self) -> [&'static str; 2] {
                match self {
                    $(Outfit::$outfit => [$arabic, $english],)+
                }
            }
        }
    };
}

outfits! {
    /// Nothing but its fur.
    Bare "بلا ملابس" "Nothing",
    Formal "رسمي" "Formal",
    Casual "كاجوال" "Casual",
    /// For the summer.
    Light "خفيف للصيف" "Light, for summer",
    Winter "شتوي" "Winter",
    Autumn "خريفي" "Autumn",
    Rain "للمطر" "For the rain",
    Home "في البيت" "At home",
    Sleep "للنوم" "For the night",
    School "للمدرسة" "For school",
    Sport "رياضي" "Sport",
    Football "كرة قدم" "Football",
    Basketball "كرة سلة" "Basketball",
    Skater "زلاجات" "Skater",
    Ski "للثلج" "For the snow",
    Beach "للبحر" "For the beach",
    Swimmer "سبّاح" "Swimmer",
    Gamer "لاعب" "Gamer",
    Rap "راب" "Rapper",
    Party "للحفلة" "For a party",
    Groom "عريس" "Groom",
    Thobe "ثوب وشماغ" "Thobe",
    Eid "للعيد" "For the Eid",
    Ramadan "رمضان" "Ramadan",
    Santa "بابا نويل" "Santa",
    Graduate "تخرّج" "Graduate",
    Doctor "طبيب" "Doctor",
    Chef "طبّاخ" "Chef",
    Builder "عامل بناء" "Builder",
    Captain "قبطان" "Captain",
    Artist "رسّام" "Artist",
    Explorer "مستكشف" "Explorer",
    Astronaut "رائد فضاء" "Astronaut",
    Cowboy "كاوبوي" "Cowboy",
    Pirate "قرصان" "Pirate",
    Wizard "ساحر" "Wizard",
    Hero "بطل خارق" "Super hero",
    King "ملك" "King",
    Fairy "فراشة" "Fairy",
    Angel "ملاك" "Angel",
    Ballet "باليه" "Ballet",
}

impl Outfit {
    pub fn clothes(self) -> Clothes {
        use {BackKind as B, GlassesKind as G, GlovesKind as Gl, HandKind as Ha, HatKind as H, JacketKind as J, ScarfKind as Sc, ShirtKind as S, ShoesKind as Sh, SocksKind as So, TieKind as Ti, TrousersKind as T, UmbrellaKind as U};
        /// In its usual colors, or in others.
        fn a<K: Kind>(kind: K) -> Wear<K> {
            Wear::of(kind)
        }
        fn b<K: Kind>(kind: K, color: &str, second: &str) -> Wear<K> {
            Wear::in_colors(kind, color, second)
        }
        let none = Clothes::default();
        match self {
            Outfit::Bare => none,
            Outfit::Formal => Clothes { shirt: a(S::Formal), tie: a(Ti::Tie), jacket: a(J::Suit), trousers: a(T::Formal), shoes: a(Sh::Formal), ..none },
            Outfit::Casual => Clothes { hat: a(H::Cap), shirt: b(S::Striped, "#F4F1EA", "#D9534F"), jacket: a(J::Denim), trousers: b(T::Jeans, "#3F5673", ""), shoes: a(Sh::Sneakers), ..none },
            Outfit::Light => Clothes { hat: a(H::Straw), glasses: a(G::Sun), shirt: a(S::Tank), trousers: b(T::Shorts, "#5BA7C4", ""), shoes: a(Sh::Sandals), ..none },
            Outfit::Winter => Clothes { hat: a(H::Beanie), scarf: a(Sc::Knitted), shirt: a(S::Sweater), jacket: a(J::Puffer), trousers: a(T::Jeans), gloves: a(Gl::Knitted), shoes: a(Sh::Boots), ..none },
            Outfit::Autumn => Clothes { hat: b(H::Beret, "#8A5230", "#5A3520"), scarf: b(Sc::Snood, "#D98A3A", ""), shirt: a(S::Turtleneck), jacket: a(J::Coat), trousers: a(T::Checked), shoes: a(Sh::Hiking), ..none },
            Outfit::Rain => Clothes { jacket: a(J::Raincoat), trousers: a(T::Jeans), shoes: a(Sh::Wellies), umbrella: a(U::Frog), ..none },
            Outfit::Home => Clothes { glasses: a(G::Round), shirt: a(S::Apricot), jacket: a(J::Cardigan), trousers: b(T::Pajama, "#8E9AAF", "#FFF3E0"), socks: a(So::Fluffy), hand: a(Ha::Cup), ..none },
            Outfit::Sleep => Clothes { hat: a(H::Nightcap), shirt: a(S::Pajama), trousers: a(T::Pajama), shoes: a(Sh::Bunny), hand: a(Ha::Teddy), ..none },
            Outfit::School => Clothes { glasses: b(G::Square, "#2F4A7C", ""), shirt: a(S::Polo), trousers: b(T::Shorts, "#2F4A7C", "#F2C14E"), socks: a(So::Striped), shoes: a(Sh::Sneakers), back: a(B::Backpack), ..none },
            Outfit::Sport => Clothes { hat: a(H::Headband), shirt: a(S::Hoodie), trousers: a(T::Sport), shoes: a(Sh::Running), ..none },
            Outfit::Football => Clothes { shirt: a(S::Football), trousers: a(T::SportShorts), socks: a(So::Football), shoes: a(Sh::Football), ..none },
            Outfit::Basketball => Clothes { hat: b(H::Headband, "#E0763A", ""), shirt: a(S::Basketball), trousers: b(T::SportShorts, "#E0763A", "#23262F"), socks: a(So::Sport), shoes: a(Sh::HighTops), ..none },
            Outfit::Skater => Clothes { hat: a(H::BackCap), shirt: a(S::Raglan), trousers: a(T::Ripped), gloves: a(Gl::Fingerless), shoes: a(Sh::Skates), ..none },
            Outfit::Ski => Clothes { hat: b(H::Beanie, "#E0763A", ""), glasses: a(G::Ski), shirt: a(S::Snow), jacket: b(J::Puffer, "#2F6FB0", "#E0763A"), trousers: b(T::Sport, "#23262F", "#E0763A"), gloves: b(Gl::Knitted, "#E0763A", ""), shoes: b(Sh::Boots, "#F4F1EA", "#FFFFFF"), ..none },
            Outfit::Beach => Clothes { hat: a(H::Visor), glasses: a(G::Star), scarf: a(Sc::Lei), shirt: a(S::Hawaii), trousers: a(T::Swim), shoes: a(Sh::FlipFlops), umbrella: a(U::Beach), hand: a(Ha::IceCream), ..none },
            Outfit::Swimmer => Clothes { glasses: a(G::Swim), trousers: b(T::Swim, "#2F6FB0", "#F5C33B"), shoes: a(Sh::Flippers), ..none },
            Outfit::Gamer => Clothes { hat: a(H::Headphones), shirt: b(S::Hoodie, "#4B3F92", "#36D6E7"), trousers: b(T::Cargo, "#23262F", "#36D6E7"), shoes: b(Sh::HighTops, "#23262F", "#36D6E7"), ..none },
            Outfit::Rap => Clothes { hat: b(H::BackCap, "#23262F", "#F0B93A"), glasses: a(G::Pixel), tie: a(Ti::Chain), jacket: a(J::Varsity), shirt: b(S::Plain, "#F4F5F8", "#F4F5F8"), trousers: b(T::Cargo, "#3C4454", ""), shoes: a(Sh::HighTops), ..none },
            Outfit::Party => Clothes { hat: a(H::Party), glasses: a(G::Heart), tie: b(Ti::BowTie, "#8C6FD6", "#FFF6E6"), shirt: b(S::Formal, "#FFF3E0", "#F2A7A0"), trousers: b(T::Shorts, "#8C6FD6", ""), hand: a(Ha::Balloon), ..none },
            Outfit::Groom => Clothes { hat: a(H::TopHat), tie: a(Ti::BowTie), shirt: a(S::Formal), jacket: a(J::Tuxedo), trousers: b(T::Formal, "#23252E", ""), gloves: a(Gl::White), shoes: a(Sh::Formal), hand: a(Ha::Bouquet), ..none },
            Outfit::Thobe => Clothes { hat: a(H::Shemagh), shirt: a(S::Thobe), shoes: a(Sh::Sandals), ..none },
            Outfit::Eid => Clothes { hat: a(H::Ghutra), shirt: a(S::Thobe), jacket: a(J::Bisht), shoes: a(Sh::Sandals), ..none },
            Outfit::Ramadan => Clothes { hat: a(H::Kufi), shirt: b(S::Thobe, "#CFE3DA", "#C2A45E"), shoes: a(Sh::Babouche), hand: a(Ha::Lantern), ..none },
            Outfit::Santa => Clothes { hat: a(H::Santa), jacket: b(J::Robe, "#CF2F36", "#FFFFFF"), trousers: b(T::Sport, "#CF2F36", "#CF2F36"), gloves: a(Gl::White), shoes: b(Sh::Boots, "#2E262C", "#FFFFFF"), ..none },
            Outfit::Graduate => Clothes { hat: a(H::Graduation), shirt: a(S::Formal), tie: a(Ti::Slim), jacket: b(J::Bisht, "#23262F", "#F0B93A"), trousers: b(T::Formal, "#23262F", ""), shoes: a(Sh::Loafers), hand: a(Ha::Diploma), ..none },
            Outfit::Doctor => Clothes { glasses: a(G::Round), shirt: b(S::Formal, "#CFE3F2", ""), tie: a(Ti::Dotted), jacket: a(J::Doctor), trousers: a(T::Formal), shoes: b(Sh::Clogs, "#FFFFFF", ""), ..none },
            Outfit::Chef => Clothes { hat: a(H::Chef), scarf: a(Sc::Bandana), shirt: b(S::Formal, "#FFFFFF", "#C8323A"), jacket: a(J::Apron), trousers: b(T::Checked, "#3A3540", "#F4F1EA"), shoes: b(Sh::Clogs, "#3A3540", ""), ..none },
            Outfit::Builder => Clothes { hat: a(H::HardHat), shirt: a(S::Checked), jacket: a(J::Safety), trousers: a(T::Cargo), gloves: a(Gl::Leather), shoes: a(Sh::Hiking), ..none },
            Outfit::Captain => Clothes { hat: a(H::Captain), shirt: a(S::Formal), tie: b(Ti::Slim, "#1F2A44", ""), jacket: b(J::Coat, "#1F2A44", "#F0B93A"), trousers: b(T::Formal, "#F4F5F8", ""), shoes: a(Sh::Formal), ..none },
            Outfit::Artist => Clothes { hat: a(H::Beret), shirt: b(S::Striped, "#F4F1EA", "#2F4A7C"), jacket: b(J::Apron, "#8A7462", "#F4F1EA"), trousers: a(T::Jeans), shoes: a(Sh::Loafers), ..none },
            Outfit::Explorer => Clothes { hat: a(H::Explorer), scarf: a(Sc::Bandana), shirt: b(S::Polo, "#CDB98A", "#8A6F45"), trousers: b(T::Shorts, "#A8925E", "#7B5F3A"), socks: b(So::Wool, "#8A6F45", ""), shoes: a(Sh::Hiking), back: b(B::Backpack, "#7C8F5A", "#C9A24A"), ..none },
            Outfit::Astronaut => Clothes { hat: a(H::Space), jacket: a(J::Space), trousers: b(T::Sport, "#F4F6FA", "#3F8FD0"), gloves: b(Gl::White, "#F4F6FA", "#3F8FD0"), shoes: a(Sh::Moon), ..none },
            Outfit::Cowboy => Clothes { hat: a(H::Cowboy), scarf: a(Sc::Bandana), shirt: a(S::Checked), jacket: a(J::Vest), trousers: a(T::Jeans), shoes: a(Sh::Cowboy), ..none },
            Outfit::Pirate => Clothes { hat: a(H::Pirate), glasses: a(G::EyePatch), shirt: b(S::Striped, "#F4F1EA", "#C8323A"), jacket: b(J::Vest, "#3A2A26", "#F0B93A"), trousers: b(T::Shorts, "#3A3540", "#3A3540"), shoes: b(Sh::Wellies, "#3B2A25", "#F0B93A"), hand: a(Ha::Sword), ..none },
            Outfit::Wizard => Clothes { hat: a(H::Wizard), jacket: b(J::Bisht, "#4B3F92", "#FFD35C"), shirt: b(S::Turtleneck, "#6A5AC0", ""), trousers: b(T::Sport, "#33296B", "#33296B"), shoes: b(Sh::Babouche, "#4B3F92", "#FFD35C"), hand: a(Ha::Wand), ..none },
            Outfit::Hero => Clothes { glasses: b(G::Mask, "#C8323A", ""), shirt: a(S::Hero), trousers: b(T::Sport, "#2F62B0", "#2F62B0"), gloves: b(Gl::Rubber, "#C8323A", ""), shoes: b(Sh::Wellies, "#C8323A", "#FFD35C"), back: a(B::Cape), ..none },
            Outfit::King => Clothes { hat: a(H::Crown), tie: a(Ti::Chain), shirt: b(S::Formal, "#FFF3E0", "#F0B93A"), trousers: b(T::Shorts, "#A3243B", "#F0B93A"), socks: b(So::Plain, "#FFFFFF", ""), shoes: a(Sh::Loafers), back: b(B::Cape, "#A3243B", "#FFFFFF"), ..none },
            Outfit::Fairy => Clothes { hat: a(H::Flowers), shirt: a(S::Dress), shoes: a(Sh::Ballet), back: a(B::Butterfly), hand: b(Ha::Wand, "#FFD35C", "#F28AA8"), ..none },
            Outfit::Angel => Clothes { hat: a(H::Halo), shirt: b(S::Dress, "#FFFFFF", "#FFE9B0"), shoes: b(Sh::Sandals, "#E0B64F", "#FFF3E0"), back: a(B::Wings), ..none },
            Outfit::Ballet => Clothes { hat: a(H::Bow), shirt: b(S::Tank, "#F7B6C6", "#FFFFFF"), trousers: a(T::Tutu), shoes: a(Sh::Ballet), ..none },
        }
    }
}

/// A bit of everything, thrown together: another mix for every seed.
pub fn mixed(seed: u64) -> Clothes {
    fn one<K: Kind>(dice: &mut Dice, often: f32) -> Wear<K> {
        let all = K::ALL;
        if dice.roll() < often { Wear::of(all[(dice.roll() * all.len() as f32) as usize % all.len()]) } else { Wear::default() }
    }
    let mut dice = Dice::new(seed);
    let d = &mut dice;
    let mut mix = Clothes { hat: one(d, 0.7), glasses: one(d, 0.35), shirt: one(d, 1.0), jacket: one(d, 0.4), trousers: one(d, 1.0), socks: one(d, 0.6), gloves: one(d, 0.15), shoes: one(d, 0.95), back: one(d, 0.15), umbrella: one(d, 0.05), hand: one(d, 0.25), ..Clothes::default() };
    // One thing at the neck is enough, and what is long needs no trousers.
    if d.roll() < 0.5 {
        mix.tie = one(d, 0.6);
    } else {
        mix.scarf = one(d, 0.6);
    }
    if matches!(mix.shirt.kind, ShirtKind::Dress | ShirtKind::Thobe) {
        mix.trousers = Wear::default();
    }
    mix
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::Rgb;
    use std::collections::HashSet;

    #[test]
    fn every_kind_has_its_usual_colors_and_its_own_names() {
        let all = wardrobe();
        assert_eq!(all.len(), PIECES.len());
        for shelf in &all {
            assert!(shelf.kinds.len() > 3 && !shelf.names[0].is_ascii() && shelf.names[1].is_ascii(), "{}", shelf.key);
            for kind in &shelf.kinds {
                // Only glasses can be clear.
                let clear = shelf.key == "glasses" && kind.second.is_empty();
                assert!(Rgb::read(kind.color).is_some() && (clear || Rgb::read(kind.second).is_some()), "{kind:?}");
                assert!(!kind.key.is_empty() && !kind.names[0].is_ascii() && kind.names[1].is_ascii(), "{kind:?}");
            }
            for n in 0..2 {
                assert_eq!(shelf.kinds.iter().map(|k| k.names[n]).collect::<HashSet<_>>().len(), shelf.kinds.len(), "each has another name: {}", shelf.key);
            }
        }
        for n in 0..2 {
            assert_eq!(Outfit::ALL.iter().map(|o| o.names()[n]).collect::<HashSet<_>>().len(), Outfit::ALL.len());
        }
    }

    #[test]
    fn what_was_there_before_is_still_there() {
        let all = wardrobe();
        for (piece, kinds) in [
            ("hat", "beanie cap straw topHat fedora beret party crown"),
            ("glasses", "round square sun aviator heart"),
            ("tie", "tie bowTie"),
            ("scarf", "knitted bow"),
            ("shirt", "plain striped tank formal sweater hoodie"),
            ("jacket", "suit denim leather puffer raincoat"),
            ("trousers", "formal jeans sport shorts"),
            ("gloves", "knitted leather"),
            ("shoes", "sneakers formal boots sandals"),
            ("umbrella", "plain striped"),
        ] {
            let shelf = all.iter().find(|s| s.key == piece).unwrap();
            assert!(kinds.split(' ').all(|k| shelf.kinds.iter().any(|m| m.key == k)), "{piece}");
        }
        for name in ["bare", "formal", "casual", "light", "winter", "sport", "rain", "party"] {
            assert!(serde_json::from_value::<Outfit>(name.into()).is_ok(), "{name}");
        }
        // A file from before has fewer pieces.
        let old: Clothes = serde_json::from_str(r##"{ "hat": { "kind": "cap", "color": "", "second": "" }, "umbrella": { "kind": "striped" } }"##).unwrap();
        assert_eq!(old, Clothes { hat: Hat::of(HatKind::Cap), umbrella: Umbrella::of(UmbrellaKind::Striped), ..Clothes::default() });
    }

    #[test]
    fn clothes_come_back_from_a_file_as_they_were() {
        for outfit in Outfit::ALL {
            let clothes = outfit.clothes();
            assert_eq!(serde_json::from_str::<Clothes>(&serde_json::to_string(&clothes).unwrap()).unwrap(), clothes);
            assert_eq!(clothes == Clothes::default(), *outfit == Outfit::Bare);
        }
        let some: Clothes = serde_json::from_str(r##"{ "hat": { "kind": "topHat" }, "tie": { "color": "#112233" } }"##).unwrap();
        assert_eq!((some.hat, some.tie.is_on(), some.tie.color.as_str()), (Hat::of(HatKind::TopHat), false, "#112233"));
    }

    #[test]
    fn a_mix_is_another_one_for_every_seed() {
        let all: Vec<Clothes> = (0..1000).map(mixed).collect();
        assert!(mixed(7) == all[7] && all.windows(2).all(|two| two[0] != two[1]));
        assert!(all.iter().all(|c| c.shirt.is_on() && !(c.tie.is_on() && c.scarf.is_on())));
        assert_eq!(all.iter().map(|c| c.hat.kind).collect::<HashSet<_>>().len(), HatKind::ALL.len() + 1, "all of them and none");
    }

    #[test]
    fn a_piece_has_its_own_colors_or_the_usual_ones() {
        let clothes = Clothes { hat: Hat::in_colors(HatKind::Crown, "", "#112233"), ..Clothes::default() };
        assert_eq!(clothes.colors("hat"), Some(["#F0B93A".to_string(), "#112233".to_string()]));
        // Every one in a file is known by its name.
        let serde_json::Value::Object(all) = serde_json::to_value(&clothes).unwrap() else { panic!() };
        assert!(all.len() == PIECES.len() && PIECES.iter().all(|(piece, _)| all.contains_key(*piece) && clothes.colors(piece).is_some()));
        assert_eq!((clothes.colors("shoes"), clothes.colors("sock")), (Some([String::new(), String::new()]), None));
    }
}
