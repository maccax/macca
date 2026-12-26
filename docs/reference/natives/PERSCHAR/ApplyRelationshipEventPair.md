---
name: ApplyRelationshipEventPair
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# ApplyRelationshipEventPair

Processes a relationship event with a second context key.

```lua
ApplyRelationshipEventPair(eventKey: Hash, contextKey: Hash): void
```

## Parameters

- `eventKey` (Hash): First event key.
- `contextKey` (Hash): Second code supplied with the event.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ApplyRelationshipEventPair(eventKey, contextKey)
```
