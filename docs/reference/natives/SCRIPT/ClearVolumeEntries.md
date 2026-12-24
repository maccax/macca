---
name: ClearVolumeEntries
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# ClearVolumeEntries

Clears the volume's key collection while preserving the component's other collections.

```lua
ClearVolumeEntries(volumeId: uint32): void
```

## Parameters

- `volumeId` (uint32): ID of the volume whose collection is being cleared.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
ClearVolumeEntries(zone)
```
