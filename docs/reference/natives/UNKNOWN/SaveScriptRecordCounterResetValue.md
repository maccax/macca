---
name: SaveScriptRecordCounterResetValue
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# SaveScriptRecordCounterResetValue

Saves the current counter value as its new reset value.

```lua
SaveScriptRecordCounterResetValue(groupKey: integer, entryKey: integer): void
```

## Parameters

- `groupKey` (integer): Counter group key.
- `entryKey` (integer): Entry key to test.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupKey: counter group key
-- entryKey: entry key to test
SaveScriptRecordCounterResetValue(groupKey, entryKey)
```
