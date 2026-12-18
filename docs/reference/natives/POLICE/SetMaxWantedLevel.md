---
name: SetMaxWantedLevel
kind: native
category: POLICE
status: stable
confidence: verified
---

# SetMaxWantedLevel

Sets the maximum wanted level. Zero suppresses wanted stars.

```lua
SetMaxWantedLevel(wantedLevel: integer): void
```

## Parameters

- `wantedLevel` (integer): Wanted stars from 0 through 6.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
SetMaxWantedLevel(2)
```

See also: SetDisablePlayerWantedLevel, SetEveryoneIgnorePlayer
