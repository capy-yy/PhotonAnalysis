package com.photonanalysis.core;

/**
 * Structured ground-truth verification labels ("Label This") mirrored from
 * {@code schemas/analysis.schema.json#/$defs/UserFeedbackLabel}.
 *
 * <p>Strictly enum-based (no free-text PII) so opt-in dataset uploads remain anonymous.
 */
public enum UserFeedbackLabel {
    ACCURATE("ACCURATE", "Accurate"),
    INTENTIONAL_BAIT_WON_BACK("INTENTIONAL_BAIT_WON_BACK", "Intentional bait / Won back"),
    MISSED_HIT("MISSED_HIT", "Missed hit"),
    SPACING_ERROR("SPACING_ERROR", "Spacing error"),
    ARMOR_XP_TIMING("ARMOR_XP_TIMING", "Armor/XP timing"),
    PEARL_COBWEB_ERROR("PEARL_COBWEB_ERROR", "Pearl/cobweb error"),
    PING_DESYNC("PING_DESYNC", "Ping / desync"),
    FALSE_POSITIVE("FALSE_POSITIVE", "False positive");

    private final String schemaId;
    private final String displayLabel;

    UserFeedbackLabel(String schemaId, String displayLabel) {
        this.schemaId = schemaId;
        this.displayLabel = displayLabel;
    }

    public String schemaId() {
        return schemaId;
    }

    public String displayLabel() {
        return displayLabel;
    }
}
