---
name: AddScenarioBlockingVolume
kind: native
category: PED
status: experimental
confidence: probable
---

# AddScenarioBlockingVolume

Creates a scenario blocking area from a volume and a flag mask.

```lua
AddScenarioBlockingVolume(volumeId: integer, flags: integer): integer
```

## Parameters

- `volumeId` (integer): Handle of an existing spatial volume.
- `flags` (integer): Blocking-area mask. Only the low ten bits are retained (0 to 1023). Observed values include 68, 71.

## Returns

Blocking-area identifier, or -1 for an unresolved volume.

## Notes

Experimental.

See also: RemoveScenarioBlockingArea, IsScenarioBlockingAreaValid
