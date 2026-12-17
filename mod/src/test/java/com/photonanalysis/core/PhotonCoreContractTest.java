package com.photonanalysis.core;

import com.photonanalysis.capture.FightSessionBuffer;
import com.photonanalysis.replay.DummyReplayController;
import com.photonanalysis.replay.NoOpDummyReplayController;
import com.photonanalysis.ui.Md3eTokens;
import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.assertDoesNotThrow;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

final class PhotonCoreContractTest {
    @Test
    void fairPlayInvariantsEnforcePassiveModeAndDummyCombatLockout() {
        assertDoesNotThrow(FairPlayPolicy::assertFairPlayInvariants);
        assertFalse(FairPlayPolicy.LIVE_COMBAT_HUD_ALLOWED);
        assertFalse(FairPlayPolicy.OUTBOUND_GAMEPLAY_PACKETS_ALLOWED);
        assertFalse(FairPlayPolicy.OPT_IN_UPLOAD_DEFAULT);
        assertTrue(FairPlayPolicy.LOCAL_FIRST_STORAGE);
        assertTrue(FairPlayPolicy.DUMMY_REPLAY_CLIENT_ONLY);
        assertFalse(FairPlayPolicy.DUMMY_REPLAY_ALLOWED_IN_COMBAT);
        assertTrue(FairPlayPolicy.DUMMY_ENTITY_ID_MAX < 0);
        assertFalse(FairPlayPolicy.canStartDummyReplay(true));
        assertTrue(FairPlayPolicy.canStartDummyReplay(false));
    }

    @Test
    void dummyReplayStubEnforcesCombatLockoutAndDespawn() {
        var controller = new NoOpDummyReplayController();
        var locked = controller.toggleReplay("sample-diasmp-001", true);
        assertFalse(locked.active());
        assertTrue(locked.combatLockedOut());

        var started = controller.toggleReplay("sample-diasmp-001", false);
        assertTrue(started.active());
        assertFalse(started.combatLockedOut());

        var jumped = controller.jumpToNextTurningPoint();
        assertEquals(1, jumped.turningPointIndex());

        var despawned = controller.stopReplay(DummyReplayController.DespawnReason.DAMAGE_TAKEN);
        assertFalse(despawned.active());
        assertTrue(despawned.combatLockedOut());
    }

    @Test
    void userFeedbackEnumHasEightStructuredLabels() {
        assertEquals(8, UserFeedbackLabel.values().length);
        assertEquals("INTENTIONAL_BAIT_WON_BACK", UserFeedbackLabel.INTENTIONAL_BAIT_WON_BACK.schemaId());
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
        assertEquals(0xFFA78BFA, Md3eTokens.GRADE_WON_BACK_ACCENT);
    }
}
