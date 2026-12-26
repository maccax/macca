---
name: RegisterAntiGriefVolume
kind: native
category: HUD
status: experimental
confidence: strong
---

# RegisterAntiGriefVolume

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Registers an existing volume in the local player's anti-grief list.

```lua
RegisterAntiGriefVolume(volume: integer): void
```

## Parameters

- `volume` (integer): Existing volume ID.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
RegisterAntiGriefVolume(volume)
```
