package com.photonanalysis.ui;

/**
 * Material Design 3 Expressive (MD3E) ARGB tokens mirrored directly from {@code docs/design-tokens.json}.
 * Safe for Minecraft 26.2+ GuiGraphicsExtractor (ARGB ints, zero raw OpenGL calls).
 */
public final class Md3eTokens {
    private Md3eTokens() {}

    // Dark-first surface hierarchy (ARGB 0xAARRGGBB)
    public static final int SURFACE = 0xFF0B0E14;
    public static final int SURFACE_CONTAINER_LOW = 0xFF121620;
    public static final int SURFACE_CONTAINER = 0xFF171C28;
    public static final int SURFACE_CONTAINER_HIGH = 0xFF212736;
    public static final int SURFACE_CONTAINER_HIGHEST = 0xFF2B3244;
    public static final int SCRIM_BACKDROP = 0xC807090E;

    // Content & outline
    public static final int ON_SURFACE = 0xFFE3E8F4;
    public static final int ON_SURFACE_VARIANT = 0xFFA9B4C9;
    public static final int OUTLINE_VARIANT = 0xFF3E475B;

    // Expressive photon accents
    public static final int PRIMARY = 0xFF9EC0FF;
    public static final int PRIMARY_CONTAINER = 0xFF1B468F;
    public static final int ON_PRIMARY_CONTAINER = 0xFFD6E3FF;
    public static final int SECONDARY = 0xFF7CE4D8;
    public static final int TERTIARY = 0xFFE5B4FF;

    // Eval Bar semantic roles
    public static final int EVAL_SUBJECT_ADVANTAGE = 0xFF38BDF8;
    public static final int EVAL_OPPONENT_ADVANTAGE = 0xFFF87171;
    public static final int EVAL_EVEN = 0xFF94A3B8;
    public static final int EVAL_TURNING_POINT = 0xFFFBBF24;

    // Chess-style exchange grades
    public static final int GRADE_BRILLIANT_ACCENT = 0xFF22D3EE;
    public static final int GRADE_GREAT_ACCENT = 0xFF60A5FA;
    public static final int GRADE_BEST_ACCENT = 0xFF4ADE80;
    public static final int GRADE_GOOD_ACCENT = 0xFFA3E635;
    public static final int GRADE_WON_BACK_ACCENT = 0xFFA78BFA;
    public static final int GRADE_WON_BACK_CONTAINER = 0xFF27204A;
    public static final int GRADE_WON_BACK_ON_CONTAINER = 0xFFEDE9FE;
    public static final int GRADE_INACCURACY_ACCENT = 0xFFFACC15;
    public static final int GRADE_MISTAKE_ACCENT = 0xFFFB923C;
    public static final int GRADE_BLUNDER_ACCENT = 0xFFF87171;

    // Interactive "Label This" verification chip tokens
    public static final int FEEDBACK_ACCURATE_ACCENT = 0xFF7CE4D8;
    public static final int FEEDBACK_ACCURATE_CONTAINER = 0xFF114F48;
    public static final int FEEDBACK_ACCURATE_ON_CONTAINER = 0xFFA7F3EA;
    public static final int FEEDBACK_OVERRIDE_ACCENT = 0xFF9EC0FF;
    public static final int FEEDBACK_OVERRIDE_CONTAINER = 0xFF1B468F;
    public static final int FEEDBACK_OVERRIDE_ON_CONTAINER = 0xFFD6E3FF;
    public static final int FEEDBACK_FALSE_POSITIVE_ACCENT = 0xFFFFB4AB;
    public static final int FEEDBACK_FALSE_POSITIVE_CONTAINER = 0xFF5B141A;
    public static final int FEEDBACK_FALSE_POSITIVE_ON_CONTAINER = 0xFFFFDAD6;

    // Shape radii (dp/px)
    public static final int RADIUS_SM = 8;
    public static final int RADIUS_MD = 14;
    public static final int RADIUS_LG = 20;
    public static final int RADIUS_XL = 28;

    /**
     * Critically/slightly underdamped expressive easing curve for panel transitions.
     */
    public static float easeOutExpressive(float t) {
        float clamped = Math.max(0.0f, Math.min(1.0f, t));
        float inv = 1.0f - clamped;
        return 1.0f - (inv * inv * inv);
    }
}
