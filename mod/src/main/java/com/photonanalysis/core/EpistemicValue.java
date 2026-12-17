package com.photonanalysis.core;

import java.util.Objects;
import java.util.function.Function;

/**
 * Epistemic telemetry wrapper enforcing "Measured, Not Imagined".
 * Missing or client-blind metrics MUST NEVER be coerced to zero.
 */
public sealed interface EpistemicValue<T>
        permits EpistemicValue.Measured, EpistemicValue.Estimated, EpistemicValue.Unavailable {

    record Measured<T>(T value) implements EpistemicValue<T> {
        public Measured {
            Objects.requireNonNull(value, "measured value must not be null");
        }
    }

    record Estimated<T>(T value, double confidence, String basis) implements EpistemicValue<T> {
        public Estimated {
            Objects.requireNonNull(value, "estimated value must not be null");
            if (confidence < 0.0 || confidence > 1.0) {
                throw new IllegalArgumentException("confidence must be within [0.0, 1.0]");
            }
            if (basis == null || basis.isBlank()) {
                throw new IllegalArgumentException("estimated basis must not be blank");
            }
        }
    }

    record Unavailable<T>(String reason) implements EpistemicValue<T> {
        public Unavailable {
            if (reason == null || reason.isBlank()) {
                throw new IllegalArgumentException("unavailable reason must not be blank");
            }
        }
    }

    static <T> EpistemicValue<T> measured(T value) {
        return new Measured<>(value);
    }

    static <T> EpistemicValue<T> estimated(T value, double confidence, String basis) {
        return new Estimated<>(value, confidence, basis);
    }

    static <T> EpistemicValue<T> unavailable(String reason) {
        return new Unavailable<>(reason);
    }

    default String displayOrDash() {
        return displayOrDash(Object::toString);
    }

    default String displayOrDash(Function<T, String> formatter) {
        return switch (this) {
            case Measured<T>(var value) -> formatter.apply(value);
            case Estimated<T>(var value, var ignoredConf, var ignoredBasis) ->
                    "~" + formatter.apply(value);
            case Unavailable<T>(var ignoredReason) -> "—";
        };
    }
}
