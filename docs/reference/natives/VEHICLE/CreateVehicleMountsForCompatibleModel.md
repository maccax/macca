---
name: CreateVehicleMountsForCompatibleModel
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# CreateVehicleMountsForCompatibleModel

Enables carrier mounts if the model meets the requirements.

```lua
CreateVehicleMountsForCompatibleModel(carrier: Entity): void
```

## Parameters

- `carrier` (Entity): Carrier vehicle equipped for this link.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
CreateVehicleMountsForCompatibleModel(car)
```
