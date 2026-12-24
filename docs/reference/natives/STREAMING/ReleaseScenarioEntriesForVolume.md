---
name: ReleaseScenarioEntriesForVolume
kind: native
category: STREAMING
status: stable
confidence: strong
---

# ReleaseScenarioEntriesForVolume

Removes or releases entries associated with an identifier in a scenario-related registry.

```lua
ReleaseScenarioEntriesForVolume(volumeId: integer): void
```

## Parameters

- `volumeId` (integer): Existing volume identifying the entries to release.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
ReleaseScenarioEntriesForVolume(zone)
```
