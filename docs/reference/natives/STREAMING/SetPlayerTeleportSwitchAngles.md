---
name: SetPlayerTeleportSwitchAngles
kind: native
category: STREAMING
status: experimental
confidence: verified
---

# SetPlayerTeleportSwitchAngles

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets two view angles for a teleport switch. The first is adjusted by one turn if needed.

```lua
SetPlayerTeleportSwitchAngles(heading: number, angle: number): void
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
SetPlayerTeleportSwitchAngles(heading, angle)
```
