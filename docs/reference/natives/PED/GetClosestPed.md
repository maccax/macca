---
name: GetClosestPed
kind: native
category: PED
status: stable
confidence: strong
---

# GetClosestPed

Searches for the closest matching ped and writes its reference.

```lua
GetClosestPed(position: vector3, radius: number, searchOptionA: boolean = false, searchOptionB: boolean = false, searchOptionC: boolean = false, searchOptionD: boolean = false, searchOptionE: boolean = false, searchOptionF: boolean = false): (boolean, Ped)
```

## Parameters

- `position` (vector3): World coordinates of the point, in world distance units.
- `radius` (number): Radius measured from the supplied centre, in world distance units.
- `searchOptionA` (boolean): Additional search a switch. The effect of each state is unresolved.
- `searchOptionB` (boolean): Additional search b switch. The effect of each state is unresolved.
- `searchOptionC` (boolean): Additional search c switch. The effect of each state is unresolved.
- `searchOptionD` (boolean): Additional search d switch. The effect of each state is unresolved.
- `searchOptionE` (boolean): Additional search e switch. The effect of each state is unresolved.
- `searchOptionF` (boolean): Additional search f switch. The effect of each state is unresolved.

## Returns

- `found` (boolean): True if the lookup succeeds. Read the separate output only for a successful lookup.
- `outPed` (Ped): Nearest matching ped or zero.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the nearest character, within ten metres
local found, ped = GetClosestPed(GetEntityCoords(PlayerPedId()), 10.0, true, true, true, true, true, true)
if found then print(GetEntityModel(ped)) end
```
