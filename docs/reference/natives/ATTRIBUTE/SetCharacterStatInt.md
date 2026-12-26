---
name: SetCharacterStatInt
kind: native
category: ATTRIBUTE
status: experimental
confidence: verified
---

# SetCharacterStatInt

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets an integer character stat at the supplied index.

```lua
SetCharacterStatInt(characterHash: Hash, statIndex: integer, value: integer): void
```

## Parameters

- `characterHash` (Hash): Character key for the stat to update.
- `statIndex` (integer): Stat index from zero through thirty-six, validate before calling.
- `value` (integer): Integer passed to the collection.

## Returns

No return value.

## Notes

Experimental client call.
