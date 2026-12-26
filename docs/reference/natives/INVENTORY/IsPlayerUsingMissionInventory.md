---
name: IsPlayerUsingMissionInventory
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# IsPlayerUsingMissionInventory

Checks whether the local player is currently using a mission inventory.

```lua
IsPlayerUsingMissionInventory(): boolean
```

## Returns

True if the local player is using a mission inventory.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPlayerUsingMissionInventory())
```
