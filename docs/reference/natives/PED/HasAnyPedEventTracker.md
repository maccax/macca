---
name: HasAnyPedEventTracker
kind: native
category: PED
status: stable
confidence: strong
---

# HasAnyPedEventTracker

Checks whether any of four ped tracking references is set.

```lua
HasAnyPedEventTracker(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped to use.

## Returns

True if at least one of the ped's four tracking references is set.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasAnyPedEventTracker(PlayerPedId()))
```
