# First-Login FTB Chunks Starting Territory

**Target:** Minecraft 1.20.1 Forge.  
**Purpose:** establish exactly four adjacent chunks (2×2) for the starting factory, without claiming a larger square by accident.  
**Runtime status:** source-contract correction implemented; the exact installed FTB Chunks JAR and the first-login behavior still require a fresh Forge test.

## Why the old command was wrong

The previous first-login script ran:

```text
ftbchunks admin claim_as <player> 32
```

The 1.20.1-era FTB Chunks command implementation used for this source review defines the radius argument as `radius_in_blocks`, divides it by 16 to get a chunk radius, and loops inclusively from `-r` through `+r` on both axes.

Therefore:

- radius `32` → chunk radius `2` → `5 × 5 = 25` chunks, not 2×2;
- radius `0` → chunk radius `0` → exactly one chunk.

The command's first argument is a FTB Teams `TeamArgument`, not an `EntityArgument`. The 1.20.1-era TeamArgument source resolves a team name first, then falls back to the online server profile cache and that player's team. Thus the online player's sanitized username can be used as the team resolver input; it is not a literal "player" parameter in FTB Chunks itself.

The optional anchor is a `ColumnPosArgument` (X/Z column coordinates), not a block-position XYZ triple.

## Correct 2×2 layout

The player-login script now submits four one-chunk claims with radius `0` and explicit block-column anchors:

| Persistent flag | Anchor X | Anchor Z | Chunk X | Chunk Z |
|---|---:|---:|---:|---:|
| `bureaucracy_factory_chunk_00_claimed` | 8 | 8 | 0 | 0 |
| `bureaucracy_factory_chunk_10_claimed` | 24 | 8 | 1 | 0 |
| `bureaucracy_factory_chunk_01_claimed` | 8 | 24 | 0 | 1 |
| `bureaucracy_factory_chunk_11_claimed` | 24 | 24 | 1 | 1 |

Chunk coordinates are obtained by shifting the anchor coordinates right by four bits (divide by 16). Each anchor is centered inside its target chunk. The four cells form one 2×2 area in the world-origin spawn region, preserving the original console-command default location.

Each chunk's flag is stored only when that individual command returns a positive claim count. If part of the operation fails, the successful per-chunk flags remain set and only missing claims are retried on a later login. The overall `bureaucracy_chunks_claimed` completion flag is set only after all four claims plus the +4 claim-slot and +4 force-load-capacity grants report success.

## Existing worlds and safety

Older worlds may already have `bureaucracy_chunks_claimed=true` from the previous radius-32 implementation. The updated script does **not** unclaim any of those chunks automatically: the existing area may contain player-built or intentionally retained claims. Such players receive a one-time warning to inspect the FTB Chunks map and remove unwanted extra claims manually.

For a fresh world, the four target chunks should be unclaimed before first-login auto-setup. If a target chunk is already claimed, FTB Chunks returns an `ALREADY_CLAIMED` result and the script cannot safely infer ownership from the command's integer result alone; the operator should inspect the claim owner rather than forcibly overwrite it.

The +4 force-load command grants capacity only. It does not itself force-load all four chunks. The player/operator still chooses which chunks to force-load using the normal FTB Chunks controls.

## Source references inspected

- [FTB Chunks command documentation](https://github.com/FTBTeam/docs/blob/main/mod-docs/mods/suite/Chunks/commands.md) — `claim_as` uses a team argument and a radius expressed in blocks.
- [1.20.1-era FTB Chunks command source dump](https://github.com/MortarHQ/TnoServer-1.1.2a-src/blob/09c27c4f1c654587e9f620a874bfda9170f5068e/mods/ftbchunks/dev/ftb/mods/ftbchunks/FTBChunksCommands.java) — command tree, `radius_in_blocks`, `r >>= 4`, inclusive chunk-square loop, `ColumnPosArgument`, and claim result count.
- [1.20.1-era FTB Teams command argument source dump](https://github.com/MortarHQ/TnoServer-1.1.2a-src/blob/09c27c4f1c654587e9f620a874bfda9170f5068e/mods/ftbteams/dev/ftb/mods/ftbteams/data/TeamArgument.java) — team-name lookup followed by profile-cache/player-team lookup.

These references explain the source-level correction. They do not establish which exact FTB Chunks jar is installed in the packaged modpack.

## Fresh-world runtime acceptance

1. Verify the exact installed FTB Chunks and FTB Teams JAR versions in the packaged `mods/` directory.
2. Start a disposable fresh world at the normal spawn location and trigger first-login setup with an online player.
3. Inspect FTB Chunks' map/claim manager: only chunks `(0,0)`, `(1,0)`, `(0,1)`, and `(1,1)` should be newly claimed for that player's team.
4. Verify the claim and force-load capacity grants are exactly +4 each; verify that the four chunks are not automatically force-loaded merely because capacity was granted.
5. Force one simulated command failure or deny one target chunk and verify successful per-chunk flags persist while only the missing chunk is retried.
6. Test a returning player with the old completion flag and confirm the warning is shown without unclaiming anything.
7. Repeat login and confirm no duplicate capacity grants or repeated claims occur.

Do not mark the FTB Chunks task runtime-complete until this exact installed-build test passes.
