---
name: Unnamed_15283
kind: native
category: PERSCHAR
status: experimental
confidence: probable
---

# Unnamed_15283

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Passes a code and a 16-byte payload to a persistent-character record. Requires a resolved character and a nonzero code.

```lua
Unnamed_15283(characterId: integer, entryCode: uint32, data: bytes[16]): void
```

## Parameters

- `characterId` (integer): Identifier of the persistent character whose record receives the update.
- `entryCode` (uint32): Key of the entry in the selected collection.
- `data` (bytes[16]): Payload supplied by the caller. Its complete field layout is not known yet.

## Returns

No return value.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_15283` is a placeholder. An idea? Open an issue.
