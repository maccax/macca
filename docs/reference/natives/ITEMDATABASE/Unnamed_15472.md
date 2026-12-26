---
name: Unnamed_15472
kind: native
category: ITEMDATABASE
status: experimental
confidence: strong
---

# Unnamed_15472

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks up a code and fills a structured output of at least 46 bytes. The boolean indicates whether the record exists.

```lua
Unnamed_15472(code: integer, record: output pointer): boolean
```

## Parameters

- `code` (integer): Signed 32-bit integer in position 1. What exactly it is for is not known yet.
- `record` (output pointer): Writable output storage in position 2. What exactly it is for is not known yet. The observed memory access extends at least 46 bytes from the base.

## Returns

Boolean. The boolean indicates whether the record exists.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_15472` is a placeholder. An idea? Open an issue.
