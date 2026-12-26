---
name: TestWorldEventInstanceProperty
kind: native
category: EVENT
status: experimental
confidence: strong
---

# TestWorldEventInstanceProperty

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Tests a selected world event instance property. Returns false if the instance is missing.

```lua
TestWorldEventInstanceProperty(eventId: bytes[16], selector: integer): boolean
```

## Parameters

- `eventId` (bytes[16]): Full world event instance reference.
- `selector` (integer): Condition selector, zero and one observed.

## Returns

Tests a selected world event instance property. Returns false if the instance is missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- eventId: full world event instance reference
-- selector: condition selector, zero and one observed
print(TestWorldEventInstanceProperty(eventId, selector))
```
