---
name: AddFleeTargetCoords
kind: native
category: TASK
status: stable
confidence: strong
---

# AddFleeTargetCoords

Adds a position to avoid to the current flee task. A positive value sets its duration in seconds.

```lua
AddFleeTargetCoords(ped: Ped, position: vector3, durationSeconds: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `position` (vector3): World position in x, y, z order.
- `durationSeconds` (number): Duration in seconds.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- a ped who is running away also avoids this place, for ten seconds
local function avoidThis(ped, place)
    AddFleeTargetCoords(ped, place, 10.0)
end
```
