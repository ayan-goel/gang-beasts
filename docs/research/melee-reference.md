# Gang Beasts: melee mode, controls, moves, camera and look (reference)

Research date: 2026-12-15. This document fills the gaps in `gang-beasts-mechanics.md` (which covers HP and KO numbers, grabs, stamina, headbutt, dropkick and climbing). It does not repeat that material. Everything here is paraphrased. Source numbers such as [M3] refer to the list at the end.

Evidence tags work as in the mechanics doc: **[DEV]** Boneloaf patch notes, posts or store listings · **[CODE]** names in community mod code built against the current IL2CPP build · **[WIKI]** Fandom wiki · **[COMMUNITY]** Steam guides, threads and press guides · **[FOOTAGE]** what I saw in official trailer frames · **[INFERENCE]** my own reading of the evidence.

---

## 1. Melee mode rules

### Confirmed
- **Win condition: last Beast (or gang) standing.** Melee rounds have 2–8 players. Each round is won by the last player not yet eliminated [M1][M2] [WIKI][DEV store]. Players are eliminated only by entering an elimination volume (the "death barrier": a pit, water, the track under a train, and so on). A wrestling bell rings once on each elimination [M3] [WIKI]. In 2021, 1.16 enlarged every elimination zone and added an out-of-bounds check that eliminates escapees no matter what the physics does [M4] [DEV]. KOs never eliminate anyone.
- **Round-end check in code.** The game's `GameMode` has `GetNumRemainingGangsAlive()`, a countdown field `timer`, `SetupTimer()`, `HandleScore()` and `GetGameWinners()`. In melee every player is a one-member "gang" (`NetGang`). Setting `timer` to 0 ends the round on the next frame [M5][M6] [CODE]. So a round ends when one gang is left alive *or* the timer runs out.
- **Round time limit exists in the current build.** The NoTimeLimit mod (MelonLoader, current build) patches `GameMode.SetupTimer` to remove "the time limit in local games" [M6] [CODE]. The current value is not published. History: 0.4.3 (2016) added a "temporary" 5-minute round timeout, to be reviewed once stage escalations were finished [M7] [DEV]. In 2017 forum regulars said rounds that reached 5 minutes ended in a **draw** [M8] [COMMUNITY].
- **Draws.**
  - Boneloaf worked on "a longer window for identifying draw states" (0.7.0 notes, 2017) [M9] [DEV]. When the last players are eliminated close together, the round is scored as a draw [INFERENCE from the "draw window" wording].
  - 1.0.6 (2018): if a stage ends in a draw, the next stage in the stage sequence loads [M10] [DEV].
  - Players report draws as common and say they do not count as round wins [M11][M12] [COMMUNITY].
- **Wins to take the match.** The local setup screen has a **Wins** option from 1 to 8; the first player to reach it wins the session [M13] [COMMUNITY]. Public online matches go to **3** wins; custom/private games use the host's 1–8 setting [M1] [WIKI]. The online rule has changed over time: 3 round wins per stage (0.4.1), then 1 per stage (0.4.3), then 2 per stage "so first-round losers get another round before the stage cycles" (0.5.6) [M7][M14][M15] [DEV].
- **Between rounds: the "balloon" score screen.** Wins are shown as balloons. Balloons from earlier stages fade in during a screen-blur transition, and the balloon won on the current stage inflates in place [M16] [DEV]. Hold **Tab** during play to see the scoreboard [M17] [COMMUNITY]. The session winner gets **confetti**, which since 1.0.4 passes through characters and geometry [M16] [DEV].
- **Start of round.**
  - Local games start after a countdown [M13] [COMMUNITY].
  - Beasts spawn spread out across separate parts of the stage [M18] [COMMUNITY]. Since 0.4.1 spawn points are random [M14] [DEV].
  - Gang mode uses explicit spawn patterns that put teams on opposite sides [M9] [DEV].
- **Sudden death = stage escalation, not a mode.** No sudden-death rule exists. Players kept asking for one into 2024 [M19] [COMMUNITY]. Instead, some stages "escalate" over time (section 6). Boneloaf tied the timeout review to escalations [M7] [DEV].
- **Spectating when eliminated.**
  - Eliminated players watch the rest of the round. Spectate previous/next player is on the punch keys (`,` `.` or LMB/RMB), per a Steam regular in 2017 who also says these are rebindable. RT on Xbox [M20][M21] [COMMUNITY].
  - Online, someone who joins mid-stage spectates until the next round or stage [M15] [DEV].
  - The Esc player list and nametags (hold **Q**) help identify who is who [M17] [COMMUNITY].
