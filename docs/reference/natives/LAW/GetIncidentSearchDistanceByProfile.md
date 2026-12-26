---
name: GetIncidentSearchDistanceByProfile
kind: native
category: LAW
status: experimental
confidence: strong
---

# GetIncidentSearchDistanceByProfile

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the search distance for an incident profile or zero if the profile is missing.

```lua
GetIncidentSearchDistanceByProfile(profileId: integer, alternate: boolean, firstPair: boolean, useBaseline: boolean): number
```

## Parameters

- `profileId` (integer): Profile identifier from the incident data.
- `alternate` (boolean): True for the alternate range family.
- `firstPair` (boolean): True for the first pair in the family, false for the next.
- `useBaseline` (boolean): True to use the reference value regardless of the pair.

## Returns

Returns the search distance for an incident profile or zero if the profile is missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- profileId: profile identifier from the incident data
print(GetIncidentSearchDistanceByProfile(profileId, true, true, true))
```
