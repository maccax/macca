---
name: IsPedArrestingAnyPed
kind: native
category: TASK
status: experimental
confidence: strong
---

# IsPedArrestingAnyPed

Checks whether the ped is arresting another character.

```lua
IsPedArrestingAnyPed(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

true if the ped is arresting another character, otherwise false.

## Notes

Client only.
