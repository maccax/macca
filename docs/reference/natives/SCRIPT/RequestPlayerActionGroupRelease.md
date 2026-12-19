---
name: RequestPlayerActionGroupRelease
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# RequestPlayerActionGroupRelease

Requests release of a player action group through a separate callback from the one used for individual actions.

```lua
RequestPlayerActionGroupRelease(groupId: integer): void
```

## Parameters

- `groupId` (integer): Player action group being released.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RequestPlayerActionGroupRelease(0)
```
