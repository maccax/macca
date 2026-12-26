---
name: SetScriptRecordCounterTargetReached
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# SetScriptRecordCounterTargetReached

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Brings an existing counter to its target or resets it to zero if its completion state needs to change.

```lua
SetScriptRecordCounterTargetReached(recordId: uint32, counterKey: Hash, reached: boolean): void
```

## Parameters

- `recordId` (uint32): Identifier of an existing script record.
- `counterKey` (Hash): Hash of a counter declared in the record definition.
- `reached` (boolean): True to reach the target, false to clear a completed state.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- recordId: identifier of an existing script record
-- counterKey: hash of a counter declared in the record definition
SetScriptRecordCounterTargetReached(recordId, counterKey, true)
```
