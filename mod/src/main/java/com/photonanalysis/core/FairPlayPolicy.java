package com.photonanalysis.core;

/**
 * Compile-time fair-play and privacy invariants enforced across all platform adapters.
 *
 * <p>PhotonAnalysis is strictly a passive, read-only post-match review instrument so competitive
 * PvP servers can whitelist it safely:
 * <ul>
 *   <li>Zero live in-combat HUD elements, timers, cooldown bars, or opponent ESP/indicators.</li>
 *   <li>Zero outbound gameplay packets created, modified, or cancelled.</li>
 *   <li>Client-only dummy replay entities use reserved negative IDs and are hard-locked out during active combat.</li>
 *   <li>Local-first storage with opt-in dataset contribution OFF by default.</li>
 * </ul>
 */
public final class FairPlayPolicy {
    public static final boolean LIVE_COMBAT_HUD_ALLOWED = false;
    public static final boolean OUTBOUND_GAMEPLAY_PACKETS_ALLOWED = false;
    public static final boolean OPT_IN_UPLOAD_DEFAULT = false;
    public static final boolean LOCAL_FIRST_STORAGE = true;

    public static final boolean DUMMY_REPLAY_CLIENT_ONLY = true;
    public static final boolean DUMMY_REPLAY_ALLOWED_IN_COMBAT = false;
    public static final int DUMMY_ENTITY_ID_MIN = -1_000_000;
    public static final int DUMMY_ENTITY_ID_MAX = -999_000;

    private FairPlayPolicy() {}

    public static void assertFairPlayInvariants() {
        if (LIVE_COMBAT_HUD_ALLOWED
                || OUTBOUND_GAMEPLAY_PACKETS_ALLOWED
                || OPT_IN_UPLOAD_DEFAULT
                || !DUMMY_REPLAY_CLIENT_ONLY
                || DUMMY_REPLAY_ALLOWED_IN_COMBAT
                || DUMMY_ENTITY_ID_MIN >= DUMMY_ENTITY_ID_MAX
                || DUMMY_ENTITY_ID_MAX >= 0) {
            throw new IllegalStateException("PhotonAnalysis fair-play invariant violated");
        }
    }

    public static boolean canStartDummyReplay(boolean inActiveCombat) {
        return !inActiveCombat && DUMMY_REPLAY_CLIENT_ONLY && !DUMMY_REPLAY_ALLOWED_IN_COMBAT;
    }
}
