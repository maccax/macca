---
name: SetPedDecisionMakerOverride
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedDecisionMakerOverride

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Applies an override to the ped decision profile. Ignores code zero.

```lua
SetPedDecisionMakerOverride(ped: Ped, entryCode: uint32): void
```

## Parameters

- `ped` (Ped): Ped to use.
- `entryCode` (uint32): Code recognized by the ped component.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- entryCode: code recognized by the ped component
SetPedDecisionMakerOverride(PlayerPedId(), entryCode)
```