- **Player counts.** Xbox lists local 2–4 and online 2–8, with cross-platform play [M2] [DEV store]. PS4 lists 1–4 local and up to 8 online [M22] [DEV store]. Private online sessions accept 2 or more players (lowered from 4 in 0.7.0) [M9] [DEV].
- **How the stage is chosen.**
  - **Local:** the host picks a specific stage or **Random**. Random picks a new stage every round [M13] [COMMUNITY]. Restarting from the pause menu in a Random session loads a new stage [M16] [DEV].
  - **Online:** a server-side **rotation** runs. The game has `GBConfigLoader.LoadRotationConfig` and `RotationConfig`, an ordered list of {mode, map} entries plus a `random` flag, applied through `GameManagerNew.ChangeRotationConfig` [M5] [CODE]. Patch notes talk about a "stage sequence" [M10] [DEV].
  - **No stage vote** shows up in any source [INFERENCE].
- **Idle kick.** Official servers disconnect players who send too few inputs [M15] [DEV].

### Unconfirmed
- The current round timer value (5 min is the last published figure, from 2016–17), and whether time-out in the current build still gives a draw.
- Whether a "<player> wins" banner or a winner camera shot appears before the balloon screen. Footage is needed.
- The exact length of the draw window.

---

## 2. PC keyboard and mouse bindings (default)

Every guide from 2017 to 2026 that I checked gives the same defaults [M17][M23][M24][M25][M26] [COMMUNITY]. Boneloaf's own reference is the in-game input screen, which is rebindable in Settings → Input [M21][M27]. Boneloaf's 2014 Steam guide is for build 0.1.2 and is out of date.

| Action | Default key | Notes |
|---|---|---|
| Move | W A S D | Arrow keys are also reported to move [M25] |
| Jump | Space | **Hold + move = run/sprint; hold while still = sit** |
| Headbutt | Left Ctrl (tap) | **Hold = duck; hold + move = crawl; hold while still = lie forward** |
| Kick | M (tap) | **Hold = lie down / fall backward** |
| Lift / taunt | Left Shift | Lifts what you hold; with empty hands it raises the arms |
| Left punch / grab | Left mouse **or `,`** | Tap = punch, hold = grab |
| Right punch / grab | Right mouse **or `.`** | Tap = punch, hold = grab |
| Show nametags | Q (hold) | |
| Scoreboard | Tab (hold) | |
| Previous / next camera | ← / → | Cycles preset camera angles (section 5) |
| Spectate previous / next | `,` / `.` (or mouse buttons) | Only while spectating |
| Pause menu | Esc | |
| Debug keys (local only, old builds) | `-` / `0` / `+` time scale; Backspace hitbox view; 1–7 spawn forces and props | Reported in 2017 and 2026; not needed for our game |

**Keyboard-only takeaway [INFERENCE]:** the official keyboard-only layout is WASD + Space + Ctrl + M + Shift + `,` + `.`. Several guides warn that cheap keyboards drop 3+ simultaneous keys (for example W+A+Space) [M24][M26]. A popular 2021–23 guide rebinds headbutt to Q and kick to E so that no hand has to move [M28] [COMMUNITY].

Controller defaults, for reference: A jump, B headbutt/duck, X kick, Y lift, LB/RB arms, D-pad camera, RT spectate target [M18][M29] [COMMUNITY].

---

## 3. Move list with inputs and timings

Keys below are PC defaults. "Hold" thresholds are not published anywhere. The only number from code is the ~0.2 s arm tap/hold split noted in the mechanics doc.

