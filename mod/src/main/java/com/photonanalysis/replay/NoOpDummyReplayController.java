package com.photonanalysis.replay;

import com.photonanalysis.core.FairPlayPolicy;

/**
 * Phase 0 compiling stub for {@link DummyReplayController}.
 * Full client-only dummy entity rendering &amp; audio cues unlock in Phase 4.
 */
public final class NoOpDummyReplayController implements DummyReplayController {
    private PlaybackState currentState = PlaybackState.idle(false);

    @Override
    public PlaybackState toggleReplay(String fightId, boolean inActiveCombat) {
        if (!FairPlayPolicy.canStartDummyReplay(inActiveCombat)) {
            currentState = PlaybackState.idle(true);
            return currentState;
        }
        if (currentState.active()) {
            return stopReplay(DespawnReason.USER_TOGGLE);
        }
        currentState = new PlaybackState(true, fightId, 0L, 0, false);
        return currentState;
    }

    @Override
    public PlaybackState stopReplay(DespawnReason reason) {
        boolean lockedOut = reason == DespawnReason.COMBAT_STARTED || reason == DespawnReason.DAMAGE_TAKEN;
        currentState = PlaybackState.idle(lockedOut);
        return currentState;
    }

    @Override
    public PlaybackState jumpToNextTurningPoint() {
        if (!currentState.active()) {
            return currentState;
        }
        currentState = new PlaybackState(
                true,
                currentState.fightId(),
                currentState.currentMs(),
                currentState.turningPointIndex() + 1,
                false
        );
        return currentState;
    }

    @Override
    public PlaybackState state() {
        return currentState;
    }
}
