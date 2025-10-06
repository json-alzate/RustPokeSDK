# PokeSDK Android

Este directorio contiene los archivos necesarios para integrar PokeSDK en aplicaciones Android.

## Estructura

```
android/
├── build.gradle          # Configuración de Gradle
├── src/main/java/        # Código Java
│   └── com/poke_sdk/     # Paquete del SDK
│       └── PokeSDK.java  # Interfaz Java para las funciones nativas
└── README.md            # Este archivo
```

## Uso

### 1. Compilar la librería nativa

```bash
./build.sh android
```

Esto generará las librerías `.so` en `dist/android/` para diferentes arquitecturas:
- `aarch64-linux-android` (ARM64)
- `armv7-linux-androideabi` (ARMv7)
- `i686-linux-android` (x86)
- `x86_64-linux-android` (x86_64)

### 2. Integrar en tu proyecto Android

1. Copia las librerías `.so` a tu proyecto:
   ```
   app/src/main/jniLibs/
   ├── arm64-v8a/
   │   └── libpoke_sdk.so
   ├── armeabi-v7a/
   │   └── libpoke_sdk.so
   ├── x86/
   │   └── libpoke_sdk.so
   └── x86_64/
       └── libpoke_sdk.so
   ```

2. Copia la clase `PokeSDK.java` a tu proyecto:
   ```
   app/src/main/java/com/poke_sdk/PokeSDK.java
   ```

3. Usa el SDK en tu código:

```java
import com.poke_sdk.PokeSDK;

public class MainActivity extends AppCompatActivity {
    private PokeSDK pokeSDK;
    
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.activity_main);
        
        pokeSDK = new PokeSDK();
        
        // Ejemplo de uso
        String result = pokeSDK.multiplyByTwo(5);
        Log.d("PokeSDK", result); // "El resultado es 10, gracias!"
    }
}
```

## Requisitos

- Android SDK API 21+
- Android NDK (para compilar desde Rust)
- Rust con target Android configurado

## Arquitecturas soportadas

- ARM64 (aarch64-linux-android)
- ARMv7 (armv7-linux-androideabi)
- x86 (i686-linux-android)
- x86_64 (x86_64-linux-android)
