//! Diagnóstico básico do ambiente de compilação e execução.

#[derive(Debug, PartialEq, Eq)]
pub struct SystemInfo {
    pub os: &'static str,
    pub arch: &'static str,
    pub pointer_width: &'static str,
}

pub fn system_info() -> SystemInfo {
    SystemInfo {
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
        pointer_width: if cfg!(target_pointer_width = "64") {
            "64"
        } else {
            "32"
        },
    }
}

pub fn is_termux_arm64_candidate(info: &SystemInfo) -> bool {
    info.arch == "aarch64" && info.pointer_width == "64"
}

pub fn print_report() {
    let info = system_info();
    println!("Diagnóstico do sistema:");
    println!("  Sistema operacional: {}", info.os);
    println!("  Arquitetura Rust:    {}", info.arch);
    println!("  Ponteiros:           {} bits", info.pointer_width);
    println!(
        "  Alvo Termux ARM64:   {}",
        if is_termux_arm64_candidate(&info) {
            "compatível"
        } else {
            "não confirmado neste dispositivo"
        }
    );
    println!("  Observação: a confirmação final depende de compilar e executar no próprio Termux.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_aarch64_64_bit() {
        let info = SystemInfo {
            os: "android",
            arch: "aarch64",
            pointer_width: "64",
        };
        assert!(is_termux_arm64_candidate(&info));
    }

    #[test]
    fn rejects_non_arm64() {
        let info = SystemInfo {
            os: "linux",
            arch: "x86_64",
            pointer_width: "64",
        };
        assert!(!is_termux_arm64_candidate(&info));
    }

    #[test]
    fn current_system_info_is_populated() {
        let info = system_info();
        assert!(!info.os.is_empty());
        assert!(!info.arch.is_empty());
    }
}
