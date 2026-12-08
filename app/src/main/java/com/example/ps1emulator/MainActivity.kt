package com.example.ps1emulator

import android.app.Activity
import android.os.Bundle
import android.graphics.Color
import android.view.Gravity
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView

class MainActivity : Activity() {
    companion object {
        init { System.loadLibrary("ps1_emulator") }
        @JvmStatic external fun nativeCoreStatus(): String
    }

    private lateinit var status: TextView

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(28, 36, 28, 28)
            setBackgroundColor(Color.rgb(15, 23, 42))
        }
        val title = TextView(this).apply {
            text = "PS1 EMULATOR"
            textSize = 28f
            setTextColor(Color.WHITE)
            gravity = Gravity.CENTER
        }
        val badge = TextView(this).apply {
            text = "PROTÓTIPO ANDROID • ARM64"
            textSize = 13f
            setTextColor(Color.rgb(250, 204, 21))
            gravity = Gravity.CENTER
            setPadding(0, 12, 0, 24)
        }
        status = TextView(this).apply {
            textSize = 15f
            setTextColor(Color.rgb(226, 232, 240))
            setPadding(0, 16, 0, 16)
        }
        val refresh = Button(this).apply {
            text = "Verificar núcleo Rust"
            setOnClickListener { refreshStatus() }
        }
        val note = TextView(this).apply {
            text = "\nEsta versão confirma a comunicação entre Android e Rust. Ainda não carrega nem executa jogos de PlayStation."
            textSize = 14f
            setTextColor(Color.rgb(148, 163, 184))
        }
        root.addView(title)
        root.addView(badge)
        root.addView(status)
        root.addView(refresh)
        root.addView(note)
        setContentView(ScrollView(this).apply { addView(root) })
        refreshStatus()
    }

    private fun refreshStatus() {
        status.text = try {
            nativeCoreStatus()
        } catch (error: UnsatisfiedLinkError) {
            "Biblioteca nativa não carregada: ${error.message}"
        }
    }
}
