package com.example.ps1emulator

object CueValidator {
    private val fileLine = Regex("""(?im)^\s*FILE\s+"([^"]+)"\s+\S+\s*$|^\s*FILE\s+([^\s"]+)\s+\S+\s*$""")
    fun referencedFiles(cueText: String): List<String> =
        fileLine.findAll(cueText).mapNotNull { m ->
            (m.groups[1]?.value ?: m.groups[2]?.value)?.substringAfterLast('/' )?.substringAfterLast('\\')
        }.distinctBy { it.lowercase() }.toList()
}
