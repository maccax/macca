---
name: GetControlHowLongAgo
kind: native
category: PAD
status: stable
confidence: strong
---

# GetControlHowLongAgo

Measures elapsed time since the input group's recorded activity.

```lua
GetControlHowLongAgo(controlGroup: integer): integer
```

## Parameters

- `controlGroup` (integer): Input group index. Groups 0 and 1 have distinct routes. Group 2 uses the fallback route. Observed literals include 0, 1.

## Returns

Elapsed time in milliseconds since the group's last recorded input activity.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetControlHowLongAgo(0))
```

See also: GetControlUnboundNormal, IsUsingKeyboardAndMouse, StopControlShake
