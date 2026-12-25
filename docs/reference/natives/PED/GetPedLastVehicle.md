---
name: GetPedLastVehicle
kind: native
category: PED
status: experimental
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

Returns the ped's stored last vehicle or a null handle.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetPedLastVehicle(PlayerPedId()))
```
