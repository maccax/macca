---
name: UpdatePlayerSwitchTargetFromCoords
kind: native
category: SCENARIO
status: experimental
confidence: strong
---

# UpdatePlayerSwitchTargetFromCoords

Changes where a change of character leads, from a position and a heading.

```lua
UpdatePlayerSwitchTargetFromCoords(destination: vector3, heading: number): void
```

## Parameters

- `destination` (vector3): Target world position.
- `heading` (number): Target heading in radians.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
UpdatePlayerSwitchTargetFromCoords(GetEntityCoords(PlayerPedId()), 1.0)
```
