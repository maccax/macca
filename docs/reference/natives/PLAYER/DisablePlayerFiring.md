---
name: DisablePlayerFiring
kind: native
category: PLAYER
status: stable
confidence: verified
---

# DisablePlayerFiring

Requests firing suppression for the current player.

```lua
DisablePlayerFiring(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DisablePlayerFiring()
```