| Move | Input | Timing / notes | Tag |
|---|---|---|---|
| Punch (per hand) | Tap LMB / RMB | A release under ~0.2 s is a punch, longer is a grab (mechanics doc §3). Spaced punches hit harder than mashed ones | [CODE]+[COMMUNITY] |
| Charged punch / haymaker | None: no charge input exists | Momentum only (spin or run, then punch early) | [COMMUNITY] |
| Kick | Tap M | Low stomp | [COMMUNITY] |
| Dropkick | Space, then M held shortly after | "Jump + kick slightly held or tapped" gives a dropkick; holding kick longer turns into a backflip | [M30] [COMMUNITY] |
| Flying / diving dropkick | Sprint (hold Space + move), tap Space, hold M | Highest-damage version | [M26][M31] [COMMUNITY] |
| Backflip / flip kick | Hold M first (lean back), then Space | One PC guide says hold kick about **1.3 s** before jumping; the mechanics doc cites about 0.5 s. **1.28 (2025) made backflips easier** | [M32][M33] [COMMUNITY][DEV] |
| Headbutt | Tap Ctrl | Standing lunge with the head | [COMMUNITY] |
| Charged headbutt | Tap Ctrl, then hold Ctrl | Bigger lean-back | [M26] [COMMUNITY] |
| Flying headbutt / belly flop | Space, then Ctrl (hold) | Hold-in-air variant = "fall forward" | [M29] [COMMUNITY] |
| Knockout headbutt | Grab with both hands, then Ctrl | Head held still while you butt it | [M26] [COMMUNITY] |
| Lift / throw | Grab (LMB+RMB held), hold Shift, move or run, release Shift then the grabs | Release while the target is overhead. Running adds distance | [M26][M29] [COMMUNITY] |
| Climb | Grab a ledge with both hands, press Space (double-tap for a leap-up); alternate hands while holding Space | Kicking helps swing the legs over | [M26][M29] [COMMUNITY] |
| Handstand / mantle | Hold Ctrl, grab with both hands, then Space | See mechanics doc §7 | [COMMUNITY] |
| Sit | Hold Space while not moving | 1.27 fixed sitting failing while jump is held | [M34] [DEV] |
| Butt scoot | Sit, then M | | [M35] [COMMUNITY] |
| Lie down (back / front) | Hold M / hold Ctrl while still | | [M36] [COMMUNITY] |
| Crawl | Hold Ctrl + move | | [M36] [COMMUNITY] |
| Power slide (on back) | While sprinting, hold M | | [M36] [COMMUNITY] |
| Penguin / belly slide | While sprinting, hold Ctrl + M | Very fast; reported to travel about 1.25 ring-lengths; can KO yourself on a wall | [M36][M37] [COMMUNITY] |
| Taunt / celebrate | Shift with empty hands (arms up) | No emote menu. 1.0.5 tuned "contextual and random character emotes", which play on their own | [M17] [COMMUNITY], [M10] [DEV] |
| Wake from KO | Mash Space (jump) | A loading-screen hint says to mash jump. The wiki says attack + jump. Mashing only helps a little | [M12][M38] [COMMUNITY] |

**Footage timings.** See the [frame review](footage-timings.md) for timing ranges and confidence. The overhead carry occurs during a football montage and the ledge scene around 37 seconds is in Waves. Neither establishes a Melee input threshold or knockout duration.

---

## 4. Knockout presentation

### Confirmed
- On KO a distinct sound plays and the **eyes close**. The body goes fully limp, grabs release, and the Beast takes no damage [M38] [WIKI]. There are no stars or X-eyes in vanilla; mods add them (mechanics doc).
- **Elimination is different from KO:** a single wrestling-bell ring [M3] [WIKI].
- **Duration in practice.** The dev formula gives +1 s of max KO time per knockout. Since 1.13 (2020) the local cap is 20 s; before that, online KOs were stuck at 4 s [M4] [DEV]. Players describe first KOs as about 1 s ("less than a second" when mashing, 2017–18) and later ones as much longer [M11][M39] [COMMUNITY]. A 2025 forum regular says repeated KOs and very hard hits give long KOs that mashing cannot shorten much [M12] [COMMUNITY].
- **No visible escalation.** No UI shows HP, KO count or KO timer. The status bar exists in code but is hidden; a mod re-enables it (mechanics doc). The only cue is that you stay down longer [INFERENCE].
- **Get-up.** You revive at full HP and the upright forces take over again. Nothing is canned; the Beast pushes itself up with the same procedural animation. For 4 s after reviving you get damage reduction that fades out (1.16) [M4] [DEV]. 1.0.5 "modified concussion timings" without giving numbers [M10] [DEV].

### Unconfirmed
- Get-up duration from limp to standing (likely under 1 s from the physics, but not measured).
- Whether the eyes change gradually or snap open on waking.

---

## 5. Camera

### Confirmed
- **One shared camera for everyone**, no split screen [M2][M22].
  - Since 0.7.0 (2017) it runs on Unity **Cinemachine**, with group tracking, clipping avoidance, camera bias and damping [M9] [DEV].
  - It tracks the ball in Football (1.0.5) [M10] [DEV].
  - 1.13 fixed "camera tracking" issues [M4] [DEV].
