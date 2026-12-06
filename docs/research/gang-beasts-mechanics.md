# Gang Beasts: combat and physics mechanics research

Research date: 2026-12-05. Scope: how Gang Beasts (Boneloaf, Unity/PhysX) handles balance, strikes, knockouts, grabbing, climbing and stamina, plus how comparable active-ragdoll games (Human: Fall Flat, TABS) implement the same ideas. This covers mechanics only. No assets, code or text are reused; everything below is paraphrased.

## How to read the evidence tags

| Tag | Meaning |
|---|---|
| **[DEV]** | Stated by Boneloaf: patch notes, dev posts, or a developer quote relayed from the official Discord. |
| **[CODE]** | Seen in decompiled code of community mods on Thunderstore. These show real field and method names from the shipped game, but not the game's own tuning values unless noted. |
| **[WIKI]** | Community wiki (Fandom). Usually accurate but unofficial, and one line is disputed by an editor inline. |
| **[COMMUNITY]** | Steam guides, forum regulars, player lore. Often right about *what* happens, sometimes wrong about *why*. |
| **[INFERENCE]** | My reading of the evidence. Not stated by any source. |
| **[OURS]** | A number or rule proposed for our server, not taken from any source. |

---

## 1. Summary of the design model

Gang Beasts is a fully physics-driven brawler. A long-time forum regular says the only canned animation is the eyes opening and closing; every body movement is procedural forces [26] [COMMUNITY]. Boneloaf call it their "procedural character animation system" [DEV]. The core loop:

1. **Bodies are ragdolls kept upright by external forces.** Locomotion runs through an invisible sphere rolled under the hips, not through stepping legs. That is why Beasts have stubby, footless legs [14] [WIKI]. The shipped game has a method called `RunCycleRotateBall` on its movement handler, which confirms the rolling ball [15] [CODE].
2. **Damage comes from collisions.** Any collision (fist, head, foot, prop, floor, train) deals damage scaled by impact force. Attacks work by putting a damage multiplier on the striking body part [1] [WIKI], [5] [DEV].
3. **There is a hidden HP pool and a burst threshold.** A Beast has 100 HP. It is knocked out when HP reaches 0, or when it takes 40 or more damage in a single physics frame [1][2] [DEV via Discord quote].
4. **Knockouts escalate.** Each KO adds +1 s to a maximum KO time, which decays slowly while you stay conscious. Mashing buttons shortens the KO slightly. You revive at full HP [2] [DEV].
5. **Eliminations come from the stage, never from HP.** You win by throwing, dragging or knocking opponents off the stage or into hazards. A KO just gives the other player time to do that.
6. **Grabs are physics joints with a stamina budget.** Each hand is bound to its own button: tap to punch, hold to grab. A grab is a temporary joint per hand with a break threshold. Stamina drains while holding and limits hanging and carrying [3][9][15] [DEV][CODE].

The fighting rewards **position and momentum, not combo inputs**: grab from behind, use spin and run-up speed, time dives, and throw near edges [18][26] [COMMUNITY].

---

## 2. Active ragdoll balance

### What keeps Beasts upright
- **Rolling-ball locomotion.** Short legs exist because "an invisible sphere made to roll on the floor" simplifies movement and keeps the body balanced and upright. Colliders are only spheres and capsules, for speed [14] [WIKI]. The PowerWalk mod patches `MovementHandeler_HumanoidMediumEctomorph.RunCycleRotateBall` and its `_cycleModifer` to change walk speed [15] [CODE]. "HumanoidMediumEctomorph" suggests one movement handler per body type [INFERENCE].
- **Fewer concurrent forces.** In 2014 the characters were rebuilt to "reduce the number of concurrent forces acting on them" so that climbing, straddling, kicking and stairs would work [28] [DEV]. Early pre-alpha notes mention tuning hip-joint articulation for faster lateral movement, foot placement, and "less rigid" falling postures [13b] [DEV].
- **Torque alignment.** The lift code in the PowerLift mod calls the game's own `AlignToVector(rigidbody, axis, target, …)` helper to steer upper arm and forearm toward a target direction [15] [CODE]. Human: Fall Flat uses a helper with the same name and the same idea (see section 9). So arms and torso are probably steered by applied torques toward target directions, not by joint motors [INFERENCE].
- **Drag.** Boneloaf tuned per-character drag several times: to make movement "less erratic" and to shorten maximum throw distance [6] [DEV], and to make lifting and throwing characters easier [5] [DEV].

### What makes them lose balance
No source gives a numeric "stagger threshold". The observed behaviour:
- **Hits and impacts.** Strong strikes, dropkicks and props knock players over even without a KO [16][18] [COMMUNITY]. The dev team says they deliberately moved away from players getting flung far by normal hits [26] [COMMUNITY, reporting dev intent].
- **Self-inflicted.** Penguin slides into walls, backflips, body slams, missed dives and misjudged headbutts can knock *yourself* down or out [16][17] [COMMUNITY]. Since 0.6.0, missing a forceful move (diving headbutt, dropkick, sliding kick) can "concuss the assailant temporarily" [7] [DEV].
- **Walking into things.** No source says that walking into ordinary geometry trips a Beast. The rolling ball under the hips rides over small obstacles, which is the point of that design (early large-footed prototypes "kept getting caught on things" [14] [WIKI]). Losing balance comes from impulses, ledges, slopes and moving platforms, not from normal walking [INFERENCE].
- **Ledges and moving stages.** Falling is a separate state. Early patch work made falling characters easier to swing and less rigid [13b] [DEV].
- **Water.** Characters float but lose stamina, and concussed characters sink [11] [DEV].

### Wobble
Wobble comes from soft torque alignment plus a body that is heavy relative to its control forces. Gang Beasts publishes no numbers. Wobble is the emergent result of under-damped steering forces [INFERENCE].

---

## 3. Punches, kicks, dropkicks

