---
name: GetKeyMappingKey
kind: function
category: PAD
status: stable
confidence: verified
---

# GetKeyMappingKey

Returns the key that runs a command right now: the one the player chose in the game's settings, or yours.

```lua
GetKeyMappingKey(commandName: string, device: string): (string?, string?)
```

## Parameters

- `commandName` (string): The command given to RegisterKeyMapping, with its + if it has one.
- `device` (string): The device given to RegisterKeyMapping: 'keyboard', 'mouse_button', 'mouse_wheel' or 'pad_digitalbutton'.

## Returns

- `label` (string?): The key as the player reads it. nil: this command has no key on this device.
- `name` (string?): Its name, as RegisterKeyMapping takes it. nil: this key has no name there.

## Notes

Client only. The player can change the key while they play: ask each time you show it, not once at the start. The device is the one you declared: for a line of the keyboard, the player may have chosen a mouse button or the wheel. The label of a key of the keyboard comes from the player's Windows (ENTREE, EINGABE), whatever language they chose in Macca; the mouse, the wheel and the arrows of the pad follow the language of Macca. To draw a picture of the key, use the name.

## Example

```lua
RegisterCommand('showclock', function() print(GetClockHours()) end, false)
RegisterKeyMapping('showclock', 'Show the clock', 'keyboard', 'F6')

local label, name = GetKeyMappingKey('showclock', 'keyboard')
print(('Press %s (%s) to see the time'):format(label, name))
```

See also: RegisterKeyMapping, IsUsingKeyboardAndMouse
