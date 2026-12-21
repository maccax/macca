---
name: AddToScriptRecordCounter
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# AddToScriptRecordCounter

Adds to the selected counter up to its defined limit. Missing counters are ignored.

```lua
AddToScriptRecordCounter(recordId: uint32, counterKey: Hash, amount: integer): void
```

## Parameters

- `recordId` (uint32): Script record ID.
- `counterKey` (Hash): Counter key in the record definition.
- `amount` (integer): Amount to add. Use a nonnegative value.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddToScriptRecordCounter(0, counterKey, 0)
```
