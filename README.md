# CK3 Access

A screen reader mod for **Crusader Kings III**. It reads the game's own interface and speaks
it through your screen reader (NVDA, JAWS and others, through Prism) or Windows speech, and
lets you play with the keyboard: menus, the new game screen, the Character Designer, every
in-game window, events, notifications and the map.

Works with Crusader Kings III **1.21.1.1** (Steam). Early version: expect rough edges.

## Install

**With the installer (recommended):** download `CrusaderKingsIIIAccessibilityInstaller.exe`
from the [latest release](https://github.com/gomods1/ck3_access/releases/latest) and run it. It
finds the game through Steam, installs or updates the mod, and can uninstall it.

**By hand:** download `CK3Access-<version>.zip` from the latest release and extract it into the
game's `binaries` folder, usually
`C:\Program Files (x86)\Steam\steamapps\common\Crusader Kings III\binaries`, so that
`winmm.dll` sits next to `ck3.exe` and the `CK3Access` folder is beside it.

To uninstall by hand, delete `winmm.dll` and the `CK3Access` folder from `binaries`.

Start the game from Steam. You should hear "CK3 Access loaded" a few seconds after the game
window opens.

**Turn off the Steam overlay for Crusader Kings III** (Steam, the game's Properties, General):
the overlay takes Shift+Tab, which the mod uses. The mod reminds you at start while it is on.

**After a game update** the mod may not know the new game version yet. It then says only
"CK3 Access loaded" and stays silent: install the mod's next version.

## Keys

| Keys | What they do |
|---|---|
| Up / Down | Move through the items of the window in front |
| Home / End | First / last item of the current section |
| Tab / Shift+Tab | Next / previous section (tabs, lists, controls, the map) |
| Enter | Activate the item (press a button, pick an entry, toggle a checkbox, open a dropdown, start typing in a text field) |
| Left / Right | Change a slider or a selector (difficulty, game rules, skills in the Character Designer) |
| Applications key, Shift+Enter | Right click the item (character interaction menu) |
| Ctrl+Up / Ctrl+Down | Read the review buffer line by line (the focused item's details and tooltip, or past announcements) |
| Ctrl+Left / Ctrl+Right | Switch review buffer (Item, Events) |
| Escape | The game's own Escape (close a window, game menu) |

In a text field, type normally; each letter is echoed. Enter or Escape finishes typing,
Up / Down / Tab leave the field and move on.

On the map (the "Map" section of the game view and the last section of every in-game window),
the arrows move a cursor from province to province, the camera follows, and the province under
the cursor is read. Enter clicks the province, the Applications key right clicks it (for
example to move a selected army there).

The game's own keyboard shortcuts keep working (F1 your character, F2 realm, Space pause...).

## Starting a game

New Game opens the bookmark screen: the start dates are the first section, then the scenarios,
then the playable characters (the one you picked says "selected"), then the main controls
(difficulty, Ironman, Start). Pick "Custom Character" and press Start to open the Character
Designer: choose sex, faith and culture, type a name, add traits from the trait list, set the
skills with Left / Right, then Finalize and Submit.

## Files

The mod is `winmm.dll` (the game loads it from its own folder; every call is passed on to
Windows' real winmm.dll) and the `CK3Access` folder: Prism and its speech backends, this
README, licences, and the mod's log `ck3access.log` (attach it when you report a problem).

## Credits

Speech through [Prism](https://github.com/ethindp/prism) (licences in `CK3Access\licenses`).
