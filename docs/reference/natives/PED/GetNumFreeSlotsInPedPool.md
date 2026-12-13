---
name: GetNumFreeSlotsInPedPool
kind: native
category: PED
status: stable
confidence: strong
---

# GetNumFreeSlotsInPedPool

Returns the number of free ped slots in the population pool.

```lua
GetNumFreeSlotsInPedPool(): uint32
```

## Returns

The number of free ped slots in the population pool.

## Notes

Client only.

## Example

```lua
print(GetNumFreeSlotsInPedPool())
```

See also: SetPedSegmentDensityMultiplierThisFrame, IsInstantlyFillPedPopulationFinished
