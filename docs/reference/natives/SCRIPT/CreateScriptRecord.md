---
name: CreateScriptRecord
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# CreateScriptRecord

Creates a script record using a registered schema and returns its identifier. The spare slot is ignored.

```lua
CreateScriptRecord(schemaKey: Hash): uint32
```

## Parameters

- `schemaKey` (Hash): Key of the record schema. 32-bit identifier for the lookup. Observed values (0x87B92255).

## Returns

Unsigned 32-bit result.

## Notes

Client only. The current result markers cannot retrieve this unsigned result. The example discards it. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CreateScriptRecord(schemaKey))
```
