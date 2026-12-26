---
name: SetPedDecisionMakerOverride
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedDecisionMakerOverride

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedDecisionMakerOverride(PlayerPedId(), 0)
```
