---
name: SetPedSwitchAngles
kind: native
category: STREAMING
status: experimental
confidence: verified
---

# SetPedSwitchAngles

Sets two view angles for the switch between peds.

```lua
SetPedSwitchAngles(heading: number, angle: number): void
```

## Parameters

- `heading` (number): Horizontal angle in radians.
- `angle` (number): Second angle passed unchanged, units not confirmed yet.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetPedSwitchAngles(heading, angle)
```