### Punches
- **One button per hand.** Left and right arm each have a button (LB/RB, L1/R1, or left/right mouse). **Tap = punch; hold = grab** with that hand [34][17] [DEV controls / COMMUNITY]. Boneloaf once renamed "left grab" to "left punch" in the English UI to match other languages [12] [DEV].
- **The same input goes through `ControlHandeler_Human.PunchGrab`.** An `armActionTimer` tracks how long the arm button has been held. The PowerThrow mod treats a release after more than 0.2 s on the timer as a throw/grab release [15] [CODE]. So the punch/grab split is probably around 0.2 s of hold time [INFERENCE].
- **No charge button.** Holding the button grabs; it does not charge a punch. Punch strength comes from:
  - **Fist velocity.** Damage scales with impact speed [COMMUNITY, many threads]. This matches TABS, where damage = collision force × multiplier [31].
  - **Spacing between punches.** Mashing makes punches weaker and less accurate; spacing them out gives more force and precision [19] [COMMUNITY]. The shipped game has an `inputSpamForceModifier` on `Actor`, described by a modder as "the force decay when punching or jumping too frequently" [15] [CODE]. This anti-mash decay is confirmed in code; its curve is unknown.
  - **Body momentum.** The "haymaker" or "super punch": spin or run, then throw the punch about half a second early, ideally at the head [17][18] [COMMUNITY].
  - **Per-character modifiers.** `Actor._punchForceModifer` and `Actor._punchDamageModifer` exist, and there is a global `punchForceMul` [15] [CODE]. The Waves AI uses lower values. Mods describe default values as small (≤ 10) [CODE]; exact defaults are unknown.
- **Head targeting.** Punches auto-aim at nearby targets and prefer the head, because heads take more damage per blow than body or limbs [13] [DEV 2013]. Later builds target "susceptible body parts" when punching, kicking, butting and grabbing (1.0.5) [12] [DEV]. Holding **Lift** while punching raises the arms so punches land on the head, which also gets past bulky costumes [17] [COMMUNITY].
- **Close range.** 1.13 raised punch velocity for close targets, improved how punch and grab targets resolve, and added extra arm force in the pose just before a punch or grab, for consistency [3] [DEV].
- **No punching during a headbutt.** Arms flail with no attack until the headbutt ends [19][26] [COMMUNITY]. 1.0.6 fixed punch and headbutt forces being calculated at the same time [12] [DEV]. Punching at someone behind you becomes an elbow [19] [COMMUNITY].
- **Stagger vs KO.** A normal punch mostly chips HP. KOs come from accumulated damage or one big frame of 40+ damage. Single punches rarely reach 40 unless they are fast, aimed at the head, and backed by momentum [1][19] [WIKI/COMMUNITY]. Players reported KOs that felt random ("one hit in the face and I'm out"). That is the hidden-HP model at work: the last hit lands on an already-damaged opponent [COMMUNITY + INFERENCE].
- **Grab + punch ("brawl").** Hold the opponent with one hand and punch with the other. In 2013 the devs called this "brutal" and planned a weakening grip in response [13] [DEV]. It is still the core "brawler" style [18] [COMMUNITY].

### Kicks
- **Kick (tap).** A small stomp with little damage. Useful on someone below a ledge [18] [COMMUNITY]. 0.5.0 limited kick spam [5] [DEV].
- **Dropkick.** Jump, then press and hold kick (originally "jump immediately before holding kick") [8] [DEV]. Dropkicks are "reverse dives" that deal damage through hip/leg collisions [8] [DEV]. They carry extra damage, and missing one can concuss you [7] [DEV]. Players treat it as a near-guaranteed KO on a clean hit [17][18] [COMMUNITY]. Dives deal most damage to the *body*, not the head, and speed matters [19] [COMMUNITY]. Dropkick and dive states have "minimal assistive targeting" [10] [DEV].
- **Dropkick variants** [17][18] [COMMUNITY]: charged dropkick (tap jump+kick, then hold both), drop slide, diving dropkick (run, hold kick for about 1 s, lunge; the hardest hitting), accelerated dropkick (add a headbutt mid-air to push forward), and flip kick (hold kick about 0.5 s, then jump: a backflip that counters dives).
- **Rear slide.** Hold kick while running [10] [DEV]. **Lie back:** hold kick when still [16] [COMMUNITY].

---

## 4. Headbutt

- **Input.** Tap the duck/crouch button for a standing headbutt (added 0.3.0) [10] [DEV]. Tap then immediately hold for a **charged headbutt**: you lean back further and hit harder, but self-KO is easier [18] [COMMUNITY]. Jump + headbutt gives a **flying/diving headbutt**. Originally headbutts were "forward dives" that dealt damage when the head/face collided [8] [DEV].
- **Why it beats punches.** The head is heavy and carries the whole torso's momentum, and the headbutt state applies a damage multiplier to the head collider. 1.25 fixed some hats that gave headbutts "unintentionally excessive force", which shows headbutt damage is collision-based on whatever is attached to the head [12b] [DEV]. In early versions headbutts were strong enough that Boneloaf lowered their damage in 0.3.1 [10] [DEV]. Players complained about "headbutt spam", and the standing headbutt's range was later reduced [21] [COMMUNITY]. Community claims headbutts hit harder backwards [16] [COMMUNITY].
- **Risk.**
  - Your own head is the striking surface, and the head is a weak point [1] [WIKI].
  - You take more damage while mid-strike (minor increase) and much more while mid-dive (major increase) [1] [WIKI], [19] [COMMUNITY].
  - Missing a forceful dive can concuss you [7] [DEV].
  - You cannot punch until the headbutt ends [19] [COMMUNITY].
  - Running into a headbutt "softens" it [17] [COMMUNITY]. The likely cause is that forward momentum moves the head along with the target, lowering relative velocity [INFERENCE].
- **Design intent.** Headbutts and dropkicks were added so that head and foot contacts deal real damage. Boneloaf said landing them with enough force to concuss should be "sufficiently difficult" so it isn't frequent [8] [DEV].

---

## 5. Stun / knockout

