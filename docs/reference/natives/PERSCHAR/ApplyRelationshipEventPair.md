---
name: ApplyRelationshipEventPair
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# ApplyRelationshipEventPair

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
