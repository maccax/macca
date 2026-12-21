---
name: ResetScriptRecordCounter
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# ResetScriptRecordCounter

Restores a record counter to its reference value, which may be nonzero.

```lua
ResetScriptRecordCounter(recordId: uint32, counterKey: Hash): void
```

## Parameters

- `recordId` (uint32): Script record ID.
- `counterKey` (Hash): Counter key in the record definition.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetScriptRecordCounter(0, counterKey)
```
