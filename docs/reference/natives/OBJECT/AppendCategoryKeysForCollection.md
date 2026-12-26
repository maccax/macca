---
name: AppendCategoryKeysForCollection
kind: native
category: OBJECT
status: stable
confidence: verified
---

# AppendCategoryKeysForCollection

Lists the category keys of one of the two collections the game knows here.

```lua
AppendCategoryKeysForCollection(categoryListKey: Hash): table
```

## Parameters

- `categoryListKey` (Hash): Collection key accepted by this command. Two keys are supported.

## Returns

- `list` (table): The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
for _, key in ipairs(AppendCategoryKeysForCollection(categoryListKey)) do print(key) end
```
