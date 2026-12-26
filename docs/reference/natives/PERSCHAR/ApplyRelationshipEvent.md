---
name: ApplyRelationshipEvent
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# ApplyRelationshipEvent

Processes a defined character relationship event.

```lua
ApplyRelationshipEvent(eventKey: Hash): void
```

## Parameters

- `eventKey` (Hash): Registered relationship event key.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ApplyRelationshipEvent(eventKey)
```
