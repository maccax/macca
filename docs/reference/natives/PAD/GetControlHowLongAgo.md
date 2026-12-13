---
name: GetControlHowLongAgo
kind: native
category: PAD
status: experimental
confidence: strong
---

# GetControlHowLongAgo

Measures elapsed time since the input group’s recorded activity.

```lua
GetControlHowLongAgo(controlGroup: integer): integer
```

## Parameters

- `controlGroup` (integer): Input group index. Groups 0 and 1 have distinct routes. Group 2 uses the fallback route. Observed literals include 0, 1.

## Returns

Elapsed time in milliseconds since the group’s last recorded input activity.

## Notes

Client only.

See also: GetControlUnboundNormal, IsUsingKeyboardAndMouse, StopControlShake
