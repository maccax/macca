---
name: SetEventGroupTrackingEnabled
kind: native
category: CAM
status: stable
confidence: strong
---

# SetEventGroupTrackingEnabled

Updates tracking for a key in the current context and forwards the activation request.

```lua
SetEventGroupTrackingEnabled(key: integer, enabled: boolean): void
```

## Parameters

- `key` (integer): Key to add to or remove from tracking.
- `enabled` (boolean): True requests the enabled state and false the disabled state.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEventGroupTrackingEnabled(0, true)
```
