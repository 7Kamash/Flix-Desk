//! What can be chosen for the Start menu and for folder windows in plain words,
//! as the rules the modules understand.
use crate::settings::{FolderGlass, Menu, Rule, Settings};

/// A color with how much of it covers what is behind, in percent.
pub fn tint(color: &str, fill: u32) -> String {
    let rgb = color.strip_prefix('#').filter(|c| c.len() == 6).unwrap_or("000000");
    format!("#{:02X}{}", (fill.min(100) * 255 + 50) / 100, rgb)
}

fn rule(target: &str, styles: &[String]) -> Rule {
    Rule { target: target.into(), styles: styles.to_vec() }
}

/// The later rule wins, so these go after a theme's and after one's own.
pub fn menu(m: &Menu) -> Vec<Rule> {
    let mut out = Vec::new();
    let mut add = |targets: &[&str], styles: &[&str]| {
        let styles: Vec<String> = styles.iter().map(|s| s.to_string()).collect();
        out.extend(targets.iter().map(|t| rule(t, &styles)));
    };
    // The menu itself, the phone beside it, and the search that opens over it.
    const BACKS: [&str; 3] = ["Border#AcrylicBorder", "Border#AppBorder", "Grid#CompanionRoot > Border#AcrylicBorder"];
    if m.own_back {
        let blur = format!("Background:=<WindhawkBlur BlurAmount=\"{}\" TintColor=\"{}\"/>", m.blur * 3 / 5, tint(&m.color, m.fill));
        add(&BACKS, &[&blur]);
        add(&["Border#AcrylicOverlay", "Border#LayerBorder", "Border#AccentAppBorder"], &["Background=Transparent"]);
    }
    if m.own_edge {
        let radius = format!("CornerRadius={}", m.radius);
        let (width, line) = (format!("BorderThickness={}", m.border), format!("BorderBrush:=<SolidColorBrush Color=\"{}\"/>", tint(&m.border_color, m.border_fill)));
        add(&BACKS, &[&radius, &width, &line]);
        add(&["Border#AcrylicOverlay", "Border#StartDropShadow", "Border#dropshadow", "Border#RootGridDropShadow", "Border#RightCompanionDropShadow", "Border#DropShadow", "Grid#MainContent"], &[&radius]);
    }
    if m.own_size {
        let wide = [format!("Width={}", m.width), format!("MinWidth={}", m.width), format!("MaxWidth={}", m.width)];
        let tall = [format!("Height={}", m.height), format!("MinHeight={}", m.height), format!("MaxHeight={}", m.height)];
        add(&["Grid#MainMenu"], &wide.each_ref().map(|s| s.as_str()));
        add(&["StartMenu.StartBlendedFlexFrame > Grid#FrameRoot"], &tall.each_ref().map(|s| s.as_str()));
        // The older menu.
        let both: Vec<&str> = wide.iter().chain(&tall).map(String::as_str).collect();
        add(&["StartDocked.LauncherFrame > Grid#RootGrid", "StartDocked.LauncherFrame > Grid#RootPanel > Grid#RootGrid"], &both);
        add(&["StartDocked.StartSizingFrame"], &[&format!("MaxWidth={}", m.width.max(1874))]);
    }
    if m.middle {
        add(&["StartMenu.StartBlendedFlexFrame > Grid#FrameRoot"], &["HorizontalAlignment=Center", "VerticalAlignment=Center", "Margin=0"]);
    }
    const GONE: &[&str] = &["Visibility=Collapsed"];
    for (hide, targets) in [
        (m.hide_search, &["StartMenu.SearchBoxToggleButton", "StartDocked.SearchBoxToggleButton"][..]),
        (m.hide_pinned, &["StartMenu.PinnedList", "Grid#PinnedListHeaderGrid", "Grid#ShowMorePinnedGrid", "TextBlock#PinnedListHeaderText"]),
        (m.hide_recommended, &["Grid#TopLevelSuggestionsRoot", "Grid#TopLevelSuggestionsListHeader", "Grid#TopLevelSuggestionsContainer", "Grid#SuggestionsParentContainer", "Grid#ShowMoreSuggestions"]),
        (m.hide_account, &["StartDocked.UserTileView"]),
        (m.hide_power, &["StartDocked.PowerOptionsView"]),
        (m.hide_names, &["StartMenu.PinnedListTile > Grid > TextBlock#DisplayName", "TextBlock#DisplayName"]),
        (m.hide_phone, &["StartMenu.StartMenuCompanion#RightCompanion", "StartDocked.StartMenuCompanion#RightCompanion", "Border#RightCompanionDropShadow"]),
    ] {
        if hide {
            add(targets, GONE);
        }
    }
    if !m.account_place.is_empty() || !m.power_place.is_empty() {
        // Both go over the whole row, each to its side of it. Side by side the
        // power button is the outer one: its width is known.
        add(&["StartDocked.NavigationPaneView > Grid#RootPanel"], &["FlowDirection=0"]);
        let together = m.account_place == m.power_place;
        for (target, place, other) in [("StartDocked.UserTileView", &m.account_place, 52), ("StartDocked.PowerOptionsView", &m.power_place, 0)] {
            let inner = m.foot_edge + if together { other } else { 0 };
            let (side, margin) = match place.as_str() {
                "left" => ("Left", format!("Margin={inner},0,0,0")),
                "right" => ("Right", format!("Margin=0,0,{inner},0")),
                "middle" if together && other > 0 => ("Center", "Margin=0,0,52,0".into()),
                "middle" if together => ("Center", "Margin=52,0,0,0".into()),
                "middle" => ("Center", "Margin=0".into()),
                _ => continue,
            };
            add(&[target], &["Grid.Column=0", "Grid.ColumnSpan=9", &format!("HorizontalAlignment={side}"), &margin, "FlowDirection=0"]);
        }
    }
    // And from there to where they are wanted, over anything else of the menu.
    for (target, x, y) in [("StartDocked.UserTileView", m.account_x, m.account_y), ("StartDocked.PowerOptionsView", m.power_x, m.power_y)] {
        if (x, y) != (0, 0) {
            add(&["StartDocked.NavigationPaneView"], &["Canvas.ZIndex=9"]);
            add(&[target], &[&format!("RenderTransform:=<TranslateTransform X=\"{x}\" Y=\"{}\" />", -y), "Canvas.ZIndex=9"]);
        }
    }
    if !m.side.is_empty() {
        let (pinned, all, columns) = if m.side == "left" { (0, 1, ("540*", "292*")) } else { (1, 0, ("292*", "540*")) };
        add(&["Grid#SideBySidePinnedWrapper"], &[&format!(
            "ColumnDefinitions:=<ColumnDefinitionCollection><ColumnDefinition Width=\"{}\"/><ColumnDefinition Width=\"{}\"/></ColumnDefinitionCollection>",
            columns.0, columns.1
        )]);
        add(&["GridView#AllAppsGrid > Border > Grid#SideBySidePinnedWrapper > ScrollViewer#ScrollViewer"], &[&format!("Grid.Column={all}")]);
        add(&["ScrollViewer#SideBySidePinnedScrollViewer"], &[&format!("Grid.Column={pinned}")]);
        add(&["Grid#SideBySidePinnedWrapper > ScrollViewer > Border#Root > Grid > ScrollContentPresenter > ItemsPresenter > ItemsWrapGrid"], &["Margin=32,0,32,14"]);
        add(&["Grid#AllListHeading > TextBlock#AllListHeadingText"], &["Margin=43,6,12,7"]);
        add(&["Grid#AllListHeading > Microsoft.UI.Xaml.Controls.DropDownButton#ViewSelectionButton"], &["Margin=0,0,32,0"]);
        add(&["Grid#TopLevelSuggestionsContainer"], &["Margin=28,0,0,0"]);
    }
    out
}

