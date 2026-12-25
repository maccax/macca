---
name: DoesMessageHaveAction
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# DoesMessageHaveAction

Checks whether the message provides at least one action target.

```lua
DoesMessageHaveAction(descriptor: bytes[16]): boolean
```

## Parameters

- `descriptor` (bytes[16]): Full 16-byte message reference.

## Returns

Checks whether the message provides at least one action target.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- descriptor: full 16-byte message reference
print(DoesMessageHaveAction(descriptor))
```
