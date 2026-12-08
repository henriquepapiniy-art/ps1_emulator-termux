#!/data/data/com.termux/files/usr/bin/bash
set -euo pipefail

echo "== Preparação do PS1 Emulator Rust =="

if ! command -v pkg >/dev/null 2>&1; then
  echo "Erro: este script deve ser executado dentro do Termux."
  exit 1
fi

echo "[1/4] Atualizando pacotes..."
pkg update -y
pkg upgrade -y

echo "[2/4] Instalando ferramentas..."
pkg install -y rust git clang make

echo "[3/4] Verificando arquitetura..."
ARCH="$(uname -m)"
echo "Arquitetura detectada: ${ARCH}"
if [ "${ARCH}" != "aarch64" ]; then
  echo "Aviso: o alvo principal é ARM64 (aarch64); compilação não confirmada para esta arquitetura."
fi

echo "[4/4] Verificando Rust e Cargo..."
rustc --version
cargo --version

echo
echo "Ambiente preparado. Na pasta do projeto, execute:"
echo "  cargo fmt --check"
echo "  cargo test"
echo "  cargo build --release"
