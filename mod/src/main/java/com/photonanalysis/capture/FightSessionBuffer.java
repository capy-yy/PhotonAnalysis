package com.photonanalysis.capture;

import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

/**
 * In-memory bounded skeleton buffer for a single passively recorded fight session.
 * Crash-safe .fight.zst persistence is scheduled for Phase 4.
 */
public final class FightSessionBuffer implements PassiveTelemetrySink {
    public record CapturedEvent(long seq, long tMs, String actorId, String eventType, String detailsJson) {}

    private final List<CapturedEvent> events = new ArrayList<>();
    private final int maxEvents;

    public FightSessionBuffer(int maxEvents) {
        if (maxEvents <= 0) {
            throw new IllegalArgumentException("maxEvents must be positive");
        }
        this.maxEvents = maxEvents;
    }

    @Override
    public synchronized void recordEvent(long fightRelativeMs, String actorId, String eventType, String detailsJson) {
        if (events.size() >= maxEvents) {
            return;
        }
        long nextSeq = events.size() + 1L;
        events.add(new CapturedEvent(nextSeq, Math.max(0L, fightRelativeMs), actorId, eventType, detailsJson));
    }

    @Override
    public synchronized int eventCount() {
        return events.size();
    }

    public synchronized List<CapturedEvent> snapshotEvents() {
        return Collections.unmodifiableList(new ArrayList<>(events));
    }

    public synchronized void clear() {
        events.clear();
    }
}