### Damage accumulation
- 100 HP. Every collision from strikes, props or the environment drains it [1] [WIKI]. The HP bar used to show briefly above the head. It was hidden because players ran away to regenerate [1] [WIKI]. The game still has a hidden status bar. The KnockoutBars mod re-enables it and shows `healthBarBack`, `staminaBarBack` and the `unconsciousTime` bar [15] [CODE].
- **HP regenerates continuously while awake** [22] [COMMUNITY]. No rate is published.
- **Weak points:** head, stomach and crotch take extra damage [1] [WIKI], [19] [COMMUNITY]. 0.5.0 raised damage to chest, waist, hips, arms and legs, leaving head, stomach, crotch, hands and feet unchanged [5] [DEV]. 0.5.0 also scaled character-strike damage "to inflict more violence than other collisions" [5] [DEV]. In other words, player hits are weighted above environmental bumps.
- **Damage-received multipliers** [1] [WIKI]:
  - mid-strike: small increase
  - mid-dive: large increase
  - airborne: some increase
  - knocked out: immune
  - just revived: damage reduction that fades out
- The status component (`StatusHandeler`) has fields `healthDamage`, `knockoutThreshold`, `staminaDamage`, `stamina`, `maxStamina`, `staminaRegeneration`, `unconsciousTime`, `minUnconsciousTime`, `invulnerable` and `immortal`, and methods `AddDamage(type, amount, source)`, `CheckConscious()`, `SetMaxUnconsciousTime()` and `UpdateStamina()` [15] [CODE]. To force a KO, the ForceKO mod pushes both `healthDamage` past `knockoutThreshold` and `staminaDamage` past `maxStamina`. So stamina is probably also part of the consciousness check [INFERENCE].

### KO trigger and duration (developer quote, ~2018 [2] [DEV via Discord])
- KO if damage in a single frame exceeds `knockoutThreshold` (**40**), or if HP reaches **0**.
- On entering KO: `maxUnconsciousTime += 1 s` (capped at **6 s** at the time), and `unconsciousTime = maxUnconsciousTime`.
- `unconsciousTime` drains at **1 per second**.
- Revive at full HP when `unconsciousTime` reaches 0 or HP reaches 100%.
- `maxUnconsciousTime` decays at **0.1 per second**, so escalation fully resets after about 60 s without a KO.
- **Mashing:** each valid input removes 0.05 s and adds 5 HP. It can trigger at most once every 0.5 s.
- You cannot be KO'd again while already KO'd.

Later changes and caveats:
- **2020 (1.13):** locally, each KO added 1 s **up to a maximum of 20 s**. A bug had fixed online KOs at 4 s; that was fixed [3] [DEV]. The cap therefore changed from 6 to 20 between 2018 and 2020.
- Community members add that **harder final hits give longer KOs** (train > punch) [21][23][36] [COMMUNITY]. One player claims +1.5 s or +3 s per KO depending on hit strength and remaining HP [22] [COMMUNITY]. The dev quote does not mention hit strength, so treat that as lore.
- **Mashing** has gone back and forth: all buttons, then only jump, now "attack and jump" [1][23][36] [COMMUNITY/WIKI]. By the dev numbers it is weak: about 0.1 s per second of mashing, roughly 10% faster [INFERENCE from [2]].
- **Anti-camping:** 1.13 added post-revive damage reduction, 100% fading to 0% over 10 s [3] [DEV]. 1.16 shortened the timer to **4 s** [4] [DEV]. Before KO'd players became immune, opponents could keep someone down indefinitely by punching them [21] [COMMUNITY], [1] [WIKI].
- Historical: pre-alpha KO'd you below 50 HP and revived you at 50 HP regenerated [1] [WIKI]. Several patches made concussions "less immediate" or "less frequent" (0.2.4, 0.5.2) [6] [DEV].
- Players repeatedly complain about both extremes: KOs that are too short (1–2 s, "no fun") and too long (minutes after repeated KOs) [21][6-comments] [COMMUNITY].

### Visuals and the "dizzy" state
- On KO a unique sound plays and the **eyes close** [1] [WIKI]. Vanilla Gang Beasts has no stars or X-eyes. There are community mods named "KoStars" and "SlowMoKO" that add stars and slow motion [15] [CODE], which suggests the base game lacks them [INFERENCE].
- **No source documents a separate pre-KO dizzy or stagger state.** The game goes from hidden HP straight to unconscious. The 0.5.7 notes use "concussed" as a synonym for KO'd [11] [DEV]. A pre-KO wobble state would be our own addition (see section 10).

---

## 6. Grabbing, lifting, throwing, dragging

- **Independent hands.** Holding a hand's button grabs whatever that hand touches: a body part, a ledge, a prop or a rope. Each hand has its own `leftGrabJoint`/`rightGrabJoint` (a Unity ConfigurableJoint), `…GrabRigidbody` and `…GrabInteractable` (with a `partOfRagdoll` flag) [15] [CODE]. Grabs are temporary joints created on contact and removed on release [7] [DEV]. 0.6.0 fixed cases where the grab system failed to reset temporary joints.
- **Targeting.** Grabs and punches prefer targets in front of you (0.5.0). Jumping has a short grab delay so you don't grab things behind you [5] [DEV]. Grab "attraction distances" pull the hand to close targets [3] [DEV]. Targeting also prefers objects that can hurt you, so you can catch incoming dropkicks and headbutts [8] [DEV].
- **Grip break.** Grabs have a break threshold, raised in 0.3.1 and again "slightly" in 1.13 [10][3] [DEV]. In Unity this is joint break force. Boneloaf noted that "break force values" were critical for grabbing, lifting, pulling and climbing when moving to PhysX 3.3 [29] [DEV]. Hard throws ("superthrows") break the victim's own grip [18] [COMMUNITY].
- **Lifting.** Press or hold **Lift** while grabbing to raise the held object or person overhead. With nothing held, Lift just raises the arms [34][25] [DEV controls/COMMUNITY]. The mod code shows lift as arm torque toward "up + 0.8 × chest-forward", plus an upward force on the held body and an equal downward force on the lifter's arm while grounded. The force is capped by a `liftStrength` stat [15] [CODE]; the mod's own numbers are not vanilla. Lifting a conscious opponent is hard because they grab back and squirm; lifting a KO'd one is easy [24-thread "Help."][34] [COMMUNITY]. 1.27 fixed walk cycles when carrying on stairs [12b] [DEV].
- **Throwing.** Lift the victim, build momentum (run, spin or swing), then release Lift or the grab [16][18][34] [COMMUNITY]. Throw speed is mostly the arms' and body's real velocity. Boneloaf "slightly increased the strength of throws" in 1.13 [3] [DEV], which implies a bonus impulse on release [INFERENCE]. Drag tuning also capped throw distance [6] [DEV]. A **power throw** adds a headbutt on release for extra push, and possibly a KO so the victim can't climb back [18] [COMMUNITY]. Grabbing the feet or legs with both hands lets you swing someone around [16] [COMMUNITY].
- **Slam.** Lift, then drop while still holding to slam them into the ground ("dirt feeder"), or throw onto rails and walls. Slams knock out reliably [16][18] [COMMUNITY].
- **Dragging KO'd players.** Grab any part and walk; carry to the nearest edge [17] [COMMUNITY]. KO'd bodies are fully limp (no grabs, no actions) [1] [WIKI].
- **Grip quality** [18] [COMMUNITY]:
  - Grabbing the back or shoulder blades is the "perfect grab": the victim can hardly reach you.
  - Grabbing the butt or crotch makes it hard for them to grip back and throws easy.
  - A foot grab gives the most throw control but is the easiest to wiggle out of.
