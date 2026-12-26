---
name: UnlinkPlayerCompanion
kind: native
category: PED
status: experimental
confidence: strong
---

# UnlinkPlayerCompanion

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests removal of a companion link between the player and another ped.

```lua
UnlinkPlayerCompanion(firstPed: Ped, secondPed: Ped, pairOption: boolean, groupOption: boolean): void
```

## Parameters

- `firstPed` (Ped): First ped in the pair.
- `secondPed` (Ped): Second ped in the pair, different from the first.
- `pairOption` (boolean): First link option, both true and false observed.
- `groupOption` (boolean): Second link option, exact effect not confirmed yet.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
local me = PlayerPedId()
local other = CreatePed(4, 's_m_x_di_privatesecurity_00', GetEntityCoords(me) + vector3(2.0, 0.0, 0.0), 0.0)
LinkPlayerCompanion(me, other, true, true)
UnlinkPlayerCompanion(me, other, true, true)
```
