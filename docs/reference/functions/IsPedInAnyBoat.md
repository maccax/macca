---
name: IsPedInAnyBoat
kind: function
category: PED
status: stable
confidence: strong
---

# IsPedInAnyBoat

Tells whether a ped is in a boat.

```lua
IsPedInAnyBoat(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): The ped.

## Returns

true in a boat.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
print(IsPedInAnyBoat(PlayerPedId()))
```

See also: GetVehiclePedIsIn
