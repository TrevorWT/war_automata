# War Automata

**Author:** Trevor Thompson
**Repository:** https://github.com/TrevorWT/war_automata

War Automata is a turn-based battle simulation with a medieval theme, written in Rust and inspired by cellular automata such as Conway's Game of Life. Two teams, Red and Blue, place units on a 32×32 grid and then watch them fight. No team has an overall strategy. Each unit follows a few local rules based on its type and the nearest enemy, and the battle comes out of those rules. The point is to see how army makeup and starting positions lead to results such as fronts, clustered fights, flanking, or stalemates.

## How it works

**Setup.** Each team gets a budget of points (30 by default) to spend on units. Blue places units on the left half of the board and Red on the right. There are four unit types:

| Unit | Cost | Health | Behavior | Look |
|---|---|---|---|---|
| Basic | 1 | 4 | Deals 1 damage to each touching enemy. | plain square |
| Healer | 2 | 3 | Does no damage. Heals each touching ally by 1. | green outline |
| Priest | 4 | 5 | Does no damage. Converts every touching enemy to its own team. | gold outline |
| Commander | 6 | 6 | Deals 1 damage. Each touching ally that fights or heals gets +1 damage or +1 healing. | black outline |

A unit's current health is drawn as a number on its square. The number turns gold when a Commander is boosting that unit.

**A round** has four steps:

1. **First team moves.** Each unit takes one step. Units closest to their nearest enemy go first, so the front line clears room for the units behind it. Ties in this order are broken randomly using the battle's seed.
2. **Second team moves** in the same way. Which team moves first alternates every round, so neither side keeps the first-move advantage.
3. **Damage and healing.** Every unit takes the summed damage of the enemies touching it (counting the 8 cells around it) and gains the summed healing of the allies touching it. All results are worked out before any are applied, so the order units are processed in does not matter. Health is capped at the unit's starting health, and units at 0 are removed.
4. **Conversion.** Each Priest flips every enemy it touches to its own team. A converted unit keeps its type and health. All flips are decided before any are applied, so two opposing Priests that touch each other swap sides.

**Movement** is set by a list of rule "bands" in priority order. Every unit type currently uses the same two bands:

1. **Advance:** step to a free neighboring cell that is strictly closer to the nearest enemy.
2. **Sidestep:** if that is not possible, step to a free neighboring cell at the same distance.

Distance is Chebyshev distance, so a diagonal step counts as 1. When two choices are equally near, the one on the straighter line to the target wins. Any tie left after that is broken randomly using the battle's seed.

**Ending.** A team wins when the other team has no units left. If both teams are wiped out in the same round, or 500 rounds pass, the battle is a draw. The program keeps a running tally of wins and draws across battles. You can also play many battles back to back from the same setup to see which army wins more often. The team that moves first alternates from one game to the next.

### Code layout

The crate is a library (the simulation) plus a binary (the Macroquad window and controls).

| File | Contents |
|---|---|
| `src/unit.rs` | `Team`, `UnitKind`, `Unit`, per-type `Stats`, and movement bands |
| `src/board.rs` | `Board`: the grid, which holds at most one unit per cell |
| `src/setup.rs` | `Setup`: the placement phase, with team halves and budgets |
| `src/rules.rs` | Pure rule functions: nearest enemy, movement, damage, healing, boosts, conversion |
| `src/battle.rs` | `Battle`: round order, the seeded random number generator, and the outcome |
| `src/main.rs` | Drawing, input, animation, repeated battles, and the win tally |

The simulation does not depend on Macroquad, so it can be tested without opening a window. All randomness comes from a small seeded generator (splitmix64), so the same seed and the same board always play out the same battle.

Run `cargo doc --open` to read the API documentation. `docs/proposal.md` has the original proposal and `docs/plan.md` has the library notes.

## Building and running

