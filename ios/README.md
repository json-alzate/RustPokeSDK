# PokeSDK iOS

Este directorio contiene los archivos necesarios para integrar PokeSDK en aplicaciones iOS.

## Estructura

```
ios/
├── PokeSDK.h          # Header C para interfaz con Rust
├── PokeSDK.swift      # Wrapper Swift
├── PokeSDK.podspec    # Especificación de CocoaPods
└── README.md         # Este archivo
```

## Uso

### 1. Compilar la librería nativa

```bash
./build.sh ios
```

Esto generará las librerías `.a` en `dist/ios/` para diferentes arquitecturas:
- `aarch64-apple-ios` (ARM64 - dispositivos físicos)
- `x86_64-apple-ios` (x86_64 - simulador Intel)
- `aarch64-apple-ios-sim` (ARM64 - simulador Apple Silicon)

### 2. Integrar en tu proyecto iOS

#### Opción A: CocoaPods

1. Agrega PokeSDK a tu `Podfile`:

```ruby
pod 'PokeSDK', :path => './ios'
```

2. Ejecuta `pod install`

#### Opción B: Integración manual

1. Copia `PokeSDK.h` y `PokeSDK.swift` a tu proyecto
2. Copia `libpoke_sdk.a` a tu proyecto
3. Agrega la librería estática en "Linked Frameworks and Libraries"

### 3. Usar el SDK en tu código Swift

```swift
import PokeSDK

class ViewController: UIViewController {
    override func viewDidLoad() {
        super.viewDidLoad()
        
        let pokeSDK = PokeSDK()
        
        // Ejemplo de uso
        let result = pokeSDK.multiplyByTwo(5)
        print(result) // "El resultado es 10, gracias!"
        
        // O usando el método estático
        let result2 = PokeSDK.multiply(10)
        print(result2) // "El resultado es 20, gracias!"
    }
}
```

### 4. Probar el SDK

```swift
// Probar múltiples números
PokeSDK.testMultipleNumbers()
```

## Requisitos

- iOS 12.0+
- Xcode 12.0+
- Swift 5.0+
- macOS (para compilar desde Rust)

## Arquitecturas soportadas

- ARM64 (dispositivos físicos)
- x86_64 (simulador Intel)
- ARM64 Simulator (simulador Apple Silicon)

## Notas importantes

- Las librerías están compiladas para diferentes arquitecturas
- Para distribución universal, se debe crear una librería universal con `lipo`
- El podspec incluye un script que crea automáticamente la librería universal
- Recuerda liberar la memoria de los strings retornados por las funciones C