/// The layout the menu needs for these, if it is another one than was chosen.
pub fn menu_layout(m: &Menu) -> Option<&'static str> {
    (!m.side.is_empty()).then_some("newLayoutSideBySide")
}

/// The settings of the glass look of folder windows.
pub fn folders(g: &FolderGlass) -> String {
    let line = tint(&g.border_color, g.border_fill);
    let line = format!(
        "<LinearGradientBrush StartPoint=\"0,0\" EndPoint=\"1,1\"><GradientStop Color=\"{line}\" Offset=\"0.0\" /><GradientStop Color=\"{}\" Offset=\"0.55\" /><GradientStop Color=\"{line}\" Offset=\"1\" /></LinearGradientBrush>",
        if g.border == 0 { "#00000000" } else { "{ThemeResource SurfaceStrokeColorDefault}" }
    );
    let words = [
        ("{blur}", g.blur.to_string()),
        ("{tint}", tint(&g.color, g.fill)),
        ("{tintChosen}", tint(&g.color, g.fill + 14)),
        ("{tintMore}", tint(&g.color, g.fill + 6)),
        ("{tintLess}", tint(&g.color, g.fill.saturating_sub(6))),
        ("{radius}", g.radius.to_string()),
        ("{tabRadius}", g.radius.saturating_sub(2).min(14).to_string()),
        ("{smallRadius}", (g.radius * 4 / 7).to_string()),
        ("{border}", g.border.to_string()),
        ("{line}", line),
    ];
    let mut rules: Vec<Rule> = Vec::new();
    for text in include_str!("folders.txt").lines() {
        let Some(style) = text.strip_prefix('\t') else {
            rules.push(rule(text, &[]));
            continue;
        };
        // Some are there only while a part is hidden.
        let parts = [("{commands}", g.commands), ("{search}", g.search), ("{labels}", g.labels), ("{icons}", g.icons)];
        let style = match parts.iter().find_map(|(mark, on)| Some((style.strip_prefix(mark)?, *on))) {
            Some((style, on)) => (!on).then_some(style),
            None => Some(style),
        };
        if let (Some(style), Some(last)) = (style, rules.last_mut()) {
            last.styles.push(words.iter().fold(style.to_owned(), |s, (word, value)| s.replace(word, value)));
        }
    }
    rules.retain(|r| !r.styles.is_empty());
    let mut out = format!(
        "theme=\nbackgroundTranslucentEffect={}\nbackgroundTranslucentEffectRegion=\nxamlDiagnosticsHandling=allow\nexplorerFrameContainerHeight={}\n",
        g.back,
        if g.commands { 0 } else { 87 }
    );
    // The chosen folder at the side, drawn by the module itself: as a tab, but
    // never so clear that it can't be told from the others.
    let fill = g.fill.max(16);
    for (name, part) in [("itemFill", fill), ("itemHot", fill * 3 / 5), ("itemBoth", fill + 6)] {
        out += &format!("{name}={}\n", tint(&g.color, part));
    }
    out += &format!("itemLine={}\nitemMiddle=#66757575\nitemRadius={}\nitemBorder={}\n", tint(&g.border_color, g.border_fill), g.radius.saturating_sub(2).min(14), g.border);
    out += &crate::settings::listed(&rules);
    for (i, constant) in include_str!("folders-constants.txt").lines().enumerate() {
        out += &format!("styleConstants[{i}]={}\n", constant.replace("{smallRadius}", &(g.radius * 4 / 7).to_string()));
    }
    out
}