- **Preset angles, cycled by the player.**
  - Most stages have a frontal default view plus four set alternatives, two turned left and two turned right. ← / → (D-pad on controller) cycles them [M40] [WIKI].
  - The camera does not orbit freely. Some stages are not modelled from every side, which limits the angles [M41] [COMMUNITY].
  - On Lighthouse the presets are instead five rotation speeds: still, slow left/right, fast left/right [M40] [WIKI].
- **Angle and distance.**
  - High three-quarter view looking down at roughly 30–50°, framing the whole playable area or the group of players. Beasts are small on screen in wide shots [FOOTAGE].
  - A 2024 update moved some stages (Train, Aquarium, Wheel) to a higher, more overhead and more zoomed-out rig, and players complained that their Beast became "a little spot" [M42] [COMMUNITY].
  - Subway's camera was clamped to set bounds in 1.27 (2025) [M34] [DEV].
- **Falling off.** Eliminated players drop out of tracking [INFERENCE from group tracking and spectator mode]. No source describes the camera following a falling body.

### Unconfirmed
- The zoom range and its limits; whether zoom is driven by player spread or by fixed rigs per angle.

---

## 6. Look and stage hazards (descriptions only)

### Beasts
- **Proportions:**
  - About **1.45 m** tall, per Boneloaf's account in 2020 [M43] [WIKI citing DEV].
  - The body is one soft rounded capsule or gumdrop, a little wider at the hips. The head is the rounded top of that capsule, with **no neck** and no separate skull shape [M43] [WIKI], [FOOTAGE].
  - The "face" zone (the eyes and above) is roughly the top 25–30% of the height. Body width is about 45% of height [FOOTAGE estimate].
- **Limbs:**
  - Arms are long, soft tubes hanging from high on the body, reaching about hip level, and ending in rounded mitten fists with no fingers.
  - Legs are very short stumps (about 20% of height), slightly splayed, with **no feet**.
  - Movement is driven by an invisible rolling ball (mechanics doc).
- **Face:** two widely spaced, **solid white round or oval eyes** with no pupils. No mouth or nose by default [M43] [WIKI], [FOOTAGE]. Costumes add hats, masks and onesies.
- **Shading:**
  - Smooth, slightly glossy "gummy/doughy" material with soft gradient shading, ambient occlusion and soft cast shadows.
  - **No ink outlines** and no hard cel bands. It reads as soft-lit 3D clay, not toon-outlined [FOOTAGE].
  - Twelve saturated solid body colours [M16] [DEV].
- **Stages:**
  - Bright, chunky, low-detail industrial and urban sets with saturated primaries, caution stripes and pastel pink fog over a distant city.
  - Lighting is warm daylight, with darker interiors such as Aquarium [FOOTAGE][M42].

### Melee hazard types (21–23 stages) [M44] [WIKI]
| Hazard type | Where it appears (examples) |
|---|---|
| Plain drop / pit / out-of-ring | Ring (smallest; no escalation), Blimp (tilts toward/away from the camera), Lighthouse, Billboard, Girders |
| Trains | Subway (pin someone on the tracks until the train comes), Train stage (carts uncouple, falling rocks get bigger, derails at the end) |
| Grinders / sticky rollers | Grind: slow rollers that drag Beasts out of the stage; a thick, slow "meat slurry" liquid |
| Conveyors + fire pit | Incinerator: belts feeding boxes and barrels into a central fire pit |
| Fans / wind / vents | Vents: fans switch on in cycles and lift players; a big central fan under collapsible bridges. Towers: smoke stack; stairs collapse |
| Water / drowning | Wheel, Buoy, Containers, Aquarium pools, Trawler. Beasts swim briefly, then sink (1.13) |
| Animals | Sharks (Buoy late in the round, Trawler), birds that carry you off (Roof, Crane; more birds over time) |
| Moving platforms | Elevators (erratic up/down, cable snaps), Trucks (moving lorries, overhead road signs that get more frequent; duck under them), Containers (swinging on cranes), Gondola |
| Breakable cables | Containers, Elevators, Gondola: snap them to drop the platform |
| Breakable glass / railings / panels | Lighthouse glass and railings, Elevators glass, Roof skylight; Billboard and Lighthouse detachable panels; Girders impact-collapsing floor blocks; Chutes railing |
| Falling objects + trapdoors | Chutes: heavy sausages fall, knock out players and push trapdoors open |
| Sinking / breaking ground | Trawler sinks; Buoy ice splits, drifts and melts; Wheel breaks apart after about 2–3 min, and a gondola dwell timer drops campers (1.13) |
| Driveable | Crane cockpit (1.25) |

