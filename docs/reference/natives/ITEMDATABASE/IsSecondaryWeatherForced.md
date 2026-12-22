---
name: IsSecondaryWeatherForced
kind: native
category: ITEMDATABASE
status: stable
confidence: verified
---

# IsSecondaryWeatherForced

Checks whether a secondary weather type is forced.

```lua
IsSecondaryWeatherForced(): boolean
```

## Returns

Checks whether a secondary weather type is forced.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsSecondaryWeatherForced())
```
