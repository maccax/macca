---
name: AddScriptRecordCounter
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# AddScriptRecordCounter

Adds a defined counter to the record if it is not already present.

```lua
AddScriptRecordCounter(recordId: uint32, counterKey: Hash): void
```

## Parameters

- `recordId` (uint32): Identifier of an existing script record.
- `counterKey` (Hash): Hash of a counter declared in the record definition.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddScriptRecordCounter(0, counterKey)
```
