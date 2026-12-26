---
name: UpdatePlayerSwitchTargetFromCoords
kind: native
category: SCENARIO
status: experimental
confidence: strong
---

# UpdatePlayerSwitchTargetFromCoords

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
