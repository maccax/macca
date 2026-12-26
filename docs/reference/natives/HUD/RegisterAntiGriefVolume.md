---
name: RegisterAntiGriefVolume
kind: native
category: HUD
status: stable
confidence: strong
---

# RegisterAntiGriefVolume

Registers an existing volume in the local player's anti-grief list.

```lua
RegisterAntiGriefVolume(volume: integer): void
```

## Parameters

- `volume` (integer): Existing volume ID.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RegisterAntiGriefVolume(0)
```
