---
name: IsInputDisabled
kind: function
category: PAD
status: stable
confidence: strong
---

# IsInputDisabled

Tells what the player used last.

```lua
IsInputDisabled(group: integer): boolean
```

## Parameters

- `group` (integer): 0, 1 or 2: read and ignored.

## Returns

true with the keyboard and the mouse, false with a controller.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
print(IsInputDisabled(2))
```

See also: IsUsingKeyboardAndMouse
