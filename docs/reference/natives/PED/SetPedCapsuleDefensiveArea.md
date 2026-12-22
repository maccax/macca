---
name: SetPedCapsuleDefensiveArea
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedCapsuleDefensiveArea

Sets a vertical defensive area around the point for the ped.

```lua
SetPedCapsuleDefensiveArea(ped: Ped, position: vector3, radius: number, height: number, areaOption: boolean, alternate: boolean, updateAnimal: boolean): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `position` (vector3): World position.
- `radius` (number): Positive area radius.
- `height` (number): Positive full height, centered vertically on the point.
- `areaOption` (boolean): Area option applied after creation.
- `alternate` (boolean): Selects the alternate area slot.
- `updateAnimal` (boolean): Also requests an update for eligible animals.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedCapsuleDefensiveArea(PlayerPedId(), GetEntityCoords(PlayerPedId()), 1.0, 1.0, true, true, true)
```
