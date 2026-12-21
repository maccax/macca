---
name: GetVehicleCarrierSlotCount
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleCarrierSlotCount

Returns the total number of carrier slots, including occupied slots.

```lua
GetVehicleCarrierSlotCount(carrier: Entity): integer
```

## Parameters

- `carrier` (Entity): Carrier vehicle equipped for this link.

## Returns

Returns the total number of carrier slots, including occupied slots.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleCarrierSlotCount(PlayerPedId()))
```
