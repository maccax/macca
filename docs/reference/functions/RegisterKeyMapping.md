---
name: RegisterKeyMapping
kind: function
category: PAD
status: stable
confidence: verified
---

# RegisterKeyMapping

Binds a key, a mouse button or a pad button to a command. A command that starts with + also has a counterpart that starts with -, run on release.

```lua
RegisterKeyMapping(commandName: string, description: string, device: string, keyName: string): void
```

## Parameters

- `commandName` (string): Command name as one word.
- `description` (string): What the command does, as the player reads it in the Settings menu, in 80 characters at most.
- `device` (string): 'keyboard', 'mouse_button', 'mouse_wheel' or 'pad_digitalbutton'.
- `keyName` (string): The default key: 'F6', 'E', 'LMENU' on the keyboard; 'MOUSE_LEFT', 'MOUSE_RIGHT', 'MOUSE_MIDDLE', 'MOUSE_EXTRABTN1', 'MOUSE_EXTRABTN2'; 'IOM_WHEEL_UP', 'IOM_WHEEL_DOWN'; 'DPAD_UP', 'A', 'B', 'X', 'Y', 'LB', 'RB', 'LT', 'RT', 'LS', 'RS', 'MENU', 'VIEW' on the pad. An empty text: none, the player chooses one in the settings.

## Returns

No return value.

## Notes

Client only. The player can change the key: the game's Settings menu has a tab, "Server key bindings", with the keys of every resource and your description of each; the choice is kept on their computer for this server. To write the key on a page, ask GetKeyMappingKey. Seen in game on 21/12/2026. One key per device for each command: call it once for the keyboard and once for the pad. The game receives the key too: to keep it for yourself, use DisableControlAction. Nothing runs while the console is open or a page has the focus. The names LUP_INDEX, RDOWN_INDEX, L1_INDEX and the others work for the pad. The pad and the mouse need a launcher that passes their buttons on (bridge-host, version 6).

## Example

```lua
RegisterCommand('showclock', function() print(GetClockHours()) end, false)
RegisterKeyMapping('showclock', 'Show the clock', 'keyboard', 'F6')
RegisterKeyMapping('showclock', 'Show the clock', 'pad_digitalbutton', 'DPAD_UP')
```

See also: RegisterCommand, ExecuteCommand, IsControlJustPressed, DisableControlAction
