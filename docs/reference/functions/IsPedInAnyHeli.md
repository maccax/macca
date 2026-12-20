---
name: IsPedInAnyHeli
kind: function
category: PED
status: stable
confidence: verified
---

# IsPedInAnyHeli

Tells whether a ped is in a helicopter.

```lua
IsPedInAnyHeli(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): The ped.

## Returns

true in a helicopter.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
print(IsPedInAnyHeli(PlayerPedId()))
```

See also: GetVehiclePedIsIn
