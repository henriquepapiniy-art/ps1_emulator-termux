package com.example.ps1emulator

import android.app.Activity
import android.app.AlertDialog
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.graphics.Color
import android.view.Gravity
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
    private lateinit var list: LinearLayout
    private val games = mutableListOf<GameEntry>()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL; setPadding(24, 28, 24, 24)
            setBackgroundColor(Color.rgb(15, 23, 42))
        }
        root.addView(TextView(this).apply {
            text = "PS1 EMULATOR"; textSize = 27f; gravity = Gravity.CENTER
            setTextColor(Color.WHITE)
        })
        root.addView(Button(this).apply { text = "Adicionar jogo"; setOnClickListener { pickGames() } })
        root.addView(TextView(this).apply {
            text = "Biblioteca"; textSize = 20f; setTextColor(Color.WHITE); setPadding(0, 18, 0, 8)
        })
        list = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        root.addView(list)
        status = TextView(this).apply { setTextColor(Color.LTGRAY); setPadding(0, 18, 0, 8) }
        root.addView(status)
        root.addView(Button(this).apply { text = "Verificar núcleo Rust"; setOnClickListener { refresh() } })
        root.addView(TextView(this).apply {
            text = "Importação disponível. A execução de jogos ainda não foi implementada."
            setTextColor(Color.LTGRAY); setPadding(0, 12, 0, 0)
        })
        setContentView(ScrollView(this).apply { addView(root) })
        load(); render(); refresh()
    }

    private fun pickGames() {
        val i = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE); type = "*/*"
            putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true)
        }
        startActivityForResult(i, PICK)
    }

    @Deprecated("SAF compatibility with minSdk 23")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode != PICK || resultCode != RESULT_OK || data == null) return
        val uris = linkedMapOf<String, Uri>()
        data.data?.let { uris[it.toString()] = it }
        data.clipData?.let { clip -> for (n in 0 until clip.itemCount) {
            val u = clip.getItemAt(n).uri; uris[u.toString()] = u
        } }
        val names = uris.values.associateWith { displayName(it) }
        val selectedNames = names.values
        var count = 0
        val errors = mutableListOf<String>()
        for ((key, uri) in uris) {
            val name = names[uri] ?: "arquivo"
            val ext = name.substringAfterLast('.', "").lowercase()
            if (ext !in setOf("cue", "bin", "iso") || games.any { it.uri == key }) continue
            try { contentResolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION) }
            catch (_: SecurityException) { }
            when (ext) {
                "iso" -> { games += GameEntry(key, name, "ISO"); count++ }
                "bin" -> if (selectedNames.none { it.endsWith(".cue", true) }) {
                    games += GameEntry(key, name, "BIN sem CUE"); count++
                }
                "cue" -> try {
                    val text = contentResolver.openInputStream(uri)?.bufferedReader()?.use { it.readText().take(262144) }
                        ?: error("não foi possível ler o CUE")
                    val refs = CueValidator.referencedFiles(text)
                    require(refs.isNotEmpty()) { "CUE sem entradas FILE" }
                    val missing = refs.filter { ref -> selectedNames.none { it.equals(ref, true) } }
                    require(missing.isEmpty()) { "selecione também: \${missing.joinToString()}" }
                    games += GameEntry(key, name, "BIN/CUE"); count++
                } catch (e: Exception) { errors += "$name: \${e.message}" }
            }
        }
        save(); render()
        val msg = "$count jogo(s) adicionado(s)." + if (errors.isEmpty()) "" else "\n" + errors.joinToString("\n")
        AlertDialog.Builder(this).setMessage(msg).setPositiveButton("OK", null).show()
    }

    private fun displayName(uri: Uri): String {
        contentResolver.query(uri, arrayOf(android.provider.OpenableColumns.DISPLAY_NAME), null, null, null)?.use {
            if (it.moveToFirst()) return it.getString(0)
        }
        return uri.lastPathSegment ?: "jogo"
    }
    private fun render() {
        list.removeAllViews()
        if (games.isEmpty()) list.addView(TextView(this).apply {
            text = "Nenhum jogo importado."; setTextColor(Color.LTGRAY)
        })
        games.toList().forEach { g ->
            val box = LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL; setPadding(10, 8, 10, 8)
                setBackgroundColor(Color.rgb(30, 41, 59))
            }
            box.addView(TextView(this).apply {
                text = "\${g.name}\nFormato: \${g.format}\nURI: \${g.uri}"
                setTextColor(Color.WHITE); textSize = 12f
            })
            box.addView(Button(this).apply {
                text = "Iniciar (núcleo não executa jogos)"; isEnabled = false
            })
            box.addView(Button(this).apply {
                text = "Remover"; setOnClickListener { games.remove(g); save(); render() }
            })
            list.addView(box)
        }
    }
    private fun load() {
        try {
            val a = JSONArray(getSharedPreferences("library", 0).getString("games", "[]"))
            for (n in 0 until a.length()) {
                val o = a.getJSONObject(n)
                games += GameEntry(o.getString("uri"), o.getString("name"), o.getString("format"))
            }
        } catch (_: Exception) { games.clear() }
    }
    private fun save() {
        val a = JSONArray()
        games.forEach { a.put(JSONObject().put("uri", it.uri).put("name", it.name).put("format", it.format)) }
        getSharedPreferences("library", 0).edit().putString("games", a.toString()).apply()
    }
    private fun refresh() {
        status.text = try { nativeCoreStatus() }
        catch (e: UnsatisfiedLinkError) { "Biblioteca Rust indisponível: \${e.message}" }
    }
}
internal data class GameEntry(val uri: String, val name: String, val format: String)
