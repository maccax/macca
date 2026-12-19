---
name: SetDisableSuperdummy
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetDisableSuperdummy

Changes whether the vehicle may use its simplified representation.

```lua
SetDisableSuperdummy(vehicle: Vehicle, disabled: boolean = true): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `disabled` (boolean): Suppresses the behaviour described here. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetDisableSuperdummy(GetVehiclePedIsUsing(PlayerPedId()))
```
