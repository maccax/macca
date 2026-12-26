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

- `position` (vector3): World coordinates of the point, in metres.
- `radius` (number): Radius measured from the supplied centre, in metres.
- `searchOptionA` (boolean): Additional search a switch. What each state does is not known yet.
- `searchOptionB` (boolean): Additional search b switch. What each state does is not known yet.
- `searchOptionC` (boolean): Additional search c switch. What each state does is not known yet.
- `searchOptionD` (boolean): Additional search d switch. What each state does is not known yet.
- `searchOptionE` (boolean): Additional search e switch. What each state does is not known yet.
- `searchOptionF` (boolean): Additional search f switch. What each state does is not known yet.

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