- **Struggling free.** There is no dedicated mash-to-escape. You escape by moving and twisting, headbutting backwards, punching the grabber, kicking, or by their stamina running out [16][18] [COMMUNITY]. A forum regular in 2018 said Boneloaf planned a "break grabs by landing several hits" rule [26] [COMMUNITY, unverified]. One controls site claims "press punch to break free" [34] [low-quality source].
- **Grabbing on during throws.** A thrown or falling player instinctively grabs nearby surfaces or people. AI enemies do this too (0.2.6) [9] [DEV].

---

## 7. Climbing, mantling, ledge hanging, stamina

- **Basic climb.** Grab a ledge with both hands and press jump. For higher ledges, double-tap jump. Alternate hands while holding jump to climb walls [16][24][20] [COMMUNITY]. Double-tapping grab does a "punch-grab" that places the hand higher, for fast climbing [25] [COMMUNITY].
- **Hoisting.** Climbing "self lift" strength was raised in 1.13 [3] [DEV]. The hoist direction follows your movement input (0.6.0) [7] [DEV]. A slight body-alignment force turns you toward your input while climbing [3] [DEV]. Climbing applies per-arm targeting offsets [5] [DEV]. Feet push against walls while climbing (0.3.0) [10] [DEV].
- **Handstand / mantle.** While hanging, hold headbutt and then jump. Your legs go over your head and over the ledge; release grip and you stand up where your legs are. It is fast but slow to start and leaves you open [17][20] [COMMUNITY].
- **Ledge spring.** Spamming jump while hanging can pop you up fast, but works less each time until you touch ground [20] [COMMUNITY].
- **Grip stamina.**
  - Grabbing drains stamina. When it runs out the grip fails.
  - Since 2015, grip also "abruptly fails" after hanging on the same surface for a protracted time [9] [DEV].
  - Since 1.13, stamina drains while grabbing **even with feet on the ground**, to stop exploit positions [3] [DEV].
  - Stamina recovers when your feet touch ground and you are not holding [20] [COMMUNITY].
  - It drains more slowly while moving (0.3.4) [10] [DEV].
  - Controller rumble warns when grip stamina is nearly spent (1.0.4) [12] [DEV].
  - Early builds had a "grip strength" option to turn stamina off for climbing and lifting forever. It was a debug and accessibility toggle, and achievements were disabled with it [24][37] [DEV].
- **No published drain rates.** Players asked for about a 30 s cap on hanging because hangs dragged on for minutes [35] [COMMUNITY]. Stages also stop you climbing above set heights [25] [COMMUNITY].

---

## 8. Hit reactions: knockback, flinch, dazed

- **Knockback is pure physics.** Hits transfer momentum through colliders. There is no scripted flinch animation [26] [COMMUNITY]. Boneloaf "standardised" the force parameters of punches, headbutts and kicks (0.5.0) [5] [DEV], and generally reduced flinging [26].
- **Flinch is emergent.** A punch rocks the head and torso back while the upright forces pull them back up. That produces the "wobble" reaction [INFERENCE].
- **Dazed.** There is no documented intermediate dazed state in Gang Beasts (see section 5). Damage is invisible until the KO. Players found that unsatisfying ("I threw countless punches and nothing happened") [19][3b] [COMMUNITY].
- **Grab release on KO.** KO'd players can do nothing, so their grabs release [1] [WIKI]. Human: Fall Flat explicitly releases grabs for 3 s on KO (section 9).

---

## 9. Community techniques and what makes fights feel good

### Named techniques [COMMUNITY: 16, 17, 18]
| Name | What it is | Why it works |
|---|---|---|
| Brawl | One hand grabs, the other punches | Holds the target still and keeps punches on target |
| Haymaker / super punch | Spin or run, then punch early | Body momentum flows into the fist |
| Charged headbutt | Tap, then hold headbutt | Bigger lean-back gives more head velocity |
| Charged flying headbutt | Jump, tap, hold headbutt | One of the strongest moves; good for edge-guarding; leaves you open |
| Belly flop | Jump + headbutt held together | Low damage, high knockback |
| Dropkick and variants | Jump + hold kick (charged, slide, diving, accelerated) | Highest burst damage; self-KO risk on a miss |
| Flip kick | Hold kick about 0.5 s, then jump | Counter to dives; makes you hard to grab |
| Power throw | Release the throw, then headbutt | Extra push, plus a chance to KO so they can't climb back |
| Slam / dirt feeder | Lift, then drop while holding | KO from hitting the ground |
| Sunset flip | Grab the head with both hands, lift + charged headbutt, flip over | Puts you grounded and them airborne, ready to throw |
| Crouching tiger | Hold jump + kick + headbutt to lean back | Head out of range; punches angle upward |
| Handstand (lucha) | Hold headbutt, grab, jump | Mantling; riding on top of opponents |
| "Suplex" / "chokehold" | Not named techniques in Gang Beasts | Closest are the sunset flip and the back grab |

