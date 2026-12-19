---
name: TransferPerscharOwnership
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# TransferPerscharOwnership

Checks the persistent character's current owner and requests a transfer or release.

```lua
TransferPerscharOwnership(character: Entity, ownerThread: integer, ownerTag: uint32, newThread: integer, newTag: uint32): boolean
```

## Parameters

- `character` (Entity): Persistent character reference to transfer.
- `ownerThread` (integer): Expected owner thread, often the current one.
- `ownerTag` (uint32): Current one-byte owner tag.
- `newThread` (integer): Receiving thread or zero in observed release calls.
- `newTag` (uint32): New one-byte tag, 255 with a zero thread.

## Returns

Boolean result of the operation.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(TransferPerscharOwnership(PlayerPedId(), 0, 0, 0, 0))
```
