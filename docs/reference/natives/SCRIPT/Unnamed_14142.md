---
name: Unnamed_14142
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# Unnamed_14142

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks up a record from three words, writes a success byte and supplies a fallback record when the lookup fails.

```lua
Unnamed_14142(firstCode: uint32, secondCode: uint32, thirdCode: uint32, foundOut: output buffer (1 bytes minimum)): internal reference
```

## Parameters

- `firstCode` (uint32): First code of the lookup or association.
- `secondCode` (uint32): Second code of the lookup or association. Seen in the game: 1, 0, 2, 3.
- `thirdCode` (uint32): Third discriminator in the record lookup.
- `foundOut` (output buffer (1 bytes minimum)): Writable byte indicating whether the lookup succeeded.

## Returns

Internal reference to the selected record.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_14142` is a placeholder. An idea? Open an issue.
