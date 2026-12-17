package com.photonanalysis.ui;

import com.photonanalysis.core.EpistemicValue;
import com.photonanalysis.core.ModeCapabilityRegistry;

/**
 * Loader-agnostic view model backing post-match review & history screens.
 */
public record ReviewScreenViewModel(
        String fightTitle,
        ModeCapabilityRegistry.GameMode mode,
        EpistemicValue<Double> accuracyScore,
        int capturedEvents,
        boolean optInUploadEnabled
) {
    public static ReviewScreenViewModel placeholder(int capturedEvents) {
        return new ReviewScreenViewModel(
                "DiaSMP Post-Match Review (Phase 4 Preview)",
                ModeCapabilityRegistry.GameMode.DIASMP,
                EpistemicValue.unavailable("Capture & Chicory WASM bridge unlock in Phase 4"),
                capturedEvents,
                false
        );
    }
}
