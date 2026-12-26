---
name: GetPedLastVehicle
kind: native
category: PED
status: experimental
confidence: strong
---

# GetPedLastVehicle

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