**Escalation timing (all [WIKI]):** Buoy's shark arrives after about 2 min; Wheel starts breaking at about 2–3 min. Many stages (Ring, Grind, Incinerator, Chutes, Girders, Gondola, Lighthouse, Blimp) have none.

---

## Gaps
1. Current round time-limit value and time-out result (last published: 5 min → draw, 2016–17).
2. Default local "Wins" value; whether online stages change every round or every N rounds today.
3. The round-end presentation before the balloon screen (winner text? slow motion? camera on the winner?).
4. Draw-window length.
5. Frame timings for punch, headbutt, dropkick, KO and get-up. YouTube blocked downloads twice, and the trailers are too edited. A screen capture of real gameplay would close this.
6. Camera zoom limits and the exact pitch per stage.
7. Exact hold thresholds for Ctrl (headbutt vs duck), M (kick vs lie down) and Space (jump vs run/sit).
8. All bindings come from community sources that agree over 2017–2026; I could not read the in-game input screen.

## Notes against `gang-beasts-mechanics.md`
- **Wake-up mash:** that doc says "attack and jump" (wiki). Forum regulars in 2017 and 2025 say **jump only**, which matches the loading-screen hint [M12][M39]. Treat jump as primary.
- **Backflip/flip kick:** that doc says hold kick about 0.5 s, then jump. One PC guide says about 1.3 s, and 1.28 (2025) made backflips easier. The exact time is still unknown.
- **Dropkick vs backflip:** the input order matters. Jump first, then kick = dropkick. Kick held first (lean back), then jump = backflip [M30][M32]. One 2026 press guide swaps tap and hold [M25], so treat it as low quality.

