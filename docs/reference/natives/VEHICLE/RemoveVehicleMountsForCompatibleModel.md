---
name: RemoveVehicleMountsForCompatibleModel
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# RemoveVehicleMountsForCompatibleModel

Disables the carrier mounts after checking model compatibility.

```lua
RemoveVehicleMountsForCompatibleModel(carrier: Entity): void
```

## Parameters

- `carrier` (Entity): Carrier vehicle equipped for this link.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- carrier: a vehicle that carries another one
RemoveVehicleMountsForCompatibleModel(carrier)
```
