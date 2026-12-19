---
name: GetInventoryIdFromKey
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# GetInventoryIdFromKey

Looks up an inventory ID by key. Returns -1 if the key is missing.

```lua
GetInventoryIdFromKey(inventoryKey: Hash): integer
```

## Parameters

- `inventoryKey` (Hash): 32-bit name hash.

## Returns

Signed 32-bit result.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetInventoryIdFromKey(inventoryKey))
```
