---
name: GetPerscharStateEntryKeys
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# GetPerscharStateEntryKeys

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns a managed list of state keys to look up on persistent characters.

```lua
GetPerscharStateEntryKeys(): int64
```

## Returns

Returns a managed list of state keys to look up on persistent characters.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetPerscharStateEntryKeys())
```
