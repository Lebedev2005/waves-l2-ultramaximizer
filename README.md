<h1 align="center">Waves L2 Ultramaximizer - Brickwall Limiter Plugin on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-dc2626?style=flat&labelColor=161b22" alt="Version 2026.1"></p>
​
<p align="center"><i>Waves L2 Ultramaximizer - loudness maximizer, brickwall limiter, peak control, audio mastering plugin</i></p>

<p align="center"><img src="./assets/cover.png" alt="Waves L2 Ultramaximizer on Windows, reference page banner" width="100%"></p>

<h2 align="center">▶️ Setup Assistant</h2>

<p align="center">
  <a href="https://lebedev2005.github.io/waves-l2-ultramaximizer/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## In 60 seconds

* A look-ahead brickwall limiter plugin that raises loudness while stopping peaks from clipping.
* Load it on your master bus and set the output ceiling before you push gain.
* After playback starts, peaks stay under the ceiling and the mix sounds louder, not distorted.

## First 3 clicks

1. Open your DAW, add Waves L2 Ultramaximizer on the master insert slot, then click the plugin to open its window.
2. Drag the Out Ceiling fader to -0.1 dB so peaks cannot cross full scale.
3. Push the Threshold fader down until gain reduction meters move, then press Play to audition.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+Z | Undo last parameter change |
| Ctrl+Shift+Z | Redo last parameter change |
| Ctrl+S | Save current preset |
| Ctrl+O | Open preset browser |
| Ctrl+R | Reset all parameters to default |
| Ctrl+D | Toggle bypass on and off |
| Tab | Move to next control |
| Shift+Tab | Move to previous control |
| Arrow Up / Arrow Down | Nudge focused fader by one step |
| Ctrl+Alt+L | Toggle A/B compare snapshot |

## Next steps
​
* **A/B compare** - Save a snapshot, tweak the threshold, then flip between the two to hear the loudness change.
* **Meter calibration** - Set the gain reduction meter scale so small reductions are easier to see during mastering.
* **Preset chain** - Build a preset with your ceiling and release values so new sessions start at your defaults.

## FAQ

### Why does the output look quieter than the input on the meter even though it sounds louder?
​
The Out Ceiling caps peak level, so the meter sits at that ceiling while average loudness rises. That gap is normal brickwall limiting behavior, not a fault.

### What release setting should I start with for a full mix?
​
Begin around 1.0 ms for the automatic release and listen for pumping. Longer release values smooth the gain movement, shorter ones keep transients tighter.

### Why is the gain reduction meter barely moving when I lower the threshold?

Check that the plugin is not bypassed and that your signal is actually reaching it. If the mix is already below threshold, lower it further or raise input gain first.

## Notes

Waves L2 Ultramaximizer is a product of Waves Audio Ltd. All trademarks belong to their respective owners. This page is an independent quick-start guide and is not affiliated with or endorsed by Waves Audio.

<!-- m:bed769998a -->

