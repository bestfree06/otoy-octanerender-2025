<h1 align="center">Otoy Octanerender 2025 - GPU Path Tracing and Material Workflows for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-23a5d5?style=flat" alt="Version 2026"></p>

<p align="center"><i>Otoy Octanerender 2025 - GPU path tracing, AI denoiser, OctaneMaterial, hybrid rendering, Windows render engine</i></p>

<p align="center"><img src="./assets/cover.png" alt="Otoy Octanerender 2025 on Windows, reference page banner" width="100%"></p>

<h2 align="center">Windows Setup Button</h2>

<p align="center">
  <a href="https://bestfree06.github.io/otoy-octanerender-2025/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added the Out-of-Core Texture Paging option under Settings > Render, letting scenes with large texture sets stream geometry from disk during final renders.
* Fixed a denoiser pipeline bug where the OptiX AI denoiser dropped alpha channels on multi-layer EXR exports from the Render Queue.
* Improved viewport responsiveness in the OctaneMaterial node editor by batching live-update redraws during texture drag operations.
* Removed the legacy DirectX 11 fallback device path, so CUDA devices are now the only backend on Windows.
* Updated the bundled NVIDIA driver compatibility layer to 555.x and raised the minimum supported GPU driver to 537.58.
​
## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2025.4 | 2025-11-18 | Out-of-core texture paging, denoiser alpha fix, node editor batching |
| 2025.3.2 | 2025-10-02 | Hybrid render stability, ORBX import fix, faster scene compile |
| 2025.3 | 2025-08-21 | OctaneMaterial scatter rewrite, EXR layer presets, Queue pause |
| 2025.2.1 | 2025-07-09 | Crash fix on scene reload, color management LUT update |
| 2025.2 | 2025-05-27 | New sky model, GPU memory readout, AOV compositing fixes |
​
## Core features

* Renders physically based scenes with GPU path tracing and a hybrid path-traced mode that mixes rasterized passes into the same frame.
* Ships the OptiX and Spectron AI denoisers, selectable per render target in the Render Settings panel.
* Provides the OctaneMaterial node graph for layered scatter, sheen, and anisotropy on a single material asset.
* Converts materials between OctaneMaterial and standard PBR inputs through the Material Converter utility.
* Supports ORBX scene packaging along with Alembic, USD, and FBX import for geometry and animation.
* Exports multi-layer EXR and 16-bit PNG sequences through the Render Queue with AOV compositing.
* Runs a live viewport with region render, lock-to-camera, and progressive resolution preview.

## Migration from previous versions
​
Version 2025 stores render settings in per-user JSON under `%APPDATA%\Otoy\Octane\settings` instead of the shared registry keys used by 2024 releases, and the DirectX 11 fallback device is gone, so machines without a CUDA capable GPU can no longer start the renderer. Legacy `.ocs` scene files still open, but the material converter must be run manually before saving into the new `.orbx` layout.

Before uninstalling the 2024 build, open Preferences > Export Settings and write a config backup to disk, then install 2025 and use Preferences > Import Settings to read that file back. Scenes referenced by absolute paths should be re-pointed with the Asset Browser after the first launch, since the old plugin cache directory is not migrated automatically.

## FAQ

### Why does my scene render slower after updating to 2025.4?

Out-of-core texture paging trades first-frame time for lower VRAM use, so scenes that already fit in GPU memory can disable it under Settings > Render and recover the previous throughput.

### Does the OptiX denoiser still work with multi-layer EXR output?

Yes. Version 2025.4 fixed the alpha channel drop, and the denoiser now writes each layer with its alpha intact when AOV compositing is enabled.

### Can I keep using my 2024 OctaneMaterial libraries?

Libraries load through the Material Converter, which rewrites scatter inputs to the 2025 node layout. Save the converted library under a new name so the 2024 copies remain untouched.

### Where do my render settings live now that the registry keys are gone?

They are stored as JSON files in `%APPDATA%\Otoy\Octane\settings`. Back up that folder before a major update and restore it to keep camera, kernel, and queue presets.

## Notes

Otoy, OctaneRender, and Octane are trademarks of Otoy, Inc. This page describes the Windows build of Otoy Octanerender 2025 and is not an official Otoy publication. NVIDIA, CUDA, and OptiX are trademarks of NVIDIA Corporation.

<!-- m:32510f61df -->

