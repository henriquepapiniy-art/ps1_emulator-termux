package com.example.ps1emulator

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class CueValidatorTest {
    @Test fun parsesQuotedAndUnquotedFileEntries() {
        val cue = """FILE "Game Disc.bin" BINARY
FILE audio.bin BINARY
TRACK 02 AUDIO"""
        assertEquals(listOf("Game Disc.bin", "audio.bin"), CueValidator.referencedFiles(cue))
    }
    @Test fun rejectsCueWithoutFiles() {
        assertTrue(CueValidator.referencedFiles("REM empty").isEmpty())
    }
}
