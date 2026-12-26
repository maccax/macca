---
name: UnregisterScenarioVolume
kind: native
category: STREAMING
status: stable
confidence: strong
---

# UnregisterScenarioVolume

Removes the first matching scenario registration for this volume ID. The volume itself remains available.

```lua
UnregisterScenarioVolume(volumeId: integer): void
```

## Parameters

- `volumeId` (integer): Identifier of an existing volume.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UnregisterScenarioVolume(0)
```
