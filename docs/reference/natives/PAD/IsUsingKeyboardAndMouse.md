---
name: IsUsingKeyboardAndMouse
kind: native
category: PAD
status: stable
confidence: verified
---

# IsUsingKeyboardAndMouse

Tells what the player used last.

```lua
IsUsingKeyboardAndMouse(): boolean
```

## Parameters

- None.

## Returns

true with the keyboard and the mouse, false with a controller.

## Notes

Client only. Macca answers in place of the game, which always sees a controller.

## Example

```lua
print(IsUsingKeyboardAndMouse())
```

See also: StopControlShake, GetControlUnboundNormal, GetControlHowLongAgo
