---
name: IsUsingKeyboard
kind: function
category: PAD
status: stable
confidence: strong
---

# IsUsingKeyboard

Tells what the player used last.

```lua
IsUsingKeyboard(group: integer): boolean
```

## Parameters

- `group` (integer): 0, 1 or 2: read and ignored.

## Returns

true with the keyboard and the mouse, false with a controller.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
print(IsUsingKeyboard(2))
```

See also: IsUsingKeyboardAndMouse
