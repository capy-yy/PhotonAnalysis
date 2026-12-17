package com.photonanalysis.replay;

/**
 * Loader-agnostic contract for client-only 3D dummy entity playback and Turning-Point Jump.
 *
 * <p>Platform adapters (Minecraft 26.2 Fabric, 1.21.1 NeoForge via Stonecutter, etc.) MUST spawn
 * entities strictly client-side with reserved negative IDs ({@code FairPlayPolicy.DUMMY_ENTITY_ID_*})
 * and enforce hard combat lockout &amp; immediate despawn on combat start or damage taken.
 */
public interface DummyReplayController {
    enum DespawnReason {
        USER_TOGGLE,
        COMBAT_STARTED,
        DAMAGE_TAKEN,
        DIMENSION_CHANGE,
        DISCONNECT,
        PLAYBACK_ENDED
    }

    record PlaybackState(
            boolean active,
            String fightId,
            long currentMs,
            int turningPointIndex,
            boolean combatLockedOut
    ) {
        public static PlaybackState idle(boolean combatLockedOut) {
            return new PlaybackState(false, null, 0L, 0, combatLockedOut);
        }
    }

    PlaybackState toggleReplay(String fightId, boolean inActiveCombat);

    PlaybackState stopReplay(DespawnReason reason);

    PlaybackState jumpToNextTurningPoint();

    PlaybackState state();
}
