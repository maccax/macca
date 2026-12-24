---
name: SetScriptCameraFlags
kind: native
category: CAM
status: stable
confidence: strong
---

# SetScriptCameraFlags

Enables or clears selected camera-state flags for the active script context. Only the five lowest bits select flags.

```lua
SetScriptCameraFlags(mask: integer = 1, enabled: boolean): void
```

## Parameters

- `mask` (integer): Each set bit selects one flag to change.
- `enabled` (boolean): True requests the enabled state and false the disabled state.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the first flag on, then off
SetScriptCameraFlags(1, true)
SetScriptCameraFlags(1, false)
```

See also: RenderScriptCams, ClearGameplayCamScriptState
