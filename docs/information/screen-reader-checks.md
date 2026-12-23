# Checks with screen readers

Read this file if you run or judge a check with Orca, VoiceOver, NVDA, or Narrator.

The speech checks with Orca are in `tools/linux-driver/speech/`, and `tools/ax-probe/` reads the macOS tree and VoiceOver. For the leases of the VMs, read `docs/information/vm-rules.md`. For the macOS VM, read also `docs/information/vm-macos.md`.

## Decisions of the owner

- The owner accepts `tools/readwyn-vm ax actionless` as the check for Switch Control: the command must find no control without an action. A real scan cannot run in the macOS VM. There, Switch Control scans only its own Home panel and never enters the window of an app, also not of Finder or Safari. The guest causes this, so do not look for a fault in the tree of Readwyn.
- The owner ended the robot users: AI agents that tried the app through Orca to find accessibility faults. Do not start such a run again. The speech checks (`tools/readwyn-linux speech check`) replay their key sequences without an agent, and run only when the owner asks.
- When you judge a transcript of a speech check or of a robot user, report only what Readwyn does wrong. Speech or behaviour that Orca 46 itself causes is not a finding, because Readwyn cannot change it (the owner, 2026-12-02).

## Speech of Orca that is not a fault of Readwyn

- Orca speaks the name of each pressed key ("tab", "left control") and says "Readwyn", the window, when a dialog receives the focus.
- Orca 46 never says "selected" for a focused page tab, and gives its place in the row only on Where Am I. If the user presses Space or Return on the tab that already shows, Orca is silent.
- Orca 46 speaks a plain menu item without a role, and gives its place only on Where Am I.
- If Orca does not say the place of a menu item, a radio button, or a push button, treat it as a fault only if the user needs the place and Readwyn offers no other way to hear it.
- When a dialog opens, Orca 46 sometimes skips the description of the control that gets the focus, such as "1 of 2" on a radio button. Before you report a missing description, check it with Where Am I.
- If a dialog closes and the focus returns to a link of the page, Orca 46 is silent, although it follows the focus. It speaks again at the next Tab or Shift-Tab.
- If the user types over selected text, Orca itself announces "Selection deleted.". With less than about 50 ms between keys, this comes several letters late. It does not mean that Readwyn lost text.
- Flat review speaks the text of a link in a document twice, because AccessKit gives no placeholder character for a child object. Readwyn does not repair this, nor the late "Selection deleted.". Do not search the accessibility tree of Readwyn for a duplicate node.
- If Shift with an arrow key changes a text selection, Orca speaks a letter with "selected" or "unselected", for example "I unselected". This is not a stray text of Readwyn.
- If the page of the reader receives the focus, Orca speaks only the drawn line that holds the caret. That speech can begin or end inside a sentence.
- If the user presses Down during Say All, Orca answers "Not presenting text because SayAll is active". Stop Say All with Ctrl before you check the caret keys.
- Say All of Orca speaks only the text of the document. If it gives the words of a display formula and stays silent about the numerator and the other part groups, that is expected and not a fault of the app.
- Orca 46 does its braille work at every caret move, even with no braille display, and reads the full document text three times for it (about 20 ms each at 650,000 characters). It also empties its event queue after a page turn before it handles the caret. With keys about 0.3 s apart, it can therefore speak a later line. This delay is in Orca, not in Readwyn.

## Speech checks with Orca

- In `tools/linux-driver/speech/checks.json`, write each expected text as Orca speaks it. Orca puts the state of a menu or panel button before its role: "Filter collapsed push button". A percent has a narrow no-break space before the sign, so expect only the number.
- Put an expectation on the step that can cause the speech. Speech that typing causes, such as a count of results, belongs to the `type` step: the check waits for silence after each step, so a later `wait` step hears nothing. The speech of a device read can come in the key step or later: add a wait, then press `KP_Enter` (Where Am I) and check the focused control.
- Flat review goes across the whole window row by row: one line joins all nodes at the same height, the sidebar included. If a check must show that a hidden node is gone, make it test the line where that node was.
- On a two-page spread, flat review mixes a left line with the right line at the same height. Check the reading order of a page with Say All or the arrow keys, not with flat review.
- After a page turn, flat review still holds the old window and says "blank". Start flat review again before you judge the new page.
- If a speech check fails with "(nothing)" at every step after some point, look at the end of the Orca log. If the log stops there, inside a key event, Orca itself stalled. Run the check again before you search for a fault in the app.
- GNOME starts Orca at login while the gsettings key `org.gnome.desktop.a11y.applications screen-reader-enabled` is true. If a check in the desktop session of the Linux VM starts its own Orca, set the key to false before that boot, and set it back to true after the check.
- If a script sends keys with `GenerateKeyboardEvent` of the accessibility bus, Orca can miss KP_Add (Say All), although the flat review keys KP_8, KP_5, and KP_2 arrive. For a reliable Say All, set `keyboardLayout` 2 and the Orca key Caps_Lock in `~/.local/share/orca/user-settings.conf`, and send Caps_Lock with semicolon (key codes 66 and 47). Restore the desktop layout after the check.
- In that laptop layout, the keypad keys go to Readwyn: KP_9 turns the page back. For flat review, send Caps_Lock (key code 66) with U, I, or O (30, 31, 32) for the previous, current, or next line.

