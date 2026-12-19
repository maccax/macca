---
name: GetEntityHeight
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetEntityHeight

Returns a height at the specified sample point, in world distance units.

```lua
GetEntityHeight(entity: Entity, position: vector3, atTop: boolean = true, worldSpace: boolean = true): number
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `position` (vector3): World position in metres, ordered x, y, z.
- `atTop` (boolean): Selects a height sampling convention. Interpretation of each switch in isolation remains unconfirmed. Observed values (1).
- `worldSpace` (boolean): Selects a height sampling convention. Interpretation of each switch in isolation remains unconfirmed. Observed values (1).

## Returns

A height at the specified sample point, in world distance units.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntityHeight(PlayerPedId(), GetEntityCoords(PlayerPedId())))
```
