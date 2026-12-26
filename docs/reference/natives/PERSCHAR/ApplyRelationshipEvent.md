---
name: ApplyRelationshipEvent
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# ApplyRelationshipEvent

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
