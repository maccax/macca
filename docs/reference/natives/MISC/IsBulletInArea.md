---
name: IsBulletInArea
kind: native
category: MISC
status: stable
confidence: strong
---

# IsBulletInArea

Checks for bullets in a spherical region with an optional ownership filter.

```lua
IsBulletInArea(center: vector3, radius: number, playerOnly: boolean): boolean
```

## Parameters

- `center` (vector3): World-space location as x, y and z in world distance units.
- `radius` (number): Search or effect radius in world distance units, measured from the center.
- `playerOnly` (boolean): Candidate ownership filter restricting the query to the player.

## Returns

Checks for bullets in a spherical region with an optional ownership filter.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsBulletInArea(GetEntityCoords(PlayerPedId()), 1.0, true))
```
