---
name: SetVehicleModelIsSuppressed
kind: native
category: MISC
status: stable
confidence: strong
---

# SetVehicleModelIsSuppressed

Requests that a model be excluded from ambient traffic or allowed again.

```lua
SetVehicleModelIsSuppressed(modelId: Model, enabled: boolean): void
```

## Parameters

- `modelId` (Model): Vehicle model ID.
- `enabled` (boolean): True to enable the setting, false to disable it.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleModelIsSuppressed('akane', true)
```
