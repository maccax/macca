---
name: SetPlayerHasDiscoveredCharacterNameSp
kind: native
category: PLAYER
status: stable
confidence: verified
---

# SetPlayerHasDiscoveredCharacterNameSp

Records discovery of a character name and optionally triggers a notification.

```lua
SetPlayerHasDiscoveredCharacterNameSp(player: uint32, discoveryType: integer, discoveryHash: Hash, notifyOnDiscovery: boolean = false, forceNotify: boolean = false): void
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `discoveryType` (integer): Category of the name-discovery record. Seen in the game: 0, 3.
- `discoveryHash` (Hash): Identifier of the discoverable character name.
- `notifyOnDiscovery` (boolean): Request a notification the first time this name is recorded. Seen in the game: false.
- `forceNotify` (boolean): Request a notification even when the name is already recorded. Seen in the game: false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPlayerHasDiscoveredCharacterNameSp(PlayerId(), 0, discoveryHash)
```

See also: GetPlayerIndex
