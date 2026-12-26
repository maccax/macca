---
name: AddEntityToPedConfig
kind: native
category: PED
status: experimental
confidence: strong
---

# AddEntityToPedConfig

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Adds an entity to the ped configuration. Its effect on reactions is not confirmed yet.

```lua
AddEntityToPedConfig(ped: Ped, entity: Entity): void
```

## Parameters

- `ped` (Ped): Ped in the world.
- `entity` (Entity): Entity in the world.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
local me = PlayerPedId()
local other = CreatePed(4, 's_m_x_di_privatesecurity_00', GetEntityCoords(me) + vector3(2.0, 0.0, 0.0), 0.0)
AddEntityToPedConfig(other, me)
```
