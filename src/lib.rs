//! Biblioteca compartilhada pelo executável Termux e pelo aplicativo Android.
pub mod cpu;
pub mod diagnostics;

/// Identificação honesta do estado atual do núcleo.
pub fn core_status() -> String {
    format!(
        "PS1 Emulator Rust v{}\nNúcleo nativo carregado. CPU MIPS R3000A e mapa inicial de memória disponíveis.\nEstado: PROTÓTIPO — não executa jogos. GPU, SPU, CD-ROM, DMA, timers e sistema de interrupções ainda não estão integrados.",
        env!("CARGO_PKG_VERSION")
    )
}

/// Ponte JNI usada pelo aplicativo Android.
#[no_mangle]
pub extern "system" fn Java_com_example_ps1emulator_MainActivity_nativeCoreStatus(
    mut env: jni::JNIEnv,
    _class: jni::objects::JClass,
) -> jni::sys::jstring {
    match env.new_string(core_status()) {
        Ok(value) => value.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}
