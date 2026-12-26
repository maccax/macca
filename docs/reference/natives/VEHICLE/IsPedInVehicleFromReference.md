---
name: IsPedInVehicleFromReference
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# IsPedInVehicleFromReference

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the referenced ped currently occupies a vehicle.

```lua
IsPedInVehicleFromReference(object: bytes[8]): boolean
```

## Parameters

- `object` (bytes[8]): Internal reference holding a live pointer.

## Returns

Checks whether the referenced ped currently occupies a vehicle.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
IsPedInVehicleFromReference(object)
```
