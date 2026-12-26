---
name: GetPedLastVehicle
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedLastVehicle

Returns the ped's stored last vehicle or a null handle.

```lua
GetPedLastVehicle(ped: Ped): Entity
```

## Parameters

- `ped` (Ped): Ped in the world.

## Returns

The ped's last recorded vehicle, or a null handle.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedLastVehicle(PlayerPedId()))
```
