package com.photonanalysis.platform.fabric;

import com.mojang.blaze3d.platform.InputConstants;
import com.photonanalysis.capture.FightSessionBuffer;
import com.photonanalysis.core.FairPlayPolicy;
import com.photonanalysis.core.PhotonConstants;
import com.photonanalysis.replay.DummyReplayController;
import com.photonanalysis.replay.NoOpDummyReplayController;
import com.photonanalysis.ui.ReviewScreenViewModel;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keymapping.v1.KeyMappingHelper;
import net.minecraft.client.KeyMapping;
import net.minecraft.resources.Identifier;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

/**
 * Minecraft 26.2 Fabric client adapter.
 *
 * <p>Fair-play boundary: registers ONLY post-match review/history and client-only dummy replay
 * hotkeys ({@code Right Shift}, {@code V}, {@code K}). Zero HUD render callbacks, zero combat
 * timers, and zero outbound gameplay packets are ever registered here.
 */
public final class PhotonAnalysisFabricClient implements ClientModInitializer {
    public static final Logger LOGGER = LoggerFactory.getLogger(PhotonConstants.MOD_ID);

    private static final KeyMapping.Category PHOTON_CATEGORY = KeyMapping.Category.register(
            Identifier.fromNamespaceAndPath(PhotonConstants.MOD_ID, "general")
    );

    private final FightSessionBuffer sessionBuffer = new FightSessionBuffer(4096);
    private final DummyReplayController dummyReplayController = new NoOpDummyReplayController();
    private KeyMapping openReviewKey;
    private KeyMapping toggleDummyReplayKey;
    private KeyMapping jumpTurningPointKey;

    @Override
    public void onInitializeClient() {
        FairPlayPolicy.assertFairPlayInvariants();

        openReviewKey = KeyMappingHelper.registerKeyMapping(new KeyMapping(
                "key.photonanalysis.open_review",
                InputConstants.Type.KEYSYM,
                InputConstants.KEY_RSHIFT,
                PHOTON_CATEGORY
        ));

        toggleDummyReplayKey = KeyMappingHelper.registerKeyMapping(new KeyMapping(
                "key.photonanalysis.toggle_dummy_replay",
                InputConstants.Type.KEYSYM,
                InputConstants.KEY_V,
                PHOTON_CATEGORY
        ));

        jumpTurningPointKey = KeyMappingHelper.registerKeyMapping(new KeyMapping(
                "key.photonanalysis.jump_turning_point",
                InputConstants.Type.KEYSYM,
                InputConstants.KEY_K,
                PHOTON_CATEGORY
        ));

        // Strictly passive: only opens post-match Blaze3D screens or controls client-only playback
        // when outside active combat.
        ClientTickEvents.END_CLIENT_TICK.register(client -> {
            while (openReviewKey.consumeClick()) {
                var model = ReviewScreenViewModel.placeholder(sessionBuffer.eventCount());
                client.gui.setScreen(new PhotonReviewPlaceholderScreen(client.gui.screen(), model));
            }
            while (toggleDummyReplayKey.consumeClick()) {
                // Phase 4 wires real active-combat detector; Phase 0 defaults safe non-combat stub.
                boolean inActiveCombat = false;
                dummyReplayController.toggleReplay("latest", inActiveCombat);
            }
            while (jumpTurningPointKey.consumeClick()) {
                dummyReplayController.jumpToNextTurningPoint();
            }
        });

        LOGGER.info("{} client initialized for Minecraft 26.2 (passive post-match review & client-only dummy replay stubs)",
                PhotonConstants.DISPLAY_NAME);
    }
}
