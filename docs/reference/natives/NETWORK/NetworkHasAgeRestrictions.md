---
name: NetworkHasAgeRestrictions
kind: native
category: NETWORK
status: experimental
confidence: strong
---

# NetworkHasAgeRestrictions

Reads the age-restriction flag for the active local profile. Returns false if there is no valid local profile slot.

```lua
NetworkHasAgeRestrictions(): boolean
```

## Returns

True when the active local profile has the age restriction.

## Notes

Client only.
