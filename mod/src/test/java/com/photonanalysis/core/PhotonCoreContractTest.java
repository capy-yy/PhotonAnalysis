package com.photonanalysis.core;

import com.photonanalysis.capture.FightSessionBuffer;
import com.photonanalysis.ui.Md3eTokens;
import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.assertDoesNotThrow;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

final class PhotonCoreContractTest {
    @Test
    void fairPlayInvariantsEnforcePassiveMode() {
        assertDoesNotThrow(FairPlayPolicy::assertFairPlayInvariants);
        assertFalse(FairPlayPolicy.LIVE_COMBAT_HUD_ALLOWED);
        assertFalse(FairPlayPolicy.OUTBOUND_GAMEPLAY_PACKETS_ALLOWED);
        assertFalse(FairPlayPolicy.OPT_IN_UPLOAD_DEFAULT);
        assertTrue(FairPlayPolicy.LOCAL_FIRST_STORAGE);
    }

    @Test
    void epistemicValuesNeverCoerceUnavailableToZero() {
        var measured = EpistemicValue.measured(20.0);
        var estimated = EpistemicValue.estimated(82.0, 0.6, "Kit baseline");
        var unavailable = EpistemicValue.<Integer>unavailable("Client-blind opponent inventory");

        assertEquals("20.0", measured.displayOrDash());
        assertEquals("~82.0", estimated.displayOrDash());
        assertEquals("—", unavailable.displayOrDash());
    }

    @Test
    void modeCapabilitiesMatchCanonicalMatrix() {
        var diasmp = ModeCapabilityRegistry.forMode(ModeCapabilityRegistry.GameMode.DIASMP);
        assertEquals(ModeCapabilityRegistry.CapabilityLevel.FULL, diasmp.fightReview());
        assertEquals(ModeCapabilityRegistry.CapabilityLevel.FULL, diasmp.diasmpResources());

        var spear = ModeCapabilityRegistry.forMode(ModeCapabilityRegistry.GameMode.SPEAR_MACE);
        assertEquals(ModeCapabilityRegistry.CapabilityLevel.COMING_SOON, spear.fightReview());
        assertEquals(ModeCapabilityRegistry.CapabilityLevel.FULL, spear.tierTagging());
    }

    @Test
    void sessionBufferAndTokensBehaveDeterministically() {
        var buffer = new FightSessionBuffer(8);
        buffer.recordEvent(120, "player_a", "CRIT_HIT", "{}");
        assertEquals(1, buffer.eventCount());
        assertEquals(1, buffer.snapshotEvents().get(0).seq());
        assertEquals(1.0f, Md3eTokens.easeOutExpressive(1.0f));
    }
}
