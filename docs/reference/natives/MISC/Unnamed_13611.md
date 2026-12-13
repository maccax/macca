---
name: Unnamed_13611
kind: native
category: MISC
status: experimental
confidence: probable
---

# Unnamed_13611

Resolves an identifier into two caller-owned outputs. Failure paths initialize the outputs with -1 sentinels.

```lua
Unnamed_13611(entryId: integer, firstResult: output pointer, secondResult: output pointer): void
```

## Parameters

- `entryId` (integer): Identifier of the registry entry.
- `firstResult` (output pointer): Writable output storage in position 2. Its exact role is unresolved. The observed memory access extends at least 8 bytes from the base.
- `secondResult` (output pointer): Writable output storage in position 3. Its exact role is unresolved. The observed memory access extends at least 4 bytes from the base.

## Returns

No return value.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_13611` is a placeholder. An idea? Open an issue.
