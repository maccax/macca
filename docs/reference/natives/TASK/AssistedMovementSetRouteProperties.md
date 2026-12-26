---
name: AssistedMovementSetRouteProperties
kind: native
category: TASK
status: stable
confidence: strong
---

# AssistedMovementSetRouteProperties

Changes the properties of an assisted movement route.

```lua
AssistedMovementSetRouteProperties(recordingId: integer, routeFlags: uint32): void
```

## Parameters

- `recordingId` (integer): 32-bit identifier for a waypoint recording. Use the same identifier for loading and playback.
- `routeFlags` (uint32): Option bits for this operation. The effect of each bit is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AssistedMovementSetRouteProperties(0, 0)
```
