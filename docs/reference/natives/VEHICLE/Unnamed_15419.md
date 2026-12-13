---
name: Unnamed_15419
kind: native
category: VEHICLE
status: experimental
confidence: probable
---

# Unnamed_15419

Resolves a vehicle and a ped and updates a managed output on the successful path.

```lua
Unnamed_15419(vehicle: Vehicle, ped: Ped, result: output pointer): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose component is accessed.
- `ped` (Ped): Ped whose component is accessed.
- `result` (output pointer): Writable caller-owned storage. Its layout must match the operation.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

A typed binding with caller-owned storage is required.

Nobody knows its real name yet: `Unnamed_15419` is a placeholder. An idea? Open an issue.
