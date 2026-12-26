---
name: SetPedBuddyKey
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedBuddyKey(PlayerPedId(), buddyKey)
```
