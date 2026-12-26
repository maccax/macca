---
name: RemoveAllEligibleParticleFx
kind: native
category: ENTITY
status: stable
confidence: verified
---

# RemoveAllEligibleParticleFx

Removes all eligible particle effects without a distance limit. Effects excluded by the filter remain in place.

```lua
RemoveAllEligibleParticleFx(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveAllEligibleParticleFx()
```