Players describe a **striker / brawler / grappler triangle**: strikers beat brawlers with burst damage, brawlers beat grapplers up close, and grapplers beat strikers by redirecting their committed dives [18] [COMMUNITY].

### Feel: what players say works or fails
- **Good:**
  - Damage that follows how hard you actually hit, so speed, aim and momentum matter [27-thread "physics engine"] [COMMUNITY].
  - Comedy from limp bodies being dragged.
  - Big committed moves (dropkicks) that pay off or backfire.
  - Grappling as a "tug of war for position" [26] [COMMUNITY].
- **Bad:**
  - Hits that "never seem to connect", with invisible HP so KOs feel random [19][3b].
  - Mash spam beating deliberate play [26].
  - Long chain-KOs that take you out of the round [21].
  - Being punched endlessly while down (since fixed with KO immunity) [21][1].
  - Endless hanging stalemates [35].
- **Boneloaf's own fixes for "floaty" or inconsistent:**
  - more arm force just before a punch or grab
  - higher punch velocity at close range
  - better target vector resolution [3]
  - less drag-driven erraticness [6]
  - assistive targeting on dives [10]

---

## 10. How active-ragdoll games implement this (technical notes)

### Gang Beasts (from the evidence above)
- Unity/PhysX. Collider-only bodies (spheres and capsules), with ConfigurableJoints between parts and for grabs [14][15].
- A rolling ball under the hips for locomotion (`RunCycleRotateBall`) [14][15].
- Torque-based alignment helpers (`AlignToVector`) for arms and lift [15].
- Collision-driven damage with per-part receive multipliers and per-move deal multipliers [1][5].
- A status component handling HP, stamina, KO timers and invulnerability [15].

### Human: Fall Flat (decompiled Assembly-CSharp, GitHub [32])
I read this as a reference design. The constants are HFF's, not Gang Beasts'.
- **Ball locomotion.** A sphere at the bottom of the body gets its angular velocity set directly to `speed / radius` along the walk direction, plus a constant push force (~300 N). An equal and opposite reaction goes into the ground or grabbed object to conserve momentum.
- **Upright support.** While standing, an upward "lift" force of about **0.8 × body weight** is split across head (~20%), chest (~60%) and waist (~20%), scaled by a "tonus" factor. The total torso force is fed back downward onto the ball and feet, so the body pushes against the ground rather than floating.
- **Horizontal stabilizer.** Each tick, a force pulls the hips (and weakly the head) horizontally over the ball's predicted position, with the equal and opposite force on the ball. This "keep COM over support" spring is what makes it stand.
- **Orientation.** `AlignLook` applies `torque = axis × angle × spring − angularVelocity × damping` (acceleration mode) per segment. Head, chest, waist and hips each have their own spring/damping, with roughly 2× multipliers from tonus. This is a PD controller applied as an external torque, not a joint motor.
- **KO trigger.** If the largest hit impulse summed over the last two physics frames exceeds **30 N·s**, the character goes unconscious for a fixed **3 s** and **releases grabs for 3 s**.
- **Recovery ramp.** After waking, torso tonus ramps from 0 to full over **1 s** and upward lift over **3 s**. Lift is also reduced right after leaving the ground. The body visibly "gets up" instead of snapping upright.
- **Falling states.** Airborne for more than 1 s gives Fall (weaker support); more than 3 s gives FreeFall (random torque, flailing).
- **Step-up assist.** When the ball hits a small step (floor normal above 0.7 and a wall normal below 0.4 within 7–10 cm), it gets an upward impulse. That is how ball-walkers climb kerbs without tripping.

### Totally Accurate Battle Simulator (Landfall, RPS interview [31])
- Upward "marionette" forces on torso and head, applied **only if a downward raycast from the head about the unit's height hits ground**. The force is stronger the closer the head is to the foot contact, i.e. the more slumped the unit is.
- A balance script compares the midpoint of the feet to the centre of mass and steps a foot toward the COM to avoid falling.
- Walking: thighs swing like pendulums, and feet get alternating up and down forces. Legs and feet are low-friction while swinging and grippy when planted.
- Damage = collision force × per-weapon multiplier (sword 5×; spear tip within 20 cm 10×; a club is 1×).
- Strikes are an animation **curve of force over time** with a small negative dip at the start (wind-up "tell"), then a large push toward the target.
- Held weapons are positioned by forces toward a torso-relative target (e.g. 50 cm forward).

### General active-ragdoll practice [33 and general]
- Balance with **external forces**: hips and head support plus a horizontal COM stabilizer. Use joint motors (PD drives) only for **pose**.
- **Reduce motor and balance strength on hit or KO, then blend back up.** That reads as stun.
- Separate "loses balance" (impulse beyond what the support forces can absorb) from "unconscious" (gameplay state with forces set to zero).

---

## 11. Design implications for our server (Rust + Rapier)

Values marked **[SRC]** are taken from Gang Beasts or HFF sources. **[OURS]** are proposed starting points to tune in playtests. Rates are per second; "tick" means one server physics step.

### 11.1 Body and balance
| Rule | Starting value | Basis |
|---|---|---|
| Locomotion via a ball collider under the hips, driven by angular velocity = target_speed / r, plus a push force. Apply the reaction to the ground or grabbed body. | walk ≈ 2.5 m/s, run ≈ 1.6× walk | Concept [SRC: GB wiki/code, HFF]; numbers [OURS] (HFF uses 2.5 / 1.2 for ball speed by state) |
| Upright support force split head / chest / waist; feed the reaction into the ball | 0.8 × weight total; split 20 / 60 / 20 % | [SRC: HFF] |
| Horizontal COM stabilizer: spring hips over the ball | Full strength on hips, 0.2× on head | [SRC: HFF] |
| Segment orientation as external PD torque (spring × angle − damping × ω), per segment | Spring 2–4, damping 10–20 (acceleration units), scaled by `tonus` | [SRC: HFF], tune for wobble |
| Arm pose / reach: PD torque toward the target direction, with a max-torque clamp | Clamp = `arm_strength` stat | [SRC: GB `AlignToVector`, HFF] |
| **Stagger** (knocked off balance, still conscious): when tick impulse on the torso exceeds the stagger threshold, scale support and tonus to 30% for 0.35 s, then ramp back over 0.5 s | Stagger impulse ≈ 0.35 × KO impulse equivalent | [OURS]. GB has no explicit stagger state, so we add it to make hits readable |
| Walking into geometry does **not** cause a stagger; only impulses above the threshold do. Add a step-up impulse for small ledges. | Step ≤ 0.12 m | [SRC: HFF ball step assist; GB ball rationale] |
| Ground raycast gate: no support force without ground under the head or ball | Ray length ≈ body height | [SRC: TABS] |
| Airborne for more than 1 s: support at 50%. More than 3 s: free-fall flail. | 1 s / 3 s | [SRC: HFF] |

