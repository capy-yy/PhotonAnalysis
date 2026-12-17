package com.photonanalysis.core;

/**
 * Pure-Java boundary between the Minecraft mod and the deterministic analysis core.
 *
 * <p>Per ADR-001, Phase 4 evaluates executing {@code photon-core} compiled to WebAssembly via
 * Chicory (100% pure-JVM WASM, zero native {@code .dll}/{@code .so} binaries), with a documented
 * fallback to golden-fixture-verified pure-Java parity.
 */
public interface AnalysisEngineBridge {
    String engineId();

    boolean isNativeLibraryFree();

    String analyzeFightJson(String canonicalFightJson);
}
