---
name: SetVehicleModelIsSuppressed
kind: native
category: MISC
status: experimental
confidence: strong
---

# SetVehicleModelIsSuppressed

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
SetVehicleModelIsSuppressed('akane', true)
```
