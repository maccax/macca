---
name: GetPedIncidentId
kind: native
category: PED
status: experimental
confidence: strong
---

# GetPedIncidentId

Returns the incident ID associated with the ped for the selected key and variant.

```lua
GetPedIncidentId(ped: Ped, entryCode: uint32, option: boolean): integer
```

## Parameters

- `ped` (Ped): Live character reference.
- `entryCode` (uint32): Key used to select the incident for the character.
- `option` (boolean): Switch that selects a processing path. Its gameplay meaning is unresolved.

## Returns

integer value.

## Notes

Experimental client call.
