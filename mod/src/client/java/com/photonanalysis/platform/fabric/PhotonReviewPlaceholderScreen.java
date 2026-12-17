package com.photonanalysis.platform.fabric;

import com.photonanalysis.core.ModeCapabilityRegistry;
import com.photonanalysis.ui.Md3eTokens;
import com.photonanalysis.ui.ReviewScreenViewModel;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;

/**
 * Phase 0 MD3E Blaze3D-only placeholder screen for post-match Game Review.
 * Uses strictly {@link GuiGraphicsExtractor} (OpenGL + Vulkan safe, zero raw GL calls).
 */
public final class PhotonReviewPlaceholderScreen extends Screen {
    private final Screen parent;
    private final ReviewScreenViewModel viewModel;

    public PhotonReviewPlaceholderScreen(Screen parent, ReviewScreenViewModel viewModel) {
        super(Component.translatable("screen.photonanalysis.review.title"));
        this.parent = parent;
        this.viewModel = viewModel;
    }

    @Override
    protected void init() {
        int cardWidth = Math.min(440, this.width - 40);
        int cardHeight = 200;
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

        int cardWidth = Math.min(440, this.width - 40);
        int cardHeight = 200;
        int left = (this.width - cardWidth) / 2;
        int top = (this.height - cardHeight) / 2;

        // MD3E tonal surface container + outline hairline
        graphics.fill(left - 1, top - 1, left + cardWidth + 1, top + cardHeight + 1, Md3eTokens.OUTLINE_VARIANT);
        graphics.fill(left, top, left + cardWidth, top + cardHeight, Md3eTokens.SURFACE_CONTAINER);

        // Eval Bar preview strip
        int barLeft = left + 16;
        int barTop = top + 52;
        int barWidth = cardWidth - 32;
        graphics.fill(barLeft, barTop, barLeft + barWidth / 2, barTop + 8, Md3eTokens.EVAL_SUBJECT_ADVANTAGE);
        graphics.fill(barLeft + barWidth / 2, barTop, barLeft + barWidth, barTop + 8, Md3eTokens.EVAL_OPPONENT_ADVANTAGE);
        graphics.fill(barLeft + barWidth / 2 - 2, barTop - 2, barLeft + barWidth / 2 + 2, barTop + 10, Md3eTokens.EVAL_TURNING_POINT);

        var caps = ModeCapabilityRegistry.forMode(viewModel.mode());
        graphics.text(this.font, viewModel.fightTitle(), left + 16, top + 16, Md3eTokens.ON_SURFACE, true);
        graphics.text(
                this.font,
                "Mode: " + viewModel.mode().label() + " (" + caps.fightReview() + ")",
                left + 16,
                top + 32,
                Md3eTokens.PRIMARY,
                false
        );
        graphics.text(
                this.font,
                "Accuracy: " + viewModel.accuracyScore().displayOrDash() + "   |   Buffered Events: " + viewModel.capturedEvents(),
                left + 16,
                top + 74,
                Md3eTokens.ON_SURFACE_VARIANT,
                false
        );
        graphics.text(
                this.font,
                "Passive capture + Chicory WASM review unlock in Phase 4.",
                left + 16,
                top + 96,
                Md3eTokens.SECONDARY,
                false
        );
        graphics.text(
                this.font,
                "Opt-in dataset upload: OFF (local-first fair-play guarantee)",
                left + 16,
                top + 116,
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
