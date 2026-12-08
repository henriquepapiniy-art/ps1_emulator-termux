package com.example.ps1emulator

import android.app.Activity
import android.app.AlertDialog
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.graphics.Color
import android.view.Gravity
import android.view.View
import android.widget.*
import org.json.JSONArray
import org.json.JSONObject

class MainActivity : Activity() {
    companion object {
        private const val PICK = 4102
        init { System.loadLibrary("ps1_emulator") }
        @JvmStatic external fun nativeCoreStatus(): String
    }

    private lateinit var status: TextView
    private lateinit var fpsStatus: TextView
    private lateinit var list: LinearLayout
    private val games = mutableListOf<GameEntry>()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(24, 28, 24, 24)
            setBackgroundColor(Color.rgb(15, 23, 42))
        }
        root.addView(TextView(this).apply {
            text = "PS1 EMULATOR"
            textSize = 27f
            gravity = Gravity.CENTER
            setTextColor(Color.WHITE)
        })
        root.addView(Button(this).apply {
            text = "Adicionar jogo"
            setOnClickListener { pickGames() }
        })
        val actions = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        actions.addView(Button(this).apply {
            text = "Pausa"
            setOnClickListener { showPauseMenu() }
        }, LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
        actions.addView(Button(this).apply {
            text = "FPS / Gráficos"
            setOnClickListener { showGlobalPerformanceInfo() }
        }, LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
        root.addView(actions)
        root.addView(TextView(this).apply {
            text = "Biblioteca"
            textSize = 20f
            setTextColor(Color.WHITE)
            setPadding(0, 18, 0, 8)
        })
        list = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        root.addView(list)
        fpsStatus = TextView(this).apply {
            text = "FPS: --   Quadros perdidos: -- (renderer ainda não implementado)"
            setTextColor(Color.LTGRAY)
            setPadding(0, 14, 0, 4)
        }
        root.addView(fpsStatus)
        status = TextView(this).apply {
            setTextColor(Color.LTGRAY)
            setPadding(0, 8, 0, 8)
        }
        root.addView(status)
        root.addView(Button(this).apply {
            text = "Verificar núcleo Rust"
            setOnClickListener { refresh() }
        })
        root.addView(TextView(this).apply {
            text = "Protótipo: importa jogos e salva configurações. A execução, GPU, áudio e telemetria real ainda não estão disponíveis."
            setTextColor(Color.LTGRAY)
            setPadding(0, 12, 0, 0)
        })
        setContentView(ScrollView(this).apply { addView(root) })
        load()
        render()
        refresh()
    }

    private fun pickGames() {
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "*/*"
            putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true)
        }
        startActivityForResult(intent, PICK)
    }

    @Deprecated("SAF compatibility with minSdk 23")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode != PICK || resultCode != RESULT_OK || data == null) return
        val uris = linkedMapOf<String, Uri>()
        data.data?.let { uris[it.toString()] = it }
        data.clipData?.let { clip ->
            for (index in 0 until clip.itemCount) {
                val uri = clip.getItemAt(index).uri
                uris[uri.toString()] = uri
            }
        }
        val names = uris.values.associateWith { displayName(it) }
        val selectedNames = names.values
        var count = 0
        val errors = mutableListOf<String>()
        for ((key, uri) in uris) {
            val name = names[uri] ?: "arquivo"
            val ext = name.substringAfterLast('.', "").lowercase()
            if (ext !in setOf("cue", "bin", "iso") || games.any { it.uri == key }) continue
            try {
                contentResolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION)
            } catch (_: SecurityException) { }
            when (ext) {
                "iso" -> { games += GameEntry(key, name, "ISO"); count++ }
                "bin" -> if (selectedNames.none { it.endsWith(".cue", true) }) {
                    games += GameEntry(key, name, "BIN sem CUE")
                    count++
                }
                "cue" -> try {
                    val cueText = contentResolver.openInputStream(uri)?.use { stream ->
                        val bytes = ByteArray(262144)
                        val size = stream.read(bytes)
                        require(size > 0) { "CUE vazio" }
                        String(bytes, 0, size, Charsets.UTF_8)
                    } ?: error("não foi possível ler o CUE")
                    val refs = CueValidator.referencedFiles(cueText)
                    require(refs.isNotEmpty()) { "CUE sem entradas FILE" }
                    val missing = refs.filter { ref -> selectedNames.none { it.equals(ref, true) } }
                    require(missing.isEmpty()) { "selecione também: ${missing.joinToString()}" }
                    games += GameEntry(key, name, "BIN/CUE")
                    count++
                } catch (e: Exception) {
                    errors += "$name: ${e.message}"
                }
            }
        }
        save()
        render()
        val message = "$count jogo(s) adicionado(s)." +
            if (errors.isEmpty()) "" else "\n" + errors.joinToString("\n")
        AlertDialog.Builder(this).setMessage(message).setPositiveButton("OK", null).show()
    }

    private fun displayName(uri: Uri): String {
        contentResolver.query(
            uri,
            arrayOf(android.provider.OpenableColumns.DISPLAY_NAME),
            null, null, null
        )?.use { cursor ->
            if (cursor.moveToFirst()) return cursor.getString(0)
        }
        return uri.lastPathSegment ?: "jogo"
    }

    private fun render() {
        list.removeAllViews()
        if (games.isEmpty()) {
            list.addView(TextView(this).apply {
                text = "Nenhum jogo importado."
                setTextColor(Color.LTGRAY)
            })
        }
        games.toList().forEach { game ->
            val box = LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(10, 8, 10, 8)
                setBackgroundColor(Color.rgb(30, 41, 59))
            }
            box.addView(TextView(this).apply {
                text = "${game.name}\nFormato: ${game.format}\nURI: ${game.uri}"
                setTextColor(Color.WHITE)
                textSize = 12f
            })
            box.addView(Button(this).apply {
                text = "Iniciar (aguardando núcleo de execução)"
                isEnabled = false
            })
            val row = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
            row.addView(Button(this).apply {
                text = "Configurar"
                setOnClickListener { showGameSettings(game) }
            }, LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
            row.addView(Button(this).apply {
                text = "Patches"
                setOnClickListener { showPatches(game) }
            }, LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
            row.addView(Button(this).apply {
                text = "Remover"
                setOnClickListener { games.remove(game); save(); render() }
            }, LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
            box.addView(row)
            list.addView(box)
        }
    }

    private fun settingsKey(game: GameEntry) = "settings_${game.uri.hashCode()}"

    private fun readSettings(game: GameEntry): GameSettings =
        GameSettings.fromJson(getSharedPreferences("game_settings", 0).getString(settingsKey(game), null))

    private fun showGameSettings(game: GameEntry) {
        val current = readSettings(game)
        val panel = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(28, 12, 28, 8)
        }
        fun addSpinner(label: String, values: List<String>, selected: String): Spinner {
            panel.addView(TextView(this).apply { text = label; setPadding(0, 8, 0, 4) })
            val spinner = Spinner(this)
            spinner.adapter = ArrayAdapter(
                this, android.R.layout.simple_spinner_dropdown_item, values
            )
            spinner.setSelection(values.indexOf(selected).coerceAtLeast(0))
            panel.addView(spinner)
            return spinner
        }
        fun addSwitch(label: String, checked: Boolean): Switch {
            val control = Switch(this).apply { text = label; isChecked = checked }
            panel.addView(control)
            return control
        }
        val resolution = addSpinner("Escala de resolução", GameSettings.resolutionOptions, current.resolutionScale)
        val filter = addSpinner("Filtro de textura", GameSettings.filterOptions, current.filter)
        val renderer = addSpinner("Backend gráfico (preparação)", GameSettings.rendererOptions, current.renderer)
        val frameLimit = addSpinner("Limite de apresentação (não altera a emulação)", GameSettings.frameLimitOptions, current.frameLimit)
        val smoothing = addSwitch("Suavização de imagem", current.smoothing)
        val vSync = addSwitch("V-Sync", current.vSync)
        val fps = addSwitch("Exibir contador de FPS", current.fpsOverlay)
        val patches = addSwitch("Permitir patches verificados", current.patchesEnabled)
        panel.addView(TextView(this).apply {
            text = "As opções são salvas por jogo. Escala, filtros, V-Sync e FPS só terão efeito quando o renderer e o loop de emulação forem implementados."
            textSize = 12f
            setTextColor(Color.DKGRAY)
            setPadding(0, 10, 0, 0)
        })
        val scroll = ScrollView(this).apply { addView(panel) }
        val dialog = AlertDialog.Builder(this)
            .setTitle("Configurações — ${game.name}")
            .setView(scroll)
            .setNegativeButton("Cancelar", null)
            .setNeutralButton("Restaurar padrão", null)
            .setPositiveButton("Salvar", null)
            .create()
        dialog.setOnShowListener {
            dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener {
                val settings = GameSettings(
                    resolutionScale = resolution.selectedItem.toString(),
                    filter = filter.selectedItem.toString(),
                    smoothing = smoothing.isChecked,
                    vSync = vSync.isChecked,
                    renderer = renderer.selectedItem.toString(),
                    fpsOverlay = fps.isChecked,
                    frameLimit = frameLimit.selectedItem.toString(),
                    patchesEnabled = patches.isChecked
                )
                getSharedPreferences("game_settings", 0).edit()
                    .putString(settingsKey(game), settings.toJson()).apply()
                dialog.dismiss()
                Toast.makeText(this, "Configurações salvas para ${game.name}", Toast.LENGTH_SHORT).show()
            }
            dialog.getButton(AlertDialog.BUTTON_NEUTRAL).setOnClickListener {
                getSharedPreferences("game_settings", 0).edit().remove(settingsKey(game)).apply()
                dialog.dismiss()
                Toast.makeText(this, "Padrões restaurados", Toast.LENGTH_SHORT).show()
            }
        }
        dialog.show()
    }

    private fun showPatches(game: GameEntry) {
        val patches = PatchCatalog.compatiblePatches("")
        val message = if (patches.isEmpty()) {
            "Nenhum patch verificado está cadastrado para este jogo. Nenhum desbloqueio de FPS ou resolução será aplicado sem identificação e validação reais."
        } else {
            patches.joinToString("\n\n") { "${it.title}\n${it.description}" }
        }
        AlertDialog.Builder(this)
            .setTitle("Patches — ${game.name}")
            .setMessage(message)
            .setPositiveButton("OK", null)
            .show()
    }

    private fun showGlobalPerformanceInfo() {
        AlertDialog.Builder(this)
            .setTitle("FPS e gráficos")
            .setMessage(
                "Telemetria: indisponível (sem loop de emulação/renderização).\n" +
                "Quadros perdidos: indisponível.\n\n" +
                "60/120 Hz e limites 30/60/120 são opções preparadas nas configurações por jogo; ainda não controlam a apresentação. A velocidade original será preservada quando o frame pacing for implementado."
            )
            .setPositiveButton("OK", null)
            .show()
    }

    private fun showPauseMenu() {
        val items = arrayOf(
            "Continuar (sem sessão ativa)",
            "Reiniciar jogo (indisponível)",
            "Salvar estado (indisponível)",
            "Carregar estado (indisponível)",
            "Voltar à biblioteca"
        )
        AlertDialog.Builder(this)
            .setTitle("Pausa")
            .setItems(items) { dialog, which ->
                if (which == 4) dialog.dismiss()
                else Toast.makeText(this, "A emulação ainda não possui uma sessão ativa.", Toast.LENGTH_SHORT).show()
            }
            .setNegativeButton("Fechar", null)
            .show()
    }

    override fun onStop() {
        super.onStop()
        // Quando existir uma sessão nativa, o ciclo de vida chamará pause/resume via JNI.
        // Atualmente não há loop de emulação em execução para pausar.
    }

    private fun load() {
        try {
            val array = JSONArray(getSharedPreferences("library", 0).getString("games", "[]"))
            for (index in 0 until array.length()) {
                val item = array.getJSONObject(index)
                games += GameEntry(
                    item.getString("uri"),
                    item.getString("name"),
                    item.getString("format")
                )
            }
        } catch (_: Exception) {
            games.clear()
        }
    }

    private fun save() {
        val array = JSONArray()
        games.forEach { game ->
            array.put(JSONObject().put("uri", game.uri).put("name", game.name).put("format", game.format))
        }
        getSharedPreferences("library", 0).edit().putString("games", array.toString()).apply()
    }

    private fun refresh() {
        status.text = try {
            nativeCoreStatus()
        } catch (error: UnsatisfiedLinkError) {
            "Biblioteca Rust indisponível: ${error.message}"
        }
    }
}

internal data class GameEntry(val uri: String, val name: String, val format: String)
