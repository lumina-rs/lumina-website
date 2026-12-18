+++
title = "Materials"
lead = "Author reusable optical surfaces — glass, frosted acrylic, brushed metal, refractive lenses, and luminous accents — on a live GPU stage and bind them by name across your screens."
meta = ["Workspace 4 of 5", "Optical Surfaces", "Copy Rust"]
+++

The **Materials** workspace is a live GPU surface studio built directly on `lumina::MaterialConfig`. Every material you author can be assigned to containers across your project or copied out as standalone Rust code.

![Lumina Builder Materials workspace showing built-in preset families, live refractive glass stage, and optical layer controls](/assets/builder-materials.png "Authoring refractive glass over color shapes in the Materials workspace.")

## Built-in preset families

The left sidebar lists your **Project Materials** at the top (each with a live **usage count badge** — click the badge to jump straight to the widget using that material in Screens), followed by 17 read-only built-in presets organized into five families:

| Family | Built-in Presets |
|---|---|
| **Glass** | `GlassRegular`, `GlassClear`, `RefractiveLens`, `ProgressiveFrost`, `SmokedGlass` |
| **Surfaces & Cards** | `ElevatedCard`, `MattePaper`, `AccentCallout` |
| **Metals & Tactile** | `BrushedMetal`, `AnodizedDark`, `RecessedDisplay`, `SoftEmbossed` |
| **Luminous & Creative** | `NeonGlow`, `HolographicFoil`, `EnergyShield` |
| **Optical & Motion** | `LiquidRipple`, `ConcaveLens` |

Scheme-aware presets automatically adapt between your project's Light and Dark color schemes. Just like Theme Studio, adjusting any slider on a built-in preset **auto-forks** it into a named project material so your original presets stay clean.

## Interactive GPU stage

The center canvas lets you stress-test legibility and optics before committing a material to a screen:

- **Drag and rotate** the sample card directly across the backdrop to see how refraction, blur, and highlights respond to moving edges behind the surface.
- **Switch backdrops** across 7 built-in stages — **Current Screen** (real UI copy and widgets behind the surface), **Color Shapes** (high-contrast geometry for evaluating blur radius and lens distortion), **Document Text**, **Checkerboard**, **Light Surface**, **Dark Surface** — or pick a custom local image on desktop.

## Optical control groups

The right inspector exposes `MaterialConfig` in six grouped layers:

1. **Surface Fill:** Base fill tint, opacity, corner smoothing (squircle), and surface finish.
2. **Backdrop Blur:** Blur radius, kernel mode (including progressive blur ramps), saturation/luminance **Vibrancy**, brightness, and frost noise grain.
3. **Displacement:** Optical lens refraction (`convex` / `concave` lens strength, edge refraction, ripple, caustic highlights, and animated liquid motion).
4. **Surface & Lighting:** Interactive **XY light-direction pad** to steer specular highlights, sheen, and machined metallic reflections.
5. **Bevel & Border:** Beveled rims, Fresnel edge reflections, and crisp hairlines.
6. **Shape & Shadows:** Multi-layer outer elevation shadows, inner/inset shadows (for recessed wells), and tinted glow shadows.

> [!TIP]
> Keep backdrop blur and heavy refractive displacement focused on foreground chrome (floating toolbars, cards, modals, overlays) rather than wrapping an entire scrolling list. Overlays and panels get the clearest visual payoff with minimal overdraw.

## Binding materials vs. Copy Rust

There are two ways to use a material you design here:

- **Assign by name in Screens (`MaterialRef::Named`):** Open any `Panel` or styled container in **Screens** and select your named project material from the Inspector's **Material** picker. Updating the material later in the Materials workspace updates every widget referencing it on the next export.
- **Copy Rust:** Click **Copy Rust** in the Materials toolbar to copy a clean `lumina::Material` builder snippet straight to your clipboard for use in any hand-written `lumina` or `lumina-ui` codebase. **Copy Rust** runs through the exact same code emitter as crate export — what you preview on the stage is byte-for-byte what ships.
