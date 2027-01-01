# Your own clothes

A garment of the game in your colours, under a name of its own: a resource can add thousands of them. The garment it comes from stays as it is, and no file of the game is sent.

Put a list in the `stream` folder of your resource. Nothing to declare in the manifest.

```
my-shop/
├── manifest.lua
├── client.lua
└── stream/
    └── clothes.json
```

```json
{
  "format": 1,
  "clothes": {
    "my_blue_tee": { "like": "b0aaf489", "tints": [30, 0, 255] }
  }
}
```

Then it is a garment like any other, for you and for every player:

```lua
-- client.lua
RegisterCommand('tee', function()
    SetPedClothes(PlayerPedId(), 'my_blue_tee')
end)
```

| | |
|---|---|
| `like` | the piece of the game it comes from, eight digits: [GetClothesCatalog](../reference/functions/GetClothesCatalog.md) gives them. Its shape, its pictures and the place where it is worn are the same |
| `tints` | a line of its palette, from 0 to 255, for each of its three parts |

Its name: small letters without accents, digits and `_`, a letter first, 40 at most. Start it with something of your own (`my_`), so that two resources never use the same.

A garment whose colours are in its picture has no palette: it cannot be tinted, it takes a picture of yours instead. The F8 console of the player tells which one a garment expects.

## Your own picture on a garment

A logo, a pattern, a team shirt: put your picture in a `.ztd` of the same folder, and name it.

```json
{
  "format": 1,
  "clothes": {
    "my_club_tee": { "like": "5cd937c4", "picture": "my_club_tee.ztd" }
  }
}
```

- `like` is a garment without a palette. Its shape, its folds and its fabric stay; only the colours are yours.
- The picture is laid flat, like a sewing pattern: front, back and sleeves each have their place. Start with a numbered grid to see where everything goes.
- 1024 × 1024 is plenty, 2048 at most; sides are powers of two.
- Whoever wears the original next to you keeps it as it is, and the other players of the server see yours.

## A hairstyle in another colour

A hairstyle has no palette. It takes a hair colour of the game instead, natural or not:

```json
{
  "format": 1,
  "clothes": {
    "my_pink_hair": { "like": "a0a8a4ca", "color": "hair_color_bright_pink" }
  }
}
```

`like` is a hairstyle, from `GetClothesCatalog('hair')`. `color` is the name of a hair colour, or its eight digits: `GetClothesCatalog('hairColor')` gives both. A piece has `tints` or `color`, never the two.

```lua
SetPedClothes(PlayerPedId(), 'my_pink_hair')
```

## Limits

8,192 garments at most for the whole server.

A player whose Macca is older than 0.8.5 joins without an error, and does not see these garments.
