package com.poke_sdk;

/**
 * PokeSDK - SDK de Pokémon para Android
 * 
 * Esta clase proporciona una interfaz Java para acceder a las funciones
 * nativas implementadas en Rust.
 */
public class PokeSDK {
    
    // Cargar la librería nativa
    static {
        System.loadLibrary("poke_sdk");
    }
    
    /**
     * Multiplica un número por 2 y devuelve el resultado con un mensaje.
     * 
     * @param number El número a multiplicar
     * @return El mensaje con el resultado de la multiplicación
     */
    public native String multiplyByTwo(int number);
    
    /**
     * Método de ejemplo para probar la integración
     */
    public static void main(String[] args) {
        PokeSDK sdk = new PokeSDK();
        
        // Probar con diferentes números
        int[] testNumbers = {5, 0, -3, 100};
        
        for (int num : testNumbers) {
            String result = sdk.multiplyByTwo(num);
            System.out.println("Input: " + num + " -> " + result);
        }
    }
}
