//
//  PokeSDK.swift
//  PokeSDK
//
//  Wrapper Swift para PokeSDK
//

import Foundation

public class PokeSDK {
    
    /**
     * Multiplica un número por 2 y devuelve el resultado con un mensaje.
     * 
     * - Parameter number: El número a multiplicar
     * - Returns: El mensaje con el resultado de la multiplicación
     */
    public func multiplyByTwo(_ number: Int32) -> String {
        let resultPtr = multiply_by_two_ios(number)
        let result = String(cString: resultPtr)
        free_string(resultPtr)
        return result
    }
    
    /**
     * Método de conveniencia que acepta Int en lugar de Int32
     */
    public func multiplyByTwo(_ number: Int) -> String {
        return multiplyByTwo(Int32(number))
    }
}

// Extensión para hacer el SDK más fácil de usar
public extension PokeSDK {
    
    /**
     * Método estático para multiplicar un número por 2
     */
    static func multiply(_ number: Int) -> String {
        let sdk = PokeSDK()
        return sdk.multiplyByTwo(number)
    }
    
    /**
     * Método de ejemplo para probar múltiples números
     */
    static func testMultipleNumbers() {
        let testNumbers: [Int] = [5, 0, -3, 100]
        let sdk = PokeSDK()
        
        print("🧪 Probando PokeSDK:")
        for number in testNumbers {
            let result = sdk.multiplyByTwo(number)
            print("  Input: \(number) -> \(result)")
        }
    }
}
