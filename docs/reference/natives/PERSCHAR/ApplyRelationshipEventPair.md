---
name: ApplyRelationshipEventPair
kind: native
category: PERSCHAR
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
-- eventKey: first event key
-- contextKey: second code supplied with the event
ApplyRelationshipEventPair(eventKey, contextKey)
```