### 11.2 Damage model (collision-based)
Compute per contact pair per tick:
`damage = impulse_rel × k × part_recv_mult × attacker_part_deal_mult × state_recv_mult`

`impulse_rel` is the normal impulse, or relative normal velocity × reduced mass. Ignore contacts below a floor so walking and leaning do nothing.

| Rule | Starting value | Basis |
|---|---|---|
| Max HP | 100 | [SRC: GB] |
| Instant-KO burst: damage summed over one tick (or two ticks at 60 Hz) ≥ threshold | 40 | [SRC: GB] (HFF sums 2 frames) |
| Minimum damaging impulse | Tune so a brisk walk into a wall = 0 damage and a 3 m fall ≈ 10 | [OURS] |
| `k` (impulse→damage) | Tune so a clean standing punch to the head ≈ 12–15, to the chest ≈ 6–8 | [OURS] |
| Receive multipliers by part | Head 2.0, stomach 1.5, crotch 1.5, chest/hips 1.0, arms/legs 0.7, hands/feet 0.4 | Weak points [SRC: GB]; numbers [OURS] |
| Deal multipliers (attacking collider only, while the move is active) | Punch 1.0; standing headbutt 1.6; charged headbutt 2.2; stomp kick 0.6; dropkick 2.5; diving headbutt 3.0; thrown prop 1.0 × prop factor | Concept [SRC: GB wiki trivia, patch 0.6.0]; numbers [OURS] |
| Player-vs-player hits weighted above environment bumps | Environment × 0.6 | Concept [SRC: GB 0.5.0]; number [OURS] |
| Attacker's own receive multipliers | Mid-strike ×1.15, mid-dive ×1.6, airborne ×1.2 | Concept [SRC: GB wiki]; numbers [OURS] |
| Missed dive self-concussion: a dive ending in a hard head/feet contact with world geometry applies its deal multiplier to yourself | Same formula | [SRC: GB 0.6.0] |
| **Anti-mash decay**: each strike's force and damage × `spam_mult`, where `spam_mult = clamp((t_since_last_same_limb − 0.15) / 0.45, 0.35, 1.0)` | Full power at ≥ 0.6 s spacing | Concept [SRC: GB code `inputSpamForceModifier`, community]; curve [OURS] |
| HP regen while conscious | 6 HP/s after 2.0 s without damage | Existence [SRC: GB community]; numbers [OURS] |
| Show damage feedback (hit flash, sound pitch by damage, low-HP wobble) | Always | [OURS]. Fixes GB's top complaint that KOs feel random |

### 11.3 Knockout
| Rule | Starting value | Basis |
|---|---|---|
| Enter KO at HP ≤ 0 or burst ≥ 40 | See 11.2 | [SRC: GB] |
| `max_ko += 1.0 s` per KO; `ko_timer = max_ko`; timer drains 1/s | First KO lasts `base + 1` | [SRC: GB] |
| Base KO duration | 2.0 s (first KO = 3 s) | [OURS]. GB's numbers give 1 s at first KO, which players called too short; HFF uses a flat 3 s |
| Heavy-hit bonus: burst ≥ 2× threshold adds +1 s to this KO only | +1 s | Community lore [COMMUNITY]; value [OURS] |
| Escalation cap | 8 s | GB cap moved 6 → 20 s [SRC]; 8 s is [OURS], a compromise matching player requests for 5–10 s caps |
| Escalation decay while conscious | −0.1 s/s (resets in ≤ 80 s) | [SRC: GB] |
| Mash to wake: each valid press (any action button) −0.08 s, max 1 press per 0.25 s | Up to ~0.32 s/s, about 25% faster | Concept [SRC: GB]; GB value (−0.05 per 0.5 s) is nearly invisible, so ours is stronger [OURS] |
| While KO'd: immune to damage, all grabs released, inputs ignored except mash, tonus and support = 0 (limp), eyes-closed state flag for the client | — | [SRC: GB wiki; HFF releases grabs] |
| Cannot re-KO while KO'd | — | [SRC: GB] |
| Revive at full HP | — | [SRC: GB] |
| Revive ramp: tonus 0→1 over 1.0 s, support 0→1 over 2.0 s | — | [SRC: HFF uses 1 s / 3 s]; 2 s [OURS] for snappier brawling |
| Post-revive damage reduction 100% → 0% linearly over 4 s | 4 s | [SRC: GB 1.16] |
| Pre-KO "dazed" telegraph: when HP < 30, tonus × 0.75 plus small random torque on head and chest, and a client effect (stars/sway) | HP 30 | [OURS]. Not in GB |

### 11.4 Strikes and inputs
| Rule | Starting value | Basis |
|---|---|---|
| Each arm button: release before 0.2 s = punch; held past 0.2 s = grab with that hand | 0.2 s | [SRC: GB code hint `armActionTimer > 0.2`] + [INFERENCE] |
| Punch: drive the hand toward the target point (head-preferred auto-target within ~1.2 m, ±60° cone) with a force spike lasting ~0.12 s, after a short pre-pose force on the arm | Pre-pose 0.05 s | Concept [SRC: GB 1.13, IndieDB]; numbers [OURS] |
| Lift held while punching: aim at the head | — | [SRC: community] |
| No punches during a headbutt (arms disabled until the headbutt ends) | Headbutt ~0.35 s | [SRC: community + 1.0.6]; duration [OURS] |
| Charged headbutt: tap then hold = lean back 0.25 s, then snap; higher deal multiplier; self-damage risk via normal collision rules | — | [SRC: community]; timing [OURS] |
| Dropkick: jump, then kick held = both legs extend, torso tilts back, the leg/hip colliders get the 2.5× deal multiplier, attacker gets mid-dive receive ×1.6 | Active until landing or 0.8 s | [SRC: GB 0.2.5/0.6.0]; numbers [OURS] |
| Body momentum counts automatically (damage from relative impulse), so spin and run-up punches emerge on their own | — | [SRC: GB physics-based damage] |

