---
name: HasAnyPedEventTracker
kind: native
category: PED
status: experimental
confidence: strong
---

# HasAnyPedEventTracker

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether any of four ped tracking references is set.

```lua
HasAnyPedEventTracker(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped to use.

## Returns

Checks whether any of four ped tracking references is set.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(HasAnyPedEventTracker(PlayerPedId()))
```
