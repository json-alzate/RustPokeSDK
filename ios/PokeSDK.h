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
 * Obtiene información de un Pokémon por su ID.
 * 
 * @param pokemon_id El ID del Pokémon (1-898+)
 * @return Un string C con información del Pokémon (debe ser liberado con free_string)
 */
char* get_pokemon_info_ios(int pokemon_id);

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