### 11.5 Grabs, stamina, lift and throw
| Rule | Starting value | Basis |
|---|---|---|
| Grab = Rapier impulse joint (spherical or fixed) created at the contact point between hand and target collider, one per hand | — | [SRC: GB per-hand joints] |
| Grip break: if a hand joint's force exceeds the break force, remove the joint (Rapier has no built-in break force; read joint impulses each tick) | 2.5 × own body weight per hand | Concept [SRC: GB "grip break threshold"]; number [OURS] |
| Stamina 0–100. Regen +30/s when not grabbing and grounded, after 0.5 s | 100 / 30 | [OURS]. GB has `maxStamina`/`staminaRegeneration` but values are unknown |
| Drain per hand: hanging with feet off ground 10/s; holding a conscious person 6/s; holding a KO'd body or prop 3/s; lifting overhead +8/s; climbing hoist +12/s | — | Drains even on ground [SRC: GB 1.13]; numbers [OURS] (gives ~5 s two-hand hang, ~16 s one-hand carry) |
| Same-surface hang limit: after 20 s on one object the grip fails regardless of stamina | 20 s | [SRC: GB 0.2.6 concept]; number [OURS] (players asked for ~30 s) |
| At stamina 0: release all grabs; no new grabs until grounded for 0.5 s | — | [OURS] |
| Victim hits on a grabber drain the grabber's stamina | 1.5 × damage dealt | [OURS], matching the community-reported plan to break grabs with hits |
| Lift: with ≥ 1 hand grabbed, PD-steer upper arm and forearm toward `up + 0.8 × chest_forward`; apply an upward force on the held body and an equal downward force on the lifter, clamped by `lift_strength` | Lift force cap ≈ 1.4 × held mass × g with two hands, 0.6× with one | Direction [SRC: GB code]; numbers [OURS] |
| Throw: on releasing Lift or grab while lifted, the target keeps its real velocity; add a release impulse of 1.25 × current hand velocity × target mass | 1.25 | "Slightly increased throw strength" [SRC: GB]; number [OURS] |
| Headbutt within 0.25 s of a release counts as a power throw (normal headbutt collision; nothing special needed) | — | Emerges from physics [SRC: community] |
| Climb: while grabbing with feet off ground and jump held, apply a hoist force at the chest toward the grab points + input direction | 1.2 × weight | Concept [SRC: GB 1.13 / 0.6.0]; number [OURS] |
| Ledge spring (jump spam while hanging) decays 30% per use until grounded | — | [SRC: community]; number [OURS] |

### 11.6 Rapier-specific notes [INFERENCE / engineering]
- Use `ActiveEvents::CONTACT_FORCE_EVENTS` with a per-collider `contact_force_event_threshold` to collect hit magnitudes. Rapier reports **forces**; multiply by `dt` to get the per-tick impulse for the burst check. Check the exact event fields against our Rapier version.
- Keep a per-character `strike_state` that maps active striking colliders to deal multipliers, so the same collision code covers punches, headbutts, dropkicks and environment hits. This mirrors GB's per-part damage multiplier approach [1].
- Apply balance as external forces and torques (`add_force`, `add_torque`) on hips, chest and head, not as joint motors. Reserve joint motors for limb pose. Scale everything by one `tonus` value per character, so stun, KO and recovery ramps are a single number.
- Debounce burst damage per attacker–victim pair (e.g. take the max impulse per pair per tick) so a multi-contact hit isn't counted several times.

---

## Sources

1. Gang Beasts Wiki (Fandom), "K.O. mechanic" (wikitext via API). https://gangbeasts.fandom.com/wiki/K.O._mechanic
2. Steam discussion "Knockout Time Option" (2018), quoting developer *SoporificDonkey* from the official Discord. https://steamcommunity.com/app/285900/discussions/0/1751232561625952952/
3. Steam announcement, Gang Beasts Aquarium Update (build 1.13), Dec 2020; same items in Beta 1/2 notes (Aug/Sep 2020). https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/3879252510628415885 · https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/3664194214735495685
   - 3b. Steam discussion "How the hell do you knock people out so easily." https://steamcommunity.com/app/285900/discussions/0/142261352641946873/
4. Steam announcement, Update 1.16 (Feb 2021): damage reduction timer 10 s → 4 s. https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/4051520269926417826
5. Steam patch notes 0.5.0 beta (Dec 2016). https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/3819571572131184663
6. Steam patch notes 0.5.2 beta (Jan 2017) and comments. https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/3819571572131184462 · https://steamcommunity.com/app/285900/eventcomments/1635292137560173342
7. Steam patch notes 0.6.0 unstable (Sep 2017). https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/3819571572131183648
8. Steam patch notes 0.2.5 (Jun 2015) and pre-release info. https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/424810855071246600 · https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/499119164375447834
9. Steam patch notes 0.2.6 (Sep 2015). https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/405678801263410948
10. Steam patch notes 0.3.0 (Dec 2015), 0.3.1/0.3.2 (Jan 2016), 0.3.4 (Apr 2016). https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/377538916262790720 · https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/341513286995989332 · https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/3819571572131185519
11. Steam patch notes 0.5.7 (Jun 2017), buoyancy and stamina. https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/3819571572131183852
12. Steam changelogs 1.0.4 (haptics), 1.0.5 (targeting), 1.0.6 (headbutt/punch forces), 1.0.8 (punch label). https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/3819571572131183344 · https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/2454911758740039138 · https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/2454914931398588614
   - 12b. Update 1.25 (headbutt force on hats) and 1.27 (lifting on stairs). https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1783872411947842 · https://gangbeasts.game/posts/2025/8/11/improved-glass-destruction-update-127
