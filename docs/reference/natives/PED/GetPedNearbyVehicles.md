---
name: GetPedNearbyVehicles
kind: native
category: PED
status: experimental
confidence: guess
---

# GetPedNearbyVehicles

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Collects nearby vehicles into a caller-supplied buffer.

```lua
GetPedNearbyVehicles(ped: Ped, outVehicles: inout<Vehicle[]>): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `outVehicles` (inout<Vehicle[]>): Writable collection for nearby vehicle references.

## Returns

No return value.

## Notes

Native contract only. The Lua binding cannot supply the required writable storage.

## Example

```lua
-- Writable storage is required by GetPedNearbyVehicles.
```

See also: DoesEntityExist, IsEntityAPed
