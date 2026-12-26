---
name: GetVehicleIndexInLinkChain
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# GetVehicleIndexInLinkChain

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the vehicle index along the chain. The first link is zero. Returns -1 if absent.

```lua
GetVehicleIndexInLinkChain(vehicle: Vehicle, targetVehicle: Vehicle, maxLinks: integer): integer
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `targetVehicle` (Vehicle): Vehicle to locate in the chain.
- `maxLinks` (integer): Maximum links to follow. Nonpositive values effectively remove the limit.

## Returns

Returns the vehicle index along the chain. The first link is zero. Returns -1 if absent.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetVehicleIndexInLinkChain(vehicle, targetVehicle, maxLinks)
```
