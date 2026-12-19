---
name: Unnamed_14992
kind: native
category: VEHICLE
status: experimental
confidence: probable
---

# Unnamed_14992

Collects vehicle part-group data into a managed output for the supplied part-group hash.

```lua
Unnamed_14992(vehicle: Vehicle, partGroupHash: Hash, result: output pointer): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose component is accessed.
- `partGroupHash` (Hash): 32-bit name hash. Observed: Tyres (0x85BE39BE), engines (0xC647B0E0).
- `result` (output pointer): Writable caller-owned storage. Its layout must match the operation.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

A typed binding with caller-owned storage is required.

Nobody knows its real name yet: `Unnamed_14992` is a placeholder. An idea? Open an issue.
