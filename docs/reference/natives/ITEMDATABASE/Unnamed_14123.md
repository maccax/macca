---
name: Unnamed_14123
kind: native
category: ITEMDATABASE
status: experimental
confidence: probable
---

# Unnamed_14123

Looks up bundle information and fills a multi-field buffer. The boolean indicates whether the record was found.

```lua
Unnamed_14123(bundleId: integer, buffer: output pointer, selector: integer): boolean
```

## Parameters

- `bundleId` (integer): Signed 32-bit integer in position 1. Its exact role is unresolved.
- `buffer` (output pointer): Writable output storage in position 2. Its exact role is unresolved. The observed memory access extends at least 40 bytes from the base.
- `selector` (integer): Selects the record to inspect. Observed values (0).

## Returns

Boolean. The boolean indicates whether the record was found.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_14123` is a placeholder. An idea? Open an issue.
