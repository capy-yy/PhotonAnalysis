# ADR-003: Stonecutter Multi-Version & Multi-Loader Strategy

- **Status:** Accepted
- **Date:** 2026-12-17
- **Deciders:** PhotonAnalysis Core Team

## Context

Competitive Minecraft PvP communities (including DiaSMP) span multiple active Minecraft versions and mod loaders simultaneously: modern unobfuscated `26.x` releases alongside entrenched `1.21.1` / `1.21.10` / `1.21.11` Fabric and NeoForge ecosystems. In Minecraft `26.1+`, Mojang removed obfuscation and shipped native Mojang names, raised the minimum runtime to **Java 25**, updated Loom to the non-remapping plugin (`net.fabricmc.fabric-loom`), and in `26.2` moved screen management to `Minecraft.getInstance().gui.setScreen(...)` and mandated Blaze3D `GuiGraphicsExtractor` rendering to support both OpenGL and experimental Vulkan backends.

## Decision

1. **Pre-ML Porting Sequence:**
   - **Phase 0–4 (Primary Reference Target):** Build the complete mod on **Minecraft 26.2 Fabric** (`net.fabricmc.fabric-loom`, Java 25, Gradle 9.5+, `implementation` dependencies, `Minecraft.getInstance().gui.setScreen`, Blaze3D-only `GuiGraphicsExtractor` UI).
   - **Phase 6 (First Multi-Loader Port):** Convert `mod/` to **Stonecutter** (`dev.kikugie.stonecutter`) and add **Minecraft 1.21.1 NeoForge** targeting Java 21 bytecode with official Mojang mappings (matching 26.2's native class names).
   - **Phase 7 (Full Active PvP Matrix Before ML Gate):** Expand Stonecutter targets to:
     - Fabric: `1.21.1`, `1.21.10`, `1.21.11` (via `net.fabricmc.fabric-loom-remap` + Mojang mappings) and `26.1`, `26.2`, `26.3` (via `net.fabricmc.fabric-loom`).
     - NeoForge: `1.21.1`, `26.1`, `26.2`.
2. **Module Boundary Enforced from Day 1:**
   - `com.photonanalysis.core`, `com.photonanalysis.capture`, and `com.photonanalysis.ui` MUST contain zero `net.minecraft.*`, `net.fabricmc.*`, or `net.neoforged.*` imports.
   - Loader and version specifics live strictly inside `com.photonanalysis.platform.<loader>` (`fabric` initially, `neoforge` in Phase 6) with Stonecutter preprocessor directives (`/*? if >=26.2 { ... } else { ... } ?*/`) confined to thin UI/keybind/screen/Mixin shims.

## Consequences

- Phase 0–4 iterates rapidly on a single clean unobfuscated 26.2 Fabric build without Stonecutter overhead.
- Because shared core/capture/UI packages already avoid MC/Fabric imports and follow Mojang naming conventions, migrating to Stonecutter in Phase 6 requires zero rewrite of domain models, MD3E tokens, or capture state machines.
- Zero raw OpenGL calls ensures forward compatibility with 26.2+ Vulkan rendering.
