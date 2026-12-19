---
name: TryGetGroupDisplayCode
kind: native
category: HUD
status: experimental
confidence: strong
---

# TryGetGroupDisplayCode

Looks up a group entry and copies its code to a one-byte output. Returns whether the entry exists.

```lua
TryGetGroupDisplayCode(entryId: integer): (boolean, uint32)
```

## Parameters

- `entryId` (integer): Identifier of the registry entry.

## Returns

- `result` (boolean): result
- `displayCode` (uint32): displayCode

## Notes

Experimental client call.
