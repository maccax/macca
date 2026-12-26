---
name: TriggerRelationshipBreakdown
kind: native
category: PLAYER
status: stable
confidence: verified
---

# TriggerRelationshipBreakdown

Triggers a relationship breakdown, resets points and state to zero, and blocks ordinary changes to both.

```lua
TriggerRelationshipBreakdown(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TriggerRelationshipBreakdown()
```
