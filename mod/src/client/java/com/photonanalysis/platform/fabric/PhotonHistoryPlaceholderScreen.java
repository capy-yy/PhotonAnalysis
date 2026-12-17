package com.photonanalysis.platform.fabric;

import com.photonanalysis.ui.Md3eTokens;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;

/**
 * Phase 0 MD3E Blaze3D-only placeholder screen for Local Fight History (opened via H).
 */
public final class PhotonHistoryPlaceholderScreen extends Screen {
    private final Screen parent;

    public PhotonHistoryPlaceholderScreen(Screen parent) {
        super(Component.translatable("screen.photonanalysis.history.title"));
        this.parent = parent;
    }

    @Override
    protected void init() {
        int cardWidth = Math.min(400, this.width - 40);
        int cardHeight = 160;
        int left = (this.width - cardWidth) / 2;
        int top = (this.height - cardHeight) / 2;

        this.addRenderableWidget(
                Button.builder(Component.translatable("screen.photonanalysis.close"), button -> this.onClose())
                        .bounds(left + cardWidth - 136, top + cardHeight - 36, 120, 20)
                        .build()
        );
    }

    @Override
    public void extractRenderState(GuiGraphicsExtractor graphics, int mouseX, int mouseY, float delta) {
        graphics.fill(0, 0, this.width, this.height, Md3eTokens.SCRIM_BACKDROP);

        int cardWidth = Math.min(400, this.width - 40);
        int cardHeight = 160;
        int left = (this.width - cardWidth) / 2;
        int top = (this.height - cardHeight) / 2;

        graphics.fill(left - 1, top - 1, left + cardWidth + 1, top + cardHeight + 1, Md3eTokens.OUTLINE_VARIANT);
        graphics.fill(left, top, left + cardWidth, top + cardHeight, Md3eTokens.SURFACE_CONTAINER);

        graphics.text(this.font, "Local Fight History (Phase 4 Preview)", left + 16, top + 16, Md3eTokens.ON_SURFACE, true);
        graphics.text(
                this.font,
                "Local .fight.zst match archive and cross-fight pattern",
                left + 16,
                top + 46,
                Md3eTokens.ON_SURFACE_VARIANT,
                false
        );
        graphics.text(
                this.font,
                "aggregation will appear here after Phase 4 capture wiring.",
                left + 16,
                top + 62,
                Md3eTokens.ON_SURFACE_VARIANT,
                false
        );

        super.extractRenderState(graphics, mouseX, mouseY, delta);
    }

    @Override
    public void onClose() {
        if (this.minecraft != null) {
            this.minecraft.gui.setScreen(this.parent);
        }
    }
}
