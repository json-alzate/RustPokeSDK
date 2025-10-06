Pod::Spec.new do |spec|
  spec.name         = "PokeSDK"
  spec.version      = "0.1.0"
  spec.summary      = "SDK de Pokémon multi-plataforma"
  spec.description  = <<-DESC
                    PokeSDK es un SDK multi-plataforma desarrollado en Rust
                    que proporciona funcionalidades básicas para aplicaciones
                    relacionadas con Pokémon.
                    DESC

  spec.homepage     = "https://github.com/username/poke_sdk"
  spec.license      = { :type => "MIT", :file => "LICENSE" }
  spec.author       = { "Alexander" => "alexander@example.com" }

  spec.platform     = :ios
  spec.ios.deployment_target = "12.0"

  spec.source       = { :path => "." }

  spec.source_files = "PokeSDK.h", "PokeSDK.swift"
  spec.vendored_libraries = "libpoke_sdk.a"

  spec.swift_version = "5.0"

  spec.requires_arc = true

  spec.prepare_command = <<-CMD
    # Script para copiar las librerías compiladas
    mkdir -p ios
    cp ../dist/ios/aarch64-apple-ios/libpoke_sdk.a ios/libpoke_sdk_arm64.a
    cp ../dist/ios/x86_64-apple-ios/libpoke_sdk.a ios/libpoke_sdk_x86_64.a
    
    # Crear librería universal
    lipo -create ios/libpoke_sdk_arm64.a ios/libpoke_sdk_x86_64.a -output libpoke_sdk.a
    
    # Limpiar archivos temporales
    rm -rf ios
  CMD

  spec.subspec 'Core' do |core|
    core.source_files = "PokeSDK.h", "PokeSDK.swift"
    core.vendored_libraries = "libpoke_sdk.a"
  end
end
