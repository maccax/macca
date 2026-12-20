---
name: IsPedInAnyPlane
kind: function
category: PED
status: stable
confidence: verified
---

# IsPedInAnyPlane

Tells whether a ped is in a plane.

```lua
IsPedInAnyPlane(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): The ped.

## Returns

true in a plane.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
print(IsPedInAnyPlane(PlayerPedId()))
```

See also: GetVehiclePedIsIn
