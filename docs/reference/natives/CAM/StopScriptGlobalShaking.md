---
name: StopScriptGlobalShaking
kind: native
category: CAM
status: stable
confidence: verified
---

# StopScriptGlobalShaking

Stops global script camera shakes.

```lua
StopScriptGlobalShaking(immediate: boolean): void
```

## Parameters

- `immediate` (boolean): True to stop immediately, false to let the shake fade.

## Returns

No return value.

## Notes

Client only. Checked in game on 21/12/2026: the shake stops.

## Example

```lua
StopScriptGlobalShaking(true)
```
