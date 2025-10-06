//
//  PokeSDK.h
//  PokeSDK
//
//  PokeSDK para iOS - Header C para interfaz con Rust
//

#ifndef PokeSDK_h
#define PokeSDK_h

#include <stdio.h>

#ifdef __cplusplus
extern "C" {
#endif

/**
 * Multiplica un número por 2 y devuelve el resultado con un mensaje.
 * 
 * @param number El número a multiplicar
 * @return Un string C con el mensaje del resultado (debe ser liberado con free_string)
 */
char* multiply_by_two_ios(int number);

/**
 * Libera la memoria asignada por multiply_by_two_ios.
 * 
 * @param s El string a liberar
 */
void free_string(char* s);

#ifdef __cplusplus
}
#endif

#endif /* PokeSDK_h */