You need stable Rust (built and tested with Rust 1.96, edition 2024). The only dependency is [Macroquad](https://macroquad.rs/), which Cargo downloads.

```sh
git clone https://github.com/TrevorWT/war_automata.git
cd war_automata
cargo run --release
```

On Linux, Macroquad needs the X11, OpenGL, and ALSA development headers. On Debian or Ubuntu, install them with:

```sh
sudo apt install pkg-config libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev
```

### Controls

**While placing units:**

| Input | Action |
|---|---|
| `Tab` or `1` to `4` | Pick a unit type (Basic, Healer, Priest, Commander) |
| Left mouse (click or drag) | Place the unit. The team depends on which half of the board you click. |
| Right mouse (click or drag) | Remove a unit and get its cost back |
| `+` / `-` | Raise or lower both teams' budget by 5 |
| `]` / `[` | Raise or lower how many battles to play in a row (hold `Shift` to change by 10) |
| `Space` | Start. A single battle starts paused. Repeated battles run at full speed without animation. |

**During a battle:**

| Input | Action |
|---|---|
| `Space` | Pause or resume |
| `N` | Step forward one round (this pauses the battle) |
| `R` | Rerun the same armies with a new seed |
| `S` | Go back to setup, keeping the placed units |
| `C` | Clear the win tally (works at any time) |

Damage flashes white, healing flashes green, conversions flash gold, and a removed unit bursts in its team's color.

## Testing

Run the tests with:

```sh
cargo test
```

There are 111 unit tests: 107 in the library and 4 in the binary. They cover:

- **Board:** bounds checks and neighbor lists at edges and corners.
- **Setup:** placing units only on your own half, budget limits, refunds when removing, and changing the budget after units are placed.
- **Rules:** choosing the nearest enemy and breaking ties, Advance and Sidestep around occupied cells, falling through from one band to the next, damage and healing happening at the same time, the health cap, Commander boosts, conversion (including two Priests swapping and two Priests competing for the same unit), and deaths.
- **Battle:** round order and which team moves first, win, draw, and round-limit outcomes, and the same seed always giving the same battle.
- **Binary:** mapping mouse position to grid cells, and the win tally and percentages.

Rule tests pass in a fixed tie-breaker (always take the first choice, or always the last) instead of random choices, so each one checks exactly one result.

To keep the code clean I also ran `cargo fmt --check` and `cargo clippy --all-targets`. I tested the program by hand by placing armies, stepping through rounds with `N`, and checking the results against the rules. I also played thousands of repeated battles with the same setup to check the balance between unit types and between first and second movers.

## Example

Start the program, press `1`, and drag a column of Basic units on the left (Blue) half. Press `4` and add a Commander right behind the column. Then press `1` again and drag a slightly longer column of Basics on the right (Red) half, so both teams spend about the same.

Press `Space` and then `N` a few times. Both lines advance until they meet in the middle. In the round they meet, a Red Basic touching one Blue Basic takes 1 damage and drops from 4 health to 3. A Red Basic touching both the Commander and a Blue Basic next to the Commander takes 1 from the Commander and 2 from the boosted Basic (1 + 1 boost), dropping from 4 to 1. The boosted Blue Basic's health is drawn in gold. That part of the line breaks first.

Press `S` to go back to setup, set the repeat count to 100 with `Shift`+`]` ten times, and press `Space`. The program plays 100 battles with these armies and shows the win counts and percentages for each team at the bottom of the window.

## What worked and what didn't

- **Worked:** Keeping the rules separate from the display made them easy to unit test, and having every random choice come from a seed made bugs reproducible. Resolving damage, healing, and conversion all at once removed problems caused by processing order. Alternating which team moves first, and moving the front line first, fixed early balance and "traffic jam" problems.
- **Didn't get done:** The `Retreat` and `FollowAlly` movement actions are defined but not implemented, so every unit type uses the same Advance/Sidestep movement. Healers and Priests charge the enemy instead of staying behind their own lines. Terrain was not added.

## Satisfaction and future work

I am satisfied with the results of my project. If I were to work on it longer, I would like to add more unit types and more unique interactions. The visual UI library was easy to implement, which was helpful.

Possible improvements:

- Implement `Retreat` and `FollowAlly` and give each unit type its own bands, so that, for example, Healers stay behind the front line and ranged units keep their distance.
- Add more unit types (ranged units were in the original proposal) and terrain.
- Save and load army setups, and export the results of repeated battles.

## Contribution, sources, and AI

I designed the rules and wrote the project.

Sources:

- [Macroquad documentation](https://docs.rs/macroquad/latest/macroquad/all.html)
- Macroquad examples: [snake](https://github.com/not-fl3/macroquad/blob/master/examples/snake.rs) and [game of life](https://github.com/not-fl3/macroquad/blob/master/examples/life.rs). I used these for the window, input, and grid drawing patterns.
- The Rust Book on [`match`](https://doc.rust-lang.org/book/ch06-02-match.html) and [derivable traits](https://doc.rust-lang.org/book/appendix-03-derivable-traits.html)
- The splitmix64 random number generator (Steele, Lea, and Flood, 2014)
- Conway's Game of Life, as the inspiration for local-rule simulation

### AI assistance

I used AI heavily as a guide. In almost all cases I wrote the code. When I was stuck, I would often have AI explain options to solve an issue and implement one based on my understanding and judgement. I had AI generate most of the documentation, including the rustdoc comments and a majority of this README file.

## License

This project is dual-licensed under your choice of:

- MIT License ([LICENSE](LICENSE))
- Apache License 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
