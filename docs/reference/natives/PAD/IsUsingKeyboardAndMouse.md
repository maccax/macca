---
name: IsUsingKeyboardAndMouse
kind: native
category: PAD
status: stable
confidence: verified
---

# IsUsingKeyboardAndMouse

Reports keyboard-and-mouse use as false in the current version.

```lua
IsUsingKeyboardAndMouse(): boolean
```

## Parameters

- None.

## Returns

Always false in this build, independently of the active input device.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsUsingKeyboardAndMouse())
```

See also: StopControlShake, GetControlUnboundNormal, GetControlHowLongAgo
