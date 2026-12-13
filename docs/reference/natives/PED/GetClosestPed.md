---
name: GetClosestPed
kind: native
category: PED
status: experimental
confidence: guess
---

# GetClosestPed

Searches for the closest matching ped and writes its reference.

```lua
GetClosestPed(position: vector3, radius: number, searchOptionA: boolean, searchOptionB: boolean, outPed: out<Ped>, searchOptionC: boolean, searchOptionD: boolean, searchOptionE: boolean, searchOptionF: boolean): boolean
```

## Parameters

- `position` (vector3): World coordinates of the point, in world distance units.
- `radius` (number): Radius measured from the supplied centre, in world distance units.
- `searchOptionA` (boolean): Additional search a switch. The effect of each state is unresolved.
- `searchOptionB` (boolean): Additional search b switch. The effect of each state is unresolved.
- `outPed` (out<Ped>): Writable storage for the closest matching ped reference.
- `searchOptionC` (boolean): Additional search c switch. The effect of each state is unresolved.
- `searchOptionD` (boolean): Additional search d switch. The effect of each state is unresolved.
- `searchOptionE` (boolean): Additional search e switch. The effect of each state is unresolved.
- `searchOptionF` (boolean): Additional search f switch. The effect of each state is unresolved.

## Returns

true if the lookup succeeds. Read the separate output only for a successful lookup.

## Notes

Native contract only. The Lua binding cannot supply the required writable storage.

## Example

```lua
-- Writable storage is required by GetClosestPed.
```
