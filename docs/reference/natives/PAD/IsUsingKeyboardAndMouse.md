---
name: IsUsingKeyboardAndMouse
kind: native
category: PAD
status: experimental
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

Client only.

See also: StopControlShake, GetControlUnboundNormal, GetControlHowLongAgo
