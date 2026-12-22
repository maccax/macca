# A resource in TypeScript, with a page in Svelte

A small garage: the `garage` command opens a page, the chosen car comes out next to the player, the server counts how many times each one was taken. Copy the folder and change what you want.

| Folder | What it holds |
|---|---|
| `src/client`, `src/server` | the scripts of the two sides |
| `src/page` | the web page, in Svelte |
| `src/messages.ts` | what the page and the script tell each other, checked on both sides |
| `client.js`, `server.js`, `web/` | what is built, and all that Macca reads |

You need [Node](https://nodejs.org), on your own PC only: neither the server nor the players do.

```sh
npm install
npm run build    # client.js, server.js and web/
npm run check    # the types of the three parts
npm run dev      # builds again at every change
```

While `npm run dev` runs, tell the game to take the page from it, in the F8 console, on a server of your own PC: `nuidev macca-example-typescript http://localhost:5173/`. What you save in `src/page` shows at
once. After a change in a script, write `restart macca-example-typescript` in the console of the server.

The types of the functions come from the `types` folder of the Macca repository. If you move this folder elsewhere, copy `types` too and change its path in `src/client/tsconfig.json` and `src/server/tsconfig.json`.
Another framework than Svelte works the same way: change the plugin in `vite.config.ts`.
