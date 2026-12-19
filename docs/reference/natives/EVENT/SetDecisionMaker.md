---
name: SetDecisionMaker
kind: native
category: EVENT
status: stable
confidence: strong
---

# SetDecisionMaker

Assigns the decision profile used for the ped's reactions.

```lua
SetDecisionMaker(ped: Ped, profile: Hash): void
```

## Parameters

- `ped` (Ped): Ped whose reaction, profile or event history is used.
- `profile` (Hash): Decision profile identifier. A nonzero identifier is required.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetDecisionMaker(PlayerPedId(), profile)
```

See also: SetDecisionMakerToDefault
