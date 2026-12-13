---
name: GetRelationshipBetweenPeds
kind: native
category: GROUP
status: stable
confidence: verified
---

# GetRelationshipBetweenPeds

Returns the relationship code from the first ped toward the second.

```lua
GetRelationshipBetweenPeds(sourcePed: Ped, targetPed: Ped): uint32
```

## Parameters

- `sourcePed` (Ped): Ped whose attitude is being measured.
- `targetPed` (Ped): Ped targeted by the first character.

## Returns

The relationship code from the first ped toward the second.

## Notes

Client only.

## Example

```lua
local function compareAttitudes(a, b)
    return GetRelationshipBetweenPeds(a, b), GetRelationshipBetweenPeds(b, a)
end
```

See also: SetPedRelationshipGroupHash, GetPedRelationshipGroupHash
