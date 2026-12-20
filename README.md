# BitTrace Drone Tag

Fly through moving gates and return to the pad in this green-vector arcade game.

**Play the released demo:** [Windows x64 download and checksum](https://github.com/billmathers-bittrace/bittrace-drone-tag-demo/releases/tag/drone-tag). Extract the full ZIP and open `BitTrace-Drone-Tag.exe`. The released binary includes the PC pilot and optional 8-bit board mode.

**Build and modify:** The MIT-licensed source in this repo is the **manual desktop game**: game physics, controls, courses, scoring, and rendering. It builds without private models or Forge. The full six-model pilot is in the released binary, not this source tree.

**Use Forge on your own model:** The [Rust lineup example](examples/forge-lineup/) builds against a Forge C export you generate separately. It demonstrates one synthetic decision; it does not control the desktop game. Start there, then use the [multi-model build guide](https://github.com/BitTrace-AI/forge-community/blob/main/examples/drone-tag/BUILD_GUIDE.md) and [model card](https://github.com/BitTrace-AI/forge-community/blob/main/examples/drone-tag/MODEL_CARD.md) to see how the release combined six decisions.

**Why the source build stops there:** The released pilot links six frozen Forge exports into the game. Leaving those artifacts out lets anyone build and change the manual game without private files or a Forge installation. The standalone example shows how to connect a model you generate yourself. It does not replace or reproduce the six-model pilot.

## Run it, change it, reuse the method

1. **Run it.** Verify the [Windows ZIP and checksum](https://github.com/billmathers-bittrace/bittrace-drone-tag-demo/releases/tag/drone-tag). Fly a course manually, then try the shipped pilot. The released binary has the full six-model pilot.
2. **Change one thing.** Follow [Build the manual game](#build-the-manual-game). Start with a course or a control in [`src/lib.rs`](src/lib.rs) and run the tests. This source build is manual play; it does not rebuild the six-model pilot today.
3. **Try Forge on your own task.** Run the [Rust lineup example](examples/forge-lineup/) with a Forge export you generate. Then read the [multi-model build guide](https://github.com/BitTrace-AI/forge-community/blob/main/examples/drone-tag/BUILD_GUIDE.md) to see how the game combined separate decisions. First verify one input-to-output path against a simple rule; then test the combined system in a full run.

## Build the manual game

On Windows x64, use Rust 1.90 or later and the Visual Studio C++ build tools.

```powershell
cargo test --locked
cargo run --locked
```

Enter starts a round; W/A/S/D move, arrow keys lift or turn, N changes course, and R restarts. M switches game type. See the keyboard legend for more controls.

On Windows, this source passed 44 Rust tests, the desktop startup smoke, and the complete built-in keyboard replay. These checks do not retest the original six-model pilot or hardware.

## Licensing

The BitTrace-authored **demo application and integration source** in this repository is [MIT-licensed](LICENSE), including commercial reuse of that source. Third-party dependencies retain their own licenses. The MIT license does not cover the Forge engine or API implementation, Forge binaries, separately distributed models or generated artifacts, or other proprietary BitTrace IP. Commercial use of proprietary BitTrace components in a product is subject to the applicable [BitTrace license](https://bittrace.ai/licensing/); modifying or reusing the MIT application code alone does not require a Forge license. The released demo package retains its existing terms.

[Forge Community reports and discussions](https://github.com/BitTrace-AI/forge-community/discussions) · [Original release and legacy downloads](https://github.com/BitTrace-AI/forge-community/releases/tag/drone-tag)
