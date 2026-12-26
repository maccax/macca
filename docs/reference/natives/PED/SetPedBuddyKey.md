---
name: SetPedBuddyKey
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedBuddyKey

Sets a key in the ped's buddy entry. Its effect on behaviour is not confirmed yet.

```lua
SetPedBuddyKey(ped: Ped, buddyKey: Hash): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `buddyKey` (Hash): Companion key to set. Use a value recognized by the character.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetPedBuddyKey(ped, buddyKey)
```
