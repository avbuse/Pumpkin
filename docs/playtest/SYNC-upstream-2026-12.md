# Sync playtest: upstream master on core-functionality

Join with a 26.4 client (protocol 778). Use a copy of a world saved by this fork before the sync, a 26.3 world (`DataVersion` 5023), and a new world. Death and the respawn screen are out of scope.

1. New survival world. Note the time, set rain with `/weather rain`, and move the border with `/worldborder set 100 60`. Stop the server with `stop`, start it again, and rejoin.
   Expect the same time of day, rain still falling, and the border still moving toward 100. `/worldborder get` reports the size in between, not 100, until the minute is up. The border on screen finishes in about a minute, not about fifty.

2. Put a chest, a score, and `/scoreboard objectives setdisplay sidebar` in the overworld. Go to the nether and run `/scoreboard objectives list`.
   Expect the same objective. Come back, stop, and rejoin.
   Expect the sidebar, the score, the chest contents, and the time from step 1.

3. Day, clear weather, standing next to an unoccupied bed. Right-click it.
   Expect the night action-bar line and a chat line that the respawn point was set. You stay standing.
   Stand several blocks away from a bed with a solid block above it and right-click.
   Expect the too-far line, and the respawn point does not move. Standing next to that bed expects the obstructed line, and the spawn still does not move.

4. At night, summon a `NoAI` zombie a few blocks from a bed's head and right-click.
   Expect the monsters-nearby line and a chat line that the respawn point was set. You do not lie down.
   Move the zombie about nine blocks from the head, beside the foot only, and right-click again.
   Expect to lie down. A slime, ghast, phantom, or calm zombified piglin beside the head also lets you lie down. In creative, a zombie beside the head lets you lie down.
   Leave the bed. Expect to stand beside the bed, not inside it.

5. At night, with a villager sleeping in a bed, right-click that bed.
   Expect the villager to wake. Your respawn point does not change.
   In the Nether, right-click a bed.
   Expect it to explode, and your overworld respawn point to stay where it was.

6. Open a world whose `level.dat` `DataVersion` is 5023, including one this fork saved before the sync.
   Expect the server to load it through `pumpkin-datafix` and rewrite chunks to data version 5136. Chunks you walk into stay the blocks you left there. A 26.4 chunk stores section biomes as `noise_biomes`; after the upgrade those sections still show the biomes you remember, including mixed palettes rather than a single biome.

7. Set particles to Decreased in the video settings and rejoin.
   Expect to stay connected through configuration. The server does not kick you for a keep-alive during configuration.

8. Run `/tick query` after the server has been up for a few seconds.
   Expect percentile lines, not an error.

9. Put items in a chest, walk far enough that the chunk unloads, then come back.
   Expect the chest contents to still be there. Stop with `stop` immediately after placing items in another chest, start again, and open that chest.
   Expect those items too.

Capture: a recording of steps 1 and 4, including the border moving and the bed messages.
