# Macca

**A multiplayer platform built by its community.**

> ### Read this first
>
> - Macca is a **community project, independent and unofficial**, in active development.
> - It contains and shares **no game, no game file and no game code**, and does not help anyone get them.
> - We do not encourage the use of an unauthorized version of a game. Each person is **solely responsible** for the software
>   they use.
> - Today, Macca is **for developers, not for players**.

## The project

Macca was born in a small team of developers used to multiplayer servers. The idea is simple: prepare a solid
platform now, so that on the day the PC version of the game is released, everyone can create their own server and their own
world, and welcome players.

In December 2026, we chose to share this project and to build it with the community, because the community is what keeps a game
alive for years. We want a platform that is **healthy, safe and respectful**: of players, of creators, and of the work it
relies on.

## What is in this repository

| Folder | What it is for |
|---|---|
| `server/` | the server, its network, the shared world, the example resources |
| `crates/` | [the bridge](docs/bridge.md) that runs in the game, the scripts in Lua and JavaScript, and the format of what players exchange |
| `natives/`, `docs/` | the functions scripts can use, and [their documentation](docs/reference/README.md) |
| `docs/server/` | [running a server](docs/server/README.md): open it, let players join, keep its keys |
| `types/` | the functions of the game and of the server, for an editor that reads TypeScript |
| `apps/` | the page of the [web console](docs/server/console.md) of a server |
| `third-party/` | the JavaScript engine, QuickJS-ng |
| `tools/` | preparing your PC, writing an error report |

A few parts come already built. `tools/setup.ps1` downloads them: you do not need to change them to work on Macca. The installer
of Macca and the server are in [macca-releases](https://github.com/maccax/macca-releases/releases).

Some names and formats were chosen to make it easy to bring scripts written for other well-known multiplayer platforms. In new
code, use the Macca names.

Most comments in the code are still in French: we are translating them. Write yours in English.

How it all fits together, and why we chose Rust, Luau and QUIC: [docs/architecture.md](docs/architecture.md).

## Getting started

**You want to write a resource for a server.** There is nothing to build:

1. [Install a server](docs/server/installing.md) on your PC, join it, and write your first resource. The page takes you from nothing to there.
2. Read [what a resource can do](docs/scripting/lua-api.md), or [the same in JavaScript or TypeScript](docs/scripting/javascript.md), and copy from the
   [examples](server/resources/README.md#the-examples). It can bring [your own models, textures and animations](docs/scripting/stream.md),
   [vehicles](docs/scripting/added-vehicles.md), [clothes](docs/scripting/added-clothes.md), [weapons](docs/scripting/added-weapons.md) and
   [interiors](docs/scripting/added-interiors.md).
3. Look for a function in [the reference](docs/reference/README.md). One is missing, or its page is wrong? [Tell us](https://github.com/maccax/macca/issues).

**You want to work on Macca itself:**

1. Prepare your PC and build: [docs/build.md](docs/build.md).
2. Read the [community guidelines](GUIDELINES.md) and the [license](LICENSE.md).
3. Pick an issue, or open one to talk about your idea.

## What we expect from you

- **Respect.** We discuss code, never a person.
- **Honesty.** Say what you tested, what you could not test, and where you used an AI.
- **Clarity.** One pull request, one subject. Simple code is better than clever code.
- **Patience.** We read everything, but we are few. A refusal is always explained.

## Working with us

1. **Talk about it first** in an issue if the change is large.
2. **Fork** the repository and work on a branch.
3. **Test**, and add a test when you can.
4. **Send a pull request** and fill in the template.
5. The automatic checks run, then **we read it, try it, and decide**.

| Do | Do not |
|---|---|
| Write names and documentation in English | Send a file, code or an address of a game |
| Keep comments short and useful | Mix several subjects in one pull request |
| Check on the server everything a player sends | Add a library without talking about it |
| Keep the code free of anything specific to one launcher | Copy code you have no right to use |
| Report a security problem in private | Describe a security problem in public |

## Our priorities

1. Crashes and security
2. A stable network and server
3. Synchronization of players and vehicles
4. Functions that scripts are missing
5. Constant improvement of the project

## Reporting a problem

| You have... | Do this |
|---|---|
| a bug or a crash | an issue, with the report made by `tools/report.ps1` |
| a missing game function, or a native you identified | a "Game function" issue |
| an idea, a page to fix | an issue |
| a security problem | **never in public**: see [SECURITY.md](SECURITY.md) |

## Contact

For anything that does not belong in an issue, write to **contact@macca-games.com**.

## Rules and sanctions

Taking part in Macca means accepting its [guidelines](GUIDELINES.md) and its [license](LICENSE.md). Any breach is handled as
soon as it is noticed, up to permanent exclusion. Serious facts are reported to the platforms concerned and, if necessary, to
the authorities.

The code is **visible, but not free**: it may not be reused, redistributed or sold.

---

Macca is an independent project. It is neither affiliated with the publisher of the game, nor approved or supported by it.
Trademarks belong to their owners.
