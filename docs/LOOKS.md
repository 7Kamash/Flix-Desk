# Looks

A look is one JSON file with everything about how Flix Desk draws things: colors, fonts, sizes, corners, the Start menu's rules, the dock, the clock. You can give it to someone else, write it by hand, or ask an AI for it.

- **Save my look** and **Open a look** are on the *Program* page.
- A saved look has none of your dock icons, city, places on the screen, reminders, sounds or shortcuts in it, and not the name you gave Mishmish.
- Opening one changes only the look. Your own icons, city and places stay, and Mishmish keeps its name, its age and its habits. It replaces the look you have, so save yours first if you want it back.
- *Save a copy* is something else: it has all your settings in it, for yourself.

## Write one

Everything can be left out, and what is missing stays as it is. This is a whole look:

```json
{
  "$schema": "https://raw.githubusercontent.com/Sattout-Flix/Flix-Desk/main/docs/look.schema.json",
  "look": { "name": "Quiet", "author": "Me" },
  "accent": "#d9d9d9",
  "text": { "font": "Bahnschrift", "weight": 300 },
  "desk": { "clockStyle": "minimal", "color": "#D9D9D9" },
  "dock": { "fill": 0, "lineStyle": "space" }
}
```

[look.schema.json](look.schema.json) lists every key with what it does and what it can be. Because of the `$schema` line, editors such as VS Code suggest the keys and mark mistakes while you type.

| Key | What it is |
|---|---|
| `accent` | Color of the program's window and of Notchi: `orange`, `blue`, `yellow`, `green`, `purple`, `red` or `#RRGGBB` |
| `text` | Font and weight on the desktop, in the control center and in Notchi |
| `taskbar`, `glass`, `logo` | Sizes, background, and the Start and Search icons |
| `start`, `notify`, `settingsApp` | A ready-made theme, and rules for single elements |
| `explorer` | Background of File Explorer |
| `battery`, `desk`, `dock`, `control`, `notch` | Those parts; `notch` has its weather too |
| `mishmish` | Its fur, face, clothes and size, and whether it is there |

Lists, such as `rules`, are replaced as a whole. A font has to be installed on the computer that opens the look.

## Ask an AI

Give it your saved look and [look.schema.json](look.schema.json), with a picture of what you want if you have one, and write:

> Change this Flix Desk look so that it is like the picture. Use only keys and values that the schema allows, and answer with the JSON file only.

## Looks from others

Open only files from people you trust, as with any theme: the rules for the Start menu, the notifications and Settings go into those Windows programs as they are written.

An example to start from: [Basic black](looks/Basic%20black.json).
