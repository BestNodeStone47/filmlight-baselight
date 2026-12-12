<h1 align="center">Filmlight Baselight - Scene-Referred HDR Color Grading on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-6f42c1?style=flat" alt="Release v1.0"></p>
​
<p align="center"><i>Filmlight Baselight - HDR color grading, scene-referred workflow, film color correction, Windows post-production</i></p>

<p align="center"><img src="./assets/cover.png" alt="Filmlight Baselight on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Grab the Installer</h2>

<p align="center">
  <a href="https://bestnodestone47.github.io/filmlight-baselight/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Filmlight Baselight

Filmlight Baselight is a professional color grading and finishing application from FilmLight, built around scene-referred color management for HDR and SDR delivery. The Windows edition brings the same grading toolset used in film and episodic post to a desktop finishing station.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (21H2) | Windows 11 64-bit (23H2) |
| CPU | 8-core x86-64 | 16-core or higher |
| RAM | 32 GB | 64 GB or more |
| GPU | 8 GB VRAM, OpenGL 4.5 | 16 GB VRAM, certified workstation card |
| Storage | 1 TB SSD for cache | NVMe scratch plus separate media RAID |
| Color | Calibrated SDR display | Calibrated HDR reference display with LUT box |

## Recipes

### Recipe 1: Set up a scene-referred working space
​
Configure a grade so every layer operates in linear scene light before display rendering.

1. Open the Scene Settings panel from the top menu bar.
2. Set Working Color Space to Linear and confirm the camera input transform matches your footage.
3. Choose a View Transform for the reference display under Display Rendering.
4. Save the scene as a template so new shots inherit the same color pipeline.

**Gotcha:** A mismatched input transform silently shifts every grade, so verify the camera ID before grading.

### Recipe 2: Grade a shot with a Base Grade operator

Apply primary corrections using the scene-referred Base Grade before adding creative layers.

1. Select the shot in the timeline and add a Base Grade layer from the Layer menu.
2. Adjust Exposure and Saturation using the on-screen trackballs.
3. Set the White Balance by sampling a neutral reference with the eyedropper.
4. Toggle the layer on and off with the A/B compare key to check the correction.

**Gotcha:** Base Grade exposure values are scene-referred stops, not display gamma, so large numbers may look subtle on an SDR monitor.

### Recipe 3: Build an HDR grade with a Dolby Vision deliverable

Create an HDR master and a trimmed Dolby Vision output from one grade.

1. Set the View Transform to your HDR display standard in Scene Settings.
2. Add a Dolby Vision analysis layer and run the automatic shot analysis.
3. Adjust the trim controls per shot to protect highlights and shadows.
4. Export the Dolby Vision XML alongside the graded render in the Deliver tab.

**Gotcha:** Re-run the Dolby Vision analysis after any upstream grade change, or trims will not match the new master.

### Recipe 4: Apply a look with a LUT

Load and apply a creative LUT while keeping the scene-referred pipeline intact.

1. Add a LUT layer from the Layer menu and browse to a .cube file.
2. Confirm the LUT is applied after the view transform, not before it.
3. Blend the LUT using the layer Opacity slider to dial back intensity.
4. Copy the LUT layer to other shots with the Paste Layer command.

**Gotcha:** A LUT built for log footage applied to linear data will crush contrast, so check the expected input space first.

### Recipe 5: Track a shape with the Window and Tracker

Attach a shaped secondary to moving footage so the correction follows the subject.

1. Draw a shape with the Window tool around the subject.
2. Enable the Tracker and place tracking points on high-contrast features.
3. Run the track forward and review the shape path for drift.
4. Refine or offset problem frames, then blur the shape edge for a soft falloff.

**Gotcha:** Fast motion or occlusion breaks the track, so add manual keyframes before the solve fails completely.

### Recipe 6: Render a graded sequence for delivery

Produce the final graded file with the correct color tags and codec.

1. Open the Deliver tab and choose the target format and codec.
2. Set the color tags to match the View Transform used during grading.
3. Pick the render range and destination folder for the output.
4. Queue the render and monitor progress in the Background Tasks panel.

**Gotcha:** Exporting with the wrong color tags produces a file that looks correct in Baselight but wrong in the client's player.

## FAQ

### How does Baselight handle HDR and SDR from the same grade?

It uses scene-referred color management with separate view transforms, letting one grade feed an HDR master and a derived SDR deliverable without regrading each shot.

### What file formats can Baselight read and write on Windows?

Baselight reads common camera raw formats, DPX, OpenEXR, and ProRes, and writes DPX, OpenEXR, and codec-based deliverables depending on the licensed configuration.

### Can I use a control surface with the Windows version?

Yes. Supported grading panels connect over the network, and the on-screen trackballs and transport controls work alongside the panel mappings.

### How do I move a grade between shots or scenes?

Use Copy Layer and Paste Layer to move individual layers, or save a grade as a scene template to reuse the full stack on another shot.

## Notes

Filmlight Baselight is a product of FilmLight Ltd. Windows is a trademark of Microsoft Corporation. Feature availability, formats, and panel support depend on the licensed configuration and installed version.

<!-- m:655da63bc7 -->
