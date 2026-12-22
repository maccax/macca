---
name: RegisterFilteredTargetsInArea
kind: native
category: PED
status: stable
confidence: strong
---

# RegisterFilteredTargetsInArea

Registers targets near a point and can restrict them to players.

```lua
RegisterFilteredTargetsInArea(ped: Ped, position: vector3, radius: number, filterFlags: uint32, registerAlso: boolean): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `position` (vector3): World position.
- `radius` (number): Positive area radius.
- `filterFlags` (uint32): Mask 1 skips classes 1 through 5. Mask 2 keeps players.
- `registerAlso` (boolean): Also requests secondary registration if available.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RegisterFilteredTargetsInArea(PlayerPedId(), GetEntityCoords(PlayerPedId()), 1.0, 0, true)
```