13. IndieDB dev post "Head Targeting and Other Moves" (James Brown, Nov 2013). https://www.indiedb.com/games/gangbeasts/news/head-targeting-and-other-moves
   - 13b. IndieDB "Gang Beasts 0.0.3 Pre-alpha Build Information" (2014). https://www.indiedb.com/news/003-pre-alpha-build-information
14. Gang Beasts Wiki (Fandom), "Beasts": collider design and invisible rolling sphere. https://gangbeasts.fandom.com/wiki/Beasts
15. Thunderstore Gang Beasts mods, decompiled sources (field and method names only): KnockoutBars, ForceKO, PowerWalk, PowerLift, PowerThrow, PowerGrip, OnePunchGB, WeakerNpcGB, SuperKickGB, BadTrainer, Blobz, KoStars, SlowMoKO. https://old.thunderstore.io/c/gang-beasts/p/TheUltimateNuke/KnockoutBars/source/ · https://old.thunderstore.io/c/gang-beasts/p/Zooks/ForceKO/source/ · https://old.thunderstore.io/c/gang-beasts/p/TheUltimateNuke/PowerWalk/source/ · https://old.thunderstore.io/c/gang-beasts/p/TheUltimateNuke/PowerLift/source/ · https://old.thunderstore.io/c/gang-beasts/p/TheUltimateNuke/PowerThrow/source/ · https://old.thunderstore.io/c/gang-beasts/p/TheUltimateNuke/PowerGrip/source/ · https://thunderstore.io/c/gang-beasts/
16. Steam guide "Special Movement & Tactics" (Penguinturd17). https://steamcommunity.com/sharedfiles/filedetails/?id=711806968
17. Steam guide "GANG BEASTS CONTROLS + MOVES" (pan, 2021–23). https://steamcommunity.com/sharedfiles/filedetails/?id=2693889024
18. Steam guide "The Moves of Gang Beasts" (Micheal Udderston, 2020). https://steamcommunity.com/sharedfiles/filedetails/?id=2026772241
19. Steam discussion "I seriously don't understand how attacks work" (2020). https://steamcommunity.com/app/285900/discussions/0/2796125475564421906/
20. Steam discussion "Tips for a noob?" (2017). https://steamcommunity.com/app/285900/discussions/0/1620599015883468212/
21. Steam discussion "On the nature of knock-outs" (2016). https://steamcommunity.com/app/285900/discussions/0/343785574531948394/
22. Steam discussion "Need help concussing" (2023). https://steamcommunity.com/app/285900/discussions/2/3807281160977273215/
23. Steam discussion "Knockout Times" (2017). https://steamcommunity.com/app/285900/discussions/0/133259956010023919/
24. Steam discussion "Climbing tutorial" (2014, with Boneloaf reply on grip limits). https://steamcommunity.com/app/285900/discussions/0/34096318781776292/
25. Steam discussion "Grip mechanics" (2015). https://steamcommunity.com/app/285900/discussions/0/483367798515475159/
26. Steam discussion "Why was the fighting changed?" (2018). https://steamcommunity.com/app/285900/discussions/2/1743355067092481026/
27. Steam discussion "About the momentum" (2014, Boneloaf reply on character refactor). https://steamcommunity.com/app/285900/discussions/0/34096318786895532/ · and "Discussion of the physics engine at use" (2016). https://steamcommunity.com/app/285900/discussions/0/152391995416478298/
28. Steam announcement "Beef City News" (Sep 2014), character rebuild. https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/3819571572131187530
29. Steam announcement "Build 0.1.5 and Information on the Transition to Unity 5" (Nov 2014), break-force values. https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/3819571572131187422
30. bit-tech, "Interview: Gang Beasts" (James Brown, 2014). https://bit-tech.net/reviews/gaming/pc/interview-gang-beasts/1/
31. Rock Paper Shotgun, "The unknowable chaos of physics in Totally Accurate Battle Simulator" (Wilhelm Nylund, 2020). https://www.rockpapershotgun.com/the-unknowable-chaos-of-physics-in-totally-accurate-battle-simulator
32. Human: Fall Flat decompiled source (research repo; files TorsoMuscles.cs, LegMuscles.cs, HumanMotion2.cs, Ball.cs, Human.cs). https://github.com/2837164889/HumanFallFlat
33. Jan Schneider, "Balancing Of Active Ragdolls in Games" (Medium, 2020). Only the intro was accessible: GB, HFF, Octodad and TABS all balance with external forces. https://medium.com/@jacasch/balancing-of-active-ragdolls-in-games-367f146b25fb
34. Controls references: GameSkinny https://www.gameskinny.com/tips/gang-beasts-controls-guide-for-pc-ps4-xbox-one/ · Dexerto https://www.dexerto.com/guides/gang-beasts-control-guide-for-xbox-ps4-pc-1725828/ · TheGamer (throwing) https://www.thegamer.com/gang-beasts-pick-up-throw-people-items/ · PC Game Spotlight (low quality) https://pcgamespotlight.com/action/how-to-pick-up-and-throw-enemies-in-gang-beasts
35. Steam discussion "A comprehensive guide to improving Gang Beasts Online" (2017), infinite hanging. https://steamcommunity.com/app/285900/discussions/0/1470840994976155408/
36. Steam discussion "Why am I not getting up?" (2025). https://steamcommunity.com/app/285900/discussions/2/600775809837332642/
37. Steam discussion "Grip Strength?" (2014). https://steamcommunity.com/app/285900/discussions/0/34096318859901955/

### Gaps
- No Boneloaf GDC talk or technical write-up on the character controller turned up. James Brown's interviews talk about design, not implementation [30].
- The fixed timing of GB moves (punch duration, headbutt lean time) and the stamina drain and regen rates are not published anywhere I could find. Every value for them above is **[OURS]**.
- Web searches targeting Reddit r/GangBeasts returned no usable threads, and YouTube guide descriptions were not reviewed. Steam guides and threads were the richest community source. Medium, IndieDB and Fandom were partly blocked: Fandom was read through its API, while [13] and [33] rely on search-engine excerpts.
