package com.photonanalysis.core;

import java.util.EnumMap;
import java.util.Map;

/**
 * Explicit capability matrix matching photon-schema::mode_capabilities.
 */
public final class ModeCapabilityRegistry {
    public enum GameMode {
        DIASMP("diasmp", "DiaSMP"),
        GENERIC_COMBAT("generic_combat", "Generic Combat"),
        SPEAR_MACE("spear_mace", "SpearMace"),
        NETHPOT("nethpot", "NethPot"),
        SWORD("sword", "Sword");

        private final String id;
        private final String label;

        GameMode(String id, String label) {
            this.id = id;
            this.label = label;
        }

        public String id() {
            return id;
        }

        public String label() {
            return label;
        }
    }

    public enum CapabilityLevel {
        FULL,
        CORE_ONLY,
        COMING_SOON
    }

    public record ModeCapabilities(
            CapabilityLevel fightReview,
            CapabilityLevel evalBar,
            CapabilityLevel diasmpResources,
            CapabilityLevel coachingCards,
            CapabilityLevel tierTagging
    ) {}

    private static final Map<GameMode, ModeCapabilities> REGISTRY = new EnumMap<>(GameMode.class);

    static {
        REGISTRY.put(GameMode.DIASMP, new ModeCapabilities(
                CapabilityLevel.FULL,
                CapabilityLevel.FULL,
                CapabilityLevel.FULL,
                CapabilityLevel.FULL,
                CapabilityLevel.FULL
        ));
        REGISTRY.put(GameMode.GENERIC_COMBAT, new ModeCapabilities(
                CapabilityLevel.CORE_ONLY,
                CapabilityLevel.CORE_ONLY,
                CapabilityLevel.COMING_SOON,
                CapabilityLevel.CORE_ONLY,
                CapabilityLevel.FULL
        ));
        for (GameMode future : new GameMode[]{GameMode.SPEAR_MACE, GameMode.NETHPOT, GameMode.SWORD}) {
            REGISTRY.put(future, new ModeCapabilities(
                    CapabilityLevel.COMING_SOON,
                    CapabilityLevel.COMING_SOON,
                    CapabilityLevel.COMING_SOON,
                    CapabilityLevel.COMING_SOON,
                    CapabilityLevel.FULL
            ));
        }
    }

    private ModeCapabilityRegistry() {}

    public static ModeCapabilities forMode(GameMode mode) {
        return REGISTRY.get(mode);
    }
}
