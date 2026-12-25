---
name: GetScreenCountForDefinition
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# GetScreenCountForDefinition

Counts consecutive screen slots in a definition, from zero to four.

```lua
GetScreenCountForDefinition(definitionId: int64): uint32
```

## Parameters

- `definitionId` (int64): Screen definition identifier.

## Returns

Counts consecutive screen slots in a definition, from zero to four.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- definitionId: screen definition identifier
print(GetScreenCountForDefinition(definitionId))
```
