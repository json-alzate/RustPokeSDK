# 🎮 PokeSDK

SDK multi-plataforma desarrollado en Rust para aplicaciones relacionadas con Pokémon. Compilable para WebAssembly, Android e iOS.

## ✨ Características

- 🦀 Desarrollado en Rust para máximo rendimiento y seguridad
- 🌐 Soporte para WebAssembly
- 📱 Soporte para Android (JNI)
- 🍎 Soporte para iOS (C interop)
- 🧪 Tests unitarios incluidos
- 🚀 Script de compilación automatizado

## 🚀 Instalación y Uso

### Prerequisitos

- Rust (instala desde [rustup.rs](https://rustup.rs/))
- Para WebAssembly: `wasm-pack`
- Para Android: Android NDK
- Para iOS: Xcode (solo en macOS)

### Compilación

```bash
# Compilar para WebAssembly
./build.sh wasm

# Compilar para Android
./build.sh android

# Compilar para iOS (solo en macOS)
./build.sh ios

# Compilar para todas las plataformas
./build.sh all
```

### Funcionalidad

El SDK incluye una función simple para probar la compilación:

```rust
pub fn multiply_by_two(number: i32) -> MultiplyResult {
    let result = number * 2;
    let message = format!("El resultado es {}, gracias!", result);
    
    MultiplyResult {
        result,
        message,
    }
}
```

## 📁 Estructura del Proyecto

```
poke_sdk/
├── src/
│   └── lib.rs              # Código principal en Rust
├── android/                # Archivos específicos para Android
│   ├── build.gradle
│   ├── src/main/java/
│   └── README.md
├── ios/                    # Archivos específicos para iOS
│   ├── PokeSDK.h
│   ├── PokeSDK.swift
│   ├── PokeSDK.podspec
│   └── README.md
├── dist/                   # Archivos compilados (generado)
│   ├── wasm/
│   ├── android/
│   └── ios/
├── build.sh               # Script de compilación
├── example.html           # Ejemplo para WebAssembly
├── Cargo.toml             # Configuración de Rust
└── README.md              # Este archivo
```

## 🌐 WebAssembly

### Compilación

```bash
./build.sh wasm
```

### Uso en JavaScript

```javascript
import init, { multiply_by_two_wasm } from './dist/wasm/poke_sdk.js';

await init();
const result = multiply_by_two_wasm(5);
console.log(result); // {"result": 10, "message": "El resultado es 10, gracias!"}
```

### Demo

Abre `example.html` en un navegador para probar la funcionalidad WebAssembly.

## 📱 Android

### Compilación

```bash
./build.sh android
```

### Uso en Java

```java
import com.poke_sdk.PokeSDK;

PokeSDK sdk = new PokeSDK();
String result = sdk.multiplyByTwo(5);
// result: "El resultado es 10, gracias!"
```

Ver `android/README.md` para instrucciones detalladas de integración.

## 🍎 iOS

### Compilación

```bash
./build.sh ios
```

### Uso en Swift

```swift
import PokeSDK

let pokeSDK = PokeSDK()
let result = pokeSDK.multiplyByTwo(5)
// result: "El resultado es 10, gracias!"
```

Ver `ios/README.md` para instrucciones detalladas de integración.

## 🧪 Testing

```bash
cargo test
```

## 📦 Distribución

Los archivos compilados se generan en el directorio `dist/`:

- `dist/wasm/` - Archivos WebAssembly
- `dist/android/` - Librerías `.so` para Android
- `dist/ios/` - Librerías `.a` para iOS

## 🛠️ Desarrollo

### Agregar nuevas funciones

1. Implementa la función en `src/lib.rs`
2. Agrega las exposiciones para cada plataforma:
   - WebAssembly: `#[wasm_bindgen]`
   - Android: `#[no_mangle]` con JNI
   - iOS: `#[no_mangle]` con C interop
3. Actualiza los wrappers en cada plataforma
4. Agrega tests

### Scripts útiles

```bash
# Limpiar archivos compilados
./build.sh clean

# Ver ayuda
./build.sh help

# Verificar dependencias
./build.sh wasm  # Verifica automáticamente dependencias
```

## 📄 Licencia

MIT License - ver archivo `LICENSE` para más detalles.

## 🤝 Contribuir

1. Fork el proyecto
2. Crea una rama para tu feature (`git checkout -b feature/AmazingFeature`)
3. Commit tus cambios (`git commit -m '✨ Agregar AmazingFeature'`)
4. Push a la rama (`git push origin feature/AmazingFeature`)
5. Abre un Pull Request

## 📞 Soporte

Si tienes problemas o preguntas, por favor abre un issue en el repositorio.
