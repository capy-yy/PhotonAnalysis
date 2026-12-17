package com.photonanalysis.platform.fabric;

import com.mojang.blaze3d.platform.InputConstants;
import com.photonanalysis.capture.FightSessionBuffer;
import com.photonanalysis.core.FairPlayPolicy;
import com.photonanalysis.core.PhotonConstants;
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
 * <p>Fair-play boundary: registers ONLY post-match review/history hotkeys. Zero HUD render
 * callbacks, zero combat timers, and zero outbound gameplay packets are ever registered here.
 */
public final class PhotonAnalysisFabricClient implements ClientModInitializer {
    public static final Logger LOGGER = LoggerFactory.getLogger(PhotonConstants.MOD_ID);

    private static final KeyMapping.Category PHOTON_CATEGORY = KeyMapping.Category.register(
            Identifier.fromNamespaceAndPath(PhotonConstants.MOD_ID, "general")
    );

    private final FightSessionBuffer sessionBuffer = new FightSessionBuffer(4096);
    private KeyMapping openReviewKey;
    private KeyMapping openHistoryKey;

    @Override
    public void onInitializeClient() {
        FairPlayPolicy.assertFairPlayInvariants();

        openReviewKey = KeyMappingHelper.registerKeyMapping(new KeyMapping(
                "key.photonanalysis.open_review",
                InputConstants.Type.KEYSYM,
                InputConstants.KEY_RSHIFT,
                PHOTON_CATEGORY
        ));

        openHistoryKey = KeyMappingHelper.registerKeyMapping(new KeyMapping(
                "key.photonanalysis.open_history",
                InputConstants.Type.KEYSYM,
                InputConstants.KEY_H,
                PHOTON_CATEGORY
        ));

        // Strictly passive: only opens post-match Blaze3D screens on explicit user key press.
        ClientTickEvents.END_CLIENT_TICK.register(client -> {
            while (openReviewKey.consumeClick()) {
                var model = ReviewScreenViewModel.placeholder(sessionBuffer.eventCount());
                client.gui.setScreen(new PhotonReviewPlaceholderScreen(client.gui.screen(), model));
            }
            while (openHistoryKey.consumeClick()) {
                client.gui.setScreen(new PhotonHistoryPlaceholderScreen(client.gui.screen()));
            }
        });

        LOGGER.info("{} client initialized for Minecraft 26.2 (passive post-match review only)",
                PhotonConstants.DISPLAY_NAME);
    }
}
