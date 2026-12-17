package com.photonanalysis.capture;

/**
 * Strictly read-only, passive combat event sink.
 *
 * <p>Fair-play boundary: implementations MUST ONLY observe already-received vanilla client
 * telemetry and MUST NEVER trigger outbound packets or live combat HUD overlays.
 */
public interface PassiveTelemetrySink {
    void recordEvent(long fightRelativeMs, String actorId, String eventType, String detailsJson);

    int eventCount();
}
