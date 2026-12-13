---
name: SetFocusPosAndVel
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# SetFocusPosAndVel

Moves the streaming focus to a position with an expected velocity.

```lua
SetFocusPosAndVel(position: vector3, velocity: vector3): void
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `velocity` (vector3): Velocity vector used to anticipate streaming around the focus. The time base is unconfirmed.

## Returns

No direct return value.

## Notes

Client only.

See also: ClearFocus, SetFocusEntity
