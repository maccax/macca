---
name: Unnamed_13751
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# Unnamed_13751

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets a reference level to the current ped value reduced by the specified percentage. Accepts 0 through 100 inclusive.

```lua
Unnamed_13751(playerId: uint32, percent: number): void
```

## Parameters

- `playerId` (uint32): Player identifier. Only the low byte is read.
- `percent` (number): Percentage from 0 to 100 inclusive. Values outside that interval leave the level untouched. Seen in the game: 100.

## Returns

No return value.

See also: GetPlayerIndex, PlayerPedId

Nobody knows its real name yet: `Unnamed_13751` is a placeholder. An idea? Open an issue.