## Sources
- M1. Fandom, Category:Melee and Category:Gang (API). https://gangbeasts.fandom.com/api.php?action=parse&page=Category:Melee&prop=wikitext&format=json
- M2. Xbox Store, Gang Beasts capabilities. https://www.xbox.com/en-US/games/store/gang-beasts/BPQZT43FWD49/0001/B0VQ7RSJVPK4
- M3. Fandom, Death Barrier. https://gangbeasts.fandom.com/wiki/Death_Barrier
- M4. Fandom, Updates (1.13 and 1.16 notes mirrored). https://gangbeasts.fandom.com/wiki/Updates
- M5. GBSU server mod source (GameMode timer, rotation config). https://git.gaboule.com/GGM/GBSU
- M6. NoTimeLimit mod (patches `GameMode.SetupTimer`). https://thunderstore.io/c/gang-beasts/p/TheUltimateNuke/NoTimeLimit/
- M7. Patch notes 0.4.3 (Sep 2016). https://store.steampowered.com/news/posts/?appids=285900&enddate=1474558546&feed=steam_community_announcements
- M8. Steam thread "Time Limits?" (2017). https://steamcommunity.com/app/285900/discussions/0/133260492058030989/
- M9. "Information on the 0.7.0 beta build" (Nov 2017), mirrored in [M4].
- M10. Patch notes 1.0.5 / 1.0.6 (2018). https://steamcommunity.com/games/285900/announcements/detail/1701687893730972581
- M11. Steam thread "Very low damage" (2018). https://steamcommunity.com/app/285900/discussions/0/1745594817434478030/
- M12. Steam thread "Why am I not getting up?" (2025). https://steamcommunity.com/app/285900/discussions/2/600775809837332642/
- M13. Steam guide "Gang Beasts ALL about him" (Darkwarro, 2018–25). https://steamcommunity.com/sharedfiles/filedetails/?id=1491085708
- M14. Patch notes 0.4.1 (Aug 2016). https://gangbeasts.game/posts/2017/5/30/patch-notes-for-the-gang-beasts-041-unstable-build
- M15. Patch notes 0.5.6 (Apr 2017). https://gangbeasts.game/posts/2017/5/30/patch-notes-for-the-gang-beasts-056-beta
- M16. Valentine's update 1.0.4 (Feb 2018), mirrored in [M4].
- M17. Steam thread "How to play with mouse and keyboard" (2017). https://steamcommunity.com/app/285900/discussions/0/1620599015880426986/
- M18. GameRant Xbox controls (2023). https://gamerant.com/gang-beasts-xbox-controls-guide/
- M19. Steam thread "have the devs given up?" (2024). https://steamcommunity.com/app/285900/discussions/0/4638238788728969152/
- M20. Steam thread "Alternate Spectating" (2017). https://steamcommunity.com/app/285900/discussions/0/133261370001501491/
- M21. Steam thread "Some sort of dynamic camera?" (2017). https://steamcommunity.com/app/285900/discussions/0/142261352664687658/
- M22. PlayStation Store listing. https://store.playstation.com/en-us/product/UP2154-CUSA04794_00-GANGBEASTSPS04NA/
- M23. Magic Game World keybindings (2023). https://www.magicgameworld.com/gang-beasts-keybindings-complete-keyboard-controller-layout/
- M24. keyboardcontrols.com. https://keyboardcontrols.com/shortcuts/games/gang-beasts/
- M25. Dexerto controls (updated 2026). https://www.dexerto.com/guides/gang-beasts-control-guide-for-xbox-ps4-pc-1725828/
- M26. Mejoress PC controls (2024). https://www.mejoress.com/controls-for-gang-beasts-pc/
- M27. Boneloaf Steam guide, input reference for 0.1.2 (2014, historical). https://steamcommunity.com/sharedfiles/filedetails/?id=308178786
- M28. Steam guide "GANG BEASTS CONTROLS + MOVES" (pan, 2021–23). https://steamcommunity.com/sharedfiles/filedetails/?id=2693889024
- M29. Gamepur controls (2022). https://www.gamepur.com/guides/gang-beasts-controls-guide-for-all-systems-pc-xbox-playstation-and-switch
- M30. Steam thread "Backflip" (2016). https://steamcommunity.com/app/285900/discussions/0/353916184351055253/
- M31. PC combo list via Ponfish/Poinfish summary. https://www.ponfish.com/wiki/how-to-play-gang-beasts-on-the-computer
- M32. Steam guide "How to backflip on gang beasts (for pc)" (2019–20). https://steamcommunity.com/sharedfiles/filedetails/?id=1932919306
- M33. Patch 1.28 notes (2025), mirrored in [M4].
- M34. Update 1.27 (Aug 2025). https://gangbeasts.game/posts/2025/8/11/improved-glass-destruction-update-127
- M35. SteamSolo mirror, "How to butt scoot and back flip" (2016). https://steamsolo.com/guide/how-to-butt-scoot-and-back-flip-on-pc-or-laptop-gang-beasts/
- M36. Steam guide "Special Movement & Tactics" (2016–21). https://steamcommunity.com/sharedfiles/filedetails/?id=711806968
- M37. Steam threads on the penguin/belly slide (2016). https://steamcommunity.com/app/285900/discussions/0/451851477877376986/ · https://steamcommunity.com/app/285900/discussions/0/365163686064022496/
- M38. Fandom, K.O. mechanic. https://gangbeasts.fandom.com/wiki/K.O._mechanic
- M39. Steam thread "Knockout Times" (2017). https://steamcommunity.com/app/285900/discussions/0/133259956010023919/
- M40. Fandom, Lighthouse (camera trivia). https://gangbeasts.fandom.com/wiki/Lighthouse
- M41. = M21.
- M42. Steam thread "Horrible new update !!!" (Jun 2024). https://steamcommunity.com/app/285900/discussions/0/6811212184811837881/
- M43. Fandom, Beasts. https://gangbeasts.fandom.com/wiki/Beasts
- M44. Fandom stage pages: Category:Stages, Subway, Train, Grind, Incinerator, Vents, Towers, Wheel, Buoy, Trawler, Roof, Crane, Elevators, Trucks, Containers, Gondola, Lighthouse, Billboard, Girders, Chutes, Blimp, Ring, Aquarium. https://gangbeasts.fandom.com/wiki/Category:Stages
- Footage: official Steam trailers "Announce Trailer" and "Crane Trailer" (store app 285900), 720p60, frame-stepped locally (scratch only).

### Close eliminations in Jelly Melee

The [0.7.0 notes](https://gangbeasts.fandom.com/wiki/Updates) describe a longer draw window. The [1.0.6 notes](https://steamcommunity.com/games/285900/announcements/detail/1701687893730972581) confirm that a draw advances the rotation. See M9–M12 for the no-point rule and reports. The exact window is unpublished. We allow 30 additional 60 Hz steps, including the last one, after a fall or drowning leaves one survivor. The remaining fighter stays under normal physics and no point is sent during this half second. Zero survivors draw immediately. The stage deadline and uncontested forfeits still settle immediately. The normal five-second round result shows the verdict before the next countdown.
