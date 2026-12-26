---
name: UnregisterScenarioVolume
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# UnregisterScenarioVolume

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Removes the first matching scenario registration for this volume ID. The volume itself remains available.

```lua
UnregisterScenarioVolume(volumeId: integer): void
```

## Parameters

- `volumeId` (integer): Identifier of an existing volume.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeId: identifier of an existing volume
UnregisterScenarioVolume(volumeId)
```
