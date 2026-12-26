---
name: ArePedsCompanions
kind: native
category: PED
status: experimental
confidence: strong
---

# ArePedsCompanions

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether two different peds share a companion link.

```lua
ArePedsCompanions(firstPed: Ped, secondPed: Ped): boolean
```

## Parameters

- `firstPed` (Ped): First ped in the pair.
- `secondPed` (Ped): Second ped in the pair, different from the first.

## Returns

Checks whether two different peds share a companion link.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
local me = PlayerPedId()
local other = CreatePed(4, 's_m_x_di_privatesecurity_00', GetEntityCoords(me) + vector3(2.0, 0.0, 0.0), 0.0)
print(ArePedsCompanions(me, other))
```
