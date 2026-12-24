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
- `profile` (Hash): How it answers what happens around it, by its name or its hash: [values.md](../../values.md) has the 26 of them, for example "timid", "aggressive", "law" (the police) or "empty" (nothing makes it react).

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- a seller who does not run away at the first shot
local function unshakeable(seller)
    SetDecisionMaker(seller, 'empty')
end
```

See also: SetDecisionMakerToDefault
