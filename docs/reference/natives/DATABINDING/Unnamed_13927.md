---
name: Unnamed_13927
kind: native
category: DATABINDING
status: experimental
confidence: guess
---

# Unnamed_13927

Returns a reference to data and writes a separate success byte. A missing entry uses a fallback reference.

```lua
Unnamed_13927(recordId: integer, found: output pointer): borrowed data reference
```

## Parameters

- `recordId` (integer): Identifier used to find the record.
- `found` (output pointer): Writable byte receiving the lookup status. The observed memory access extends at least 1 bytes from the base.

## Returns

A borrowed reference to the selected data, or a fallback reference. The success byte distinguishes the two.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_13927` is a placeholder. An idea? Open an issue.