## Checks with VoiceOver in the macOS VM

- Before a script can control VoiceOver, allow AppleScript: run `defaults write com.apple.VoiceOver4/default SCREnableAppleScript -bool YES`, create `/private/var/db/Accessibility/.VoiceOverAppleScriptEnabled`, and start VoiceOver with `VoiceOverStarter`. Then `osascript` reads the speech (`content of last phrase`) and the item at the cursor (`text under cursor of vo cursor`). To enter a group, use `tell vo cursor to move into item`.
- The first `osascript` call to VoiceOver through `tart exec` opens a permission dialog that takes the focus. A dialog that closes without an answer stores a refusal, and later calls can hang. Close the dialog. Then, in the system and the user `TCC.db` (`Library/Application Support/com.apple.TCC/`), give `tart-guest-agent` and `/usr/bin/osascript` a `kTCCServiceAppleEvents` row with `auth_value` 2 and `indirect_object_identifier` `com.apple.VoiceOver`, and run `killall tccd`.
- Read `content of last phrase` about 0.4 s after the command. If you wait longer, the property holds the hint of VoiceOver and not the words about the item.
- To poll the speech of VoiceOver in `readwyn-vm` (`content of last phrase`), run the whole loop inside the guest under a single `tart exec`. If the host polls instead, about four `tart exec` calls per second stop the VM with "Internal Virtualization error".
- Do not use the Commander command "move voiceover cursor to mouse pointer" to reach page content. It fails on an element without a name and on a page that is not visible. Step with `tell vo cursor to move right` until the text under the cursor starts with the wanted line.
- AppleScript has no direct command for the heading key of VoiceOver (VO-Command-H). Use its commander: `tell application id "com.apple.VoiceOver" to tell commander to perform command "find next heading"`. Other names that work: "find next image", "find next list", "find next table", "click mouse", "move mouse pointer to voiceover cursor".
- The voice rotor of VoiceOver (⌃⌥⌘⇧→) does not react to `tools/readwyn-vm ax syskey`, although the normal rotor does.
- To find which voice VoiceOver uses, run `log stream --predicate 'process == "VoiceOver" AND category == "AXTTSCommon"'` in the guest. The line `BFMakeVoiceSpecForIdentifierString:` names the voice.
- VoiceOver in the VM speaks text of every language with its primary voice, even with "Detect Languages" on and a French voice added. Safari shows the same, so this is a limit of the guest and no fault of the accessibility tree of Readwyn. The VM cannot prove a language switch of VoiceOver.
- To run Accessibility Inspector, first add `com.apple.AccessibilityInspector` (`client_type` 0) to the Accessibility rows of the system TCC database. Start it from `Contents/Applications/` of the Xcode bundle. With `ryn-ax-probe --name "Accessibility Inspector"`, `press audit` opens the audit tab and `press "Run Audit"` audits the current screen of Readwyn. The "Audit N" rows count the warnings. The target chooser ignores AXPress: choose `readwyn (PID)` in its submenu with `move X Y` and `click X Y` of the probe.
- During continuous reading, VoiceOver sets the keyboard focus on each link that it reads, then returns it to the page (its option "keyboard focus follows the VoiceOver cursor"). So a focus on a link in the reader does not prove that the user pressed Tab.

## Checks with NVDA and Narrator in a Windows VM

- Start NVDA with `tools/readwyn-windows run powershell -Command "Start-Process 'C:\Program Files\NVDA\nvda.exe' -ArgumentList '--log-file=C:\work\nvda.log','--log-level=10'"`: `run` waits for its command, so do not start `nvda.exe` directly. Then read the `Speaking [` lines of that log with `exec`, one line for each utterance. No other output shows what NVDA said, and the lines need `--log-level=10`.
- Narrator writes no log of its speech, so check the place of its focus box in a `shot`. Stop NVDA before you start Narrator. Close the welcome dialog of the screen reader before you click in the taskbar, because the taskbar buttons move when the dialog closes.
