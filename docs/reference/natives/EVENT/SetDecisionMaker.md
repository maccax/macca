---
name: SetDecisionMaker
kind: native
category: EVENT
status: experimental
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

See also: SetDecisionMakerToDefault
