#!/bin/bash

# Script de compilación multi-plataforma para PokeSDK
# Uso: ./build.sh [wasm|android|ios|all]

set -e  # Salir si cualquier comando falla

# Colores para output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Función para imprimir mensajes con colores
print_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Función para verificar si un comando existe
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Función para instalar dependencias necesarias
install_dependencies() {
    print_info "Verificando dependencias..."
    
    # Verificar Rust
    if ! command_exists rustc; then
        print_error "Rust no está instalado. Instala desde https://rustup.rs/"
        exit 1
    fi
    
    # Verificar wasm-pack para WebAssembly
    if ! command_exists wasm-pack; then
        print_info "Instalando wasm-pack..."
        curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh
    fi
    
    # Verificar Android NDK para Android
    if [[ "$1" == "android" || "$1" == "all" ]]; then
        if ! command_exists cargo-ndk; then
            print_info "Instalando cargo-ndk..."
            cargo install cargo-ndk
        fi
        
        # Verificar que Android NDK esté instalado
        if [[ -z "$ANDROID_NDK_HOME" && -z "$NDK_HOME" ]]; then
            print_warning "ANDROID_NDK_HOME o NDK_HOME no está configurado."
            print_warning "Por favor instala Android NDK y configura la variable de entorno."
        fi
    fi
    
    # Verificar Xcode para iOS
    if [[ "$1" == "ios" || "$1" == "all" ]]; then
        if [[ "$OSTYPE" != "darwin"* ]]; then
            print_error "iOS solo se puede compilar en macOS con Xcode instalado."
            exit 1
        fi
        
        if ! command_exists xcodebuild; then
            print_error "Xcode no está instalado. Necesario para compilar para iOS."
            exit 1
        fi
    fi
}

# Función para compilar WebAssembly
build_wasm() {
    print_info "Compilando para WebAssembly..."
    
    # Crear directorio de salida
    mkdir -p dist/wasm
    
    # Compilar con wasm-pack
    wasm-pack build --target web --out-dir dist/wasm --features wasm
    
    if [ $? -eq 0 ]; then
        print_success "WebAssembly compilado exitosamente en dist/wasm/"
    else
        print_error "Error compilando WebAssembly"
        exit 1
    fi
}

# Función para compilar Android
build_android() {
    print_info "Compilando para Android..."
    
    # Crear directorio de salida
    mkdir -p dist/android
    
    # Agregar targets para Android si no existen
    rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
    
    # Compilar para diferentes arquitecturas Android
    ANDROID_TARGETS=("aarch64-linux-android" "armv7-linux-androideabi" "i686-linux-android" "x86_64-linux-android")
    
    for target in "${ANDROID_TARGETS[@]}"; do
        print_info "Compilando para $target..."
        cargo ndk -t "$target" -o dist/android build --features android --release
    done
    
    if [ $? -eq 0 ]; then
        print_success "Android compilado exitosamente en dist/android/"
    else
        print_error "Error compilando para Android"
        exit 1
    fi
}

# Función para compilar iOS
build_ios() {
    print_info "Compilando para iOS..."
    
    # Crear directorio de salida
    mkdir -p dist/ios
    
    # Agregar targets para iOS si no existen
    rustup target add aarch64-apple-ios x86_64-apple-ios aarch64-apple-ios-sim
    
    # Compilar para diferentes arquitecturas iOS
    IOS_TARGETS=("aarch64-apple-ios" "x86_64-apple-ios" "aarch64-apple-ios-sim")
    
    for target in "${IOS_TARGETS[@]}"; do
        print_info "Compilando para $target..."
        cargo build --target "$target" --features ios --release
    done
    
    # Crear directorio de salida para iOS
    mkdir -p dist/ios
    
    # Copiar archivos compilados
    for target in "${IOS_TARGETS[@]}"; do
        mkdir -p "dist/ios/$target"
        cp "target/$target/release/libpoke_sdk.a" "dist/ios/$target/"
    done
    
    if [ $? -eq 0 ]; then
        print_success "iOS compilado exitosamente en dist/ios/"
    else
        print_error "Error compilando para iOS"
        exit 1
    fi
}

# Función para compilar todas las plataformas
build_all() {
    print_info "Compilando para todas las plataformas..."
    
    install_dependencies "all"
    
    build_wasm
    build_android
    build_ios
    
    print_success "¡Todas las plataformas compiladas exitosamente!"
    print_info "Archivos generados:"
    print_info "  - WebAssembly: dist/wasm/"
    print_info "  - Android: dist/android/"
    print_info "  - iOS: dist/ios/"
}

# Función para mostrar ayuda
show_help() {
    echo "Uso: $0 [PLATFORM]"
    echo ""
    echo "PLATFORM puede ser:"
    echo "  wasm     - Compilar para WebAssembly"
    echo "  android  - Compilar para Android"
    echo "  ios      - Compilar para iOS"
    echo "  all      - Compilar para todas las plataformas"
    echo "  help     - Mostrar esta ayuda"
    echo ""
    echo "Ejemplos:"
    echo "  $0 wasm"
    echo "  $0 android"
    echo "  $0 all"
}

# Función para limpiar archivos de compilación
clean() {
    print_info "Limpiando archivos de compilación..."
    cargo clean
    rm -rf dist/
    print_success "Limpieza completada"
}

# Main
main() {
    case "${1:-help}" in
        "wasm")
            install_dependencies "wasm"
            build_wasm
            ;;
        "android")
            install_dependencies "android"
            build_android
            ;;
        "ios")
            install_dependencies "ios"
            build_ios
            ;;
        "all")
            build_all
            ;;
        "clean")
            clean
            ;;
        "help"|"-h"|"--help")
            show_help
            ;;
        *)
            print_error "Plataforma no válida: $1"
            echo ""
            show_help
            exit 1
            ;;
    esac
}

# Verificar que estamos en el directorio correcto
if [ ! -f "Cargo.toml" ]; then
    print_error "No se encontró Cargo.toml. Ejecuta este script desde el directorio raíz del proyecto."
    exit 1
fi

# Ejecutar función principal
main "$@"
