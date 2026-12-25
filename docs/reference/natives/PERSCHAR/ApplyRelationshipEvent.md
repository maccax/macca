---
name: ApplyRelationshipEvent
kind: native
category: PERSCHAR
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
-- eventKey: registered relationship event key
ApplyRelationshipEvent(eventKey)
```
