package com.example.ps1emulator

import org.json.JSONObject

/**
 * Preferências persistidas por jogo. Valores são opções de apresentação futuras;
 * não controlam uma sessão de emulação enquanto o renderer não existir.
 */
data class GameSettings(
    val resolutionScale: String = "Original",
    val filter: String = "Nearest",
    val smoothing: Boolean = false,
    val vSync: Boolean = true,
    val renderer: String = "Auto",
    val fpsOverlay: Boolean = true,
    val frameLimit: String = "Original (60)",
    val patchesEnabled: Boolean = true
) {
    fun toJson(): String = JSONObject()
        .put("resolutionScale", resolutionScale)
        .put("filter", filter)
        .put("smoothing", smoothing)
        .put("vSync", vSync)
        .put("renderer", renderer)
        .put("fpsOverlay", fpsOverlay)
        .put("frameLimit", frameLimit)
        .put("patchesEnabled", patchesEnabled)
        .toString()

    companion object {
        val resolutionOptions = listOf("Original", "2x", "3x", "4x")
        val filterOptions = listOf("Nearest", "Bilinear")
        val rendererOptions = listOf("Auto", "OpenGL ES", "Vulkan")
        val frameLimitOptions = listOf("Original (60)", "30", "60", "120")

        fun fromJson(raw: String?): GameSettings {
            if (raw.isNullOrBlank()) return GameSettings()
            return try {
                val json = JSONObject(raw)
                GameSettings(
                    resolutionScale = json.optString("resolutionScale", "Original")
                        .takeIf { it in resolutionOptions } ?: "Original",
                    filter = json.optString("filter", "Nearest")
                        .takeIf { it in filterOptions } ?: "Nearest",
                    smoothing = json.optBoolean("smoothing", false),
                    vSync = json.optBoolean("vSync", true),
                    renderer = json.optString("renderer", "Auto")
                        .takeIf { it in rendererOptions } ?: "Auto",
                    fpsOverlay = json.optBoolean("fpsOverlay", true),
                    frameLimit = json.optString("frameLimit", "Original (60)")
                        .takeIf { it in frameLimitOptions } ?: "Original (60)",
                    patchesEnabled = json.optBoolean("patchesEnabled", true)
                )
            } catch (_: Exception) {
                GameSettings()
            }
        }
    }
}

/** Catálogo começa vazio: somente patches verificados por jogo poderão ser registrados. */
data class GamePatch(
    val id: String,
    val gameSerial: String,
    val title: String,
    val description: String,
    val verified: Boolean
)

object PatchCatalog {
    val entries: List<GamePatch> = emptyList()

    fun compatiblePatches(gameSerial: String): List<GamePatch> =
        entries.filter { it.verified && it.gameSerial == gameSerial }
}
