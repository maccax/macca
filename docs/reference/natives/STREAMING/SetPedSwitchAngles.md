---
name: SetPedSwitchAngles
kind: native
category: STREAMING
status: experimental
confidence: verified
---

# SetPedSwitchAngles

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
