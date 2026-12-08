package com.example.ps1emulator

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class GameSettingsTest {
    @Test
    fun defaultsAreSafeAndPreserveOriginalTiming() {
        val settings = GameSettings()
        assertEquals("Original", settings.resolutionScale)
        assertEquals("Original (60)", settings.frameLimit)
        assertTrue(settings.vSync)
        assertFalse(settings.smoothing)
    }

    @Test
    fun settingsRoundTripThroughJson() {
        val expected = GameSettings(
            resolutionScale = "2x",
            filter = "Bilinear",
            smoothing = true,
            vSync = false,
            renderer = "OpenGL ES",
            fpsOverlay = false,
            frameLimit = "30",
            patchesEnabled = false
        )
        assertEquals(expected, GameSettings.fromJson(expected.toJson()))
    }

    @Test
    fun invalidOptionsFallBackToDefaults() {
        val settings = GameSettings.fromJson(
            """{"resolutionScale":"16x","renderer":"FakeGPU","frameLimit":"999"}"""
        )
        assertEquals("Original", settings.resolutionScale)
        assertEquals("Auto", settings.renderer)
        assertEquals("Original (60)", settings.frameLimit)
    }

    @Test
    fun patchCatalogDoesNotInventGamePatches() {
        assertTrue(PatchCatalog.entries.isEmpty())
        assertTrue(PatchCatalog.compatiblePatches("SLUS-00000").isEmpty())
    }
}