/// The volume of each program, by the wheel over its button: the sign it shows
/// has the colors and the letters of the rest of Flix Desk.
pub fn volume(s: &Settings) -> String {
    let (back, ink) = if s.theme == "light" { ("#F4F5F7FA", "#FF1A1D23") } else { ("#F216181D", "#FFFFFFFF") };
    format!(
        "volumeChangeStep={}\nctrlClickToMute={}\nmiddleClickToMute={}\nctrlScrollVolumeChange={}\ntouchpadScroll=0\nnoAutomaticMuteToggle=0\nback={back}\nink={ink}\naccent=#FF{:06X}\nfont={}\nsilent={}\n",
        s.volume.step,
        s.volume.ctrl_mute as u8,
        s.volume.middle_mute as u8,
        s.volume.ctrl as u8,
        crate::dock::accent(s) & 0xFF_FFFF,
        s.text.font,
        if s.lang == "en" { "No sound" } else { "لا يوجد صوت" }
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_changed_until_it_is_asked_for() {
        let mut s = Settings::from_value(serde_json::json!({})).unwrap();
        assert!(menu(&s.menu).is_empty() && menu_layout(&s.menu).is_none());
        assert!(!s.volume.on);
        let before = s.start_cfg();
        s.menu.own_size = true;
        assert!(s.start_cfg().starts_with(&before[..before.find("styleConstants").unwrap_or(before.len())]));
        assert!(s.start_cfg().contains(&format!("styles[1]=MinWidth={}\n", s.menu.width)));
        s.menu.side = "left".into();
        assert!(s.start_cfg().contains("disableNewStartMenuLayout=newLayoutSideBySide\n"));
    }

    #[test]
    fn account_and_power_go_where_they_are_put() {
        let mut m = Settings::from_value(serde_json::json!({})).unwrap().menu;
        let one = |m: &Menu, t: &str| menu(m).into_iter().filter(|r| r.target == t).flat_map(|r| r.styles).collect::<Vec<_>>().join(";");
        (m.account_place, m.power_place, m.foot_edge) = ("left".into(), "left".into(), 20);
        assert!(one(&m, "StartDocked.UserTileView").contains("Margin=72,0,0,0") && one(&m, "StartDocked.PowerOptionsView").contains("Margin=20,0,0,0"));
        m.power_place = "right".into();
        assert!(one(&m, "StartDocked.UserTileView").contains("Margin=20,0,0,0") && one(&m, "StartDocked.PowerOptionsView").contains("HorizontalAlignment=Right;Margin=0,0,20,0"));
        m.account_place.clear();
        assert!(one(&m, "StartDocked.UserTileView").is_empty());
        // Up is up.
        (m.account_x, m.account_y) = (-30, 400);
        assert_eq!(one(&m, "StartDocked.UserTileView"), "RenderTransform:=<TranslateTransform X=\"-30\" Y=\"-400\" />;Canvas.ZIndex=9");
    }

    /// What is inside something else is named with " > * > ": a space alone
    /// names nothing. And the toolbar's rules stay out of the menus.
    #[test]
    fn rules_of_folders_name_what_they_mean() {
        let mut g = Settings::from_value(serde_json::json!({})).unwrap().explorer.glass;
        for on in [false, true] {
            (g.labels, g.icons, g.commands, g.search) = (on, on, on, on);
            for target in folders(&g).lines().filter_map(|l| l.split_once(".target=")).map(|(_, t)| t.to_owned()) {
                for part in target.split(", ").flat_map(|t| t.split(" > ")) {
                    assert!(!part.contains(' '), "{target}");
                }
                if target.contains("TextLabel") || target.contains("SubItemChevron") {
                    assert!(!on && target.starts_with("Microsoft.UI.Xaml.Controls.CommandBar#FileExplorerCommandBar > "), "{target}");
                }
            }
        }
    }

    #[test]
    fn the_glass_of_folders_is_as_it_was_given() {
        let mut g = Settings::from_value(serde_json::json!({})).unwrap().explorer.glass;
        let text = folders(&g);
        assert!(!text.contains("{tint") && !text.contains("{line") && !text.contains("{radius") && !text.contains("{commands"));
        assert!(text.contains("=CornerRadius=14\n") && text.contains("BlurAmount=\"15\" TintColor=\"#26ffffff\"") && text.contains("Height=87\n"));
        assert!(text.contains("CommandBarControl\n"));
        g.commands = true;
        assert!(!folders(&g).contains("CommandBarControl\n") && folders(&g).contains("Height=0\n"));
        assert_eq!(tint("#102030", 100), "#FF102030");
    }
}
