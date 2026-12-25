---
name: AddScenarioBlockingVolume
kind: native
category: PED
status: stable
confidence: verified
---

# AddScenarioBlockingVolume

Creates a scenario blocking area from a volume and a flag mask.

```lua
AddScenarioBlockingVolume(volumeId: integer, flags: integer): integer
```

## Parameters

- `volumeId` (integer): Handle of an existing spatial volume.
- `flags` (integer): Blocking-area mask. Only the low ten bits are retained (0-1023). Observed values include 68, 71.

## Returns

Blocking-area identifier, or -1 for an unresolved volume.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Macca removes the area when your resource stops.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
print(AddScenarioBlockingVolume(zone, 0))
```

See also: RemoveScenarioBlockingArea, IsScenarioBlockingAreaValid
