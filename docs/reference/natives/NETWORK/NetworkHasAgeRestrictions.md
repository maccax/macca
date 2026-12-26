---
name: NetworkHasAgeRestrictions
kind: native
category: NETWORK
status: experimental
confidence: strong
---

# NetworkHasAgeRestrictions

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the age-restriction flag for the active local profile. Returns false if there is no valid local profile slot.

```lua
NetworkHasAgeRestrictions(): boolean
```

## Returns

True when the active local profile has the age restriction.

## Notes

Client only.
